//! Owner unit: md-x-int-drv-duty
//! The duty-side driver views (K-D1): join, profile, status, consent, duty, trip, errand, fuel, checklist, face-check. The shapes are the
//! ones documented in the headers of `prototype/driver-ui/data/stand-in-join.js` and `stand-in-duty.js`; a fact the records do not hold
//! is `null` ("not known yet"), never a guess. Every view answers `None` until the replica is built, so `query` says `notBuilt`.

use md_consent::monitoring::CLAUSE_VERSION;
use md_consent::notices::Purpose;
use md_consent::x_consent::purpose_code;
use md_workflow::errands::{ErrandState, Reason};
use serde_json::{Value, json};

use crate::fold_duty::{
    ChecklistFacts, DutyState, ErrandFacts, PAGE_SWITCHES, ProfileDecision, TripPhase, ZONE_OFFSET_MS, civil_of_day, event_id_of, event_text,
    local_day, page_purposes,
};
use crate::replica::DriverReplica;

/// Hours after which an open duty is past the daily cap (the figure of the stand-in; the owner's shift plan is not served to the driver).
pub const DUTY_CAP_HOURS: f64 = 14.0;
/// Failed face checks before a check window locks.
pub const FACE_ATTEMPTS: u8 = 3;
const PROFILE_TILES: [&str; 5] = ["nic_front", "nic_back", "licence", "selfie", "photo"];

fn t(en: &str, ur: &str) -> Value {
    json!({ "en": en, "ur": ur })
}

fn hhmm(ms: i64) -> String {
    let m = (ms + ZONE_OFFSET_MS).rem_euclid(86_400_000) / 60_000;
    format!("{:02}:{:02}", m / 60, m % 60)
}

fn iso(ms: i64) -> String {
    let (y, mo, d) = civil_of_day(local_day(ms));
    let s = (ms + ZONE_OFFSET_MS).rem_euclid(86_400_000) / 1_000;
    format!("{y:04}-{mo:02}-{d:02}T{:02}:{:02}:{:02}+05:00", s / 3_600, s / 60 % 60, s % 60)
}

fn date_text(ms: i64) -> String {
    let (y, mo, d) = civil_of_day(local_day(ms));
    format!("{y:04}-{mo:02}-{d:02}")
}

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

/// The page's reason id for a recorded reason (the four the page offers for an abandoned errand, and the three more a wait or an owner record can hold).
pub fn reason_name(r: Reason) -> &'static str {
    match r {
        Reason::VehicleProblem => "car",
        Reason::RoadOrTraffic => "time",
        Reason::PlaceClosed => "closed",
        Reason::QueueOrCrowd => "queue",
        Reason::PersonNotReady => "person",
        Reason::ItemUnavailable => "item",
        Reason::Other => "other",
    }
}

fn open_errand(e: &ErrandFacts) -> bool {
    matches!(e.state, ErrandState::Requested | ErrandState::Accepted | ErrandState::EnRoute | ErrandState::AtPlace | ErrandState::Waiting)
}

/// The errand a page without an id shows: the open one that moved last.
fn current_errand(d: &DutyState) -> Option<(md_types::ids::EventId, &ErrandFacts)> {
    d.errands.iter().filter(|(_, e)| open_errand(e)).max_by_key(|(id, e)| (e.steps.last().map_or(0, |s| s.1), id.as_u128())).map(|(id, e)| (*id, e))
}

fn today(r: &DriverReplica) -> (i16, i8, i8) {
    let (y, m, d) = civil_of_day(local_day(r.now_ms));
    (i16::try_from(y).unwrap_or(0), i8::try_from(m).unwrap_or(0), i8::try_from(d).unwrap_or(0))
}

/// The checklist a page without an id shows: today's first unfinished one, else today's last.
fn current_checklist(r: &DriverReplica) -> Option<&ChecklistFacts> {
    let day = today(r);
    let todays: Vec<&ChecklistFacts> = r.duty.checklists.iter().filter(|c| c.date == Some(day)).collect();
    todays.iter().copied().find(|c| !c.finished).or_else(|| todays.last().copied())
}

fn checklist_state(c: &ChecklistFacts) -> &'static str {
    if !c.finished {
        "in_progress"
    } else if c.answers.iter().any(Option::is_none) {
        "done_with_gaps"
    } else {
        "done"
    }
}

/// The view object of `view` when this module builds it, `None` otherwise.
pub fn query(view: &str, params: &Value, replica: &DriverReplica) -> Option<Value> {
    if !replica.built {
        return None;
    }
    match view {
        "join" => Some(json!({ "triesLeft": null, "pendingCode": null, "demo": [] })),
        "profile" => Some(profile(replica)),
        "status" => Some(status(replica)),
        "consent" => Some(consent(replica)),
        "duty" => Some(duty(replica)),
        "trip" => Some(trip(replica)),
        "errand" => Some(errand(params, replica)),
        "fuel" => Some(fuel(params, replica)),
        "checklist" => Some(checklist(params, replica)),
        "face-check" => Some(face_check(replica)),
        _ => None,
    }
}

fn profile(r: &DriverReplica) -> Value {
    let d = &r.duty;
    let mut tiles = serde_json::Map::new();
    for kind in PROFILE_TILES {
        let taken = d.profile.as_ref().is_some_and(|p| p.photos.contains_key(kind));
        tiles.insert(kind.to_owned(), json!(if taken { "taken" } else { "empty" }));
    }
    let (nic, licence, expiry, dob) = d.profile.as_ref().map_or_else(Default::default, |p| (p.nic.clone(), p.licence.clone(), p.expiry.clone(), p.dob.clone()));
    json!({
        "tiles": tiles,
        "fields": { "nic": nic, "licence": licence, "expiry": expiry, "dob": dob },
        "declined": d.profile_decision == Some(ProfileDecision::Declined),
    })
}

fn status(r: &DriverReplica) -> Value {
    let state = match (&r.duty.profile, r.duty.profile_decision) {
        (None, _) => None,
        (Some(_), Some(ProfileDecision::Accepted)) => Some("accepted"),
        (Some(_), Some(ProfileDecision::Declined)) => Some("declined"),
        (Some(_), Some(ProfileDecision::NewPhone)) => Some("new_phone"),
        (Some(_), None) => Some("waiting"),
    };
    json!({ "state": state, "queued": false, "owner": null })
}

fn clause(en: &str, ur: &str) -> Value {
    t(en, ur)
}

fn consent(r: &DriverReplica) -> Value {
    let c = &r.duty.consent;
    let purposes: Vec<Value> = PAGE_SWITCHES
        .iter()
        .map(|id| {
            let on = page_purposes(id).is_some_and(|ps| ps.iter().all(|p: &Purpose| c.granted.contains(&purpose_code(*p))));
            json!({ "id": id, "on": on })
        })
        .collect();
    json!({
        "purposes": purposes,
        "contractSigned": c.contract_signed && c.terms_accepted,
        "needFace": false,
        "contract": {
            "version": CLAUSE_VERSION,
            "clauses": [
                clause("Your position is recorded only while you are on duty. Nothing is recorded when you are off duty.", "آپ کی جگہ صرف ڈیوٹی کے دوران ریکارڈ ہوتی ہے۔ ڈیوٹی ختم ہونے پر کچھ ریکارڈ نہیں ہوتا۔"),
                clause("Photos you take for fuel and expenses are kept as evidence for you and your owner.", "ایندھن اور اخراجات کی تصاویر آپ اور آپ کے مالک کے لیے ثبوت کے طور پر رکھی جاتی ہیں۔"),
                clause("Your owner decides about your pay. You see the evidence and a plain explanation for every deduction.", "تنخواہ کا فیصلہ آپ کا مالک کرتا ہے۔ ہر کٹوتی کا ثبوت اور سادہ وضاحت آپ کو ملتی ہے۔"),
                clause("The app does not listen, read messages or record your voice.", "ایپ سنتی نہیں، پیغامات نہیں پڑھتی اور آپ کی آواز ریکارڈ نہیں کرتی۔"),
                clause("You can withdraw a consent. It stops at the end of your next duty.", "آپ کوئی رضامندی واپس لے سکتے ہیں۔ یہ آپ کی اگلی ڈیوٹی ختم ہونے پر بند ہو جاتی ہے۔"),
            ],
        },
    })
}

fn tasks(r: &DriverReplica) -> Vec<Value> {
    let d = &r.duty;
    let mut out = Vec::new();
    if let Some(f) = d.face.as_ref().filter(|f| !f.passed && f.failed < FACE_ATTEMPTS) {
        let _ = f;
        out.push(json!({ "id": "face", "kind": "face", "title": t("Face check", "چہرے کی جانچ"), "sub": t("Do it now. It takes a few seconds.", "ابھی کریں۔ چند سیکنڈ لگتے ہیں۔"), "urgency": 1, "go": ["face-check", {}] }));
    }
    if let Some(tr) = &d.trip {
        let running = tr.phase == TripPhase::Running;
        out.push(json!({
            "id": tr.id, "kind": "trip", "urgency": 2, "go": ["trip", {}],
            "title": if running { t("Trip running", "سفر جاری ہے") } else { t("Trip ended", "سفر ختم") },
            "sub": t("", ""),
        }));
    }
    if let Some((id, e)) = current_errand(d) {
        let new = e.state == ErrandState::Requested;
        let at = e.steps.first().map_or_else(String::new, |s| hhmm(s.1));
        out.push(json!({
            "id": event_text(id), "kind": "errand", "urgency": 3, "go": ["errand", { "id": event_text(id) }],
            "title": if new { t("New errand", "نیا کام") } else { t("Errand", "کام") },
            "sub": t(&at, &at),
        }));
    }
    if let Some(when) = d.odometer_pending {
        out.push(json!({
            "id": format!("odo-{when}"), "kind": "capture", "urgency": 4, "go": ["fuel", { "mode": "odometer", "when": when }],
            "title": t("Take the odometer reading", "اوڈومیٹر کی ریڈنگ لیں"),
            "sub": if when == "start" { t("Start of duty", "ڈیوٹی کا آغاز") } else { t("End of duty", "ڈیوٹی کا اختتام") },
        }));
    }
    if let Some(c) = current_checklist(r).filter(|c| !c.finished) {
        let n = c.steps.len();
        out.push(json!({
            "id": event_text(c.id), "kind": "checklist", "urgency": 5, "go": ["checklist", { "id": event_text(c.id) }],
            "title": t(&c.title, &c.title), "sub": t(&format!("Checklist · {n} steps"), &format!("چیک لسٹ · {n} مرحلے")),
        }));
    }
    out
}

fn duty(r: &DriverReplica) -> Value {
    let d = &r.duty;
    let date = date_text(r.now_ms);
    if d.profile_decision != Some(ProfileDecision::Accepted) {
        return json!({
            "neutral": true, "driver": { "name": null }, "shift": null, "dayKind": null, "date": date, "status": null, "since": null,
            "hoursOpen": null, "today": null, "tasks": [], "notices": [], "phone": null, "queued": false, "offline": false,
        });
    }
    let hours = d.on_since_ms.map(|s| ((r.now_ms - s).max(0) as f64 / 3_600_000.0 * 10.0).round() / 10.0);
    let status = match (d.on_since_ms, hours) {
        (Some(_), Some(h)) if h > DUTY_CAP_HOURS => "onPastCap",
        (Some(_), _) => "on",
        (None, _) if !d.consent.duty_allowed => "consentNeeded",
        (None, _) => "off",
    };
    let today_span = d.last_span.filter(|(_, day)| *day == local_day(r.now_ms) && d.on_since_ms.is_none()).map(|(min, _)| json!({ "min": min, "km": null }));
    json!({
        "neutral": false, "driver": { "name": null }, "shift": null, "dayKind": "work", "date": date, "status": status,
        "since": d.on_since_ms.map(iso), "hoursOpen": hours, "today": today_span,
        "tasks": tasks(r), "notices": [], "phone": null, "queued": false, "offline": false,
    })
}

fn trip(r: &DriverReplica) -> Value {
    let Some(tr) = &r.duty.trip else { return json!({ "state": null, "queued": false }) };
    json!({
        "state": match tr.phase { TripPhase::Running => "running", TripPhase::Arrived => "arrived" },
        "id": tr.id, "from": null, "to": null, "fix": null, "km": null, "min": null,
        "parked": if tr.parked_photo { json!({ "photo": true }) } else { Value::Null },
        "arrivedPlace": null, "far": false, "placeSaved": if tr.place_saved { "pending" } else { "none" }, "queued": false,
    })
}

fn errand(params: &Value, r: &DriverReplica) -> Value {
    let wanted = params.get("id").and_then(Value::as_str).map(event_id_of);
    let found = match wanted {
        Some(id) => r.duty.errands.get(&id).map(|e| (id, e)),
        None => current_errand(&r.duty),
    };
    let Some((id, e)) = found else { return json!({ "id": null, "state": null, "queued": false }) };
    let steps: Vec<Value> = e.steps.iter().map(|(s, at)| json!({ "state": state_name(*s), "at": hhmm(*at) })).collect();
    json!({
        "id": event_text(id), "state": state_name(e.state),
        "place": { "name": null, "address": null, "lat": null, "lng": null },
        "at": e.steps.first().map(|s| hhmm(s.1)), "steps": steps, "reason": e.reason.map(reason_name), "queued": false,
    })
}

fn fuel(params: &Value, r: &DriverReplica) -> Value {
    let d = &r.duty;
    let odo = params.get("mode").and_then(Value::as_str) == Some("odometer");
    let when = params.get("when").and_then(Value::as_str).or(d.odometer_pending).unwrap_or("start");
    json!({
        "mode": if odo { "odometer" } else { "fuel" }, "when": if odo { json!(when) } else { Value::Null },
        "vehicle": { "name": null }, "lastOdometerKm": d.odometer_last,
        "shots": if odo { json!(["odometer"]) } else { json!(["pump", "odometer", "receipt"]) },
        "duplicate": false, "queued": false,
    })
}

fn checklist(params: &Value, r: &DriverReplica) -> Value {
    let empty = json!({ "id": null, "title": null, "state": null, "steps": [], "queued": false });
    let wanted = params.get("id").and_then(Value::as_str).map(event_id_of);
    let found = match wanted {
        Some(id) => r.duty.checklists.iter().find(|c| c.id == id),
        None => current_checklist(r),
    };
    let Some(c) = found else { return empty };
    let steps: Vec<Value> = c
        .steps
        .iter()
        .zip(&c.answers)
        .enumerate()
        .map(|(i, ((code, label), answer))| {
            let value = answer.map(|(_, v)| v);
            let (kind, extra, answer) = match code {
                1 => ("choice", json!({ "options": [{ "id": "yes", "label": t("Yes", "جی ہاں") }, { "id": "no", "label": t("No", "نہیں") }] }), value.map(|v| json!(if v == 0 { "yes" } else { "no" }))),
                2 => ("number", json!({ "unit": null }), value.map(|v| json!(v))),
                5 => ("photo", json!({}), value.filter(|v| *v > 0).map(|_| json!(true))),
                _ => ("check", json!({}), value.map(|v| json!(v == 1))),
            };
            let mut step = json!({ "id": format!("s{}", i + 1), "label": t(label, label), "type": kind, "answer": answer });
            if let (Some(o), Some(x)) = (step.as_object_mut(), extra.as_object()) {
                o.extend(x.clone());
            }
            step
        })
        .collect();
    json!({ "id": event_text(c.id), "title": t(&c.title, &c.title), "state": checklist_state(c), "steps": steps, "queued": false })
}

fn face_check(r: &DriverReplica) -> Value {
    match &r.duty.face {
        None => json!({ "state": null, "moves": [], "attemptsLeft": null, "queued": false }),
        Some(f) => {
            let state = if f.passed {
                "passed"
            } else if f.failed >= FACE_ATTEMPTS {
                "locked"
            } else {
                "tryAgain"
            };
            json!({ "state": state, "moves": [], "attemptsLeft": FACE_ATTEMPTS.saturating_sub(f.failed), "queued": false })
        }
    }
}
