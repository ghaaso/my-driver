//! Owner unit: md-x-int-views-money
//! The money commands (K2): `record_payment` and `withdraw_deduction`, read as the pages send them
//! (`prototype/owner-ui/js/pages/money.js:754` and `:906`; docs/design/UI-PLAN.md:487). Neither signs or stores anything: each checks the
//! request against the pay book of the Replica and puts one write into `CommandCtx::writes` for the host to apply through md-core's
//! `write_pay_transaction`:
//! `{"write":"pay_transaction","id":"<32 hex>","occurred_unix_ms":n,"entries":[{"account":code,"side":0|1,"minor":n}],"note":"..."}`
//! (the argument names of `md-ffi` `write_pay_transaction`; `reverses` is added for a reversal and is not stored on the wire).

use md_records::chain::sha256;
use serde_json::{Value, json};

use crate::CmdResult;
use crate::replica::{CommandCtx, Replica};
use crate::views::money::{Class, KINDS, account_balances, id_hex, rows_of, start_of};
// md-x-int-own-money2
use md_core::ports::SecureKeyStore;
use md_core::store::HouseholdStore;
use md_core::x_records::{Actor, DeviceRole};
use md_records::chain::GENESIS;
use md_records::cbor::{Reader, Writer};
use md_records::envelope::{Envelope, TimeFields};
use md_records::kind::RecordKind;
use md_records::ports::Store;
use md_rewards::goals::check_threshold;
use md_rewards::x_record_kinds::GoalProposed;
use md_types::ids::{EventId, RecordId, Seq};


use crate::views::money::{
    DriverNotice, LoanPlan, Mark, Month, NoticeKind, PayRunEvent, PaymentMark, RunStep, budget_left, live_payment, loans_of, month_param, open_claims,
    plans_of, run_view,
};

/// The views whose answers a payment changes.
const PAYMENT_EFFECTS: [&str; 7] = ["payments", "payment", "money", "balances", "ledger", "record-payment", "home"];
/// The views whose answers a withdrawn deduction changes.
const WITHDRAW_EFFECTS: [&str; 6] = ["ledger", "payrun", "money", "balances", "flag", "home"];

const METHODS: [&str; 4] = ["bank", "raast", "wallet", "cash"];
/// The largest amount a command takes, in PKR (a bound on what a page can send).
const MAX_PKR: f64 = 1.0e12;

// Account codes of the pay book's wire form (md-core `x_pay::account_from`).
const REWARDS_EXPENSE: u8 = 1;
const REIMBURSED_EXPENSE: u8 = 2;
const PAID_OUTSIDE: u8 = 5;
const WAGES_PAYABLE: u8 = 7;
const ADVANCES: u8 = 8;
const LOANS: u8 = 9;
const FLOAT: u8 = 10;
const UNALLOCATED: u8 = 11;

const DEBIT: u8 = 0;
const CREDIT: u8 = 1;

/// The answer of command `cmd` when this area handles it, else `None`.
pub fn handle(cmd: &str, args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Option<CmdResult> {
    let outcome = match cmd {
        "record_payment" => record_payment(args, replica, ctx),
        "withdraw_deduction" => withdraw_deduction(args, replica, ctx),
        // md-x-int-own-money2
        "run_pay" => run_pay(args, replica, ctx),
        "release_pay" => release_pay(args, replica, ctx),
        "post_without_ack" => post_without_ack(args, replica, ctx),
        "void_payment" => void_payment(args, replica, ctx),
        "change_loan_plan" => change_loan_plan(args, replica, ctx),
        "propose_goal" => propose_goal(args, replica, ctx),
        "approve_reward" => approve_reward(args, replica, ctx),
        "send_statement" => send_statement(args, replica, ctx),
        "send_thanks" => send_thanks(args, replica, ctx),
        _ => return None,
    };
    Some(outcome.unwrap_or_else(CmdResult::refused))
}

/// The id of the next transaction: the time over the position, so a retry at the same time and place replays the same id (PAY-005).
fn next_id(ctx: &CommandCtx, position: usize) -> u128 {
    (u128::from(u64::try_from(ctx.now_ms).unwrap_or(0)) << 64) | (position as u128 + 1)
}

/// The id of the reversal of `original`: derived from it, so withdrawing twice posts one reversal.
fn reversal_id(original: u128) -> u128 {
    reversal_id_of(b"withdraw", original)
}

fn reversal_id_of(prefix: &[u8], original: u128) -> u128 {
    let mut input = prefix.to_vec();
    input.extend_from_slice(&original.to_be_bytes());
    let digest = sha256(&input);
    let mut id = [0u8; 16];
    id.copy_from_slice(&digest[..16]);
    u128::from_be_bytes(id)
}

/// The accounts a payment of `kind` moves: (debit, credit). A repayment and a returned float lower what the driver owes.
fn accounts_of(kind: &str, minor: i64, bal: &std::collections::BTreeMap<u8, i64>) -> (u8, u8) {
    let have = |code: u8| bal.get(&code).copied().unwrap_or(0);
    match kind {
        "advance" => (ADVANCES, PAID_OUTSIDE),
        "loan" => (LOANS, PAID_OUTSIDE),
        "reward" => (REWARDS_EXPENSE, PAID_OUTSIDE),
        "expenseReimbursement" => (REIMBURSED_EXPENSE, PAID_OUTSIDE),
        "floatFunding" => (FLOAT, PAID_OUTSIDE),
        // Repaid against an advance that is open; money no open item claims waits as an unallocated credit (PAY-035).
        "driverRepayment" => (PAID_OUTSIDE, if have(ADVANCES) >= minor { ADVANCES } else { UNALLOCATED }),
        "floatReturned" => (PAID_OUTSIDE, FLOAT),
        _ => (WAGES_PAYABLE, PAID_OUTSIDE),
    }
}

fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// `record_payment{kind, method, amount, date, ref, receipt, mismatch, period}`: amount in PKR; writes one balanced transaction.
fn record_payment(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let kind = text(args, "kind").ok_or("unknown_kind")?;
    if !KINDS.contains(&kind) {
        return Err("unknown_kind");
    }
    if text(args, "method").is_some_and(|m| !METHODS.contains(&m)) {
        return Err("unknown_method");
    }
    let amount = args.get("amount").and_then(Value::as_f64).filter(|a| a.is_finite() && *a > 0.0 && *a <= MAX_PKR).ok_or("bad_amount")?;
    let minor = (amount * 100.0).round() as i64;
    if minor <= 0 {
        return Err("bad_amount");
    }
    let at_ms = match text(args, "date") {
        None => ctx.now_ms,
        Some(date) => {
            let day: jiff::civil::Date = date.parse().map_err(|_| "bad_date")?;
            start_of(day).ok_or("bad_date")?
        }
    };
    let bal = account_balances(replica).ok_or("pay_book_unreadable")?;
    let (debit, credit) = accounts_of(kind, minor, &bal);
    // The book's no-overdraft rule (D17, G-13): what is owed, or is to be recovered, is never taken below zero.
    let lowered = if debit == WAGES_PAYABLE { Some(debit) } else if credit == ADVANCES || credit == FLOAT { Some(credit) } else { None };
    if lowered.is_some_and(|code| bal.get(&code).copied().unwrap_or(0) < minor) {
        return Err("insufficient_balance");
    }
    let rows = rows_of(replica).ok_or("pay_book_unreadable")?;
    // md-x-int-own-money2: allocation lines (PAY-041) and a loan's plan at grant, checked before anything is written.
    let lines = allocation_lines(args, replica, &rows, minor)?;
    let instalments = if kind == "loan" { loan_instalments(args)? } else { None };
    let position = rows.len() + ctx.writes.len();
    let id = next_id(ctx, position);
    ctx.writes.push(json!({
        "write": "pay_transaction", "id": format!("{id:032x}"), "occurred_unix_ms": at_ms,
        "entries": [
            { "account": debit, "side": DEBIT, "minor": minor },
            { "account": credit, "side": CREDIT, "minor": minor },
        ],
        "note": format!("payment: {kind}"),
    }));
    if !lines.is_empty() {
        let lines: Vec<Value> = lines.iter().map(|(target, minor)| json!({ "target": target, "minor": minor })).collect();
        ctx.writes.push(json!({ "write": "payment_mark", "payment": format!("{id:032x}"), "mark": "allocation", "lines": lines }));
    }
    if let Some(count) = instalments {
        let instalment = (minor + i64::from(count) - 1) / i64::from(count);
        ctx.writes.push(json!({
            "write": "payment_mark", "payment": format!("{id:032x}"), "mark": "loan_plan", "count": count, "instalment_minor": instalment,
            "base_minor": minor, "reason": "Granted",
        }));
    }
    Ok(CmdResult { ok: true, error: None, effects: PAYMENT_EFFECTS.map(String::from).to_vec(), id: Some(format!("{id:032x}")) })
}

/// `withdraw_deduction{entryId}` (also read from `paymentId` or `id`): writes the mirror of a posted deduction on its own event date.
fn withdraw_deduction(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let wanted = ["entryId", "paymentId", "id"].iter().find_map(|k| text(args, k)).ok_or("unknown_entry")?;
    let wanted = u128::from_str_radix(wanted, 16).map_err(|_| "unknown_entry")?;
    let rows = rows_of(replica).ok_or("pay_book_unreadable")?;
    let row = rows.iter().find(|r| r.id.as_u128() == wanted && !r.is_reversal).ok_or("unknown_entry")?;
    if row.class != Class::Deduction {
        return Err("not_a_deduction");
    }
    let id = reversal_id(wanted);
    if row.reversed_by.is_some() || ctx.writes.iter().any(|w| w.get("id").and_then(Value::as_str) == Some(&format!("{id:032x}"))) {
        return Err("already_withdrawn");
    }
    let flipped: Vec<(u8, u8, i64)> = row.entries.iter().map(|(code, side, minor)| (*code, if *side == DEBIT { CREDIT } else { DEBIT }, *minor)).collect();
    let reason = text(args, "reason").unwrap_or("Withdrawn by you");
    ctx.writes.push(json!({
        "write": "pay_transaction", "id": format!("{id:032x}"), "occurred_unix_ms": row.at.unix_millis(),
        "entries": flipped.iter().map(|(code, side, minor)| json!({ "account": code, "side": side, "minor": minor })).collect::<Vec<_>>(),
        "note": reason, "reverses": id_hex(row.id),
    }));
    Ok(CmdResult { ok: true, error: None, effects: WITHDRAW_EFFECTS.map(String::from).to_vec(), id: Some(format!("{id:032x}")) })
}

// ==== md-x-int-own-money2 =========================================================================================================
// The pay-run, payment, loan, reward and statement commands. Each checks the request against the replica and puts its writes on
// `CommandCtx::writes`: a `pay_transaction` write (as above) where money moves, and one of these record writes (built by
// `build_owner_record`, which the owner cycle calls):
//   {"write":"pay_run","period":"YYYY-MM","event":"run"|"paid"|"partlyPaid"|"held"|"voided","revision":n,"due_minor":n,"amount_minor":n,"reason":""}
//   {"write":"payment_mark","payment":"<32 hex>","mark":"allocation","lines":[{"target":"..","minor":n}]}
//   {"write":"payment_mark","payment":"<32 hex>","mark":"posted_no_ack"}
//   {"write":"payment_mark","payment":"<32 hex>","mark":"loan_plan","count":n,"instalment_minor":n,"base_minor":n,"reason":".."}
//   {"write":"driver_notice","notice":"statement"|"reward"|"thanks","period":"YYYY-MM"|"","amount_minor":n,"text":".."}
//   {"write":"goal_proposed","goal":n,"metric":0|1,"target":n}

const PAY_RUN_EFFECTS: [&str; 4] = ["payrun", "money", "payments", "home"];
const LOAN_EFFECTS: [&str; 3] = ["loan", "balances", "money"];
const REWARD_EFFECTS: [&str; 6] = ["rewards", "payrun", "ledger", "money", "decision", "home"];
const MAX_INSTALMENTS: i64 = 120;
const MAX_ALLOCATIONS: usize = 32;
const MAX_REASON_CHARS: usize = 120;

/// The owner-written record writes `build_owner_record` makes records of (the owner cycle sends these to it).
pub const OWNER_RECORD_WRITES: [&str; 4] = ["pay_run", "payment_mark", "driver_notice", "goal_proposed"];

fn effects(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn pay_id(args: &Value) -> Result<u128, &'static str> {
    let text = ["paymentId", "loanId", "id"].iter().find_map(|k| text(args, k)).ok_or("unknown_payment")?;
    u128::from_str_radix(text, 16).map_err(|_| "unknown_payment")
}

/// An amount argument in PKR as minor units (above zero, a bounded size).
fn minor_arg(args: &Value, key: &str) -> Result<i64, &'static str> {
    let amount = args.get(key).and_then(Value::as_f64).filter(|a| a.is_finite() && *a > 0.0 && *a <= MAX_PKR).ok_or("bad_amount")?;
    let minor = (amount * 100.0).round() as i64;
    if minor <= 0 { Err("bad_amount") } else { Ok(minor) }
}

fn pay_write(id: u128, at_ms: i64, debit: u8, credit: u8, minor: i64, note: &str) -> Value {
    json!({
        "write": "pay_transaction", "id": format!("{id:032x}"), "occurred_unix_ms": at_ms,
        "entries": [{ "account": debit, "side": DEBIT, "minor": minor }, { "account": credit, "side": CREDIT, "minor": minor }],
        "note": note,
    })
}

/// True when a write already on the context is of `kind` and has `field` equal to `value`.
fn queued(ctx: &CommandCtx, kind: &str, field: &str, value: &str) -> bool {
    ctx.writes.iter().any(|w| w.get("write").and_then(Value::as_str) == Some(kind) && w.get(field).and_then(Value::as_str) == Some(value))
}

/// `run_pay{period?}`: fixes the month's net as a new revision of the pay run.
fn run_pay(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let rows = rows_of(replica).ok_or("pay_book_unreadable")?;
    let month = month_param(args, replica, &rows).ok_or("bad_period")?;
    let run = run_view(replica, &rows, month);
    if run.net_minor <= 0 {
        return Err("nothing_to_pay");
    }
    let revision = match (run.revision, run.outcome) {
        (None, _) => 1,
        (Some(r), "voided") => r.saturating_add(1),
        (Some(r), "pending") if run.stale => r.saturating_add(1),
        (Some(_), "pending") => return Err("already_run"),
        (Some(_), "held") => return Err("held"),
        (Some(_), _) => return Err("already_released"),
    };
    let key = month.key();
    if queued(ctx, "pay_run", "period", &key) {
        return Err("already_run");
    }
    ctx.writes.push(json!({ "write": "pay_run", "period": key, "event": "run", "revision": revision, "due_minor": run.net_minor, "amount_minor": 0, "reason": "" }));
    Ok(CmdResult::ok(effects(&PAY_RUN_EFFECTS)).with_id(&format!("run:{key}:{revision}")))
}

/// `release_pay{period?, outcome: paid|partlyPaid|held|voided, amount?, reason?}`: the owner's decision on the run (record-only: the
/// money moves when the payment is recorded).
fn release_pay(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let step = text(args, "outcome").and_then(RunStep::from_name).filter(|s| *s != RunStep::Run).ok_or("unknown_outcome")?;
    let rows = rows_of(replica).ok_or("pay_book_unreadable")?;
    let month = month_param(args, replica, &rows).ok_or("bad_period")?;
    let run = run_view(replica, &rows, month);
    let (Some(revision), Some(due)) = (run.revision, run.due_minor) else { return Err("no_run") };
    match run.outcome {
        "pending" if run.stale => return Err("stale_run"),
        "pending" | "held" => {}
        "voided" => return Err("no_run"),
        _ => return Err("already_released"),
    }
    let amount = match step {
        RunStep::Paid => due,
        RunStep::PartlyPaid => minor_arg(args, "amount").ok().filter(|a| *a < due).ok_or("bad_amount")?,
        _ => 0,
    };
    let reason = text(args, "reason").unwrap_or(if step == RunStep::Held { "Held by you" } else { "" });
    let key = month.key();
    ctx.writes.push(json!({
        "write": "pay_run", "period": key, "event": step.name(), "revision": revision, "due_minor": due, "amount_minor": amount, "reason": reason,
    }));
    Ok(CmdResult::ok(effects(&PAY_RUN_EFFECTS)).with_id(&format!("run:{key}:{revision}")))
}

/// `post_without_ack{paymentId}`: the owner posts the payment without the driver's acknowledgement (PAY-034).
fn post_without_ack(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let id = pay_id(args)?;
    let rows = rows_of(replica).ok_or("pay_book_unreadable")?;
    let (row, _) = live_payment(&rows, id).ok_or("unknown_payment")?;
    let hex = id_hex(row.id);
    if replica.money2.marks.iter().any(|k| k.payment == row.id && k.mark == Mark::PostedNoAck) || queued(ctx, "payment_mark", "payment", &hex) {
        return Err("already_posted");
    }
    ctx.writes.push(json!({ "write": "payment_mark", "payment": hex, "mark": "posted_no_ack" }));
    Ok(CmdResult::ok(effects(&PAYMENT_EFFECTS)).with_id(&hex))
}

/// `void_payment{paymentId, reason?}`: writes the mirror of the payment on its own event date (PAY-003).
fn void_payment(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let id = pay_id(args)?;
    let rows = rows_of(replica).ok_or("pay_book_unreadable")?;
    let row = rows.iter().find(|r| r.id.as_u128() == id && !r.is_reversal && matches!(r.class, Class::Payment(_))).ok_or("unknown_payment")?;
    let reversal = reversal_id_of(b"void", id);
    if row.reversed_by.is_some() || queued(ctx, "pay_transaction", "id", &format!("{reversal:032x}")) {
        return Err("already_voided");
    }
    let flipped: Vec<Value> = row
        .entries
        .iter()
        .map(|(code, side, minor)| json!({ "account": code, "side": if *side == DEBIT { CREDIT } else { DEBIT }, "minor": minor }))
        .collect();
    let reason = text(args, "reason").unwrap_or("Voided by you");
    ctx.writes.push(json!({
        "write": "pay_transaction", "id": format!("{reversal:032x}"), "occurred_unix_ms": row.at.unix_millis(), "entries": flipped,
        "note": reason, "reverses": id_hex(row.id),
    }));
    Ok(CmdResult::ok(effects(&PAYMENT_EFFECTS)).with_id(&format!("{reversal:032x}")))
}

/// `change_loan_plan{loanId, direction: -1 | 1}`: a new plan version over what is still owed, with one instalment fewer or more.
fn change_loan_plan(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let id = pay_id(args)?;
    let direction = match args.get("direction").and_then(Value::as_i64) {
        Some(d @ (-1 | 1)) => d,
        _ => return Err("bad_direction"),
    };
    let rows = rows_of(replica).ok_or("pay_book_unreadable")?;
    let bal = account_balances(replica).ok_or("pay_book_unreadable")?;
    let loans = loans_of(&rows, &bal);
    let state = loans.iter().find(|l| l.row.id.as_u128() == id).ok_or("unknown_loan")?;
    if state.outstanding_minor <= 0 {
        return Err("loan_settled");
    }
    let hex = id_hex(state.row.id);
    if queued(ctx, "payment_mark", "payment", &hex) {
        return Err("plan_pending");
    }
    let plans = plans_of(&replica.money2, state.row);
    let current = plans.last().map(|(p, _)| i64::from(p.count)).ok_or("unknown_loan")?;
    let count = current + direction;
    if !(1..=MAX_INSTALMENTS).contains(&count) {
        return Err("bad_plan");
    }
    let instalment = (state.outstanding_minor + count - 1) / count;
    let reason = text(args, "reason").unwrap_or("Changed by you");
    ctx.writes.push(json!({
        "write": "payment_mark", "payment": hex, "mark": "loan_plan", "count": count, "instalment_minor": instalment,
        "base_minor": state.outstanding_minor, "reason": reason,
    }));
    Ok(CmdResult::ok(effects(&LOAN_EFFECTS)).with_id(&hex))
}

fn metric_arg(args: &Value) -> Result<u8, &'static str> {
    match args.get("metric") {
        Some(Value::String(s)) if s == "weeklyScore" => Ok(0),
        Some(Value::String(s)) if s == "cleanDays" => Ok(1),
        Some(Value::Number(n)) if n.as_u64() == Some(0) => Ok(0),
        Some(Value::Number(n)) if n.as_u64() == Some(1) => Ok(1),
        _ => Err("bad_metric"),
    }
}

/// `propose_goal{metric: weeklyScore|cleanDays, target, goalId?, recentPerWeek?}`: a goal exists only once the driver accepts it
/// (RWD-03). With `recentPerWeek` the target must be reachable in 3 to 5 weeks at that rate (RWD-22); the driver's phone checks it
/// again at its own recorded rate.
fn propose_goal(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let metric = metric_arg(args)?;
    let target = args.get("target").and_then(Value::as_u64).and_then(|t| u32::try_from(t).ok()).filter(|t| *t > 0).ok_or("bad_target")?;
    if let Some(rate) = args.get("recentPerWeek").and_then(Value::as_u64) {
        let rate = u32::try_from(rate).map_err(|_| "bad_rate")?;
        check_threshold(target, rate).map_err(|_| "target_unreachable")?;
    }
    let goal = match args.get("goalId").and_then(Value::as_u64) {
        Some(g) => g,
        None => {
            // The same goal proposed again on the same day is the same goal.
            let day = crate::replica::local_date(ctx.now_ms).map(|d| d.to_string()).unwrap_or_default();
            let digest = sha256(format!("goal:{metric}:{target}:{day}").as_bytes());
            let mut id = [0u8; 8];
            id.copy_from_slice(&digest[..8]);
            u64::from_be_bytes(id)
        }
    };
    if replica.money2.goals.iter().any(|g| g.goal == goal) || ctx.writes.iter().any(|w| w.get("goal").and_then(Value::as_u64) == Some(goal)) {
        return Err("goal_exists");
    }
    ctx.writes.push(json!({ "write": "goal_proposed", "goal": goal, "metric": metric, "target": target }));
    Ok(CmdResult::ok(effects(&["rewards", "home"])).with_id(&goal.to_string()))
}

/// Pays a reward out of the published budget: the wages the driver is owed rise by `minor` (RWD-06), and the driver gets a notice.
fn pay_reward(replica: &Replica, ctx: &mut CommandCtx, tx_id: u128, minor: i64, kind: NoticeKind, text_arg: &str) -> Result<CmdResult, &'static str> {
    let rows = rows_of(replica).ok_or("pay_book_unreadable")?;
    let (_, cap, left) = budget_left(&replica.money2, &rows, ctx.now_ms).ok_or("no_budget")?;
    if minor > cap.minor() {
        return Err("over_cap");
    }
    if minor > left {
        return Err("over_budget");
    }
    let hex = format!("{tx_id:032x}");
    if rows.iter().any(|r| r.id.as_u128() == tx_id) || queued(ctx, "pay_transaction", "id", &hex) {
        return Err("already_approved");
    }
    let label = if kind == NoticeKind::Thanks { "thank-you" } else { "reward" };
    ctx.writes.push(pay_write(tx_id, ctx.now_ms, REWARDS_EXPENSE, WAGES_PAYABLE, minor, &format!("{label}: {text_arg}")));
    ctx.writes.push(json!({ "write": "driver_notice", "notice": kind.name(), "period": "", "amount_minor": minor, "text": text_arg }));
    Ok(CmdResult::ok(effects(&REWARD_EFFECTS)).with_id(&hex))
}

/// `approve_reward{id, amount, title?}`: the owner approves one reward that is due (RWD-21: only the owner's approval writes money).
fn approve_reward(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let reward = ["id", "rewardId"].iter().find_map(|k| text(args, k)).ok_or("unknown_reward")?;
    let minor = minor_arg(args, "amount")?;
    let digest = sha256(reward.as_bytes());
    let tx_id = reversal_id_of(b"reward", u128::from_be_bytes(<[u8; 16]>::try_from(&digest[..16]).map_err(|_| "unknown_reward")?));
    pay_reward(replica, ctx, tx_id, minor, NoticeKind::RewardApproved, text(args, "title").unwrap_or(reward))
}

/// `send_thanks{amount, reason}`: a thank-you paid from the reward budget (the video's 500, 1,000 or 2,000 and a reason).
fn send_thanks(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let minor = minor_arg(args, "amount")?;
    let reason = text(args, "reason").filter(|r| r.chars().count() <= MAX_REASON_CHARS).ok_or("bad_reason")?;
    let position = rows_of(replica).ok_or("pay_book_unreadable")?.len() + ctx.writes.len();
    let tx_id = next_id(ctx, position);
    pay_reward(replica, ctx, tx_id, minor, NoticeKind::Thanks, reason)
}

/// `send_statement{period?}`: the one-tap period statement to the driver (PAY-044); the driver answers Confirmed or Not confirmed.
fn send_statement(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, &'static str> {
    let rows = rows_of(replica).ok_or("pay_book_unreadable")?;
    let month = month_param(args, replica, &rows).ok_or("bad_period")?;
    let key = month.key();
    let lines_net: i64 = rows
        .iter()
        .filter(|r| r.is_live() && month.contains(r.at.unix_millis()) && !matches!(r.class, Class::Payment(_) | Class::Hold | Class::Release | Class::Other))
        .map(|r| r.effect)
        .sum();
    if !rows.iter().any(|r| r.is_live() && month.contains(r.at.unix_millis())) {
        return Err("nothing_to_send");
    }
    if replica.money2.notices.iter().any(|n| n.kind == NoticeKind::Statement && n.period == key) || queued(ctx, "driver_notice", "period", &key) {
        return Err("already_sent");
    }
    ctx.writes.push(json!({ "write": "driver_notice", "notice": "statement", "period": key, "amount_minor": lines_net, "text": "" }));
    Ok(CmdResult::ok(effects(&["money", "home"])).with_id(&format!("statement:{key}")))
}

/// The allocation lines of a `record_payment` (PAY-041): `allocations:[{target, amount}]`, each naming an open item that exists, the
/// sum not above the payment. Nothing is matched by guessing: an unknown target refuses the payment.
fn allocation_lines(args: &Value, replica: &Replica, rows: &[crate::views::money::Row], minor: i64) -> Result<Vec<(String, i64)>, &'static str> {
    let Some(list) = args.get("allocations").and_then(Value::as_array) else { return Ok(Vec::new()) };
    if list.len() > MAX_ALLOCATIONS {
        return Err("too_many_allocations");
    }
    let claims = open_claims(&replica.money2, rows);
    let mut out = Vec::with_capacity(list.len());
    let mut total = 0i64;
    for item in list {
        let target = text(item, "target").ok_or("unknown_allocation_target")?;
        let part = minor_arg(item, "amount").map_err(|_| "bad_allocation_amount")?;
        let (what, rest) = target.split_once(':').ok_or("unknown_allocation_target")?;
        let id = u128::from_str_radix(rest, 16).ok();
        let known = match what {
            "run" => rest.split_once(':').is_some_and(|(period, rev)| {
                Month::parse(period).is_some_and(|m| m.key() == period)
                    && rev.parse::<u32>().is_ok_and(|rev| replica.money2.runs.iter().any(|e| e.period == period && e.revision == rev && e.step == RunStep::Run))
            }),
            "advance" | "loan" => id.and_then(|id| live_payment(rows, id)).is_some_and(|(_, kind)| kind == what),
            "reward" => id.is_some_and(|id| rows.iter().any(|r| r.id.as_u128() == id && r.is_live() && r.class == Class::RewardEarned)),
            "expense" => claims.iter().any(|c| c.page_id() == rest),
            _ => false,
        };
        if !known {
            return Err("unknown_allocation_target");
        }
        total = total.checked_add(part).ok_or("bad_allocation_amount")?;
        out.push((target.to_owned(), part));
    }
    if total > minor {
        return Err("allocation_exceeds_payment");
    }
    Ok(out)
}

/// The number of instalments a loan is granted with (`instalments`, 1 to 120), if the page sent one.
fn loan_instalments(args: &Value) -> Result<Option<u32>, &'static str> {
    match args.get("instalments") {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_i64().filter(|n| (1..=MAX_INSTALMENTS).contains(n)).and_then(|n| u32::try_from(n).ok()).map(Some).ok_or("bad_plan"),
    }
}

// ---- the records ---------------------------------------------------------------------------------------------------------------

fn str_of<'a>(write: &'a Value, key: &str) -> Result<&'a str, String> {
    write.get(key).and_then(Value::as_str).ok_or_else(|| format!("the write has no {key}"))
}

fn int_of(write: &Value, key: &str) -> Result<i64, String> {
    write.get(key).and_then(Value::as_i64).ok_or_else(|| format!("the write has no {key}"))
}

fn event_of(write: &Value, key: &str) -> Result<EventId, String> {
    u128::from_str_radix(str_of(write, key)?, 16).map(EventId::from_u128).map_err(|_| format!("{key} is not 32 hex digits"))
}

/// Builds, signs and encodes the next record of this device's chain; nothing is applied. The kind is encoded and read back first, so a
/// record no reader would take is never signed.
fn seal<S: Store, K: SecureKeyStore, R: RecordKind>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, kind: &R) -> Result<Vec<u8>, String> {
    let mut w = Writer::new();
    kind.encode(&mut w).map_err(|e| e.to_string())?;
    let bytes = w.finish();
    let mut r = Reader::new(&bytes);
    R::decode(&mut r).map_err(|e| format!("the record would not be readable: {e}"))?;
    r.finish().map_err(|e| e.to_string())?;
    let raw = store.store();
    let (seq, prev_hash, lamport) = match raw.last_seq(a.device).map_err(|e| e.to_string())? {
        None => (Seq::new(1), GENESIS, 1),
        Some(last) => {
            let id = RecordId::new(a.device, last);
            let prev_bytes = raw.get(id).map_err(|e| e.to_string())?.ok_or("the device's last record is missing")?;
            let prev = Envelope::decode(&prev_bytes).map_err(|e| e.to_string())?;
            (Seq::new(last.get() + 1), prev.hash().map_err(|e| e.to_string())?, prev.lamport + 1)
        }
    };
    let mut env = Envelope::new(RecordId::new(a.device, seq), lamport, prev_hash, a.household, a.author, a.key, a.rule_version, times, None, None, kind)
        .map_err(|e| e.to_string())?;
    env.signature = keys.sign(&env.signing_bytes().map_err(|e| e.to_string())?, false).map_err(|e| e.to_string())?;
    env.encode().map_err(|e| e.to_string())
}

/// The next record of the owner's chain for one of the `OWNER_RECORD_WRITES` (what the owner cycle applies and uploads).
pub fn build_owner_record<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, write: &Value) -> Result<Vec<u8>, String> {
    if a.role != DeviceRole::Owner {
        return Err("only the owner's device writes this".to_owned());
    }
    let at = times.wall;
    match str_of(write, "write")? {
        "pay_run" => {
            let step = RunStep::from_name(str_of(write, "event")?).ok_or("an unknown pay-run event")?;
            let event = PayRunEvent {
                period: str_of(write, "period")?.to_owned(),
                revision: u32::try_from(int_of(write, "revision")?).map_err(|_| "bad revision")?,
                step,
                due_minor: int_of(write, "due_minor")?,
                amount_minor: int_of(write, "amount_minor")?,
                reason: write.get("reason").and_then(Value::as_str).unwrap_or("").to_owned(),
                at,
            };
            seal(a, store, keys, times, &event)
        }
        "payment_mark" => {
            let mark = match str_of(write, "mark")? {
                "allocation" => {
                    let lines = write.get("lines").and_then(Value::as_array).ok_or("the write has no lines")?;
                    let lines = lines.iter().map(|l| Ok((str_of(l, "target")?.to_owned(), int_of(l, "minor")?))).collect::<Result<Vec<_>, String>>()?;
                    Mark::Allocation(lines)
                }
                "posted_no_ack" => Mark::PostedNoAck,
                "loan_plan" => Mark::LoanPlan(LoanPlan {
                    count: u32::try_from(int_of(write, "count")?).map_err(|_| "bad count")?,
                    instalment_minor: int_of(write, "instalment_minor")?,
                    base_minor: int_of(write, "base_minor")?,
                    reason: write.get("reason").and_then(Value::as_str).unwrap_or("").to_owned(),
                }),
                other => return Err(format!("an unknown payment mark {other}")),
            };
            seal(a, store, keys, times, &PaymentMark { payment: event_of(write, "payment")?, mark, at })
        }
        "driver_notice" => {
            let kind = NoticeKind::from_name(str_of(write, "notice")?).ok_or("an unknown notice")?;
            let notice = DriverNotice {
                kind,
                period: write.get("period").and_then(Value::as_str).unwrap_or("").to_owned(),
                amount_minor: int_of(write, "amount_minor")?,
                text: write.get("text").and_then(Value::as_str).unwrap_or("").to_owned(),
                at,
            };
            seal(a, store, keys, times, &notice)
        }
        "goal_proposed" => {
            let goal = write.get("goal").and_then(Value::as_u64).ok_or("the write has no goal")?;
            let metric = u8::try_from(int_of(write, "metric")?).map_err(|_| "bad metric")?;
            let target = u32::try_from(int_of(write, "target")?).map_err(|_| "bad target")?;
            seal(a, store, keys, times, &GoalProposed { goal, metric, target, at })
        }
        other => Err(format!("write_unsupported: {other}")),
    }
}

