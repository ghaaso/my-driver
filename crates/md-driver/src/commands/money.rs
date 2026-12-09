//! Owner unit: md-x-int-drv-money
//! The money-side driver commands (K-D2): notice_seen, payment_answer, statement_answer, advance_request, expense_record (K-D4),
//! goal_answer, leave_request, payout_set, consent_withdraw, export, read with the field names of `stand-in-pay.js` and `stand-in-me.js`.
//! A command does not touch the replica: it checks its fields against it, appends the record write it asks the host to apply to
//! `ctx.writes` (JSON, `kind` first, `to` = `owner` for what the owner reads) and answers with the views its write changes. A refusal
//! is `{ok:false, error:<code>}` and writes nothing. `MoneyWrite::from_json` turns each write into the record the host signs.

use serde_json::{Value, json};

use crate::CmdResult;
use crate::fold_money::{
    CONSENT_PURPOSES, Class, ConsentState, GoalState, LeaveStatus, PaymentKind, date_string, day_of, day_start_ms, day_string, export_rows, month_days,
    parse_day, parse_month, statement_digest, weekday,
};
use crate::replica::{CommandCtx, DriverReplica};
use crate::views::money::{LEAVE_AHEAD_DAYS, advance_offer};

const METHODS: [&str; 4] = ["bank", "raast", "wallet", "cash"];
const EXPENSE_KINDS: [(&str, &str); 3] = [("parking", "Parking"), ("toll", "Toll"), ("other", "Other")];
const EXPENSE_SOURCES: [&str; 2] = ["pocket", "float"];
/// The largest expense a command takes, in whole rupees.
const MAX_EXPENSE_PKR: f64 = 1_000_000.0;
const MAX_NOTE_CHARS: usize = 120;
const MAX_MEDIA_ID_CHARS: usize = 128;
const MIN_ACCOUNT_CHARS: usize = 6;
const MAX_ACCOUNT_CHARS: usize = 40;
/// The export reaches back this many days when the page names no range.
const EXPORT_DEFAULT_DAYS: i64 = 13;
const MAX_EXPORT_DAYS: i64 = 366;

/// Why a command was refused. The `Display` text is the `error` the page reads.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
enum Refusal {
    #[error("unknown_notice")]
    UnknownNotice,
    #[error("unknown_payment")]
    UnknownPayment,
    #[error("unknown_statement")]
    UnknownStatement,
    #[error("bad_answer")]
    BadAnswer,
    #[error("advances_off")]
    AdvancesOff,
    #[error("open_request")]
    OpenRequest,
    #[error("nothing_available")]
    NothingAvailable,
    #[error("amount_not_offered")]
    AmountNotOffered,
    #[error("bad_kind")]
    BadKind,
    #[error("bad_amount")]
    BadAmount,
    #[error("bad_source")]
    BadSource,
    #[error("bad_note")]
    BadNote,
    #[error("bad_receipt")]
    BadReceipt,
    #[error("not_found")]
    NotFound,
    #[error("already_answered")]
    AlreadyAnswered,
    #[error("no_days")]
    NoDays,
    #[error("already_open")]
    AlreadyOpen,
    #[error("bad_day")]
    BadDay,
    #[error("bad_method")]
    BadMethod,
    #[error("bad_account")]
    BadAccount,
    #[error("not_given")]
    NotGiven,
    #[error("bad_format")]
    BadFormat,
    #[error("bad_range")]
    BadRange,
}

type Outcome = Result<CmdResult, Refusal>;

/// The answer of `cmd` when this module builds it, `None` otherwise (also while the replica was never built).
pub fn handle(cmd: &str, args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Option<CmdResult> {
    if !replica.built {
        return None;
    }
    let outcome = match cmd {
        "notice_seen" => notice_seen(args, replica, ctx),
        "payment_answer" => payment_answer(args, replica, ctx),
        "statement_answer" => statement_answer(args, replica, ctx),
        "advance_request" => advance_request(args, replica, ctx),
        "expense_record" => expense_record(args, ctx),
        "goal_answer" => goal_answer(args, replica, ctx),
        "leave_request" => leave_request(args, replica, ctx),
        "payout_set" => payout_set(args, ctx),
        "consent_withdraw" => consent_withdraw(args, replica, ctx),
        "export" => export(args, replica, ctx),
        _ => return None,
    };
    Some(outcome.unwrap_or_else(|refusal| CmdResult::refused(&refusal.to_string())))
}

fn effects(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
}

/// A fresh id for something the driver makes: the time and the position among this command's writes, so a retry never repeats one.
fn new_id(prefix: &str, ctx: &CommandCtx) -> String {
    format!("{prefix}-{:x}-{}", ctx.now_ms, ctx.writes.len())
}

/// A write to the owner: `kind` first, then `to`, then the fields, then the time.
fn owner_write(kind: &str, ctx: &CommandCtx, fields: Value) -> Value {
    let mut write = json!({ "kind": kind, "to": "owner" });
    if let (Some(out), Some(extra)) = (write.as_object_mut(), fields.as_object()) {
        out.extend(extra.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    write["at_unix_ms"] = json!(ctx.now_ms);
    write
}

// ---- pay ---------------------------------------------------------------------------------------------------------------------

/// `notice_seen{id}`: the driver opened the deduction notice `id`.
fn notice_seen(args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let id = text(args, "id").ok_or(Refusal::UnknownNotice)?;
    replica.money.row_by_id(id).filter(|r| r.class == Class::Deduction).ok_or(Refusal::UnknownNotice)?;
    ctx.writes.push(owner_write("notice_seen", ctx, json!({ "id": id })));
    Ok(CmdResult::ok(effects(&["pay", "pay-notice", "pay-book"])))
}

/// `payment_answer{id, answer: received|notReceived}`.
fn payment_answer(args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let id = text(args, "id").ok_or(Refusal::UnknownPayment)?;
    replica.money.row_by_id(id).filter(|r| r.class == Class::Payment(PaymentKind::PayRunPayout)).ok_or(Refusal::UnknownPayment)?;
    let answer = text(args, "answer").filter(|a| ["received", "notReceived"].contains(a)).ok_or(Refusal::BadAnswer)?;
    ctx.writes.push(owner_write("payment_answer", ctx, json!({ "id": id, "answer": answer })));
    Ok(CmdResult::ok(effects(&["pay", "payment", "statement"])))
}

/// `statement_answer{id, answer: confirmed|notConfirmed}`; `id` is the month (`YYYY-MM`) the statement covers.
fn statement_answer(args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let id = text(args, "id").ok_or(Refusal::UnknownStatement)?;
    let sent = replica.money.statement(id).ok_or(Refusal::UnknownStatement)?;
    let first = parse_month(id).ok_or(Refusal::UnknownStatement)?;
    let answer = text(args, "answer").filter(|a| ["confirmed", "notConfirmed"].contains(a)).ok_or(Refusal::BadAnswer)?;
    let digest: String = statement_digest(&sent.period, sent.amount_minor).iter().map(|b| format!("{b:02x}")).collect();
    let fields = json!({
        "id": id, "answer": answer, "period_start_unix_ms": day_start_ms(first), "period_end_unix_ms": day_start_ms(month_days(first).1 + 1),
        "statement_digest": digest,
    });
    ctx.writes.push(owner_write("statement_answer", ctx, fields));
    Ok(CmdResult::ok(effects(&["pay", "statement"])))
}

/// `advance_request{amount}`: whole rupees, one of the amounts the advance view offers; one request at a time.
fn advance_request(args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let offer = advance_offer(&replica.money);
    match offer.state {
        "off" => return Err(Refusal::AdvancesOff),
        "open" => return Err(Refusal::OpenRequest),
        "none" => return Err(Refusal::NothingAvailable),
        _ => {}
    }
    let amount = args.get("amount").and_then(Value::as_i64).filter(|a| offer.options.contains(a)).ok_or(Refusal::AmountNotOffered)?;
    let id = new_id("ad", ctx);
    ctx.writes.push(owner_write("advance_request", ctx, json!({ "id": id, "amount_pkr": amount })));
    Ok(CmdResult::ok(effects(&["pay", "advance"])).with_id(&id))
}

/// `expense_record{kind, amount, source, receipt, receipt_media_id?, note?}`: the K-D4 claim `{amount_pkr, note, receipt_media_id?}`.
fn expense_record(args: &Value, ctx: &mut CommandCtx) -> Outcome {
    let (_, label) = EXPENSE_KINDS.iter().find(|(k, _)| Some(*k) == text(args, "kind")).ok_or(Refusal::BadKind)?;
    let amount = args
        .get("amount")
        .and_then(Value::as_f64)
        .filter(|a| a.fract() == 0.0 && *a >= 1.0 && *a <= MAX_EXPENSE_PKR)
        .ok_or(Refusal::BadAmount)? as i64;
    let source = text(args, "source").filter(|s| EXPENSE_SOURCES.contains(s)).ok_or(Refusal::BadSource)?;
    let mut note = format!("{label} · {source}");
    if let Some(extra) = text(args, "note") {
        if extra.chars().count() > MAX_NOTE_CHARS {
            return Err(Refusal::BadNote);
        }
        note = format!("{note} · {extra}");
    }
    let receipt = match args.get("receipt_media_id") {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_str().map(str::trim).filter(|s| !s.is_empty() && s.chars().count() <= MAX_MEDIA_ID_CHARS).ok_or(Refusal::BadReceipt)?),
    };
    let id = new_id("ex", ctx);
    let mut fields = json!({ "id": id, "amount_pkr": amount, "note": note });
    if let Some(media) = receipt {
        fields["receipt_media_id"] = json!(media);
    }
    ctx.writes.push(owner_write("expense_claim", ctx, fields));
    Ok(CmdResult::ok(effects(&["expense"])).with_id(&id))
}

// ---- me ----------------------------------------------------------------------------------------------------------------------

/// `goal_answer{id, answer: accept|not_now}`: the goal is the one the owner proposed last.
fn goal_answer(args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let goal = replica.money.goal.as_ref().filter(|g| text(args, "id") == Some(g.goal.to_string().as_str())).ok_or(Refusal::NotFound)?;
    if goal.state == GoalState::Accepted {
        return Err(Refusal::AlreadyAnswered);
    }
    let answer = text(args, "answer").filter(|a| ["accept", "not_now"].contains(a)).ok_or(Refusal::BadAnswer)?;
    ctx.writes.push(owner_write("goal_answer", ctx, json!({ "id": goal.goal.to_string(), "goal": goal.goal, "answer": answer })));
    Ok(CmdResult::ok(effects(&["me", "goal", "progress"])))
}

/// `leave_request{days:[date], kind: casual|sick}`: days within the next week that are not rest days; one request at a time.
fn leave_request(args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let listed = args.get("days").and_then(Value::as_array).filter(|d| !d.is_empty()).ok_or(Refusal::NoDays)?;
    let kind = text(args, "kind").filter(|k| ["casual", "sick"].contains(k)).ok_or(Refusal::BadKind)?;
    if replica.money.leave.iter().any(|r| r.status == LeaveStatus::Waiting) {
        return Err(Refusal::AlreadyOpen);
    }
    let today = day_of(ctx.now_ms);
    let mut days = Vec::with_capacity(listed.len());
    for item in listed {
        let day = item.as_str().and_then(parse_day).filter(|d| (today + 1..=today + LEAVE_AHEAD_DAYS).contains(d) && weekday(*d) != 0).ok_or(Refusal::BadDay)?;
        days.push(day);
    }
    days.sort_unstable();
    days.dedup();
    let days: Vec<String> = days.into_iter().map(day_string).collect();
    let id = new_id("lv", ctx);
    ctx.writes.push(owner_write("leave_request", ctx, json!({ "id": id, "days": days, "leave_kind": kind })));
    Ok(CmdResult::ok(effects(&["leave", "me"])).with_id(&id))
}

/// `payout_set{method, account}`: how the owner pays the driver; cash needs no account.
fn payout_set(args: &Value, ctx: &mut CommandCtx) -> Outcome {
    let method = text(args, "method").filter(|m| METHODS.contains(m)).ok_or(Refusal::BadMethod)?;
    let account: String = args.get("account").and_then(Value::as_str).unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect();
    let account = if method == "cash" {
        String::new()
    } else if (MIN_ACCOUNT_CHARS..=MAX_ACCOUNT_CHARS).contains(&account.chars().count()) {
        account
    } else {
        return Err(Refusal::BadAccount);
    };
    ctx.writes.push(owner_write("payout_set", ctx, json!({ "method": method, "account": account })));
    Ok(CmdResult::ok(effects(&["details"])))
}

/// `consent_withdraw{purpose}`: takes effect at the next duty end; withdrawing twice writes once.
fn consent_withdraw(args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let (name, code) = CONSENT_PURPOSES.iter().find(|(p, _)| Some(*p) == text(args, "purpose")).ok_or(Refusal::NotFound)?;
    match replica.money.consents.get(name).copied().unwrap_or(ConsentState::NotGiven) {
        ConsentState::On => {
            let fields = json!({ "purpose": name, "purpose_code": code, "effective_at_unix_ms": null });
            ctx.writes.push(owner_write("consent_withdrawal", ctx, fields));
        }
        ConsentState::Withdrawing => {}
        ConsentState::NotGiven | ConsentState::Off => return Err(Refusal::NotGiven),
    }
    Ok(CmdResult::ok(effects(&["details", "me"])))
}

/// `export{format: json|csv|summary, from, to}`: builds the driver's own export (PRV-017) of the range and names the file the page
/// then shares. The write is the file (`export_file`), not a record; the answer is never queued.
fn export(args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let format = text(args, "format").ok_or(Refusal::BadFormat)?;
    let ext = match format {
        "json" => "json",
        "csv" => "csv",
        "summary" => "txt",
        _ => return Err(Refusal::BadFormat),
    };
    let today = day_of(replica.now_ms);
    let day = |key: &str, default: i64| text(args, key).map_or(Ok(default), |t| parse_day(t).ok_or(Refusal::BadDay));
    let (from, to) = (day("from", today - EXPORT_DEFAULT_DAYS)?, day("to", today)?);
    if from > to || to - from > MAX_EXPORT_DAYS {
        return Err(Refusal::BadRange);
    }
    let rows = export_rows(&replica.money, from, to);
    let (from_text, to_text) = (day_string(from), day_string(to));
    let content = match format {
        "json" => serde_json::to_string_pretty(&json!({
            "export": "my-records", "from": from_text, "to": to_text, "device": replica.device.map(|d| format!("{:032x}", d.as_u128())),
            "household": replica.household.map(|h| format!("{:032x}", h.as_u128())), "records": rows,
        }))
        .unwrap_or_default(),
        "csv" => {
            let mut lines = vec!["id,kind,date".to_owned()];
            lines.extend(rows.iter().map(|r| format!("{},{},{}", r["id"].as_str().unwrap_or(""), r["kind"].as_str().unwrap_or(""), r["date"].as_str().unwrap_or(""))));
            lines.join("\n")
        }
        _ => {
            format!("My records, {from_text} to {to_text}\n{} records\nMade on {}", rows.len(), date_string(replica.now_ms))
        }
    };
    let path = format!("exports/my-records-{from_text}-{to_text}.{ext}");
    ctx.writes.push(json!({ "kind": "export_file", "format": format, "from": from_text, "until": to_text, "path": path, "content": content }));
    Ok(CmdResult::ok(effects(&["records"])).with_id(&path))
}
