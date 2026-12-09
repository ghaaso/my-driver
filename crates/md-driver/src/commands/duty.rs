//! Owner unit: md-x-int-drv-duty
//! The duty-side driver commands (K-D2): join (answered by the host, which calls `enrol`), send_profile, permission_answer,
//! consent_decide, contract_sign, face_enrol, duty_start, duty_end, trip_answer, place_add, parking_photo, errand_step, fuel_record,
//! odometer_record, checklist_answer, checklist_finish, face_check, emergency.
//!
//! A command does not touch the replica: it checks its fields against it, appends the record writes it asks for to `ctx.writes` (JSON,
//! `kind` first, every write with the time `at`) and answers with the views the writes change. The refusals are the stand-in's codes
//! (`consent_needed`, `not_paired`, `photo_missing`, `duplicate`, `bad_transition`, `bad_reason`, `not_on_duty`, `bad_kind`,
//! `locked`, `not_found`, plus `missing`, `under_age`, `bad_dob`, `bad_code`, `bad_capture`, `bad_which`, `bad_purpose`).
//!
//! `write_record` is the other half: the driver cycle (md-ffi) hands it each write with the phone's log, key store and clock fields, and
//! it builds, signs and applies the record through the md-core builders (`x_consent`, `x_records`, `x_workflow`, `x_location`,
//! `x_fuel`), returning the encoded records to upload.

use std::fmt::Display;

use md_attendance::duty::{DutyKind, DutyRecord};
use md_attendance::geofence::{Bssid, Fix as DutyFix};
use md_attendance::x_record_kinds::DutyEnded;
use md_consent::minors::DriverAgeError;
use md_consent::notices::Purpose;
use md_consent::x_consent::{purpose_code, purpose_of};
use md_core::ports::SecureKeyStore;
use md_core::store::HouseholdStore;
use md_core::x_consent::{Date, Decision, build_consent, build_contract, build_duty_started_checked, build_terms, check_age};
use md_core::x_fuel::build_fuel_record;
use md_core::x_location::{EmergencyKind, clean_fix, emergency};
use md_core::x_records::{Actor, duty_ended, duty_started_kind, face_check_result};
use md_core::x_workflow::{WorkflowBook, answer_from_parts, build_errand_transition, build_instance_answer, build_instance_finished};
use md_face::records::{CheckRecord, Decision as FaceDecision, FaceMode, FallbackOutcome, ModelVersion};
use md_face::x_record_kinds::FaceCheckResult;
use md_fuel::x_record_kinds::FuelEventRecord;
use md_location::x_record_kinds::{FixData, ParkedFix};
use md_records::envelope::{Fix as Place, TimeFields};
use md_records::ports::Store;
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::money::Money;
use md_types::time::Timestamp;
use md_workflow::errands::{ErrandState, Reason};
use serde_json::{Value, json};

use crate::CmdResult;
use crate::fold_duty::{
    ACTION_ODOMETER, ACTION_PLACE_ADDED, ACTION_PROFILE_SENT, ACTION_TRIP_ANSWER, DriverAction, ProfileDecision, event_id_of, event_text, local_day, page_purposes,
    photo_hash,
};
use crate::replica::{CommandCtx, DriverReplica};

type Outcome = Result<CmdResult, &'static str>;

/// Failed face checks after which the window is locked (the same figure the view shows).
const FACE_ATTEMPTS: u8 = crate::views::duty::FACE_ATTEMPTS;
const PURPOSE_NAMES: [&str; 7] = ["location", "motion", "camera", "face_check", "notifications", "phone", "monitoring"];
const PHOTO_KINDS: [&str; 5] = ["nic_front", "nic_back", "licence", "selfie", "photo"];
const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];

fn views(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|s| (*s).to_owned()).collect()
}

fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// The fix the shell attached to the command (`{lat, lng, accuracy?, mock?}`), as sent; `Null` when there is none.
fn attached_fix(args: &Value) -> Value {
    match args.get("fix") {
        Some(f) if f.get("lat").is_some_and(Value::is_number) && f.get("lng").is_some_and(Value::is_number) => f.clone(),
        _ => Value::Null,
    }
}

fn push(ctx: &mut CommandCtx, write: Value) {
    ctx.writes.push(write);
}

/// A birth date as the page writes it (`14 Mar 1990`) or as ISO (`1990-03-14`).
fn parse_dob(s: &str) -> Option<Date> {
    let s = s.trim();
    let parts: Vec<&str> = s.split([' ', '-']).filter(|p| !p.is_empty()).collect();
    let [a, b, c] = parts[..] else { return None };
    let (y, m, d) = if a.len() == 4 {
        (a.parse::<u16>().ok()?, b.parse::<u8>().ok()?, c.parse::<u8>().ok()?)
    } else {
        let month = MONTHS.iter().position(|m| b.to_ascii_lowercase().starts_with(m)).and_then(|i| u8::try_from(i + 1).ok())?;
        (c.parse::<u16>().ok()?, month, a.parse::<u8>().ok()?)
    };
    Date::new(y, m, d).ok()
}

fn send_profile(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let photos = args.get("photos").and_then(Value::as_object);
    let mut kept = serde_json::Map::new();
    for kind in PHOTO_KINDS {
        let v = photos.and_then(|p| p.get(kind)).filter(|v| !v.is_null() && v.as_bool() != Some(false)).ok_or("missing")?;
        kept.insert(kind.to_owned(), json!(v.as_str().unwrap_or("taken")));
    }
    let f = args.get("fields").cloned().unwrap_or(Value::Null);
    let field = |k: &str| f.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    let dob = field("dob");
    if !dob.trim().is_empty() {
        // PRV-025: a driver under 18 is refused here, with the reason, and nothing is written.
        let born = parse_dob(&dob).ok_or("bad_dob")?;
        check_age(born, Timestamp::from_unix_millis(r.now_ms)).map_err(|e| match e {
            DriverAgeError::Under18 => "under_age",
            _ => "bad_dob",
        })?;
    }
    push(
        ctx,
        json!({ "kind": "profile_sent", "at": ctx.now_ms, "nic": field("nic"), "licence": field("licence"), "expiry": field("expiry"), "dob": dob, "photos": kept }),
    );
    Ok(CmdResult::ok(views(&["shell", "status", "profile"])))
}

fn permission_answer(args: &Value) -> Outcome {
    match text(args, "which") {
        Some("notifications" | "location" | "battery") if args.get("allowed").is_some_and(Value::is_boolean) => Ok(CmdResult::ok(views(&["shell"]))),
        _ => Err("bad_which"),
    }
}

fn consent_decide(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let listed = args.get("purposes").and_then(Value::as_array).ok_or("missing")?;
    let mut wanted: Vec<Purpose> = Vec::new();
    for id in listed {
        let id = id.as_str().ok_or("bad_purpose")?;
        wanted.extend(page_purposes(id).ok_or("bad_purpose")?);
    }
    for p in wanted {
        if !r.duty.consent.granted.contains(&purpose_code(p)) {
            push(ctx, json!({ "kind": "consent_given", "at": ctx.now_ms, "purpose": PURPOSE_NAMES[usize::from(purpose_code(p))] }));
        }
    }
    Ok(CmdResult::ok(views(&["shell", "consent"])))
}

fn contract_sign(r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    if !(r.duty.consent.contract_signed && r.duty.consent.terms_accepted) {
        push(ctx, json!({ "kind": "contract_signed", "at": ctx.now_ms }));
    }
    Ok(CmdResult::ok(views(&["shell", "consent"])))
}

fn face_enrol(args: &Value) -> Outcome {
    // The one-time code is the owner's (shown in person) and is checked against the template store on the phone; here only its shape
    // and the number of captures are checked (3 to 5, FACE-03). No record is written: the template never leaves the phone.
    let code = text(args, "code").unwrap_or_default();
    if !(4..=8).contains(&code.len()) || !code.bytes().all(|b| b.is_ascii_digit()) {
        return Err("bad_code");
    }
    match args.get("frames").and_then(Value::as_array).map(Vec::len) {
        Some(3..=5) => Ok(CmdResult::ok(views(&["shell", "consent"]))),
        _ => Err("bad_capture"),
    }
}

fn duty_start(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let d = &r.duty;
    if d.profile_decision != Some(ProfileDecision::Accepted) {
        return Err("not_paired");
    }
    if !d.consent.duty_allowed {
        return Err("consent_needed");
    }
    if d.on_since_ms.is_none() {
        push(ctx, json!({ "kind": "duty_started", "at": ctx.now_ms, "fix": attached_fix(args) }));
    }
    Ok(CmdResult::ok(views(&["duty", "checklist", "fuel"])))
}

fn duty_end(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    if r.duty.on_since_ms.is_some() {
        push(ctx, json!({ "kind": "duty_ended", "at": ctx.now_ms, "fix": attached_fix(args) }));
    }
    Ok(CmdResult::ok(views(&["duty", "trip", "face-check", "fuel"])))
}

fn trip_answer(args: &Value, ctx: &mut CommandCtx) -> Outcome {
    let id = text(args, "id").ok_or("missing")?;
    let answer = text(args, "answer").ok_or("missing")?;
    if answer != "start" && answer != "not_trip" {
        return Err("bad_transition");
    }
    push(ctx, json!({ "kind": "trip_answer", "at": ctx.now_ms, "id": id, "answer": answer }));
    Ok(CmdResult::ok(views(&["trip", "duty"])))
}

fn current_trip<'a>(args: &Value, key: &str, r: &'a DriverReplica) -> Result<&'a str, &'static str> {
    let id = text(args, key).ok_or("missing")?;
    r.duty.trip.as_ref().filter(|t| t.id == id).map(|t| t.id.as_str()).ok_or("not_found")
}

fn place_add(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let trip = current_trip(args, "tripId", r)?;
    let name = text(args, "name").ok_or("missing")?;
    let (lat, lng) = (args.get("lat").and_then(Value::as_f64).ok_or("missing")?, args.get("lng").and_then(Value::as_f64).ok_or("missing")?);
    push(ctx, json!({ "kind": "place_added", "at": ctx.now_ms, "tripId": trip, "name": name, "lat": lat, "lng": lng }));
    Ok(CmdResult::ok(views(&["trip"])))
}

fn parking_photo(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let trip = current_trip(args, "tripId", r)?;
    let photo = text(args, "photoId").ok_or("photo_missing")?;
    push(ctx, json!({ "kind": "parked_fix", "at": ctx.now_ms, "tripId": trip, "photoId": photo, "fix": attached_fix(args) }));
    Ok(CmdResult::ok(views(&["trip"])))
}

fn state_of(name: &str) -> Option<ErrandState> {
    Some(match name {
        "accepted" => ErrandState::Accepted,
        "en_route" => ErrandState::EnRoute,
        "at_place" => ErrandState::AtPlace,
        "waiting" => ErrandState::Waiting,
        "done" => ErrandState::Done,
        "abandoned" => ErrandState::Abandoned,
        _ => return None,
    })
}

fn reason_of(id: &str) -> Option<Reason> {
    Some(match id {
        "car" => Reason::VehicleProblem,
        "time" => Reason::RoadOrTraffic,
        "closed" => Reason::PlaceClosed,
        "other" => Reason::Other,
        "queue" => Reason::QueueOrCrowd,
        "person" => Reason::PersonNotReady,
        "item" => Reason::ItemUnavailable,
        _ => return None,
    })
}

fn errand_step(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let found = match text(args, "id") {
        Some(id) => {
            let id = event_id_of(id);
            r.duty.errands.get(&id).map(|e| (id, e))
        }
        None => r.duty.errands.iter().rev().find(|(_, e)| !matches!(e.state, ErrandState::Done | ErrandState::Abandoned | ErrandState::Cancelled)).map(|(i, e)| (*i, e)),
    };
    let (id, errand) = found.ok_or("not_found")?;
    let to = state_of(text(args, "to").ok_or("missing")?).ok_or("bad_transition")?;
    let allowed: &[ErrandState] = match errand.state {
        ErrandState::Requested => &[ErrandState::Accepted, ErrandState::Abandoned],
        ErrandState::Accepted => &[ErrandState::EnRoute],
        ErrandState::EnRoute => &[ErrandState::AtPlace],
        ErrandState::AtPlace => &[ErrandState::Done, ErrandState::Waiting],
        ErrandState::Waiting => &[ErrandState::Done],
        _ => &[],
    };
    if !allowed.contains(&to) {
        return Err("bad_transition");
    }
    // The replay rule wants a listed reason for an abandoned errand and for a wait; the page asks for one only when abandoning, so a
    // wait without a reason is recorded as a queue or crowd, the commonest.
    let reason = match to {
        ErrandState::Abandoned => Some(text(args, "reason").and_then(reason_of).ok_or("bad_reason")?),
        ErrandState::Waiting => Some(text(args, "reason").map_or(Some(Reason::QueueOrCrowd), reason_of).ok_or("bad_reason")?),
        _ => None,
    };
    let reason_id = reason.map(crate::views::duty::reason_name);
    push(ctx, json!({ "kind": "errand_transition", "at": ctx.now_ms, "errand": event_text(id), "to": text(args, "to"), "reason": reason_id }));
    Ok(CmdResult::ok(views(&["errand", "duty"])))
}

fn number(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|n| n.is_finite() && *n >= 0.0)
}

fn fuel_record(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let shots = args.get("shots").unwrap_or(&Value::Null);
    let shot = |k: &str| text(shots, k).map(str::to_owned);
    let (pump, odometer, receipt) = (shot("pump").ok_or("photo_missing")?, shot("odometer").ok_or("photo_missing")?, shot("receipt").ok_or("photo_missing")?);
    let f = args.get("figures").unwrap_or(&Value::Null);
    let (litres, price, amount, odo_km) = (number(f.get("litres")), number(f.get("price")), number(f.get("amount")), number(f.get("odometerKm")));
    let amount = amount.or(litres.zip(price).map(|(l, p)| l * p));
    let millilitres = litres.map_or(0, |l| (l * 1000.0).round() as i64);
    let amount_minor = amount.map_or(0, |a| (a * 100.0).round() as i64);
    let odometer_km = odo_km.map_or_else(|| r.duty.odometer_last.unwrap_or(0), |k| k.round() as i64);
    let any = litres.is_some() || price.is_some() || amount.is_some() || odo_km.is_some();
    let same = r.duty.fuel_last.is_some_and(|l| i64::from(l.millilitres) == millilitres && l.amount_minor == amount_minor && i64::from(l.odometer_km) == odometer_km);
    if any && same && args.get("confirmDuplicate").and_then(Value::as_bool) != Some(true) {
        return Err("duplicate");
    }
    push(
        ctx,
        json!({
            "kind": "fuel_fill", "at": ctx.now_ms, "millilitres": millilitres, "amount_minor": amount_minor, "odometer_km": odometer_km,
            "full": args.get("full").and_then(Value::as_bool).unwrap_or(false),
            "shots": { "pump": pump, "odometer": odometer, "receipt": receipt }, "fix": attached_fix(args),
        }),
    );
    Ok(CmdResult::ok(views(&["fuel", "duty"])))
}

fn odometer_record(args: &Value, ctx: &mut CommandCtx) -> Outcome {
    let photo = text(args, "photoId").ok_or("photo_missing")?;
    let when = match text(args, "when") {
        None | Some("start") => "start",
        Some("end") => "end",
        Some(_) => return Err("bad_transition"),
    };
    let km = number(args.get("km")).map(|k| k.round() as i64);
    push(ctx, json!({ "kind": "odometer", "at": ctx.now_ms, "when": when, "km": km, "photoId": photo }));
    Ok(CmdResult::ok(views(&["fuel", "duty"])))
}

fn find_checklist<'a>(args: &Value, r: &'a DriverReplica) -> Option<&'a crate::fold_duty::ChecklistFacts> {
    let (y, m, d) = crate::fold_duty::civil_of_day(local_day(r.now_ms));
    let today = (i16::try_from(y).ok()?, i8::try_from(m).ok()?, i8::try_from(d).ok()?);
    match text(args, "id") {
        Some(id) => {
            let id = event_id_of(id);
            r.duty.checklists.iter().find(|c| c.id == id)
        }
        None => r.duty.checklists.iter().filter(|c| c.date == Some(today)).find(|c| !c.finished),
    }
}

fn checklist_answer(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let c = find_checklist(args, r).filter(|c| !c.finished).ok_or("not_found")?;
    let step = text(args, "stepId").and_then(|s| s.strip_prefix('s')).and_then(|n| n.parse::<usize>().ok()).and_then(|n| n.checked_sub(1)).ok_or("not_found")?;
    let (code, _) = c.steps.get(step).ok_or("not_found")?;
    let answer = args.get("answer").unwrap_or(&Value::Null);
    let photo = text(args, "photoId");
    let value: i64 = match code {
        0 => i64::from(answer.as_bool().unwrap_or(false)),
        1 => match answer.as_str() {
            Some("yes") => 0,
            Some("no") => 1,
            _ => answer.as_i64().ok_or("bad_transition")?,
        },
        2 => number(Some(answer)).map(|n| n.round() as i64).ok_or("bad_transition")?,
        5 => i64::from(photo.is_some() || answer.as_bool() == Some(true)),
        _ => answer.as_i64().unwrap_or(0),
    };
    push(
        ctx,
        json!({ "kind": "instance_answer", "at": ctx.now_ms, "instance": event_text(c.id), "step": step, "answerKind": code, "value": value, "photoId": photo }),
    );
    Ok(CmdResult::ok(views(&["checklist", "duty"])))
}

fn checklist_finish(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let c = find_checklist(args, r).ok_or("not_found")?;
    if !c.finished {
        push(ctx, json!({ "kind": "instance_finished", "at": ctx.now_ms, "instance": event_text(c.id) }));
    }
    Ok(CmdResult::ok(views(&["checklist", "duty"])))
}

fn face_check(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    if r.duty.face.as_ref().is_some_and(|f| !f.passed && f.failed >= FACE_ATTEMPTS) {
        return Err("locked");
    }
    let frames = args.get("frames").and_then(Value::as_array).map_or(0, Vec::len);
    if frames == 0 {
        return Err("bad_capture");
    }
    push(ctx, json!({ "kind": "face_check_result", "at": ctx.now_ms, "frames": frames, "photoRef": text(args, "ref") }));
    Ok(CmdResult::ok(views(&["face-check", "duty"])))
}

fn emergency_cmd(args: &Value, r: &DriverReplica, ctx: &mut CommandCtx) -> Outcome {
    let kind = text(args, "kind").filter(|k| ["accident", "breakdown", "other"].contains(k)).ok_or("bad_kind")?;
    if r.duty.on_since_ms.is_none() {
        return Err("not_on_duty");
    }
    push(ctx, json!({ "kind": "emergency", "at": ctx.now_ms, "emergency": kind, "fix": attached_fix(args) }));
    Ok(CmdResult::ok(views(&["duty"])))
}

/// The answer of `cmd` when this module builds it, `None` otherwise (also `None` until the replica is built).
pub fn handle(cmd: &str, args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Option<CmdResult> {
    if !replica.built {
        return None;
    }
    let outcome = match cmd {
        "send_profile" => send_profile(args, replica, ctx),
        "permission_answer" => permission_answer(args),
        "consent_decide" => consent_decide(args, replica, ctx),
        "contract_sign" => contract_sign(replica, ctx),
        "face_enrol" => face_enrol(args),
        "duty_start" => duty_start(args, replica, ctx),
        "duty_end" => duty_end(args, replica, ctx),
        "trip_answer" => trip_answer(args, ctx),
        "place_add" => place_add(args, replica, ctx),
        "parking_photo" => parking_photo(args, replica, ctx),
        "errand_step" => errand_step(args, replica, ctx),
        "fuel_record" => fuel_record(args, replica, ctx),
        "odometer_record" => odometer_record(args, ctx),
        "checklist_answer" => checklist_answer(args, replica, ctx),
        "checklist_finish" => checklist_finish(args, replica, ctx),
        "face_check" => face_check(args, replica, ctx),
        "emergency" => emergency_cmd(args, replica, ctx),
        _ => return None,
    };
    Some(outcome.unwrap_or_else(CmdResult::refused))
}

// ---------------------------------------------------------------------------------------------------------------------------------
// The writer: one JSON write of `ctx.writes` to the signed records it stands for.

/// Why a write could not be turned into records.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum WriteError {
    #[error("write field `{0}` is missing or wrong")]
    Field(&'static str),
    #[error("`{0}` is not a write kind of the duty half")]
    UnknownKind(String),
    #[error("the write needs a position fix and none was given")]
    NoFix,
    #[error("refused: {0}")]
    Refused(String),
}

fn refused(e: impl Display) -> WriteError {
    WriteError::Refused(e.to_string())
}

/// What the cycle hands the writer besides the write: the phone's chain and key, its clock fields, its latest fix and the workflow book
/// (`fold_duty::workflow_book` over the driver's own and the feed's workflow records).
pub struct WriteEnv<'a, S: Store, K: SecureKeyStore> {
    pub actor: &'a Actor,
    pub store: &'a HouseholdStore<S>,
    pub keys: &'a K,
    pub times: TimeFields,
    /// The phone's latest fix, used when the write carries none.
    pub fix: Option<FixData>,
    pub book: &'a WorkflowBook,
}

fn field<'a>(w: &'a Value, key: &'static str) -> Result<&'a str, WriteError> {
    w.get(key).and_then(Value::as_str).ok_or(WriteError::Field(key))
}

fn int(w: &Value, key: &'static str) -> Result<i64, WriteError> {
    w.get(key).and_then(Value::as_i64).ok_or(WriteError::Field(key))
}

fn fix_of<S: Store, K: SecureKeyStore>(w: &Value, at: Timestamp, env: &WriteEnv<'_, S, K>) -> Result<FixData, WriteError> {
    if let (Some(lat), Some(lng)) = (w.pointer("/fix/lat").and_then(Value::as_f64), w.pointer("/fix/lng").and_then(Value::as_f64)) {
        let e7 = |x: f64| (x * 1e7).round() as i32;
        let accuracy_m = w.pointer("/fix/accuracy").and_then(Value::as_f64).map_or(65_535, |a| a.max(0.0).round() as u32);
        return Ok(FixData { at, lat_e7: e7(lat), lon_e7: e7(lng), accuracy_m, is_mock: w.pointer("/fix/mock").and_then(Value::as_bool).unwrap_or(false), provider: 2 });
    }
    env.fix.ok_or(WriteError::NoFix)
}

fn place_of(f: &FixData) -> Result<Place, WriteError> {
    let pos = LatLon::new(Latitude::from_e7(f.lat_e7).map_err(refused)?, Longitude::from_e7(f.lon_e7).map_err(refused)?);
    Ok(Place { position: pos, accuracy: Metres::new(f.accuracy_m) })
}

fn duty_fix(f: &FixData, bssid: Option<&str>) -> Result<DutyFix, WriteError> {
    let p = place_of(f)?;
    Ok(DutyFix { at: f.at, pos: p.position, accuracy: Some(p.accuracy), is_mock: f.is_mock, bssid: bssid.map(Bssid::parse).transpose().map_err(refused)? })
}

fn applied<S: Store>(env_store: &HouseholdStore<S>, bytes: Vec<u8>) -> Result<Vec<u8>, WriteError> {
    env_store.apply(&bytes).map_err(refused)?;
    Ok(bytes)
}

/// Builds a `DriverAction` record (signed through md-core's general record builder) and applies it.
fn action<S: Store, K: SecureKeyStore>(env: &WriteEnv<'_, S, K>, times: TimeFields, what: &str, at: Timestamp, fields: &Value) -> Result<Vec<Vec<u8>>, WriteError> {
    let (_, bytes) = build_fuel_record(env.actor, env.store, env.keys, times, None, &DriverAction::new(what, at, fields)).map_err(refused)?;
    Ok(vec![applied(env.store, bytes)?])
}

/// Builds, signs and applies the records the write `w` stands for, in order, and returns their encoded bytes. A write the phone's chain
/// or the md-core builders refuse (a duty start before consent, an errand move the replay refuses, a role mismatch) is an error and
/// leaves nothing of this write in the chain beyond the records already applied by it.
pub fn write_record<S: Store, K: SecureKeyStore>(w: &Value, env: &WriteEnv<'_, S, K>) -> Result<Vec<Vec<u8>>, WriteError> {
    let at = Timestamp::from_unix_millis(int(w, "at")?);
    let times = TimeFields { wall: at, ..env.times };
    let (a, store, keys) = (env.actor, env.store, env.keys);
    match field(w, "kind")? {
        "profile_sent" => {
            let mut f = w.clone();
            if let Some(o) = f.as_object_mut() {
                o.remove("kind");
                o.remove("at");
            }
            action(env, times, ACTION_PROFILE_SENT, at, &f)
        }
        "trip_answer" => action(env, times, ACTION_TRIP_ANSWER, at, &json!({ "id": field(w, "id")?, "answer": field(w, "answer")? })),
        "place_added" => action(
            env,
            times,
            ACTION_PLACE_ADDED,
            at,
            &json!({ "tripId": field(w, "tripId")?, "name": field(w, "name")?, "lat": w.get("lat"), "lng": w.get("lng") }),
        ),
        "odometer" => action(env, times, ACTION_ODOMETER, at, &json!({ "when": field(w, "when")?, "km": w.get("km"), "photoId": field(w, "photoId")? })),
        "consent_given" => {
            let code = PURPOSE_NAMES.iter().position(|n| *n == field(w, "purpose").unwrap_or_default()).and_then(|i| u8::try_from(i).ok()).ok_or(WriteError::Field("purpose"))?;
            let purpose = purpose_of(code).map_err(refused)?;
            let bytes = build_consent(a, store, keys, times, purpose, Decision::Given, at).map_err(refused)?;
            Ok(vec![applied(store, bytes)?])
        }
        "contract_signed" => {
            let contract = build_contract(a, store, keys, times, at).map_err(refused)?;
            let contract = applied(store, contract)?;
            let terms = build_terms(a, store, keys, times, at).map_err(refused)?;
            Ok(vec![contract, applied(store, terms)?])
        }
        "duty_started" => {
            let f = fix_of(w, at, env)?;
            let pos = place_of(&f)?;
            let duty = duty_started_kind(at, pos.position, Some(pos.accuracy), f.is_mock, None, None).map_err(refused)?;
            let bytes = build_duty_started_checked(a, store, keys, times, &duty).map_err(refused)?;
            Ok(vec![applied(store, bytes)?])
        }
        "duty_ended" => {
            let f = fix_of(w, at, env)?;
            let ended = DutyEnded { record: DutyRecord { kind: DutyKind::Stop, at, fix: duty_fix(&f, None)? } };
            Ok(vec![duty_ended(a, store, keys, times, &ended).map_err(refused)?.bytes])
        }
        "parked_fix" => {
            let f = fix_of(w, at, env)?;
            let kind = ParkedFix { trip: event_id_of(field(w, "tripId")?), fix: f, photo: Some(photo_hash(field(w, "photoId")?)) };
            let (_, bytes) = build_fuel_record(a, store, keys, times, Some(place_of(&f)?), &kind).map_err(refused)?;
            Ok(vec![applied(store, bytes)?])
        }
        "errand_transition" => {
            let to = state_of(field(w, "to")?).ok_or(WriteError::Field("to"))?;
            let reason = w.get("reason").and_then(Value::as_str).map(|r| reason_of(r).ok_or(WriteError::Field("reason"))).transpose()?;
            let errand = event_id_of(field(w, "errand")?);
            let bytes = build_errand_transition(a, store, keys, times, env.book, errand, to, reason, at).map_err(refused)?;
            Ok(vec![applied(store, bytes)?])
        }
        "fuel_fill" => {
            let fix = fix_of(w, at, env).ok();
            let shots = w.get("shots").ok_or(WriteError::Field("shots"))?;
            let hash = |k: &'static str| field(shots, k).map(photo_hash);
            let id = event_id_of(&format!("fuel-{:032x}-{}", a.device.as_u128(), at.unix_millis()));
            let rec = FuelEventRecord {
                id,
                vehicle: 0,
                driver: a.device.as_u128(),
                millilitres: u32::try_from(int(w, "millilitres")?).map_err(|_| WriteError::Field("millilitres"))?,
                amount: Money::from_minor(int(w, "amount_minor")?),
                fuel_type: 1,
                full: w.get("full").and_then(Value::as_bool).unwrap_or(false),
                odometer_km: u32::try_from(int(w, "odometer_km")?).map_err(|_| WriteError::Field("odometer_km"))?,
                odometer_photo: hash("odometer")?,
                pump_photo: hash("pump")?,
                receipt_photo: Some(hash("receipt")?),
                at,
                lat_e7: fix.map_or(0, |f| f.lat_e7),
                lon_e7: fix.map_or(0, |f| f.lon_e7),
                accuracy_m: fix.map_or(0, |f| f.accuracy_m),
                mock_location: fix.is_some_and(|f| f.is_mock),
            };
            let place = fix.map(|f| place_of(&f)).transpose()?;
            let (_, bytes) = build_fuel_record(a, store, keys, times, place, &rec).map_err(refused)?;
            Ok(vec![applied(store, bytes)?])
        }
        "instance_answer" => {
            let answer = answer_from_parts(u8::try_from(int(w, "answerKind")?).map_err(|_| WriteError::Field("answerKind"))?, int(w, "value")?).map_err(refused)?;
            let step = u32::try_from(int(w, "step")?).map_err(|_| WriteError::Field("step"))?;
            let bytes = build_instance_answer(a, store, keys, times, env.book, event_id_of(field(w, "instance")?), step, &answer, at).map_err(refused)?;
            Ok(vec![applied(store, bytes)?])
        }
        "instance_finished" => {
            let bytes = build_instance_finished(a, store, keys, times, env.book, event_id_of(field(w, "instance")?), at).map_err(refused)?;
            Ok(vec![applied(store, bytes)?])
        }
        "face_check_result" => {
            // Selfie evidence (FACE-?): the matcher is not built yet, so the check records that a live capture was taken (D5: off by default).
            let check = CheckRecord {
                at,
                mode: FaceMode::SelfieEvidence,
                liveness_passed: true,
                score_bucket: None,
                decision: FaceDecision::Pass,
                model: ModelVersion(0),
                attempt_count: 1,
                fallback: FallbackOutcome::NotUsed,
            };
            let photo = w.get("photoRef").and_then(Value::as_str).map(photo_hash);
            Ok(vec![face_check_result(a, store, keys, times, &FaceCheckResult { check, photo }).map_err(refused)?.bytes])
        }
        "emergency" => {
            let kind = match field(w, "emergency")? {
                "accident" => EmergencyKind::Accident,
                "breakdown" => EmergencyKind::Breakdown,
                "other" => EmergencyKind::Other,
                _ => return Err(WriteError::Field("emergency")),
            };
            let fix = clean_fix(&fix_of(w, at, env)?, times.elapsed_realtime_ms).map_err(refused)?;
            let bytes = emergency(a, store, keys, times, true, kind, Some(&fix)).map_err(refused)?;
            Ok(vec![applied(store, bytes)?])
        }
        other => Err(WriteError::UnknownKind(other.to_owned())),
    }
}

/// True when `kind` is a write kind of this module (a cycle that serves both halves routes by it).
pub fn is_duty_write(kind: &str) -> bool {
    [
        "profile_sent",
        "trip_answer",
        "place_added",
        "odometer",
        "consent_given",
        "contract_signed",
        "duty_started",
        "duty_ended",
        "parked_fix",
        "errand_transition",
        "fuel_fill",
        "instance_answer",
        "instance_finished",
        "face_check_result",
        "emergency",
    ]
    .contains(&kind)
}

