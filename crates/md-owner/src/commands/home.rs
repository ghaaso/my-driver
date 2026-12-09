//! Owner unit: md-x-int-owner-core
//! The home commands (K2): `confirm_deduction` and `dismiss_flag`. A replica that was never built answers `None`, so
//! `md_owner::handle` answers `not_built`.
//!
//! A command never writes a record itself: it pushes record-write requests, as JSON, on `CommandCtx::writes`, in the order the host
//! must apply them (the host owns the key and the log), and answers the K2 object.
//!
//! `confirm_deduction` asks for two writes. First the pay transaction (`"write":"pay_transaction"`: the driver's wages payable
//! debited and the household's deductions-recovered account credited by the same amount, so the entries balance to zero; its id is
//! `md_ledger::book::deduction_id(flag)`, so a repeat is the same record), then the flag's closure (`"write":"flag_closed"`).
//! The order matters: a closure without its transaction would read as a dismissal. The pay book never lets the driver's wages
//! payable go below zero, so a deduction above what is owed is refused here (`insufficient_wages`) before anything is written;
//! the wages must be in the book first (an earning posted by the pay run).
//!
//! `dismiss_flag` ("dismiss" is a `FlagClosed` with no deduction) is builder-designed: no document defines it, and the pay-book
//! has no entry for it (INTEGRATION-PLAN section 3.1, the slice). It asks for the one write `flag_closed`.
//!
//! The close event of a flag closure names the flag itself as its subject (`Subject::Day(flag)`): `FlagClosed` needs a subject and
//! no document says which one a flag's closure has.

use md_flags::evidence_gap::{CloseEvent, Subject};
use md_flags::x_record_kinds::FlagClosed;
use md_core::x_pay::driver_ref;
use md_ledger::book::{Account, deduction_id};
use md_types::ids::{DeviceId, EventId, RecordId};
use md_types::time::Timestamp;
use serde_json::{Value, json};

use crate::CmdResult;
use crate::replica::{ACCT_DEDUCTIONS_RECOVERED, ACCT_WAGES_PAYABLE, DecisionKind, DecisionStatus, FlagEntry, PAISA_PER_PKR, Replica, CommandCtx, flag_page_id};

/// The answer of command `cmd` when this area handles it, else `None`.
pub fn handle(cmd: &str, args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Option<CmdResult> {
    if !replica.built {
        return None;
    }
    match cmd {
        "confirm_deduction" => Some(confirm_deduction(args, replica, ctx)),
        "dismiss_flag" => Some(dismiss_flag(args, replica, ctx)),
        "accept_profile" => Some(accept_profile(replica, ctx)),     // md-x-int-own-home2
        "decide" => Some(decide(args, replica, ctx)),               // md-x-int-own-home2
        "start_find" => Some(start_find(replica, ctx)),             // md-x-int-own-home2
        "approve_hours" => Some(approve_hours(args, replica, ctx)), // md-x-int-own-home2
        _ => None,
    }
}

/// The view ids a closed flag changes.
const CLOSED_EFFECTS: [&str; 3] = ["flag", "inbox", "home"];
/// The extra view ids a deduction changes (the money views read the pay book).
const DEDUCTION_EFFECTS: [&str; 3] = ["ledger", "money", "balances"];

fn hex32(id: u128) -> String {
    format!("{id:032x}")
}

/// The open flag a command names (`flagId`, or `id`): the refusal text when it is unknown or closed.
fn open_flag<'a>(args: &Value, replica: &'a Replica) -> Result<&'a FlagEntry, &'static str> {
    let named = ["flagId", "id"].iter().find_map(|k| args.get(*k).and_then(Value::as_str));
    let flag = named.and_then(|id| replica.flag(id)).ok_or("not_found")?;
    if flag.status.is_open() { Ok(flag) } else { Err("already_closed") }
}

/// The amount of a command in whole rupees: `Ok(None)` when it names none, `Err` when it is not a positive whole number.
fn amount_of(args: &Value) -> Result<Option<i64>, &'static str> {
    match args.get("amount") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => {
            let whole = n.as_i64().or_else(|| n.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 1e12).map(|f| f as i64));
            match whole {
                Some(w) if w > 0 => Ok(Some(w)),
                _ => Err("bad_amount"),
            }
        }
        Some(_) => Err("bad_amount"),
    }
}

fn flag_closed_write(flag: &FlagEntry, now_ms: i64) -> Value {
    json!({
        "write": "flag_closed",
        "flag": hex32(flag.id.as_u128()),
        "subject": { "day": hex32(flag.id.as_u128()) },
        "closedAtMs": now_ms,
        "pending": [],
    })
}

/// What the household owes the driver in wages, in paisa (0 when no pay-book record exists); `None` when the chain does not read.
fn wages_payable(replica: &Replica, driver: DeviceId) -> Option<i64> {
    let Some(chain) = &replica.pay else { return Some(0) };
    let who = driver_ref(driver);
    let book = chain.book(who).ok()?;
    book.balance(Account::WagesPayable(who)).ok().map(|m| m.minor())
}

fn confirm_deduction(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> CmdResult {
    let flag = match open_flag(args, replica) {
        Ok(f) => f,
        Err(e) => return CmdResult::refused(e),
    };
    let rupees = match amount_of(args) {
        Ok(Some(a)) => a,
        Ok(None) => match replica.proposals.get(&flag.kind) {
            Some(a) if *a > 0 => *a,
            _ => return CmdResult::refused("amount_required"),
        },
        Err(e) => return CmdResult::refused(e),
    };
    let Some(minor) = rupees.checked_mul(PAISA_PER_PKR) else { return CmdResult::refused("bad_amount") };
    let Some(driver) = replica.driver else { return CmdResult::refused("no_driver") };
    // The pay book never lets what is owed to the driver go below zero (D17, G-13): a deduction larger than his wages payable
    // would be refused when the host posts it, so it is refused here, before anything is written.
    let Some(payable) = wages_payable(replica, driver) else { return CmdResult::refused("pay_book_unreadable") };
    if payable < minor {
        return CmdResult::refused("insufficient_wages");
    }
    ctx.writes.push(json!({
        "write": "pay_transaction",
        "driver": hex32(driver.as_u128()),
        "id": hex32(deduction_id(flag.id).as_u128()),
        "occurredMs": ctx.now_ms,
        "entries": [
            { "account": ACCT_WAGES_PAYABLE, "side": 0, "minor": minor },
            { "account": ACCT_DEDUCTIONS_RECOVERED, "side": 1, "minor": minor },
        ],
        "note": format!("Deduction confirmed for flag {}", flag_page_id(flag.id)),
    }));
    ctx.writes.push(flag_closed_write(flag, ctx.now_ms));
    let effects = CLOSED_EFFECTS.iter().chain(DEDUCTION_EFFECTS.iter()).map(|e| (*e).to_owned()).collect();
    CmdResult::ok(effects).with_id(&flag_page_id(flag.id))
}

fn dismiss_flag(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> CmdResult {
    let flag = match open_flag(args, replica) {
        Ok(f) => f,
        Err(e) => return CmdResult::refused(e),
    };
    ctx.writes.push(flag_closed_write(flag, ctx.now_ms));
    CmdResult::ok(CLOSED_EFFECTS.iter().map(|e| (*e).to_owned()).collect()).with_id(&flag_page_id(flag.id))
}

// ---- reading the writes back (the host applies them; the tests do too) -------------------------------------------------------

/// Why a write request could not be read.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum WriteError {
    #[error("the write has no usable field `{0}`")]
    Field(&'static str),
    #[error("the write is not a `{0}` write")]
    Kind(&'static str),
}

fn id_field(w: &Value, key: &'static str) -> Result<u128, WriteError> {
    let text = w.get(key).and_then(Value::as_str).ok_or(WriteError::Field(key))?;
    if text.len() != 32 {
        return Err(WriteError::Field(key));
    }
    u128::from_str_radix(text, 16).map_err(|_| WriteError::Field(key))
}

fn millis_field(w: &Value, key: &'static str) -> Result<i64, WriteError> {
    w.get(key).and_then(Value::as_i64).ok_or(WriteError::Field(key))
}

/// The `FlagClosed` record a `"write":"flag_closed"` request stands for.
pub fn parse_flag_closed(w: &Value) -> Result<FlagClosed, WriteError> {
    if w.get("write").and_then(Value::as_str) != Some("flag_closed") {
        return Err(WriteError::Kind("flag_closed"));
    }
    let flag = EventId::from_u128(id_field(w, "flag")?);
    let subject = w.get("subject").ok_or(WriteError::Field("subject"))?;
    let subject = if subject.get("day").is_some() {
        Subject::Day(EventId::from_u128(id_field(subject, "day")?))
    } else if subject.get("instance").is_some() {
        Subject::Instance(EventId::from_u128(id_field(subject, "instance")?))
    } else {
        Subject::Errand(EventId::from_u128(id_field(subject, "errand")?))
    };
    let pending = w
        .get("pending")
        .and_then(Value::as_array)
        .ok_or(WriteError::Field("pending"))?
        .iter()
        .map(|p| p.as_str().filter(|s| s.len() == 32).and_then(|s| u128::from_str_radix(s, 16).ok()).map(EventId::from_u128))
        .collect::<Option<Vec<_>>>()
        .ok_or(WriteError::Field("pending"))?;
    let closed_at = Timestamp::from_unix_millis(millis_field(w, "closedAtMs")?);
    Ok(FlagClosed { flag, close: CloseEvent::close(subject, closed_at, pending) })
}

/// The parts of a `"write":"pay_transaction"` request, as `md_core::x_pay::plain_transaction` takes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayTransactionWrite {
    pub driver: DeviceId,
    pub id: EventId,
    pub occurred: Timestamp,
    /// (account code, side 0 debit / 1 credit, minor units)
    pub entries: Vec<(u8, u8, i64)>,
    pub note: String,
}

pub fn parse_pay_transaction(w: &Value) -> Result<PayTransactionWrite, WriteError> {
    if w.get("write").and_then(Value::as_str) != Some("pay_transaction") {
        return Err(WriteError::Kind("pay_transaction"));
    }
    let entries = w
        .get("entries")
        .and_then(Value::as_array)
        .ok_or(WriteError::Field("entries"))?
        .iter()
        .map(|e| {
            let account = e.get("account").and_then(Value::as_u64).and_then(|a| u8::try_from(a).ok())?;
            let side = e.get("side").and_then(Value::as_u64).and_then(|s| u8::try_from(s).ok())?;
            Some((account, side, e.get("minor").and_then(Value::as_i64)?))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(WriteError::Field("entries"))?;
    Ok(PayTransactionWrite {
        driver: DeviceId::from_u128(id_field(w, "driver")?),
        id: EventId::from_u128(id_field(w, "id")?),
        occurred: Timestamp::from_unix_millis(millis_field(w, "occurredMs")?),
        entries,
        note: w.get("note").and_then(Value::as_str).ok_or(WriteError::Field("note"))?.to_owned(),
    })
}

// ---- md-x-int-own-home2: accept_profile, decide, start_find, approve_hours --------------------------------------------------

/// The views a decision changes.
const DECISION_EFFECTS: [&str; 4] = ["decision", "inbox", "home", "setup"];

fn effects(list: &[&str]) -> Vec<String> {
    list.iter().map(|e| (*e).to_owned()).collect()
}

fn record_id_json(id: RecordId) -> Value {
    json!({ "device": hex32(id.device().as_u128()), "seq": id.seq().get() })
}

/// PROF-002: the owner accepts the driver's profile. The write is the owner's `TermsAccepted` record.
fn profile_write(ctx: &CommandCtx) -> Value {
    json!({ "write": "profile_accepted", "atMs": ctx.now_ms })
}

fn accept_profile(replica: &Replica, ctx: &mut CommandCtx) -> CmdResult {
    let Some(d) = replica.home2.decisions.iter().find(|d| d.kind == DecisionKind::Profile && d.status == DecisionStatus::Pending) else {
        return CmdResult::refused("not_found");
    };
    ctx.writes.push(profile_write(ctx));
    CmdResult::ok(effects(&DECISION_EFFECTS)).with_id(&d.id)
}

/// The outcomes that say yes; every other outcome the pages send (`decline`, `reject`, `cancel`) declines.
const YES: [&str; 3] = ["approve", "accept", "confirm"];
const NO: [&str; 4] = ["decline", "reject", "cancel", "keep"];

fn decide(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> CmdResult {
    let Some(id) = args.get("id").and_then(Value::as_str) else { return CmdResult::refused("missing_field:id") };
    let Some(outcome) = args.get("outcome").and_then(Value::as_str) else { return CmdResult::refused("missing_field:outcome") };
    let Some(d) = replica.home2.decisions.iter().find(|d| d.id == id) else { return CmdResult::refused("not_found") };
    if d.status != DecisionStatus::Pending {
        return CmdResult::refused("already_decided");
    }
    if YES.contains(&outcome) {
        match (d.kind, d.new_device) {
            (DecisionKind::Profile, _) => ctx.writes.push(profile_write(ctx)),
            (DecisionKind::Phone, Some(new_device)) => {
                ctx.writes.push(json!({ "write": "device_approved", "newDevice": hex32(new_device.as_u128()), "atMs": ctx.now_ms }));
            }
            (DecisionKind::Phone, None) => return CmdResult::refused("bad_decision"),
        }
    } else if NO.contains(&outcome) {
        // A decline supersedes the driver's request with a reason; the request itself stays in the log.
        ctx.writes.push(json!({ "write": "decision_declined", "request": record_id_json(d.request), "reason": "declined by the owner", "atMs": ctx.now_ms }));
    } else {
        return CmdResult::refused("bad_field:outcome");
    }
    CmdResult::ok(effects(&DECISION_EFFECTS)).with_id(&d.id)
}

/// FIND-001: the owner opens a find session for the driver's phone. The session id is made from the driver and the time, so a retry
/// of one command is one session; a session that has not ended blocks a second one.
fn start_find(replica: &Replica, ctx: &mut CommandCtx) -> CmdResult {
    let Some(driver) = replica.driver else { return CmdResult::refused("no_driver") };
    if let Some(f) = replica.home2.find
        && ctx.now_ms - f.started_ms < FIND_SESSION_MS
        && !replica.home2.find_closed.contains(&f.session)
    {
        return CmdResult::refused("find_open");
    }
    let mut input = b"md-owner-find-v1".to_vec();
    input.extend_from_slice(&driver.as_u128().to_be_bytes());
    input.extend_from_slice(&ctx.now_ms.to_be_bytes());
    let digest = md_records::chain::sha256(&input);
    let mut raw = [0u8; 16];
    raw.copy_from_slice(&digest[..16]);
    let session = hex32(u128::from_be_bytes(raw));
    ctx.writes.push(json!({ "write": "find_open", "session": session, "atMs": ctx.now_ms }));
    CmdResult::ok(effects(&["find"])).with_id(&session)
}

/// A find session lasts 15 minutes (FIND-002).
const FIND_SESSION_MS: i64 = 15 * 60_000;

/// WF-14: the owner approves the hours of a pay period (`YYYY-MM`, the month of the clock when the page sends none). Approving
/// again makes the next revision.
fn approve_hours(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> CmdResult {
    if !replica.shift_plan_published {
        return CmdResult::refused("no_shift_plan");
    }
    let month = match args.get("period") {
        None | Some(Value::Null) => crate::replica::local_date(ctx.now_ms).map(|d| d.first_of_month()),
        Some(Value::String(s)) => format!("{s}-01").parse::<jiff::civil::Date>().ok(),
        Some(_) => None,
    };
    let Some(first) = month else { return CmdResult::refused("bad_field:period") };
    let Some(next) = first.checked_add(jiff::Span::new().months(1)).ok() else { return CmdResult::refused("bad_field:period") };
    let (Some(start_ms), Some(end_ms)) = (crate::replica::midnight_ms(first), crate::replica::midnight_ms(next)) else {
        return CmdResult::refused("bad_field:period");
    };
    let mut worked = 0u32;
    let mut day = first;
    while day < next {
        let off = replica.off.get(&day).copied().unwrap_or_default();
        if let Ok(h) = md_attendance::hours::day_hours(&replica.rules, day, &replica.sessions, off) {
            worked = worked.saturating_add(h.worked.get());
        }
        let Ok(following) = day.tomorrow() else { break };
        day = following;
    }
    let revision = u32::try_from(replica.home2.hours_approved.iter().filter(|a| a.period_start().unix_millis() == start_ms).count()).unwrap_or(u32::MAX).saturating_add(1);
    ctx.writes.push(json!({
        "write": "hours_approved", "periodStartMs": start_ms, "periodEndMs": end_ms, "revision": revision, "workedMinutes": worked, "atMs": ctx.now_ms,
    }));
    CmdResult::ok(effects(&["payrun", "money", "day", "month"])).with_id(&format!("{revision}"))
}
