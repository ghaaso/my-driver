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
    let mut input = b"withdraw".to_vec();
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
    let position = rows_of(replica).ok_or("pay_book_unreadable")?.len() + ctx.writes.len();
    let id = next_id(ctx, position);
    ctx.writes.push(json!({
        "write": "pay_transaction", "id": format!("{id:032x}"), "occurred_unix_ms": at_ms,
        "entries": [
            { "account": debit, "side": DEBIT, "minor": minor },
            { "account": credit, "side": CREDIT, "minor": minor },
        ],
        "note": format!("payment: {kind}"),
    }));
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
