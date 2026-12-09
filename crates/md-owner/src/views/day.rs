//! Owner unit: md-x-int-views-day
//! The day views (K1): `day`, `month`, `trip`, `checklist-run` and `errand`, in the shape of `MD_STANDIN.views`
//! (prototype/owner-ui/data/stand-in.js:20-98), built from the `Replica` fields declared by md-x-int-skel.
//!
//! Builder-designed where no document defines the value (listed in HANDBACK.md): the default date and month are those of the latest
//! known duty day or trip (the view has no clock); a day after it has `cls: null`; trip km is the haversine length of the path;
//! a checklist step label is "Step N" because `WorkflowBook` exposes no template; an errand is read by id because `WorkflowBook`
//! exposes no list of errands and no place or time of one.

use std::collections::BTreeMap;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use md_attendance::classify::DayKind;
use md_attendance::hours::{DayHours, Session, SpanKind, attribute, day_hours};
use md_attendance::trips::{Purpose, Trip};
use md_types::ids::EventId;
use md_types::time::Timestamp;
use md_workflow::errands::ErrandState;
use md_workflow::instances::{Answer, PhotoState, Status};
use md_workflow::templates::PausePoint;
use serde_json::{Map, Value, json};

use crate::replica::Replica;

/// The zone used when no rule set is known: the household is in Pakistan (no daylight saving).
const FALLBACK_ZONE: &str = "Asia/Karachi";

/// The view object for `view` when this area builds it, else `None`.
pub fn query(view: &str, params: &Value, replica: &Replica) -> Option<Value> {
    match view {
        "day" => Some(day_view(replica, params)),
        "month" => Some(month_view(replica, params)),
        "trip" => Some(trip_view(replica, params)),
        "checklist-run" => Some(checklist_run_view(replica, params)),
        "errand" => Some(errand_view(replica, params)),
        "live" => Some(live_view(replica)),             // md-x-int-own-home2
        "driving" => Some(driving_view(replica)),       // md-x-int-own-home2
        "face-checks" => Some(face_checks_view(replica)), // md-x-int-own-home2
        _ => None,
    }
}

// ---- shared helpers (the commands use the id and time forms too) ----

/// `{en, ur}` as the pages read a translated text.
pub fn text(en: &str, ur: &str) -> Value {
    json!({ "en": en, "ur": ur })
}

/// An event id as the 32 lowercase hex digits the pages carry as an item id.
pub fn event_id_hex(id: EventId) -> String {
    format!("{:032x}", id.as_u128())
}

/// The event id of 32 hex digits, `None` for anything else.
pub fn parse_event_id(hex: &str) -> Option<EventId> {
    if hex.len() != 32 {
        return None;
    }
    u128::from_str_radix(hex, 16).ok().map(EventId::from_u128)
}

fn zone(replica: &Replica) -> TimeZone {
    replica
        .rules
        .versions()
        .last()
        .and_then(|r| TimeZone::get(r.zone().as_str()).ok())
        .or_else(|| TimeZone::get(FALLBACK_ZONE).ok())
        .unwrap_or(TimeZone::UTC)
}

fn jiff_ts(at: Timestamp) -> Option<jiff::Timestamp> {
    jiff::Timestamp::from_millisecond(at.unix_millis()).ok()
}

/// ISO local time with its offset (`2026-12-08T07:28:00+05:00`).
pub fn iso(zone: &TimeZone, at: Timestamp) -> Option<String> {
    let ts = jiff_ts(at)?;
    let dt = zone.to_datetime(ts);
    let offset = zone.to_offset(ts).seconds();
    let (sign, abs) = if offset < 0 { ('-', -offset) } else { ('+', offset) };
    Some(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
        dt.year(),
        dt.month(),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second(),
        abs / 3600,
        (abs % 3600) / 60
    ))
}

fn local_date(zone: &TimeZone, at: Timestamp) -> Option<Date> {
    Some(zone.to_datetime(jiff_ts(at)?).date())
}

/// The duty day a session belongs to (WF-07); without a rule in force, its local date.
fn duty_day(replica: &Replica, zone: &TimeZone, session: &Session) -> Option<Date> {
    attribute(&replica.rules, session.start).map(|a| a.day).ok().or_else(|| local_date(zone, session.start))
}

/// The latest duty day or trip day known: the date a view shows when the page names none.
fn default_date(replica: &Replica, zone: &TimeZone) -> Option<Date> {
    let sessions = replica.sessions.iter().filter_map(|s| duty_day(replica, zone, s));
    let trips = replica.trips.iter().filter_map(|t| local_date(zone, t.start.at));
    sessions.chain(trips).max()
}

fn minutes_between(from: Timestamp, to: Timestamp) -> u32 {
    u32::try_from((to.unix_millis() - from.unix_millis()).max(0) / 60_000).unwrap_or(u32::MAX)
}

fn trip_id(trip: &Trip) -> String {
    format!("tr-{}", trip.id.get())
}

/// The id a page sends for a trip: `tr-<n>` or the bare number.
fn parse_trip_number(id: &str) -> Option<u64> {
    id.strip_prefix("tr-").unwrap_or(id).parse().ok()
}

fn param_str<'a>(params: &'a Value, key: &str) -> Option<&'a str> {
    params.get(key).and_then(Value::as_str)
}

// ---- day ----

fn event(zone: &TimeZone, at: Timestamp, kind: &str, title: Value, sub: &str, mark: &str, go: Option<Value>) -> (i64, Value) {
    let mut e = Map::new();
    e.insert("time".to_owned(), json!(iso(zone, at)));
    e.insert("kind".to_owned(), json!(kind));
    e.insert("title".to_owned(), title);
    e.insert("sub".to_owned(), json!(sub));
    e.insert("mark".to_owned(), json!(mark));
    if let Some(go) = go {
        e.insert("go".to_owned(), go);
    }
    (at.unix_millis(), Value::Object(e))
}

fn neutral_today() -> Value {
    json!({ "state": null, "place": null, "verdict": null, "lateMin": null, "lastSyncMin": null, "neutral": true })
}

fn today_of(sessions: &[&Session], hours: Option<&DayHours>) -> Value {
    let Some(h) = hours else {
        return if sessions.is_empty() {
            neutral_today()
        } else {
            let state = if sessions.iter().any(|s| s.end.is_none()) { "unknown" } else { "off" };
            json!({ "state": state, "place": null, "verdict": null, "lateMin": null, "lastSyncMin": null, "neutral": false })
        };
    };
    let state = match (sessions.is_empty(), h.class.kind) {
        (false, _) if sessions.iter().any(|s| s.end.is_none()) => "unknown",
        (false, _) => "off",
        (true, DayKind::Rest | DayKind::Holiday | DayKind::Leave) => "rest",
        (true, _) => "notStarted",
    };
    let verdict = if sessions.is_empty() {
        Value::Null
    } else if h.class.late {
        json!("late")
    } else {
        json!("present")
    };
    let late_min = if sessions.is_empty() { Value::Null } else { json!(h.late.get()) };
    json!({ "state": state, "place": null, "verdict": verdict, "lateMin": late_min, "lastSyncMin": null, "neutral": false })
}

fn day_view(replica: &Replica, params: &Value) -> Value {
    let zone = zone(replica);
    let date = match params.get("date") {
        None | Some(Value::Null) => default_date(replica, &zone),
        Some(Value::String(s)) => s.parse::<Date>().ok(),
        Some(_) => None,
    };
    let Some(date) = date else {
        return json!({ "date": null, "today": neutral_today(), "events": [], "evidenceCount": 0 });
    };
    let off = replica.off.get(&date).copied().unwrap_or_default();
    let hours = day_hours(&replica.rules, date, &replica.sessions, off).ok();
    let mine: Vec<&Session> = replica.sessions.iter().filter(|s| duty_day(replica, &zone, s) == Some(date)).collect();

    let mut events: Vec<(i64, Value)> = Vec::new();
    for (i, s) in mine.iter().enumerate() {
        let late = i == 0 && hours.as_ref().is_some_and(|h| h.class.late);
        let late_sub = hours.as_ref().map_or_else(String::new, |h| format!("late {} min", h.late.get()));
        events.push(event(&zone, s.start, "duty", text("Duty started", "ڈیوٹی شروع"), if late { late_sub.as_str() } else { "" }, if late { "warn" } else { "ok" }, None));
        for span in &s.spans {
            let (kind, title) = match span.kind {
                SpanKind::Waiting => ("stop", text("Stop: waiting", "ٹھہراؤ: انتظار")),
                SpanKind::Break => ("break", text("Break", "وقفہ")),
                SpanKind::OnCall { .. } => continue,
            };
            let sub = format!("{} min", minutes_between(span.from, span.to));
            events.push(event(&zone, span.from, kind, title, &sub, "neutral", None));
        }
        match s.end {
            Some(end) => events.push(event(&zone, end, "duty", text("Duty ended", "ڈیوٹی ختم"), "", "ok", None)),
            None => events.push(event(&zone, s.start, "duty", text("Duty not ended", "ڈیوٹی ختم نہیں"), "open", "warn", None)),
        }
    }
    for trip in replica.trips.iter().filter(|t| local_date(&zone, t.start.at) == Some(date)) {
        let sub = format!("{:.1} km", trip_km(trip));
        let go = json!(["trip", { "id": trip_id(trip) }]);
        events.push(event(&zone, trip.start.at, "trip", text("Trip", "سفر"), &sub, "ok", Some(go)));
    }
    if let Some(book) = &replica.workflow {
        for id in book.instance_ids() {
            let Some(inst) = book.instance(id) else { continue };
            if inst.date != Some(date) {
                continue;
            }
            let at = inst.window_open.unwrap_or(inst.created_at);
            let (sub, mark) = match inst.status {
                Status::Open => ("in progress", "neutral"),
                Status::Done => ("done", "ok"),
                Status::DoneWithGaps => ("steps missing", "warn"),
            };
            let go = json!(["checklist-run", { "id": event_id_hex(id) }]);
            events.push(event(&zone, at, "checklist", text("Checklist", "چیک لسٹ"), sub, mark, Some(go)));
        }
    }
    // md-x-int-own-home2: the owner's corrections of this day (WF-04), beside the originals.
    for c in replica.home2.day_corrections.iter().filter(|c| local_date(&zone, c.day_start()) == Some(date)) {
        let (from, to) = (iso(&zone, c.start()).unwrap_or_default(), iso(&zone, c.end()).unwrap_or_default());
        let sub = format!("Correction by owner: {} (original stays). {}", c.reason(), if from.is_empty() || to.is_empty() { String::new() } else { format!("{} to {}", &from[11..16], &to[11..16]) });
        events.push(event(&zone, c.at(), "correction", text("Day corrected", "دن درست کیا گیا"), &sub, "info", None));
    }
    events.sort_by_key(|(at, _)| *at);
    let count = events.len();
    let events: Vec<Value> = events.into_iter().map(|(_, e)| e).collect();
    json!({ "date": date.to_string(), "today": today_of(&mine, hours.as_ref()), "events": events, "evidenceCount": count })
}

// ---- month ----

fn class_name(h: &DayHours) -> &'static str {
    match h.class.kind {
        DayKind::Rest => "rest",
        DayKind::Holiday => "holiday",
        DayKind::Leave => "leave",
        DayKind::Absent => "absent",
        DayKind::Half => "half",
        DayKind::Present if h.class.order_violation => "orderViolation",
        DayKind::Present if h.class.late => "late",
        DayKind::Present => "present",
    }
}

fn parse_month(text: &str) -> Option<Date> {
    let (y, m) = text.split_once('-')?;
    Date::new(y.parse().ok()?, m.parse().ok()?, 1).ok()
}

fn month_view(replica: &Replica, params: &Value) -> Value {
    let zone = zone(replica);
    let latest = default_date(replica, &zone);
    let first = match params.get("month") {
        None | Some(Value::Null) => latest.map(|d| d.first_of_month()),
        Some(Value::String(s)) => parse_month(s),
        Some(_) => None,
    };
    let Some(first) = first else {
        return json!({ "month": null, "days": [], "counts": {}, "archived": false, "fetched": false, "lateDataCount": 0, "onPhone": true });
    };
    let mut days = Vec::new();
    let mut counts: BTreeMap<&'static str, u32> = BTreeMap::new();
    for n in 1..=first.days_in_month() {
        let Ok(day) = Date::new(first.year(), first.month(), n) else { continue };
        let known = latest.is_some_and(|l| day <= l);
        let had_session = replica.sessions.iter().any(|s| duty_day(replica, &zone, s) == Some(day));
        let off = replica.off.get(&day).copied().unwrap_or_default();
        let cls = if !known {
            None
        } else {
            match day_hours(&replica.rules, day, &replica.sessions, off) {
                Ok(h) => Some(class_name(&h)),
                Err(_) if had_session => Some("present"),
                Err(_) => None,
            }
        };
        if let Some(c) = cls {
            *counts.entry(c).or_insert(0) += 1;
        }
        days.push(json!({ "date": day.to_string(), "cls": cls, "lateData": false }));
    }
    let month = format!("{:04}-{:02}", first.year(), first.month());
    json!({ "month": month, "days": days, "counts": counts, "archived": false, "fetched": false, "lateDataCount": 0, "onPhone": true })
}

// ---- trip ----

/// The haversine length of the path start, waypoints, stop, in kilometres, to one decimal.
fn trip_km(trip: &Trip) -> f64 {
    let point = |p: &md_types::geometry::LatLon| (f64::from(p.lat().e7()) / 1e7, f64::from(p.lon().e7()) / 1e7);
    let path: Vec<(f64, f64)> =
        std::iter::once(&trip.start.pos).chain(trip.waypoints.iter()).chain(std::iter::once(&trip.stop.pos)).map(point).collect();
    let metres: f64 = path
        .windows(2)
        .map(|w| {
            let ((la1, lo1), (la2, lo2)) = (w[0], w[1]);
            let (p1, p2) = (la1.to_radians(), la2.to_radians());
            let (dp, dl) = ((la2 - la1).to_radians(), (lo2 - lo1).to_radians());
            let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
            2.0 * 6_371_008.8 * a.sqrt().asin()
        })
        .sum();
    (metres / 100.0).round() / 10.0
}

fn trip_view(replica: &Replica, params: &Value) -> Value {
    let wanted = match params.get("id") {
        Some(Value::String(s)) => parse_trip_number(s),
        Some(Value::Number(n)) => n.as_u64(),
        _ => None,
    };
    let none = || {
        let id = params.get("id").cloned().unwrap_or(Value::Null);
        json!({ "id": id, "start": null, "end": null, "stops": [], "km": null, "partial": null, "method": null, "purpose": null, "passengers": null })
    };
    let Some(trip) = wanted.and_then(|n| replica.trips.iter().find(|t| t.id.get() == n)) else { return none() };
    let zone = zone(replica);
    let purpose = match &trip.purpose {
        Purpose::Unassigned => Value::Null,
        Purpose::Errand(name) => json!(name),
    };
    let legs = trip.waypoints.len() + 1;
    json!({
        "id": trip_id(trip),
        "start": iso(&zone, trip.start.at),
        "end": iso(&zone, trip.stop.at),
        "stops": [{ "time": iso(&zone, trip.stop.at), "place": null, "waitingMin": trip.waiting.get() }],
        "km": trip_km(trip),
        "partial": false,
        "method": { "matched": legs, "interpolated": 0, "unmatched": 0 },
        "purpose": purpose,
        "passengers": trip.passengers,
    })
}

// ---- checklist-run ----

fn pause_point(p: PausePoint) -> &'static str {
    match p {
        PausePoint::DutyStart => "dutyStart",
        PausePoint::BeforeTrip => "beforeTrip",
        PausePoint::OnArrival => "onArrival",
        PausePoint::ParkAndLock => "parkAndLock",
        PausePoint::DutyEnd => "dutyEnd",
    }
}

/// `(step type, answer text, has stored photo)` of one answer, as the page shows it.
fn answer_parts(zone: &TimeZone, answer: &Answer) -> (&'static str, Value, bool) {
    match answer {
        Answer::Check(b) => ("yesno", json!(if *b { "yes" } else { "no" }), false),
        Answer::Choice(0) => ("yesno", json!("yes"), false),
        Answer::Choice(1) => ("yesno", json!("no"), false),
        Answer::Choice(i) => ("text", json!(i.to_string()), false),
        Answer::Number(n) => ("number", json!(n.to_string()), false),
        Answer::Photos(p) => {
            let stored = p.iter().any(|c| matches!(c.state, PhotoState::Stored { .. }));
            ("photo", if stored { json!("photo") } else { Value::Null }, stored)
        }
        Answer::Place { accuracy_m } => ("text", json!(format!("place, accuracy {accuracy_m} m")), false),
        Answer::Time(t) => ("text", json!(iso(zone, *t)), false),
    }
}

fn checklist_run_view(replica: &Replica, params: &Value) -> Value {
    let id_text = param_str(params, "id");
    let none = || json!({ "id": id_text, "title": text("No checklist", "کوئی چیک لسٹ نہیں"), "pausePoint": null, "state": null, "steps": [], "date": null });
    let (Some(book), Some(hex)) = (&replica.workflow, id_text) else { return none() };
    let Some(id) = parse_event_id(hex) else { return none() };
    let Some(inst) = book.instance(id) else { return none() };
    let zone = zone(replica);
    let gaps: Vec<usize> = book.gaps(id).iter().map(|g| g.step).collect();
    let finished = inst.status != Status::Open;
    let steps: Vec<Value> = inst
        .answers
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let (kind, answer, photo) = a.as_ref().map_or(("text", Value::Null, false), |a| answer_parts(&zone, a));
            let missing = gaps.contains(&i) || (finished && a.is_none());
            json!({ "label": text(&format!("Step {}", i + 1), &format!("مرحلہ {}", i + 1)), "type": kind, "answer": answer, "photo": photo, "required": true, "missing": missing })
        })
        .collect();
    let state = match inst.status {
        Status::Open => "in_progress",
        Status::Done => "done",
        Status::DoneWithGaps => "done_with_gaps",
    };
    json!({
        "id": hex,
        "title": text("Checklist", "چیک لسٹ"),
        "pausePoint": inst.pause_point.map(pause_point),
        "state": state,
        "date": inst.date.map(|d| d.to_string()),
        "steps": steps,
    })
}

// ---- errand ----

fn state_name(s: ErrandState) -> &'static str {
    match s {
        ErrandState::Requested => "requested",
        ErrandState::Accepted => "accepted",
        ErrandState::EnRoute => "en_route",
        ErrandState::AtPlace => "at_place",
        ErrandState::Waiting => "waiting",
        ErrandState::Done => "done",
        ErrandState::Abandoned => "abandoned",
        ErrandState::Cancelled => "cancelled",
    }
}

/// An errand the owner may still cancel (the stand-in's `canCancel`).
pub fn can_cancel(state: ErrandState) -> bool {
    matches!(state, ErrandState::Requested | ErrandState::Accepted | ErrandState::EnRoute)
}

fn errand_view(replica: &Replica, params: &Value) -> Value {
    let empty = |id: Value| json!({ "id": id, "places": [], "at": null, "state": null, "steps": [], "place": null, "canCancel": false, "list": [] });
    let id_text = param_str(params, "id");
    let state = match (&replica.workflow, id_text.and_then(parse_event_id)) {
        (Some(book), Some(id)) => book.errand_state(id),
        _ => None,
    };
    let (Some(state), Some(hex)) = (state, id_text) else { return empty(Value::Null) };
    json!({
        "id": hex,
        "places": [],
        "at": null,
        "state": state_name(state),
        "steps": [{ "at": null, "state": state_name(state) }],
        "place": null,
        "canCancel": can_cancel(state),
        "list": [],
    })
}

// ---- live, driving, face-checks (md-x-int-own-home2) ----

const DAY_MS: i64 = 86_400_000;

/// MOV-001: the driver's newest position and how old it is; `onDuty` is true while a duty is open.
fn live_view(replica: &Replica) -> Value {
    let on_duty = replica.sessions.iter().any(|s| s.end.is_none());
    let Some(fix) = replica.home2.last_fix else {
        return json!({ "onDuty": on_duty, "point": null, "accM": null, "ageSec": null, "place": null });
    };
    json!({
        "onDuty": on_duty,
        "point": { "lat": f64::from(fix.lat_e7) / 1e7, "lng": f64::from(fix.lon_e7) / 1e7 },
        "accM": fix.accuracy_m,
        "ageSec": ((replica.now_ms - fix.at_ms) / 1000).max(0),
        "place": null,
    })
}

/// DRIVE-003, the part the records give: harsh events of the last 7 days against the driver's average of the 4 weeks before. The
/// score and the speed metrics need records that are not written yet, so they stay `null`.
fn driving_view(replica: &Replica) -> Value {
    if replica.driver.is_none() {
        return json!({ "week": null, "score": null, "prevScores": [], "metrics": [], "biggest": null });
    }
    let (now, week) = (replica.now_ms, 7 * DAY_MS);
    let count = |kind: u8, from: i64, to: i64| replica.home2.harsh.iter().filter(|h| h.kind == kind && h.at_ms > from && h.at_ms <= to).count();
    let metric = |key: &str, en: &str, ur: &str, kind: Option<u8>| {
        let (value, avg) = match kind {
            Some(k) => (json!(count(k, now - week, now)), json!(count(k, now - 5 * week, now - week) as f64 / 4.0)),
            None => (Value::Null, Value::Null),
        };
        json!({ "key": key, "label": text(en, ur), "value": value, "avg4w": avg, "unit": if kind.is_some() { "per week" } else { "" } })
    };
    let metrics = vec![
        metric("harshBraking", "Harsh braking", "اچانک بریک", Some(1)),
        metric("harshAcceleration", "Harsh acceleration", "اچانک رفتار", Some(0)),
        metric("harshCornering", "Harsh cornering", "تیز موڑ", Some(2)),
        metric("speedingEpisodes", "Speeding episodes", "تیز رفتاری", None),
        metric("topSpeed", "Top speed", "زیادہ سے زیادہ رفتار", None),
        metric("overMargin", "Time over the margin", "حد سے اوپر وقت", None),
        metric("nightDriving", "Night driving", "رات کی ڈرائیونگ", None),
        metric("idling", "Idling", "انجن چلتا چھوڑنا", None),
        metric("avgSpeed", "Average speed", "اوسط رفتار", None),
    ];
    let biggest = metrics
        .iter()
        .filter_map(|m| Some((m["key"].as_str()?, m["value"].as_u64().filter(|v| *v > 0)?)))
        .max_by_key(|(_, v)| *v)
        .map(|(k, _)| k);
    let from = iso(&TimeZone::UTC, Timestamp::from_unix_millis(now - week)).map(|s| s[..10].to_owned());
    let to = iso(&TimeZone::UTC, Timestamp::from_unix_millis(now)).map(|s| s[..10].to_owned());
    json!({ "week": from.zip(to).map(|(a, b)| format!("{a} to {b}")), "score": null, "prevScores": [], "metrics": metrics, "biggest": biggest })
}

/// FACE-11: the driver's face-check results, newest first. With no result the state is `null`, never a guess.
fn face_checks_view(replica: &Replica) -> Value {
    let zone = zone(replica);
    let mut checks = replica.home2.face_checks.clone();
    checks.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let today = local_date(&zone, Timestamp::from_unix_millis(replica.now_ms));
    let list: Vec<Value> = checks
        .iter()
        .take(14)
        .filter_map(|(at, state)| {
            let stamp = iso(&zone, Timestamp::from_unix_millis(*at))?;
            Some(json!({ "date": &stamp[..10], "time": &stamp[11..16], "state": state }))
        })
        .collect();
    let latest_today = checks.first().filter(|(at, _)| local_date(&zone, Timestamp::from_unix_millis(*at)) == today).map(|(_, s)| *s);
    json!({ "today": { "state": latest_today }, "list": list, "gaps14": null })
}
