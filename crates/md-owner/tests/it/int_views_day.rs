//! Owner unit: md-x-int-views-day
//! int_views_day_001 to int_views_day_005: the day, month, trip, checklist-run and errand views (K1) and the request_errand,
//! cancel_errand, save_checklist and save_shift commands (K2) over `Replica` values built field by field (not through replica.rs).

use jiff::civil::{Time, Weekday, date};
use md_attendance::geofence::Fix;
use md_attendance::hours::{Session, SpanKind, StateSpan};
use md_attendance::rules::{MinuteOfDay, RuleBook, RuleSet, Segment, WeekMask, ZoneId};
use md_attendance::stops::Stop;
use md_attendance::trips::{CommandId, Destination, TripAuthority};
use md_core::x_records::DeviceRole;
use md_core::x_workflow::{WorkflowBook, WorkflowConfig};
use md_owner::{CommandCtx, Replica, handle, query};
use md_records::chain::GENESIS;
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use md_workflow::x_record_kinds::{ErrandTransition, InstanceAnswer, InstanceFinished, TemplatePublished};
use serde_json::{Value, json};

const OWNER: u128 = 0xd1;
const DRIVER: u128 = 0xd2;

/// A Karachi wall-clock time as a `Timestamp`.
fn pkt(y: i16, mo: i8, d: i8, h: i8, mi: i8) -> Timestamp {
    let ts = date(y, mo, d).at(h, mi, 0, 0).in_tz("Asia/Karachi").expect("zone").timestamp();
    Timestamp::from_unix_millis(ts.as_millisecond())
}

fn point(lat_e7: i32, lon_e7: i32) -> LatLon {
    LatLon::new(Latitude::from_e7(lat_e7).expect("lat"), Longitude::from_e7(lon_e7).expect("lon"))
}

/// Shift 08:00 to 16:00, Monday to Saturday, from 2026-12-01.
fn rules() -> RuleBook {
    let seg = Segment::new(MinuteOfDay::from_hm(8, 0).expect("m"), MinuteOfDay::from_hm(16, 0).expect("m")).expect("segment");
    let mask = WeekMask::from_days(&[Weekday::Monday, Weekday::Tuesday, Weekday::Wednesday, Weekday::Thursday, Weekday::Friday, Weekday::Saturday])
        .expect("mask");
    let set = RuleSet::new(date(2026, 12, 1), mask, vec![seg], ZoneId::new("Asia/Karachi").expect("zone"), Weekday::Monday).expect("rules");
    let mut book = RuleBook::default();
    book.add(set).expect("add");
    book
}

/// A duty day on Tuesday 2026-12-08: in at 08:30 (30 minutes late), a 20-minute wait, out at 16:00; one trip of about 11 km at noon.
fn duty_replica() -> Replica {
    let mut session = Session::new(pkt(2026, 12, 8, 8, 30), Some(pkt(2026, 12, 8, 16, 0)));
    session.spans.push(StateSpan { kind: SpanKind::Waiting, from: pkt(2026, 12, 8, 10, 0), to: pkt(2026, 12, 8, 10, 20) });
    let mut authority = TripAuthority::default();
    authority.start(CommandId::new(1), pkt(2026, 12, 8, 12, 0), point(315_000_000, 743_500_000), Destination::Unnamed);
    let fix = Fix { at: pkt(2026, 12, 8, 12, 20), pos: point(316_000_000, 743_500_000), accuracy: Some(Metres::new(10)), is_mock: false, bssid: None };
    authority.on_stop(&Stop { started_at: pkt(2026, 12, 8, 12, 20), fix });
    let trip = authority.finish().expect("trip");
    Replica { rules: rules(), sessions: vec![session], trips: vec![trip], ..Replica::default() }
}

fn envelope<K: RecordKind>(device: u128, seq: u64, kind: &K) -> Vec<u8> {
    let times = TimeFields { elapsed_realtime_ms: 1, boot_id: 1, wall: Timestamp::from_unix_millis(0), gnss: None, last_anchor: None };
    Envelope::new(
        RecordId::new(DeviceId::from_u128(device), Seq::new(seq)),
        seq,
        GENESIS,
        HouseholdId::from_u128(1),
        AuthorId(1),
        KeyId(1),
        1,
        times,
        None,
        None,
        kind,
    )
    .expect("envelope")
    .encode()
    .expect("encode")
}

fn new_book() -> WorkflowBook {
    let mut book = WorkflowBook::new(WorkflowConfig { zone: "Asia/Karachi".to_owned(), at: Time::new(8, 0, 0, 0).expect("time"), horizon_days: 3 });
    book.set_role(DeviceId::from_u128(OWNER), DeviceRole::Owner);
    book.set_role(DeviceId::from_u128(DRIVER), DeviceRole::Driver);
    book
}

fn query_of(replica: &Replica, view: &str, params: Value) -> Value {
    query(view, &params, replica).expect("a known view")
}

fn result_of(replica: &Replica, ctx: &mut CommandCtx, command: Value) -> Value {
    let name = command["cmd"].as_str().expect("cmd").to_owned();
    handle(&name, &command, replica, ctx).expect("a known command").to_json()
}

/// The host's job in the test: turn an `errand_transition` write into the owner's record and merge it into the book.
fn apply_errand_write(replica: &mut Replica, seq: u64, write: &Value) {
    assert_eq!(write["kind"], "errand_transition");
    let hex = write["errand"].as_str().expect("errand");
    let record = ErrandTransition {
        errand: EventId::from_u128(u128::from_str_radix(hex, 16).expect("hex")),
        state: u8::try_from(write["stateCode"].as_u64().expect("code")).expect("small"),
        reason: None,
        at: Timestamp::from_unix_millis(write["atMs"].as_i64().expect("at")),
    };
    let book = replica.workflow.get_or_insert_with(new_book);
    book.ingest(&envelope(OWNER, seq, &record)).expect("the book takes the errand record");
}

/// A book with one daily template (check, number, photo) whose instance of 2026-12-08 the driver answered and finished.
fn checklist_replica() -> (Replica, String, String) {
    let mut book = new_book();
    let template = EventId::from_u128(0xc0de);
    let published = pkt(2026, 12, 7, 22, 0);
    let record = TemplatePublished {
        template,
        version: 1,
        title: "Start of day".to_owned(),
        steps: vec![(0, "Tyres".to_owned()), (2, "Odometer".to_owned()), (5, "Car photo".to_owned())],
        at: published,
    };
    book.ingest(&envelope(OWNER, 1, &record)).expect("template");
    book.materialise_with_leave(published, &[]).expect("instances");
    let find = |book: &WorkflowBook, day: &str| {
        book.instance_ids().into_iter().find(|id| book.instance(*id).and_then(|i| i.date).is_some_and(|d| d.to_string() == day)).expect("instance of the day")
    };
    let done = find(&book, "2026-12-08");
    let open = find(&book, "2026-12-09");
    let at = pkt(2026, 12, 8, 8, 5);
    for (seq, (step, kind, value)) in [(0u32, 0u8, 1i64), (1, 2, 58), (2, 5, 1)].into_iter().enumerate() {
        let answer = InstanceAnswer { instance: done, step, kind, value, at };
        book.ingest(&envelope(DRIVER, u64::try_from(seq).expect("small") + 1, &answer)).expect("answer");
    }
    let finished = InstanceFinished { instance: done, template, version: 1, status: 0, at };
    book.ingest(&envelope(DRIVER, 4, &finished)).expect("finish");
    let hex = |id: EventId| format!("{:032x}", id.as_u128());
    (Replica { workflow: Some(book), ..Replica::default() }, hex(done), hex(open))
}

/// int_views_day_001: the day view of a Replica with a shift and events has the stand-in shape and non-empty events (V4).
#[test]
fn int_views_day_001_day_view_has_the_stand_in_shape_and_events() {
    let replica = duty_replica();
    for params in [json!({ "date": "2026-12-08" }), json!({})] {
        let day = query_of(&replica, "day", params);
        assert_eq!(day["date"], "2026-12-08");
        for key in ["date", "today", "events", "evidenceCount"] {
            assert!(day.get(key).is_some(), "day.{key}");
        }
        for key in ["state", "place", "verdict", "lateMin", "lastSyncMin", "neutral"] {
            assert!(day["today"].get(key).is_some(), "today.{key}");
        }
        assert_eq!(day["today"]["state"], "off");
        assert_eq!(day["today"]["verdict"], "late");
        assert_eq!(day["today"]["lateMin"], 30);
        assert_eq!(day["today"]["neutral"], false);
        let events = day["events"].as_array().expect("events");
        let kinds: Vec<&str> = events.iter().map(|e| e["kind"].as_str().expect("kind")).collect();
        assert_eq!(kinds, ["duty", "stop", "trip", "duty"]);
        for e in events {
            for key in ["time", "kind", "title", "sub", "mark"] {
                assert!(e.get(key).is_some(), "event.{key}");
            }
            assert!(e["title"]["en"].is_string() && e["title"]["ur"].is_string());
        }
        assert_eq!(events[0]["time"], "2026-12-08T08:30:00+05:00");
        assert_eq!(events[0]["mark"], "warn");
        assert_eq!(events[2]["go"], json!(["trip", { "id": "tr-1" }]));
        let times: Vec<&str> = events.iter().map(|e| e["time"].as_str().expect("time")).collect();
        assert!(times.windows(2).all(|w| w[0] <= w[1]), "events are in time order");
        assert_eq!(day["evidenceCount"], 4);
    }
    // A day with no record is neutral, and an empty Replica has no date at all.
    let quiet = query_of(&replica, "day", json!({ "date": "2026-12-07" }));
    assert_eq!(quiet["events"], json!([]));
    assert_eq!(quiet["today"]["state"], "notStarted");
    let empty = query_of(&Replica::default(), "day", json!({}));
    assert_eq!((empty["date"].clone(), empty["events"].clone(), empty["today"]["neutral"].clone()), (Value::Null, json!([]), json!(true)));
}

/// int_views_day_002: the trip view of a Replica with a trip has km above 0 and the month view totals match the days.
#[test]
fn int_views_day_002_trip_has_km_and_month_totals_match_the_days() {
    let replica = duty_replica();
    let trip = query_of(&replica, "trip", json!({ "id": "tr-1" }));
    assert_eq!(trip["id"], "tr-1");
    assert_eq!(trip["start"], "2026-12-08T12:00:00+05:00");
    assert_eq!(trip["end"], "2026-12-08T12:20:00+05:00");
    let km = trip["km"].as_f64().expect("km");
    assert!((10.5..11.7).contains(&km), "0.1 degree of latitude is about 11.1 km, got {km}");
    assert_eq!(trip["passengers"], 0);
    assert_eq!(trip["purpose"], Value::Null);
    assert_eq!(trip["stops"].as_array().map(Vec::len), Some(1));
    for key in ["id", "start", "end", "stops", "km", "partial", "method", "purpose", "passengers"] {
        assert!(trip.get(key).is_some(), "trip.{key}");
    }
    let unknown = query_of(&replica, "trip", json!({ "id": "tr-99" }));
    assert_eq!((unknown["km"].clone(), unknown["stops"].clone()), (Value::Null, json!([])));

    let month = query_of(&replica, "month", json!({ "month": "2026-12" }));
    assert_eq!(month["month"], "2026-12");
    let days = month["days"].as_array().expect("days");
    assert_eq!(days.len(), 31);
    let mut recount = std::collections::BTreeMap::<String, u64>::new();
    for d in days {
        if let Some(cls) = d["cls"].as_str() {
            *recount.entry(cls.to_owned()).or_insert(0) += 1;
        }
    }
    let counts: std::collections::BTreeMap<String, u64> =
        month["counts"].as_object().expect("counts").iter().map(|(k, v)| (k.clone(), v.as_u64().expect("n"))).collect();
    assert_eq!(counts, recount);
    // 1, 2, 3, 4, 5 and 7 December are working days with no punch; the 6th is a Sunday; the 8th is the late day; later days are not known.
    assert_eq!(counts, [("absent".to_owned(), 6), ("late".to_owned(), 1), ("rest".to_owned(), 1)].into_iter().collect());
    assert_eq!(days[7]["cls"], "late");
    assert_eq!(days[5]["cls"], "rest");
    assert_eq!(days[8]["cls"], Value::Null);
    assert_eq!(query_of(&replica, "month", json!({}))["month"], "2026-12");
}

/// int_views_day_003: the checklist-run view returns the driver's answers (V4).
#[test]
fn int_views_day_003_checklist_run_returns_the_drivers_answers() {
    let (replica, done, open) = checklist_replica();
    let run = query_of(&replica, "checklist-run", json!({ "id": done }));
    for key in ["id", "title", "pausePoint", "state", "date", "steps"] {
        assert!(run.get(key).is_some(), "run.{key}");
    }
    assert_eq!(run["id"], done);
    assert_eq!(run["state"], "done");
    assert_eq!(run["date"], "2026-12-08");
    let steps = run["steps"].as_array().expect("steps");
    let shown: Vec<(&str, &str)> = steps.iter().map(|s| (s["type"].as_str().expect("type"), s["answer"].as_str().expect("answer"))).collect();
    assert_eq!(shown, [("yesno", "yes"), ("number", "58"), ("photo", "photo")]);
    assert_eq!(steps[2]["photo"], true);
    assert!(steps.iter().all(|s| s["missing"] == false && s["required"] == true));

    let waiting = query_of(&replica, "checklist-run", json!({ "id": open }));
    assert_eq!(waiting["state"], "in_progress");
    assert!(waiting["steps"].as_array().expect("steps").iter().all(|s| s["answer"].is_null()));

    // The day view lists the run with a link to it.
    let day = query_of(&replica, "day", json!({ "date": "2026-12-08" }));
    let run_event = day["events"].as_array().expect("events").iter().find(|e| e["kind"] == "checklist").expect("a checklist event").clone();
    assert_eq!(run_event["go"], json!(["checklist-run", { "id": done }]));
    assert_eq!(run_event["mark"], "ok");

    let none = query_of(&replica, "checklist-run", json!({ "id": "nope" }));
    assert_eq!((none["state"].clone(), none["steps"].clone()), (Value::Null, json!([])));
}

/// int_views_day_004: the errand commands write the errand records and the errand view reflects them; save_checklist and save_shift
/// write their records (V6).
#[test]
fn int_views_day_004_commands_write_records_and_the_errand_view_reflects_them() {
    let mut replica = Replica::default();
    let mut ctx = CommandCtx { now_ms: pkt(2026, 12, 8, 9, 0).unix_millis(), ..CommandCtx::default() };

    let requested = result_of(&replica, &mut ctx, json!({ "cmd": "request_errand", "placeId": "p-1", "at": "2026-12-08T10:00:00+05:00" }));
    assert_eq!(requested["ok"], true);
    assert_eq!(requested["effects"], json!(["errand", "home", "day"]));
    let id = requested["id"].as_str().expect("id").to_owned();
    assert_eq!(id.len(), 32);
    assert_eq!(ctx.writes.len(), 1);
    assert_eq!(ctx.writes[0]["errand"], id);
    assert_eq!(ctx.writes[0]["state"], "requested");
    assert_eq!(ctx.writes[0]["placeId"], "p-1");
    assert_eq!(ctx.writes[0]["forMs"], pkt(2026, 12, 8, 10, 0).unix_millis());

    // Before the host applies the write the errand is unknown, so it cannot be cancelled.
    assert_eq!(query_of(&replica, "errand", json!({ "id": id }))["state"], Value::Null);
    let early = result_of(&replica, &mut ctx, json!({ "cmd": "cancel_errand", "id": id }));
    assert_eq!((early["ok"].clone(), early["error"].clone()), (json!(false), json!("not_found")));

    let write = ctx.writes[0].clone();
    apply_errand_write(&mut replica, 1, &write);
    let view = query_of(&replica, "errand", json!({ "id": id }));
    assert_eq!((view["id"].clone(), view["state"].clone(), view["canCancel"].clone()), (json!(id), json!("requested"), json!(true)));
    assert_eq!(view["steps"][0]["state"], "requested");

    let cancelled = result_of(&replica, &mut ctx, json!({ "cmd": "cancel_errand", "id": id }));
    assert_eq!((cancelled["ok"].clone(), cancelled["effects"].clone(), cancelled["id"].clone()), (json!(true), json!(["errand", "day"]), json!(id)));
    assert_eq!(ctx.writes.len(), 2);
    assert_eq!(ctx.writes[1]["state"], "cancelled");
    let write = ctx.writes[1].clone();
    apply_errand_write(&mut replica, 2, &write);
    let view = query_of(&replica, "errand", json!({ "id": id }));
    assert_eq!((view["state"].clone(), view["canCancel"].clone()), (json!("cancelled"), json!(false)));
    let again = result_of(&replica, &mut ctx, json!({ "cmd": "cancel_errand", "id": id }));
    assert_eq!((again["ok"].clone(), again["error"].clone()), (json!(false), json!("cannot_cancel")));
    assert_eq!(ctx.writes.len(), 2, "a refused command writes nothing");

    let steps = json!([{ "label": "Tyres", "type": "yesno", "required": true }, { "label": "Odometer", "type": "number", "required": false }]);
    let saved = result_of(
        &replica,
        &mut ctx,
        json!({ "cmd": "save_checklist", "id": "chk-1", "title": "Start of day", "pausePoint": "dutyStart", "schedule": null, "steps": steps }),
    );
    assert_eq!((saved["ok"].clone(), saved["id"].clone(), saved["effects"].clone()), (json!(true), json!("chk-1"), json!(["hh-places", "edit-checklist"])));
    let record = ctx.writes.last().expect("a write").clone();
    assert_eq!((record["kind"].clone(), record["title"].clone(), record["pausePoint"].clone()), (json!("template_published"), json!("Start of day"), json!("dutyStart")));
    assert_eq!(record["steps"], steps);

    let shift = json!({
        "cmd": "save_shift", "days": ["work", "work", "work", "work", "work", "work", "rest"], "start": "07:30", "end": "17:30",
        "graceMin": 10, "capH": 10, "overnight": false, "split": false, "validFrom": "2026-12-15"
    });
    let saved = result_of(&replica, &mut ctx, shift);
    assert_eq!((saved["ok"].clone(), saved["id"].clone()), (json!(true), json!("sh-1")));
    assert!(saved["effects"].as_array().expect("effects").contains(&json!("edit-shift")));
    let record = ctx.writes.last().expect("a write").clone();
    assert_eq!(record["kind"], "shift_plan_published");
    assert_eq!((record["start"].clone(), record["end"].clone(), record["graceMin"].clone(), record["validFrom"].clone()), (json!("07:30"), json!("17:30"), json!(10), json!("2026-12-15")));
    assert_eq!(ctx.writes.len(), 4);
}

/// int_views_day_005: each command is read with the field names the pages send, and an unknown field set answers ok false with an error.
#[test]
fn int_views_day_005_commands_read_the_page_fields_and_refuse_unknown_ones() {
    let replica = Replica::default();
    let steps = json!([{ "label": "Tyres", "type": "yesno", "required": true }]);
    let shift_days = json!(["work", "work", "work", "work", "work", "work", "rest"]);
    // The page's `cmd` helper (household.js) puts the name under cmd, type and command at once.
    let page = |name: &str, fields: Value| {
        let mut command = json!({ "type": name, "cmd": name, "command": name });
        for (k, v) in fields.as_object().expect("fields") {
            command[k] = v.clone();
        }
        command
    };
    let good = [
        page("request_errand", json!({ "placeId": "p-1", "at": "2026-12-08T10:00:00+05:00" })),
        page("cancel_errand", json!({ "id": format!("{:032x}", 7) })),
        page("save_checklist", json!({ "id": "chk-1", "title": "T", "pausePoint": "dutyEnd", "schedule": { "days": [1], "time": "08:00" }, "steps": steps })),
        page("save_shift", json!({ "days": shift_days, "start": "07:30", "end": "17:30", "graceMin": 10, "capH": 10, "overnight": false, "split": false, "validFrom": "2026-12-15" })),
    ];
    for command in &good {
        let mut ctx = CommandCtx::default();
        let name = command["cmd"].as_str().expect("cmd");
        let answer = result_of(&replica, &mut ctx, command.clone());
        if name == "cancel_errand" {
            // Read correctly, then refused because this replica holds no such errand.
            assert_eq!(answer["error"], "not_found", "{name}");
        } else {
            assert_eq!(answer["ok"], true, "{name}: {answer}");
            assert_eq!(ctx.writes.len(), 1, "{name}");
        }
    }

    let refused = |command: Value, error: &str| {
        let mut ctx = CommandCtx::default();
        let name = command["cmd"].as_str().expect("cmd").to_owned();
        let answer = result_of(&replica, &mut ctx, command);
        assert_eq!(answer["ok"], false, "{name}: {answer}");
        assert_eq!(answer["error"], error, "{name}");
        assert_eq!(answer["effects"], json!([]), "{name}");
        assert!(ctx.writes.is_empty(), "{name} wrote on a refusal");
    };
    // A field under a name the pages do not send.
    refused(page("request_errand", json!({ "place_id": "p-1" })), "unknown_field:place_id");
    refused(page("request_errand", json!({ "placeId": "p-1", "when": "now" })), "unknown_field:when");
    refused(page("cancel_errand", json!({ "errand": "x" })), "unknown_field:errand");
    refused(page("save_checklist", json!({ "name": "T", "pause": "dutyEnd", "steps": steps })), "unknown_field:pause");
    refused(page("save_shift", json!({ "days": shift_days, "from": "07:30", "end": "17:30" })), "unknown_field:from");
    // A page field that is left out or has the wrong form.
    refused(page("request_errand", json!({})), "missing_field:placeId");
    refused(page("request_errand", json!({ "placeId": "p-1", "at": "tomorrow" })), "bad_field:at");
    refused(page("cancel_errand", json!({})), "missing_field:id");
    refused(page("cancel_errand", json!({ "id": "er-1" })), "bad_field:id");
    refused(page("save_checklist", json!({ "pausePoint": "dutyEnd", "steps": steps })), "missing_field:title");
    refused(page("save_checklist", json!({ "title": "T", "pausePoint": "noon", "steps": steps })), "bad_field:pausePoint");
    refused(page("save_checklist", json!({ "title": "T", "pausePoint": "dutyEnd", "steps": [] })), "bad_field:steps");
    refused(page("save_shift", json!({ "start": "07:30", "end": "17:30" })), "missing_field:days");
    refused(page("save_shift", json!({ "days": shift_days, "start": "25:00", "end": "17:30" })), "bad_field:start");
    refused(page("save_shift", json!({ "days": shift_days, "start": "17:30", "end": "07:30" })), "bad_field:end");
    refused(page("save_shift", json!({ "days": ["rest", "rest", "rest", "rest", "rest", "rest", "rest"], "start": "07:30", "end": "17:30" })), "bad_field:days");

    // The command name may sit under any of the four keys; a name outside the four commands is not this area's.
    for key in ["cmd", "type", "name", "command"] {
        let mut ctx = CommandCtx::default();
        let command = json!({ key: "request_errand", "placeId": "p-1" });
        let name = md_owner::command_name(&command).expect("a name");
        let answer = handle(name, &command, &replica, &mut ctx).expect("known").to_json();
        assert_eq!(answer["ok"], true, "key {key}: {answer}");
    }
    let mut ctx = CommandCtx::default();
    assert_eq!(handle("save_place", &json!({ "cmd": "save_place" }), &replica, &mut ctx).map(|a| a.to_json()["error"].clone()), Some(json!("not_built")));
    assert_eq!(handle("request_errand", &Value::Null, &replica, &mut ctx).map(|a| a.to_json()["error"].clone()), Some(json!("bad_field:command")));
}
