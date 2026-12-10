//! Owner unit: md-x-int-own-home2. Tests int_own_home2_001 to 005 are written here by that unit.
//!
//! The records are made like int_owner_core does: md-core's public writers where there are some, else a small chain helper that
//! signs with a dummy key (a `Replica` trusts the signatures the log already checked). The owner's own writes go through
//! `md_owner::cycle::after_handle` with a fake device, so what is read back is what the cycle really wrote.

use std::cell::RefCell;
use std::collections::BTreeMap;

use md_attendance::duty::{DutyKind, DutyRecord};
use md_attendance::geofence::Fix as DutyFix;
use md_attendance::rules::{MinuteOfDay, RuleSet, Segment, WeekMask, ZoneId};
use md_attendance::x_record_kinds::{DutyEnded, ShiftPlanPublished};
use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_core::store::HouseholdStore;
use md_core::x_consent::{TERMS_TEXT, TERMS_VERSION};
use md_core::x_records::{Actor, DeviceRole, build_duty_started, duty_started_kind};
use md_face::records::{CheckRecord, Decision, FaceMode, FallbackOutcome, ModelVersion, ScoreBucket};
use md_face::x_record_kinds::FaceCheckResult;
use md_flags::engine::IntegrityLevel;
use md_flags::x_owner_home::{DEFAULT_FLAG_MARGIN_KMH, DayCorrected, DrivingEvent, HoursApproved, TripEvent, driving_observations};
use md_identity::x_record_kinds::{NewDeviceApproval, TermsAccepted};
use md_integrity::x_record_kinds::NewDeviceChain;
use md_location::x_record_kinds::{EmergencyEvent, FindRecord, FixData, HarshDriving};
use md_owner::cycle::{CycleDevice, CycleError, MemLog, after_handle};
use md_owner::replica::{FindPoint, FindState, TrafficNotice};
use md_owner::{CommandCtx, Replica, handle, query};
use md_records::chain::{GENESIS, sha256};
use md_records::envelope::{AuthorId, Envelope, Fix, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_records::log::Correction;
use md_records::ports::{Appended, Store, StoreError};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use serde_json::{Value, json};

// ---- a log and two devices ----------------------------------------------------------------------------------------------------

#[derive(Default)]
struct Mem(RefCell<BTreeMap<RecordId, Vec<u8>>>);

impl Store for Mem {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        self.0.borrow_mut().insert(id, bytes.to_vec());
        Ok(Appended::New)
    }

    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.0.borrow().get(&id).cloned())
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self.0.borrow().keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

struct DummyKeys;

impl SecureKeyStore for DummyKeys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(vec![4; 65])
    }

    fn sign(&self, _message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(vec![7; 64])
    }
}

const HOUSEHOLD: HouseholdId = HouseholdId::from_u128(0x4d59_0001);
const OWNER: DeviceId = DeviceId::from_u128(0x0a);
const DRIVER: DeviceId = DeviceId::from_u128(0xd1);

struct Device {
    store: HouseholdStore<Mem>,
    actor: Actor,
}

fn times(wall_ms: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: u64::try_from(wall_ms).unwrap_or(0), boot_id: 1, wall: Timestamp::from_unix_millis(wall_ms), gnss: None, last_anchor: None }
}

fn lahore() -> LatLon {
    LatLon::new(Latitude::from_e7(315_173_000).expect("lat"), Longitude::from_e7(743_490_000).expect("lon"))
}

fn duty_fix(at_ms: i64) -> DutyFix {
    DutyFix { at: Timestamp::from_unix_millis(at_ms), pos: lahore(), accuracy: Some(Metres::new(12)), is_mock: false, bssid: None }
}

fn fix_data(at_ms: i64) -> FixData {
    FixData { at: Timestamp::from_unix_millis(at_ms), lat_e7: 315_173_000, lon_e7: 743_490_000, accuracy_m: 12, is_mock: false, provider: 0 }
}

impl Device {
    fn new(role: DeviceRole, device: DeviceId) -> Self {
        let actor = Actor { role, device, household: HOUSEHOLD, author: AuthorId(device.as_u128()), key: KeyId(1), rule_version: 1 };
        Self { store: HouseholdStore::new(Mem::default(), HOUSEHOLD), actor }
    }

    fn keep(&self, bytes: Vec<u8>) -> Vec<u8> {
        let env = Envelope::decode(&bytes).expect("decode what was just built");
        self.store.store().append(env.id, &bytes).expect("append");
        bytes
    }

    /// The next record of this device's chain, signed with the dummy key.
    fn put<K: RecordKind>(&self, wall_ms: i64, place: Option<Fix>, kind: &K) -> Vec<u8> {
        let raw = self.store.store();
        let (seq, prev, lamport) = match raw.last_seq(self.actor.device).expect("last_seq") {
            None => (Seq::new(1), GENESIS, 1),
            Some(last) => {
                let bytes = raw.get(RecordId::new(self.actor.device, last)).expect("get").expect("last record is there");
                let prev = Envelope::decode(&bytes).expect("decode");
                (Seq::new(last.get() + 1), prev.hash().expect("hash"), prev.lamport + 1)
            }
        };
        let a = &self.actor;
        let mut env = Envelope::new(RecordId::new(a.device, seq), lamport, prev, a.household, a.author, a.key, a.rule_version, times(wall_ms), place, None, kind)
            .expect("envelope");
        env.signature = DummyKeys.sign(&env.signing_bytes().expect("signing bytes"), false).expect("sign");
        self.keep(env.encode().expect("encode"))
    }

    fn duty_start(&self, at_ms: i64) -> Vec<u8> {
        let kind = duty_started_kind(Timestamp::from_unix_millis(at_ms), lahore(), Some(Metres::new(12)), false, None, None).expect("duty kind");
        self.keep(build_duty_started(&self.actor, &self.store, &DummyKeys, times(at_ms), &kind).expect("build_duty_started"))
    }

    fn duty_end(&self, at_ms: i64) -> Vec<u8> {
        let ended = DutyEnded { record: DutyRecord { kind: DutyKind::Stop, at: Timestamp::from_unix_millis(at_ms), fix: duty_fix(at_ms) } };
        self.put(at_ms, Some(Fix { position: lahore(), accuracy: Metres::new(12) }), &ended)
    }

    fn harsh(&self, at_ms: i64, kind: u8, peak_milli_g: u32) -> Vec<u8> {
        self.put(at_ms, None, &HarshDriving { trip: EventId::from_u128(5), kind, fix: fix_data(at_ms), peak_milli_g, duration_ms: 900 })
    }
}

/// 2026-12-08 (a Tuesday) at `hh:mm` local time, as Unix milliseconds.
fn at(hh: u32, mm: u32) -> i64 {
    format!("2026-12-08T{hh:02}:{mm:02}:00+05:00").parse::<jiff::Timestamp>().expect("timestamp").as_millisecond()
}

fn shift_plan() -> ShiftPlanPublished {
    use jiff::civil::{Weekday, date};
    let mask = WeekMask::from_days(&[Weekday::Monday, Weekday::Tuesday, Weekday::Wednesday, Weekday::Thursday, Weekday::Friday, Weekday::Saturday]).expect("mask");
    let segment = Segment::new(MinuteOfDay::from_hm(8, 0).expect("08:00"), MinuteOfDay::from_hm(16, 0).expect("16:00")).expect("segment");
    ShiftPlanPublished(RuleSet::new(date(2026, 12, 1), mask, vec![segment], ZoneId::new("Asia/Karachi").expect("zone"), Weekday::Monday).expect("rules"))
}

fn replica(records: &[Vec<u8>], now_ms: i64) -> Replica {
    Replica::from_records(OWNER, HOUSEHOLD, records, Timestamp::from_unix_millis(now_ms)).expect("replica")
}

fn q(replica: &Replica, view: &str, params: Value) -> Value {
    query(view, &params, replica).expect("a known view")
}

fn keys(v: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = v.as_object().expect("an object").keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

/// The owner's phone as the cycle sees it: its own chain in memory.
#[derive(Default)]
struct FakeOwner {
    records: Vec<Vec<u8>>,
    opened: Vec<EventId>,
}

impl CycleDevice for FakeOwner {
    fn device_id(&self) -> Result<DeviceId, CycleError> {
        Ok(OWNER)
    }

    fn household(&self) -> Result<HouseholdId, CycleError> {
        Ok(HOUSEHOLD)
    }

    fn own_records(&self) -> Result<Vec<Vec<u8>>, CycleError> {
        Ok(self.records.clone())
    }

    fn append_record(&mut self, bytes: &[u8]) -> Result<(), CycleError> {
        self.records.push(bytes.to_vec());
        Ok(())
    }

    fn upload(&mut self) -> Result<usize, CycleError> {
        Ok(self.records.len())
    }

    fn open_find(&mut self, session: EventId) -> Result<(), CycleError> {
        self.opened.push(session);
        Ok(())
    }
}

/// Runs one command and its cycle; returns the K2 answer.
fn run(owner: &mut FakeOwner, r: &Replica, now_ms: i64, command: Value) -> Value {
    let mut ctx = CommandCtx { now_ms, writes: Vec::new() };
    let name = md_owner::command_name(&command).expect("a command name").to_owned();
    let answer = handle(&name, &command, r, &mut ctx).expect("a known command");
    if answer.ok {
        let register = |_: &mut HouseholdStore<MemLog>, _: DeviceId| Ok(());
        after_handle(owner, &DummyKeys, &register, r, &ctx).expect("the cycle writes the command's records");
    }
    answer.to_json()
}

fn decode_all(records: &[Vec<u8>]) -> Vec<Envelope> {
    records.iter().map(|b| Envelope::decode(b).expect("decode")).collect()
}

fn terms_by_driver(driver: &Device, wall: i64) -> Vec<u8> {
    driver.put(wall, None, &TermsAccepted { version: TERMS_VERSION, text_hash: sha256(TERMS_TEXT.as_bytes()), at: Timestamp::from_unix_millis(wall) })
}

fn new_phone(driver: &Device, wall: i64) -> Vec<u8> {
    driver.put(wall, None, &NewDeviceChain { at: Timestamp::from_unix_millis(wall), old_device: DRIVER.as_u128(), new_device: 0xd2, old_head: [9; 32] })
}

// ---- the tests ----------------------------------------------------------------------------------------------------------------

/// int_own_home2_001: the views decision, find, live, driving and face-checks answer with the K1 shapes from a replica with
/// matching records.
#[test]
fn int_own_home2_001_views_answer_with_the_k1_shapes() {
    let driver = Device::new(DeviceRole::Driver, DRIVER);
    let check = CheckRecord {
        at: Timestamp::from_unix_millis(at(8, 6)),
        mode: FaceMode::SelfieEvidence,
        liveness_passed: true,
        score_bucket: Some(ScoreBucket::from_score(800)),
        decision: Decision::Pass,
        model: ModelVersion(7),
        attempt_count: 1,
        fallback: FallbackOutcome::NotUsed,
    };
    let records = vec![
        terms_by_driver(&driver, at(8, 0)),
        driver.duty_start(at(8, 5)),
        driver.put(at(8, 6), None, &FaceCheckResult { check, photo: None }),
        driver.harsh(at(8, 30), 1, 300),
    ];
    let r = replica(&records, at(9, 0));

    let decision = q(&r, "decision", json!({ "id": "dec-profile-1" }));
    assert_eq!(keys(&decision), ["acts", "evidence", "id", "resolved", "time", "title", "type", "who"]);
    assert_eq!((decision["type"].as_str(), decision["resolved"].as_bool()), (Some("profile"), Some(false)));
    assert_eq!(decision["acts"].as_array().expect("acts").len(), 2);
    assert!(decision["title"]["en"].is_string() && decision["title"]["ur"].is_string());
    let gone = q(&r, "decision", json!({ "id": "dec-nothing" }));
    assert_eq!((gone["resolved"].as_bool(), gone["acts"].as_array().map(Vec::len)), (Some(true), Some(0)));

    let find = q(&r, "find", json!({}));
    assert_eq!(keys(&find), ["bearingDeg", "distanceMax", "distanceMin", "driverAccM", "mode", "ownAccM", "parked", "phone", "secondsLeft", "whatsapp"]);
    assert_eq!(find["mode"], "noFix", "no session was opened");

    let live = q(&r, "live", json!({}));
    assert_eq!(keys(&live), ["accM", "ageSec", "onDuty", "place", "point"]);
    assert_eq!((live["onDuty"].as_bool(), live["accM"].as_u64(), live["ageSec"].as_i64()), (Some(true), Some(12), Some(55 * 60)));
    assert!((live["point"]["lat"].as_f64().expect("lat") - 31.5173).abs() < 1e-6);

    let driving = q(&r, "driving", json!({}));
    assert_eq!(keys(&driving), ["biggest", "metrics", "prevScores", "score", "week"]);
    let metrics = driving["metrics"].as_array().expect("metrics");
    assert_eq!(metrics.len(), 9);
    assert_eq!(keys(&metrics[0]), ["avg4w", "key", "label", "unit", "value"]);
    assert_eq!((metrics[0]["key"].as_str(), metrics[0]["value"].as_u64()), (Some("harshBraking"), Some(1)));
    assert_eq!(driving["biggest"], "harshBraking");
    assert_eq!(driving["score"], Value::Null, "no record gives a score, so none is made up");

    let face = q(&r, "face-checks", json!({}));
    assert_eq!(keys(&face), ["gaps14", "list", "today"]);
    assert_eq!(face["today"]["state"], "verified");
    assert_eq!(face["list"], json!([{ "date": "2026-12-08", "time": "08:06", "state": "verified" }]));
}

/// int_own_home2_002: accept_profile and decide write the owner's records, and the decision view clears the item.
#[test]
fn int_own_home2_002_accept_profile_and_decide_write_owner_records() {
    let driver = Device::new(DeviceRole::Driver, DRIVER);
    let theirs = vec![terms_by_driver(&driver, at(8, 0)), new_phone(&driver, at(8, 10))];
    let now = at(9, 0);
    let mut owner = FakeOwner::default();
    let r = replica(&theirs, now);
    assert_eq!(q(&r, "home", json!({}))["needs"]["daily"], 2);
    assert_eq!(q(&r, "inbox", json!({}))["daily"].as_array().map(Vec::len), Some(2));

    // accept_profile: the owner's TermsAccepted record, then the profile decision is closed.
    let answer = run(&mut owner, &r, now, json!({ "cmd": "accept_profile" }));
    assert_eq!((answer["ok"].as_bool(), answer["id"].as_str()), (Some(true), Some("dec-profile-1")));
    let written = decode_all(&owner.records);
    assert_eq!((written.len(), written[0].tag, written[0].id.device()), (1, TermsAccepted::TAG, OWNER));
    assert_eq!(written[0].payload_as::<TermsAccepted>().expect("payload").version, TERMS_VERSION);
    let mut all = theirs.clone();
    all.extend(owner.records.clone());
    let r = replica(&all, now + 1000);
    assert_eq!(q(&r, "decision", json!({ "id": "dec-profile-1" }))["resolved"], true);
    assert_eq!(q(&r, "home", json!({}))["needs"]["daily"], 1);
    let again = run(&mut FakeOwner::default(), &r, now, json!({ "cmd": "accept_profile" }));
    assert_eq!(again["error"], "not_found");

    // decide approve on the phone: NewDeviceApproval naming the new phone.
    let answer = run(&mut owner, &r, now + 2000, json!({ "cmd": "decide", "id": "dec-phone-1", "outcome": "approve" }));
    assert_eq!(answer["ok"], true);
    let written = decode_all(&owner.records);
    assert_eq!(written[1].tag, NewDeviceApproval::TAG);
    assert_eq!(written[1].payload_as::<NewDeviceApproval>().expect("payload").new_device, 0xd2);
    let mut all = theirs.clone();
    all.extend(owner.records.clone());
    let r = replica(&all, now + 3000);
    assert_eq!(q(&r, "decision", json!({ "id": "dec-phone-1" }))["resolved"], true);
    assert_eq!(q(&r, "home", json!({}))["needs"]["daily"], 0);
    let twice = run(&mut owner, &r, now + 4000, json!({ "cmd": "decide", "id": "dec-phone-1", "outcome": "approve" }));
    assert_eq!(twice["error"], "already_decided");

    // decide decline: a Correction that names the driver's request, with a reason; the request itself stays.
    let r = replica(&theirs, now);
    let mut other = FakeOwner::default();
    let answer = run(&mut other, &r, now, json!({ "cmd": "decide", "id": "dec-phone-1", "outcome": "decline" }));
    assert_eq!(answer["ok"], true);
    let written = decode_all(&other.records);
    assert_eq!(written[0].tag, Correction::TAG);
    let correction = written[0].payload_as::<Correction>().expect("payload");
    assert_eq!(correction.superseded().device(), DRIVER);
    assert!(!correction.reason().is_empty());
    let mut all = theirs;
    all.extend(other.records);
    let r = replica(&all, now + 1000);
    assert_eq!(q(&r, "decision", json!({ "id": "dec-phone-1" }))["resolved"], true);
    assert_eq!(q(&r, "decision", json!({ "id": "dec-profile-1" }))["resolved"], false, "the other decision still waits");
    let unknown = run(&mut FakeOwner::default(), &r, now, json!({ "cmd": "decide", "id": "dec-phone-9", "outcome": "approve" }));
    assert_eq!(unknown["error"], "not_found");
}

/// int_own_home2_003: start_find and approve_hours write their records, and the find view shows the session.
#[test]
fn int_own_home2_003_start_find_and_approve_hours() {
    let owner_dev = Device::new(DeviceRole::Owner, OWNER);
    let driver = Device::new(DeviceRole::Driver, DRIVER);
    let mine = vec![owner_dev.put(at(7, 0), None, &shift_plan())];
    let theirs = vec![driver.duty_start(at(8, 5)), driver.duty_end(at(16, 0))];
    let mut all = mine.clone();
    all.extend(theirs.clone());
    let now = at(17, 0);
    let mut owner = FakeOwner { records: mine, opened: Vec::new() };
    let mut r = replica(&all, now);

    // start_find asks the device to open the session; the session id comes back as the command's id.
    let answer = run(&mut owner, &r, now, json!({ "cmd": "start_find" }));
    assert_eq!(answer["ok"], true);
    assert_eq!(owner.opened.len(), 1);
    let session = owner.opened[0];
    assert_eq!(answer["id"].as_str(), Some(format!("{:032x}", session.as_u128()).as_str()));
    r.home2.find = Some(FindState {
        session,
        started_ms: now,
        driver: Some(FindPoint { lat_e7: 315_183_000, lon_e7: 743_490_000, accuracy_m: 10 }),
        own: Some(FindPoint { lat_e7: 315_173_000, lon_e7: 743_490_000, accuracy_m: 10 }),
    });
    let find = q(&r, "find", json!({}));
    assert_eq!(find["mode"], "live");
    assert_eq!((find["bearingDeg"].as_f64(), find["secondsLeft"].as_i64()), (Some(0.0), Some(900)));
    let (min, max) = (find["distanceMin"].as_f64().expect("min"), find["distanceMax"].as_f64().expect("max"));
    assert!(min > 80.0 && min < 100.0 && max > 120.0 && max < 140.0, "about 111 m, plus and minus the two accuracies: {min} {max}");
    let second = run(&mut FakeOwner::default(), &r, now + 1000, json!({ "cmd": "start_find" }));
    assert_eq!(second["error"], "find_open", "a running session blocks a second one");
    // The driver's phone wrote its record for the session: it is over.
    let closed = driver.put(now + 60_000, None, &FindRecord { session, fixes: vec![fix_data(now)] });
    let mut with_record = all.clone();
    with_record.push(closed);
    let mut ended = replica(&with_record, now + 90_000);
    ended.home2.find = r.home2.find;
    assert_eq!((q(&ended, "find", json!({}))["mode"].as_str(), q(&ended, "find", json!({}))["secondsLeft"].as_i64()), (Some("ended"), Some(0)));

    // approve_hours: revision 1, then revision 2 for the same period.
    let answer = run(&mut owner, &r, now, json!({ "cmd": "approve_hours", "period": "2026-12" }));
    assert_eq!((answer["ok"].as_bool(), answer["id"].as_str()), (Some(true), Some("1")));
    let written = decode_all(&owner.records);
    assert_eq!(written.last().expect("a record").tag, HoursApproved::TAG);
    let first = written.last().expect("a record").payload_as::<HoursApproved>().expect("payload");
    assert_eq!(first.revision(), 1);
    assert!(first.worked_minutes() > 0, "the day's hours are summed");
    let mut all2 = all.clone();
    all2.extend(owner.records.clone());
    let r2 = replica(&all2, now + 5000);
    assert_eq!(r2.home2.hours_approved.len(), 1);
    let answer = run(&mut owner, &r2, now + 6000, json!({ "cmd": "approve_hours", "period": "2026-12" }));
    assert_eq!(answer["id"], "2");
    let none = run(&mut FakeOwner::default(), &replica(&theirs, now), now, json!({ "cmd": "approve_hours" }));
    assert_eq!(none["error"], "no_shift_plan");
}

/// int_own_home2_004: correct_day writes the day correction, and the day view shows the corrected hours.
#[test]
fn int_own_home2_004_correct_day_writes_the_correction() {
    let owner_dev = Device::new(DeviceRole::Owner, OWNER);
    let driver = Device::new(DeviceRole::Driver, DRIVER);
    let mine = vec![owner_dev.put(at(7, 0), None, &shift_plan())];
    let theirs = vec![driver.duty_start(at(8, 5)), driver.duty_end(at(14, 0))];
    let mut all = mine.clone();
    all.extend(theirs.clone());
    let now = at(20, 0);
    let r = replica(&all, now);
    let end_of = |view: &Value| view["events"].as_array().expect("events").iter().filter(|e| e["title"]["en"] == "Duty ended").map(|e| e["time"].as_str().expect("time").to_owned()).collect::<Vec<_>>();
    assert_eq!(end_of(&q(&r, "day", json!({ "date": "2026-12-08" }))), ["2026-12-08T14:00:00+05:00"]);

    let mut owner = FakeOwner { records: mine, opened: Vec::new() };
    let no_reason = run(&mut owner, &r, now, json!({ "cmd": "correct_day", "date": "2026-12-08", "end": "18:30" }));
    assert_eq!(no_reason["error"], "missing_field:reason");
    let blank = run(&mut owner, &r, now, json!({ "cmd": "correct_day", "date": "2026-12-08", "end": "18:30", "reason": "  " }));
    assert_eq!(blank["error"], "bad_field:reason");
    assert_eq!(owner.records.len(), 1, "a refused correction writes nothing");

    let answer = run(&mut owner, &r, now, json!({ "cmd": "correct_day", "date": "2026-12-08", "end": "18:30", "reason": "forgot to stop" }));
    assert_eq!(answer["ok"], true);
    let written = decode_all(&owner.records);
    assert_eq!(written.last().expect("a record").tag, DayCorrected::TAG);
    let c = written.last().expect("a record").payload_as::<DayCorrected>().expect("payload");
    assert_eq!((c.start().unix_millis(), c.end().unix_millis()), (at(8, 5), at(18, 30)), "the start the day already showed is kept");
    assert_eq!((c.supersedes().len(), c.reason()), (2, "forgot to stop"), "it names both punches of the driver");

    let mut after = all;
    after.extend(owner.records.clone().into_iter().skip(1));
    let r = replica(&after, now + 1000);
    let day = q(&r, "day", json!({ "date": "2026-12-08" }));
    assert_eq!(end_of(&day), ["2026-12-08T18:30:00+05:00"]);
    let note = day["events"].as_array().expect("events").iter().find(|e| e["kind"] == "correction").expect("the correction is on the day");
    assert!(note["sub"].as_str().expect("sub").contains("forgot to stop") && note["sub"].as_str().expect("sub").contains("original stays"));
    assert_eq!(r.home2.punches.len(), 2, "the driver's punches are still in the replica");
}

/// int_own_home2_005: the driving flag rule raises a driving flag on the matching trip, and the home view shows the emergency and
/// the traffic notices.
#[test]
fn int_own_home2_005_driving_flag_emergency_and_traffic_on_home() {
    // The rule: 25 km/h over raises, 15 does not; a severe harsh event raises, a harsh one does not.
    let trace = vec![RecordId::new(DRIVER, Seq::new(1))];
    let event = |event| TripEvent { at: Timestamp::from_unix_millis(at(9, 0)), event, trip_records: trace.clone() };
    let found = driving_observations(
        &[
            event(DrivingEvent::Speeding { over_limit_kmh: 25, inferred_limit: false }),
            event(DrivingEvent::Speeding { over_limit_kmh: 15, inferred_limit: false }),
        ],
        DEFAULT_FLAG_MARGIN_KMH,
        IntegrityLevel::Software,
    );
    assert_eq!(found.len(), 1);

    let driver = Device::new(DeviceRole::Driver, DRIVER);
    let records = vec![
        driver.duty_start(at(8, 5)),
        driver.harsh(at(9, 0), 1, 300), // harsh braking, below the severe 0.43 g
        driver.harsh(at(9, 10), 1, 500), // severe
        driver.put(at(9, 30), None, &EmergencyEvent { kind: 0, fix: fix_data(at(9, 30)) }),
    ];
    let now = at(10, 0);
    let mut r = replica(&records, now);
    assert_eq!(r.flags.len(), 1, "only the severe event is a flag");
    let flag = &r.flags[0];
    assert_eq!(flag.records, vec![RecordId::new(DRIVER, Seq::new(3))], "it cites the severe event of the trip");

    let inbox = q(&r, "inbox", json!({}));
    let urgent = inbox["urgent"].as_array().expect("urgent");
    let kinds: Vec<&str> = urgent.iter().map(|i| i["kind"].as_str().expect("kind")).collect();
    assert!(kinds.contains(&"speeding_episode") && kinds.contains(&"emergency"), "{kinds:?}");
    let flag_view = q(&r, "flag", json!({}));
    assert_eq!((flag_view["group"].as_str(), flag_view["tier"].as_str()), (Some("driving"), Some("urgent")));

    r.home2.traffic = vec![
        TrafficNotice { id: "n-1".into(), text_en: "closure near School: the 14:00 pickup may be late".into(), text_ur: "x".into(), urgent: false, at_ms: at(9, 40), expires_ms: Some(at(12, 0)) },
        TrafficNotice { id: "n-2".into(), text_en: "an old jam".into(), text_ur: "y".into(), urgent: true, at_ms: at(5, 0), expires_ms: Some(at(6, 0)) },
    ];
    let home = q(&r, "home", json!({}));
    assert_eq!(home["emergency"]["kind"], "accident");
    assert_eq!(home["emergency"]["time"], "2026-12-08T09:30:00+05:00");
    assert_eq!(keys(&home["emergency"]), ["kind", "phone", "place", "time"]);
    assert_eq!(home["needs"]["urgent"], 2, "the driving flag and the emergency");
    let daily = q(&r, "inbox", json!({}))["daily"].clone();
    let traffic: Vec<&Value> = daily.as_array().expect("daily").iter().filter(|i| i["kind"] == "traffic").collect();
    assert_eq!(traffic.len(), 1, "the expired notice is gone");
    assert_eq!(traffic[0]["title"]["en"], "closure near School: the 14:00 pickup may be late");
}

// ---- the driver's `profile_sent` action (md-x-int-w4-profile) -------------------------------------------------------------------

/// The driver app's `DriverAction` (md-driver `fold_duty.rs`: Identity block, offset 90, version 1, CBOR array of the name, the time in
/// milliseconds and the JSON text of the fields). md-owner has no md-driver dependency, so the test writes the same bytes itself.
struct DriverActionBytes {
    what: &'static str,
    at: Timestamp,
}

md_records::record_kind!(DriverActionBytes, owner: md_records::tags::TagOwner::Identity, offset: 90, version: 1, requires_place: false,
    encode: |c: &DriverActionBytes, w: &mut md_records::cbor::Writer| {
        w.array(3)?.text(c.what)?.i64(c.at.unix_millis())?.text("{}").map(drop)
    },
    decode: |r: &mut md_records::cbor::Reader<'_>| {
        r.array(3)?;
        let what = r.text()?;
        let at = Timestamp::from_unix_millis(r.i64()?);
        r.text()?;
        Ok(DriverActionBytes { what: if what == "profile_sent" { "profile_sent" } else { "other" }, at })
    });

fn driver_action(driver: &Device, wall: i64, what: &'static str) -> Vec<u8> {
    driver.put(wall, None, &DriverActionBytes { what, at: Timestamp::from_unix_millis(wall) })
}

/// int_own_home2_006: the driver's `profile_sent` action (written before the owner has accepted) opens the profile decision; the owner's
/// accept resolves it, and the driver's later TermsAccepted (written at contract signing) does not open a second one.
#[test]
fn int_own_home2_006_profile_sent_opens_the_profile_decision() {
    let driver = Device::new(DeviceRole::Driver, DRIVER);
    let now = at(9, 0);

    // Another action of the driver does not open it.
    let r = replica(&[driver_action(&driver, at(8, 0), "odometer")], now);
    assert_eq!(q(&r, "decision", json!({ "id": "dec-profile-1" }))["resolved"], true, "an odometer action is no profile");

    // profile_sent alone: the decision is waiting, type profile, two acts.
    let theirs = vec![driver_action(&driver, at(8, 0), "profile_sent")];
    let r = replica(&theirs, now);
    let decision = q(&r, "decision", json!({ "id": "dec-profile-1" }));
    assert_eq!((decision["type"].as_str(), decision["resolved"].as_bool()), (Some("profile"), Some(false)));
    assert_eq!(decision["acts"].as_array().expect("acts").len(), 2);
    assert_eq!(q(&r, "home", json!({}))["needs"]["daily"], 1);

    // The owner accepts: resolved.
    let mut owner = FakeOwner::default();
    let answer = run(&mut owner, &r, now, json!({ "cmd": "accept_profile" }));
    assert_eq!((answer["ok"].as_bool(), answer["id"].as_str()), (Some(true), Some("dec-profile-1")));
    let mut all = theirs.clone();
    all.extend(owner.records.clone());
    let r = replica(&all, now + 1000);
    assert_eq!(q(&r, "decision", json!({ "id": "dec-profile-1" }))["resolved"], true);

    // The driver signs the contract afterwards: its TermsAccepted makes no new waiting decision.
    all.push(terms_by_driver(&driver, now + 2000));
    let r = replica(&all, now + 3000);
    assert_eq!(q(&r, "decision", json!({ "id": "dec-profile-1" }))["resolved"], true);
    assert_eq!(q(&r, "decision", json!({ "id": "dec-profile-2" }))["resolved"], true, "no second profile decision exists");
    assert_eq!(q(&r, "home", json!({}))["needs"]["daily"], 0);
}
