//! Owner unit: md-x-int-views-day
//! The day commands (K2): `request_errand`, `cancel_errand`, `save_checklist` and `save_shift`, read with the field names the pages
//! send (prototype/owner-ui/js/pages/home.js:832, 873 and household.js:741, 808). A command does not touch the replica: it checks its
//! fields, appends the record write it asks the host to apply to `ctx.writes` (JSON, `kind` first) and answers with the views its
//! write changes. A field the page does not send, or one it sends under another name, refuses the command (`ok:false`, an `error`
//! code of the form `missing_field:<name>`, `bad_field:<name>` or `unknown_field:<name>`).

use jiff::civil::Date;
use md_core::x_workflow::state_code;
use md_workflow::errands::ErrandState;
use serde_json::{Value, json};

use crate::CmdResult;
use crate::replica::{CommandCtx, Replica};
use crate::views::day::{can_cancel, event_id_hex, parse_event_id};

/// The keys under which the pages put the command name; they are never a command field.
const NAME_KEYS: [&str; 4] = ["cmd", "type", "command", "name"];
const PAUSE_POINTS: [&str; 5] = ["dutyStart", "beforeTrip", "onArrival", "parkAndLock", "dutyEnd"];
const STEP_TYPES: [&str; 4] = ["yesno", "number", "photo", "text"];

/// Why a command was refused. The `Display` text is the `error` the page shows.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
enum Refusal {
    #[error("missing_field:{0}")]
    Missing(&'static str),
    #[error("bad_field:{0}")]
    Bad(&'static str),
    #[error("unknown_field:{0}")]
    Unknown(String),
    #[error("not_found")]
    NotFound,
    #[error("cannot_cancel")]
    CannotCancel,
}

/// The answer of command `cmd` when this area handles it, else `None`.
pub fn handle(cmd: &str, args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Option<CmdResult> {
    let outcome = match cmd {
        "request_errand" => request_errand(args, ctx),
        "cancel_errand" => cancel_errand(args, replica, ctx),
        "save_checklist" => save_checklist(args, ctx),
        "save_shift" => save_shift(args, ctx),
        "correct_day" => correct_day(args, replica, ctx), // md-x-int-own-home2
        _ => return None,
    };
    Some(outcome.unwrap_or_else(|refusal| CmdResult::refused(&refusal.to_string())))
}

// ---- field readers ----

/// The command object holds no key outside `allowed` and the four name keys.
fn only_fields(args: &Value, allowed: &[&str]) -> Result<(), Refusal> {
    let object = args.as_object().ok_or(Refusal::Bad("command"))?;
    match object.keys().find(|k| !allowed.contains(&k.as_str()) && !NAME_KEYS.contains(&k.as_str())) {
        Some(key) => Err(Refusal::Unknown(key.clone())),
        None => Ok(()),
    }
}

/// A field that may be left out (absent or null).
fn optional<'a>(args: &'a Value, key: &str) -> Option<&'a Value> {
    args.get(key).filter(|v| !v.is_null())
}

fn required<'a>(args: &'a Value, key: &'static str) -> Result<&'a Value, Refusal> {
    optional(args, key).ok_or(Refusal::Missing(key))
}

fn text_field<'a>(value: &'a Value, key: &'static str) -> Result<&'a str, Refusal> {
    value.as_str().map(str::trim).filter(|s| !s.is_empty()).ok_or(Refusal::Bad(key))
}

fn flag_field(args: &Value, key: &'static str) -> Result<bool, Refusal> {
    optional(args, key).map_or(Ok(false), |v| v.as_bool().ok_or(Refusal::Bad(key)))
}

/// `HH:MM` as minutes after midnight.
fn clock_minutes(value: &Value, key: &'static str) -> Result<u32, Refusal> {
    let text = text_field(value, key)?;
    let (h, m) = text.split_once(':').ok_or(Refusal::Bad(key))?;
    let (h, m): (u32, u32) = (h.parse().map_err(|_| Refusal::Bad(key))?, m.parse().map_err(|_| Refusal::Bad(key))?);
    if h < 24 && m < 60 { Ok(h * 60 + m) } else { Err(Refusal::Bad(key)) }
}

fn fnv64(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

// ---- errands ----

fn request_errand(args: &Value, ctx: &mut CommandCtx) -> Result<CmdResult, Refusal> {
    only_fields(args, &["placeId", "at"])?;
    let place = text_field(required(args, "placeId")?, "placeId")?;
    let at_ms = match optional(args, "at") {
        None => ctx.now_ms,
        Some(v) => text_field(v, "at")?.parse::<jiff::Timestamp>().map_err(|_| Refusal::Bad("at"))?.as_millisecond(),
    };
    // The errand id is made from the request time and the place, so one request is one id.
    let errand = md_types::ids::EventId::from_u128((u128::from(ctx.now_ms.unsigned_abs()) << 64) | u128::from(fnv64(place)));
    let hex = event_id_hex(errand);
    ctx.writes.push(json!({
        "kind": "errand_transition",
        "errand": hex,
        "state": "requested",
        "stateCode": state_code(ErrandState::Requested),
        "placeId": place,
        "forMs": at_ms,
        "atMs": ctx.now_ms,
    }));
    Ok(CmdResult::ok(vec!["errand".to_owned(), "home".to_owned(), "day".to_owned()]).with_id(&hex))
}

fn cancel_errand(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, Refusal> {
    only_fields(args, &["id"])?;
    let hex = text_field(required(args, "id")?, "id")?;
    let errand = parse_event_id(hex).ok_or(Refusal::Bad("id"))?;
    let state = replica.workflow.as_ref().and_then(|book| book.errand_state(errand)).ok_or(Refusal::NotFound)?;
    if !can_cancel(state) {
        return Err(Refusal::CannotCancel);
    }
    ctx.writes.push(json!({
        "kind": "errand_transition",
        "errand": hex,
        "state": "cancelled",
        "stateCode": state_code(ErrandState::Cancelled),
        "atMs": ctx.now_ms,
    }));
    Ok(CmdResult::ok(vec!["errand".to_owned(), "day".to_owned()]).with_id(hex))
}

// ---- checklist ----

/// The checklist name: a plain string, or the `{en, ur}` text of a page.
fn title_of(value: &Value) -> Result<&str, Refusal> {
    match value {
        Value::Object(o) => text_field(o.get("en").unwrap_or(&Value::Null), "title"),
        other => text_field(other, "title"),
    }
}

fn save_checklist(args: &Value, ctx: &mut CommandCtx) -> Result<CmdResult, Refusal> {
    only_fields(args, &["id", "title", "pausePoint", "schedule", "steps"])?;
    let title = title_of(required(args, "title")?)?;
    let pause = text_field(required(args, "pausePoint")?, "pausePoint")?;
    if !PAUSE_POINTS.contains(&pause) {
        return Err(Refusal::Bad("pausePoint"));
    }
    let schedule = optional(args, "schedule").cloned().unwrap_or(Value::Null);
    if !(schedule.is_null() || schedule.is_object()) {
        return Err(Refusal::Bad("schedule"));
    }
    let raw_steps = required(args, "steps")?.as_array().filter(|s| !s.is_empty()).ok_or(Refusal::Bad("steps"))?;
    let mut steps = Vec::with_capacity(raw_steps.len());
    for step in raw_steps {
        let label = text_field(step.get("label").unwrap_or(&Value::Null), "steps")?;
        let kind = text_field(step.get("type").unwrap_or(&Value::Null), "steps")?;
        if !STEP_TYPES.contains(&kind) {
            return Err(Refusal::Bad("steps"));
        }
        steps.push(json!({ "label": label, "type": kind, "required": flag_field(step, "required")? }));
    }
    let id = match optional(args, "id") {
        Some(v) => text_field(v, "id")?.to_owned(),
        None => format!("chk-{:x}", ctx.now_ms),
    };
    ctx.writes.push(json!({
        "kind": "template_published",
        "id": id,
        "title": title,
        "pausePoint": pause,
        "schedule": schedule,
        "steps": steps,
        "atMs": ctx.now_ms,
    }));
    Ok(CmdResult::ok(vec!["hh-places".to_owned(), "edit-checklist".to_owned()]).with_id(&id))
}

// ---- shift ----

fn save_shift(args: &Value, ctx: &mut CommandCtx) -> Result<CmdResult, Refusal> {
    only_fields(args, &["days", "start", "end", "graceMin", "capH", "overnight", "split", "validFrom"])?;
    let days = required(args, "days")?.as_array().filter(|d| d.len() == 7).ok_or(Refusal::Bad("days"))?;
    let mut works = 0;
    for day in days {
        match day.as_str() {
            Some("work") => works += 1,
            Some("rest") => {}
            _ => return Err(Refusal::Bad("days")),
        }
    }
    if works == 0 {
        return Err(Refusal::Bad("days"));
    }
    let start = clock_minutes(required(args, "start")?, "start")?;
    let end = clock_minutes(required(args, "end")?, "end")?;
    let overnight = flag_field(args, "overnight")?;
    if start == end || (end < start && !overnight) {
        return Err(Refusal::Bad("end"));
    }
    let grace = match optional(args, "graceMin") {
        None => Value::Null,
        Some(v) => json!(v.as_u64().filter(|g| *g <= 240).ok_or(Refusal::Bad("graceMin"))?),
    };
    let cap = match optional(args, "capH") {
        None => Value::Null,
        Some(v) => json!(v.as_f64().filter(|c| *c > 0.0 && *c <= 24.0).ok_or(Refusal::Bad("capH"))?),
    };
    let valid_from = match optional(args, "validFrom") {
        None => Value::Null,
        Some(v) => json!(text_field(v, "validFrom")?.parse::<Date>().map_err(|_| Refusal::Bad("validFrom"))?.to_string()),
    };
    ctx.writes.push(json!({
        "kind": "shift_plan_published",
        "days": days,
        "start": args["start"],
        "end": args["end"],
        "graceMin": grace,
        "capH": cap,
        "overnight": overnight,
        "split": flag_field(args, "split")?,
        "validFrom": valid_from,
        "atMs": ctx.now_ms,
    }));
    let effects = ["hh-places", "edit-shift", "household", "setup", "home", "setup-all"];
    Ok(CmdResult::ok(effects.iter().map(|e| (*e).to_owned()).collect()).with_id("sh-1"))
}

// ---- md-x-int-own-home2: correct_day (WF-04) ----

/// The owner corrects one day: `date` (`YYYY-MM-DD`), a `reason`, and the start and/or end of the duty as `HH:MM` (what the page
/// leaves out is what the day already shows). The driver's own punches stay; the correction names them.
fn correct_day(args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Result<CmdResult, Refusal> {
    only_fields(args, &["date", "reason", "start", "end"])?;
    let date_text = text_field(required(args, "date")?, "date")?;
    let date: Date = date_text.parse().map_err(|_| Refusal::Bad("date"))?;
    let reason = text_field(required(args, "reason")?, "reason")?;
    let day_ms = crate::replica::midnight_ms(date).ok_or(Refusal::Bad("date"))?;
    let on_day: Vec<&md_attendance::hours::Session> = replica.sessions.iter().filter(|s| crate::replica::local_date(s.start.unix_millis()) == Some(date)).collect();
    let at = |key: &'static str, shown: Option<i64>| -> Result<i64, Refusal> {
        match optional(args, key) {
            Some(v) => Ok(day_ms + i64::from(clock_minutes(v, key)?) * 60_000),
            None => shown.ok_or(Refusal::Missing(key)),
        }
    };
    let start_ms = at("start", on_day.iter().map(|s| s.start.unix_millis()).min())?;
    let mut end_ms = at("end", on_day.iter().filter_map(|s| s.end).map(|e| e.unix_millis()).max())?;
    if end_ms <= start_ms && optional(args, "end").is_some() {
        end_ms += 86_400_000; // an end before the start crosses midnight
    }
    let supersedes: Vec<Value> = replica
        .home2
        .punches
        .iter()
        .filter(|p| crate::replica::local_date(p.at.unix_millis()) == Some(date))
        .map(|p| json!({ "device": format!("{:032x}", p.id.device().as_u128()), "seq": p.id.seq().get() }))
        .collect();
    // The record kind checks the span and the reason again; a refusal here is the same refusal sooner.
    md_flags::x_owner_home::DayCorrected::new(
        md_types::time::Timestamp::from_unix_millis(day_ms),
        md_types::time::Timestamp::from_unix_millis(start_ms),
        md_types::time::Timestamp::from_unix_millis(end_ms),
        Vec::new(),
        reason,
        md_types::time::Timestamp::from_unix_millis(ctx.now_ms),
    )
    .map_err(|_| Refusal::Bad("end"))?;
    ctx.writes.push(json!({
        "write": "day_corrected", "dayMs": day_ms, "startMs": start_ms, "endMs": end_ms, "supersedes": supersedes, "reason": reason, "atMs": ctx.now_ms,
    }));
    Ok(CmdResult::ok(vec!["day".to_owned(), "month".to_owned(), "home".to_owned()]).with_id(date_text))
}
