//! Owner unit: md-x-int-drv-duty
//! int_drv_duty_001 to int_drv_duty_005: the duty half of md-driver. A `Phone` runs a command against the replica built from its own
//! records and the feeds, writes every record the command asked for through `write_record` (the md-core builders, real P-256
//! signatures, the phone's own chain), and the views are read from the replica rebuilt from those records.

use std::sync::atomic::{AtomicU32, Ordering};

use md_attendance::duty::DutyStarted;
use md_attendance::x_record_kinds::DutyEnded;
use md_consent::x_record_kinds::ConsentEntryRecord;
use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_core::store::HouseholdStore;
use md_core::x_fuel::build_fuel_record;
use md_core::x_records::{Actor, DeviceRole};
use md_core::x_workflow::{Time, WorkflowBook, WorkflowConfig, build_errand_transition, build_template_from_parts};
use md_driver::commands::duty::{WriteEnv, is_duty_write, write_record};
use md_driver::fold_duty::{DriverAction, workflow_book};
use md_driver::{CmdResult, CommandCtx, DriverReplica, Feeds, handle, query};
use md_face::x_record_kinds::FaceCheckResult;
use md_fuel::x_record_kinds::FuelEventRecord;
use md_location::x_record_kinds::{EmergencyEvent, ParkedFix};
use md_records::cbor::{Reader, Writer};
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::testkit::FakeStore;
use md_types::ids::{DeviceId, EventId, HouseholdId};
use md_types::time::Timestamp;
use md_workflow::errands::ErrandState;
use md_workflow::x_record_kinds::{ErrandTransition, InstanceAnswer, InstanceFinished};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use serde_json::{Value, json};

const HOUSE: HouseholdId = HouseholdId::from_u128(0x40);
const DRIVER: DeviceId = DeviceId::from_u128(0xD1);
const OWNER: DeviceId = DeviceId::from_u128(0x0E);
const DAY_MS: i64 = 86_400_000;

/// The owner's profile decision records of the K-D5 driver feed: only the tag matters to the driver.
struct ProfileAccepted;
record_kind!(ProfileAccepted, owner: TagOwner::Notify, offset: 0, version: 1, requires_place: false,
    encode: |_: &ProfileAccepted, w: &mut Writer| w.array(0).map(drop),
    decode: |r: &mut Reader<'_>| { r.array(0)?; Ok(ProfileAccepted) });
struct ProfileDeclined;
record_kind!(ProfileDeclined, owner: TagOwner::Notify, offset: 1, version: 1, requires_place: false,
    encode: |_: &ProfileDeclined, w: &mut Writer| w.array(0).map(drop),
    decode: |r: &mut Reader<'_>| { r.array(0)?; Ok(ProfileDeclined) });

struct Keys {
    sk: SigningKey,
    signed: AtomicU32,
}

impl Keys {
    fn new(seed: u8) -> Self {
        Self { sk: SigningKey::from_slice(&[seed; 32]).expect("key"), signed: AtomicU32::new(0) }
    }

    fn public(&self) -> VerifyingKey {
        *self.sk.verifying_key()
    }
}

impl SecureKeyStore for Keys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(self.public().to_sec1_point(false).as_bytes().to_vec())
    }

    fn sign(&self, message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        self.signed.fetch_add(1, Ordering::SeqCst);
        let sig: Signature = self.sk.sign(message);
        Ok(sig.to_bytes().to_vec())
    }
}

/// Days since 1970-01-01 of a civil date.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// 2026-12-09 10:00 in Karachi (05:00 UTC).
fn start_ms() -> i64 {
    days(2026, 12, 9) * DAY_MS + 5 * 3_600_000
}

fn ts(ms: i64) -> Timestamp {
    Timestamp::from_unix_millis(ms)
}

fn times(ms: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: 5_000, boot_id: 1, wall: ts(ms), gnss: None, last_anchor: None }
}

fn actor(role: DeviceRole, device: DeviceId) -> Actor {
    Actor { role, device, household: HOUSE, author: AuthorId(device.as_u128()), key: KeyId(1), rule_version: 1 }
}

fn fix() -> Value {
    json!({ "lat": 31.5204, "lng": 74.3587, "accuracy": 12.0 })
}

fn photos() -> Value {
    json!({ "nic_front": "p1", "nic_back": "p2", "licence": "p3", "selfie": "p4", "photo": "p5" })
}

fn profile_command(dob: &str) -> Value {
    json!({ "cmd": "send_profile", "photos": photos(), "fields": { "nic": "3520212345671", "licence": "LHR-123", "expiry": "12 Mar 2029", "dob": dob } })
}

/// The owner's phone: it only writes the records the driver reads from the feeds.
struct Owner {
    keys: Keys,
    store: HouseholdStore<FakeStore>,
    book: WorkflowBook,
}

impl Owner {
    fn new() -> Self {
        let keys = Keys::new(2);
        let mut store = HouseholdStore::new(FakeStore::default(), HOUSE);
        store.register_device(OWNER, keys.public());
        let book = WorkflowBook::new(WorkflowConfig { zone: "Asia/Karachi".to_owned(), at: Time::midnight(), horizon_days: 1 });
        Self { keys, store, book }
    }

    fn apply(&self, bytes: Vec<u8>) -> Vec<u8> {
        self.store.apply(&bytes).expect("the owner's chain takes the record");
        bytes
    }

    fn note<R: RecordKind>(&self, kind: &R, at: i64) -> Vec<u8> {
        let (_, bytes) = build_fuel_record(&actor(DeviceRole::Owner, OWNER), &self.store, &self.keys, times(at), None, kind).expect("note");
        self.apply(bytes)
    }

    fn template(&self, at: i64) -> Vec<u8> {
        let steps = vec![(0, "Tyres look fine".to_owned()), (1, "Fuel is enough".to_owned()), (2, "Odometer".to_owned()), (5, "Dashboard photo".to_owned())];
        let bytes = build_template_from_parts(&actor(DeviceRole::Owner, OWNER), &self.store, &self.keys, times(at), &self.book, EventId::from_u128(0x7E), "Before trip", &steps, ts(at))
            .expect("template");
        self.apply(bytes)
    }

    fn errand_requested(&self, at: i64) -> Vec<u8> {
        let bytes = build_errand_transition(&actor(DeviceRole::Owner, OWNER), &self.store, &self.keys, times(at), &self.book, EventId::from_u128(0xE1), ErrandState::Requested, None, ts(at))
            .expect("errand");
        self.apply(bytes)
    }
}

/// The driver's phone.
struct Phone {
    keys: Keys,
    store: HouseholdStore<FakeStore>,
    own: Vec<Vec<u8>>,
    workflow: Vec<Vec<u8>>,
    driver_feed: Vec<Vec<u8>>,
    now: i64,
}

impl Phone {
    fn new() -> Self {
        let keys = Keys::new(1);
        let mut store = HouseholdStore::new(FakeStore::default(), HOUSE);
        store.register_device(DRIVER, keys.public());
        Self { keys, store, own: Vec::new(), workflow: Vec::new(), driver_feed: Vec::new(), now: start_ms() }
    }

    fn replica(&self) -> DriverReplica {
        let feeds = Feeds { workflow: self.workflow.clone(), driver_feed: self.driver_feed.clone(), ..Feeds::default() };
        DriverReplica::from_feeds(DRIVER, HOUSE, &self.own, &feeds, ts(self.now)).expect("the replica builds")
    }

    fn view(&self, id: &str) -> Value {
        self.view_with(id, json!({}))
    }

    fn view_with(&self, id: &str, params: Value) -> Value {
        query(id, &params, &self.replica()).expect("a known view")
    }

    /// Runs one command: a minute passes, the command answers from the replica, and its writes become records of the phone's chain.
    fn run(&mut self, command: Value) -> (CmdResult, Vec<Value>) {
        self.now += 60_000;
        let replica = self.replica();
        let mut ctx = CommandCtx { now_ms: self.now, writes: Vec::new() };
        let name = command["cmd"].as_str().expect("cmd").to_owned();
        let result = handle(&name, &command, &replica, &mut ctx).expect("a known command");
        if result.ok {
            self.write(&ctx.writes);
        } else {
            assert!(ctx.writes.is_empty(), "a refused command writes nothing: {name}");
        }
        (result, ctx.writes)
    }

    fn write(&mut self, writes: &[Value]) {
        let envs: Vec<Envelope> = self.own.iter().chain(&self.workflow).map(|b| Envelope::decode(b).expect("record")).collect();
        let refs: Vec<&Envelope> = envs.iter().collect();
        let book = workflow_book(DRIVER, self.now, &refs);
        let actor = actor(DeviceRole::Driver, DRIVER);
        let env = WriteEnv { actor: &actor, store: &self.store, keys: &self.keys, times: times(self.now), fix: None, book: &book };
        for w in writes {
            assert!(is_duty_write(w["kind"].as_str().expect("kind")), "{w}");
            self.own.extend(write_record(w, &env).unwrap_or_else(|e| panic!("write {w}: {e}")));
        }
    }

    fn ok(&mut self, command: Value) -> Vec<Value> {
        let (result, writes) = self.run(command.clone());
        assert!(result.ok, "{command} refused: {:?}", result.error);
        writes
    }

    fn refused(&mut self, command: Value) -> String {
        let (result, _) = self.run(command.clone());
        assert!(!result.ok, "{command} was accepted");
        result.error.expect("a refusal names its reason")
    }

    fn own_envs(&self) -> Vec<Envelope> {
        self.own.iter().map(|b| Envelope::decode(b).expect("record")).collect()
    }

    fn count<R: RecordKind>(&self) -> usize {
        self.own_envs().iter().filter(|e| e.tag == R::TAG).count()
    }

    /// Joins, sends the profile, gets accepted, consents, signs and starts duty: the state most pages need.
    fn paired_and_on_duty(&mut self, owner: &Owner) {
        self.ok(profile_command("14 Mar 1990"));
        self.driver_feed.push(owner.note(&ProfileAccepted, self.now + 1_000));
        self.now += 5_000;
        self.ok(json!({ "cmd": "consent_decide", "purposes": ["location", "photos", "pay"] }));
        self.ok(json!({ "cmd": "contract_sign" }));
        self.ok(json!({ "cmd": "duty_start", "fix": fix() }));
    }
}

/// int_drv_duty_001: send_profile with a birth date writes the profile record and the status view shows waiting; the owner's decision
/// record turns it to accepted; a missing photo is refused and writes nothing.
#[test]
fn int_drv_duty_001_send_profile_makes_the_profile_record_and_status_waits() {
    let mut phone = Phone::new();
    assert_eq!(phone.view("status")["state"], Value::Null);
    assert_eq!(phone.view("profile")["tiles"]["licence"], "empty");
    assert_eq!(phone.view("join"), json!({ "triesLeft": null, "pendingCode": null, "demo": [] }));

    let mut incomplete = profile_command("14 Mar 1990");
    incomplete["photos"]["selfie"] = Value::Null;
    assert_eq!(phone.refused(incomplete), "missing");
    assert!(phone.own.is_empty());

    let writes = phone.ok(profile_command("14 Mar 1990"));
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0]["kind"], "profile_sent");
    assert_eq!(phone.count::<DriverAction>(), 1, "the profile record is on the chain");
    assert_eq!(phone.view("status"), json!({ "state": "waiting", "queued": false, "owner": null }));
    let profile = phone.view("profile");
    assert_eq!(profile["fields"], json!({ "nic": "3520212345671", "licence": "LHR-123", "expiry": "12 Mar 2029", "dob": "14 Mar 1990" }));
    assert_eq!(profile["tiles"], json!({ "nic_front": "taken", "nic_back": "taken", "licence": "taken", "selfie": "taken", "photo": "taken" }));
    assert_eq!(profile["declined"], false);
    assert_eq!(phone.view("duty")["neutral"], true, "duty stays neutral until the owner accepts");

    let owner = Owner::new();
    phone.driver_feed.push(owner.note(&ProfileAccepted, phone.now + 1_000));
    phone.now += 5_000;
    assert_eq!(phone.view("status")["state"], "accepted");
    // A decision older than the profile does not count: a profile sent again waits again.
    phone.ok(profile_command("14 Mar 1990"));
    assert_eq!(phone.view("status")["state"], "waiting");
    phone.driver_feed.push(owner.note(&ProfileDeclined, phone.now + 1_000));
    phone.now += 5_000;
    assert_eq!(phone.view("status")["state"], "declined");
    assert_eq!(phone.view("profile")["declined"], true);
    assert_eq!(phone.view("profile")["fields"]["nic"], "3520212345671", "a declined profile keeps what was typed");
}

/// int_drv_duty_002: a driver under 18 is refused with the reason (PRV-025) and nothing is written; exactly 18 is admitted; a birth date
/// that is not a date is refused; the birth date stays optional.
#[test]
fn int_drv_duty_002_under_age_is_refused_and_writes_nothing() {
    let mut phone = Phone::new();
    // The clock is 2026-12-09: born 10 Dec 2008 is 17 years and 364 days old.
    assert_eq!(phone.refused(profile_command("10 Dec 2008")), "under_age");
    assert_eq!(phone.refused(profile_command("2015-01-01")), "under_age");
    assert_eq!(phone.refused(profile_command("5 Jan 2040")), "bad_dob");
    assert_eq!(phone.refused(profile_command("31 Feb 1990")), "bad_dob");
    assert_eq!(phone.refused(profile_command("sometime")), "bad_dob");
    assert!(phone.own.is_empty(), "nothing was written");
    assert_eq!(phone.keys.signed.load(Ordering::SeqCst), 0, "nothing was signed");
    assert_eq!(phone.view("status")["state"], Value::Null);

    phone.ok(profile_command("9 Dec 2008"));
    assert_eq!(phone.view("status")["state"], "waiting");
    let mut no_dob = profile_command("");
    no_dob["fields"].as_object_mut().expect("fields").remove("dob");
    phone.ok(no_dob);
    assert_eq!(phone.count::<DriverAction>(), 2);
}

/// int_drv_duty_003: consent_decide with a subset of purposes writes only those; contract_sign writes the contract and the terms;
/// duty_start then duty_end write the duty records and the duty view follows.
#[test]
fn int_drv_duty_003_consent_subset_then_duty_start_and_end() {
    let owner = Owner::new();
    let mut phone = Phone::new();
    assert_eq!(phone.refused(json!({ "cmd": "duty_start" })), "not_paired");
    phone.ok(profile_command("14 Mar 1990"));
    phone.driver_feed.push(owner.note(&ProfileAccepted, phone.now + 1_000));
    phone.now += 5_000;
    assert_eq!(phone.view("duty")["status"], "consentNeeded");
    assert_eq!(phone.refused(json!({ "cmd": "duty_start", "fix": fix() })), "consent_needed");

    let writes = phone.ok(json!({ "cmd": "consent_decide", "purposes": ["location"] }));
    let purposes: Vec<&str> = writes.iter().map(|w| w["purpose"].as_str().expect("purpose")).collect();
    assert_eq!(purposes, ["location", "monitoring"], "only the switched-on purpose is written");
    let entries: Vec<u8> = phone.own_envs().iter().filter(|e| e.tag == ConsentEntryRecord::TAG).map(|e| e.payload_as::<ConsentEntryRecord>().expect("entry").purpose).collect();
    assert_eq!(entries, [0, 6], "location and monitoring, no camera, no notifications");
    let consent = phone.view("consent");
    assert_eq!(consent["purposes"], json!([{ "id": "location", "on": true }, { "id": "photos", "on": false }, { "id": "pay", "on": false }]));
    assert_eq!(consent["contractSigned"], false);
    assert_eq!(consent["needFace"], false);
    assert_eq!(consent["contract"]["clauses"].as_array().map(Vec::len), Some(5));
    // The same switch again writes nothing new.
    assert!(phone.ok(json!({ "cmd": "consent_decide", "purposes": ["location"] })).is_empty());
    assert_eq!(phone.refused(json!({ "cmd": "consent_decide", "purposes": ["location", "voice"] })), "bad_purpose");
    // Consent alone is not enough: the contract and the terms come first (PRV-024).
    assert_eq!(phone.refused(json!({ "cmd": "duty_start", "fix": fix() })), "consent_needed");

    assert_eq!(phone.ok(json!({ "cmd": "contract_sign" })).len(), 1);
    assert_eq!(phone.view("consent")["contractSigned"], true);
    assert!(phone.ok(json!({ "cmd": "contract_sign" })).is_empty(), "signing twice writes nothing");
    assert_eq!(phone.view("duty")["status"], "off");

    phone.ok(json!({ "cmd": "duty_start", "fix": fix() }));
    assert_eq!(phone.count::<DutyStarted>(), 1);
    let duty = phone.view("duty");
    assert_eq!((duty["status"].as_str(), duty["neutral"].clone()), (Some("on"), json!(false)));
    assert!(duty["since"].as_str().is_some_and(|s| s.starts_with("2026-12-09T10:")), "{duty}");
    assert_eq!(duty["tasks"][0]["kind"], "capture", "the start odometer reading is asked for");
    assert!(phone.ok(json!({ "cmd": "duty_start", "fix": fix() })).is_empty(), "a second start while on duty writes nothing");

    phone.now += 3 * 3_600_000;
    phone.ok(json!({ "cmd": "duty_end", "fix": fix() }));
    assert_eq!(phone.count::<DutyEnded>(), 1);
    let duty = phone.view("duty");
    assert_eq!(duty["status"], "off");
    assert_eq!(duty["since"], Value::Null);
    assert_eq!(duty["today"]["min"], 3 * 60 + 2, "the minutes between the start tap and the end tap");
    assert!(phone.ok(json!({ "cmd": "duty_end" })).is_empty(), "ending an ended duty writes nothing");

    // The permission answer is the phone's own, no record.
    let before = phone.own.len();
    phone.ok(json!({ "cmd": "permission_answer", "which": "location", "allowed": true }));
    assert_eq!(phone.refused(json!({ "cmd": "permission_answer", "which": "camera", "allowed": true })), "bad_which");
    assert_eq!(phone.own.len(), before);
}

/// int_drv_duty_004: trip_answer, errand_step, fuel_record, odometer_record and checklist_finish each write their record through the
/// md-core builder and the matching view shows it.
#[test]
fn int_drv_duty_004_trip_errand_fuel_odometer_and_checklist_are_written_and_shown() {
    let owner = Owner::new();
    let mut phone = Phone::new();
    phone.workflow.push(owner.template(start_ms() - 3_600_000));
    phone.workflow.push(owner.errand_requested(start_ms() - 1_000));
    phone.paired_and_on_duty(&owner);

    // errand: the owner's request, then the driver's moves, each checked by the replay rule
    let errand = phone.view("errand");
    let errand_id = errand["id"].as_str().expect("the owner's errand").to_owned();
    assert_eq!(errand["state"], "requested");
    assert_eq!(phone.view("duty")["tasks"].as_array().expect("tasks").iter().filter(|t| t["kind"] == "errand").count(), 1);
    assert_eq!(phone.refused(json!({ "cmd": "errand_step", "id": errand_id, "to": "done" })), "bad_transition");
    assert_eq!(phone.refused(json!({ "cmd": "errand_step", "id": errand_id, "to": "abandoned" })), "bad_reason");
    assert_eq!(phone.refused(json!({ "cmd": "errand_step", "id": "nope", "to": "accepted" })), "not_found");
    for to in ["accepted", "en_route", "at_place", "waiting", "done"] {
        phone.ok(json!({ "cmd": "errand_step", "id": errand_id, "to": to }));
        assert_eq!(phone.view_with("errand", json!({ "id": errand_id }))["state"], to);
    }
    assert_eq!(phone.count::<ErrandTransition>(), 5);
    assert_eq!(phone.view("errand")["id"], Value::Null, "a finished errand is no longer the current one");
    assert_eq!(phone.view_with("errand", json!({ "id": errand_id }))["steps"].as_array().map(Vec::len), Some(6));

    // trip: answer, place, parking photo
    phone.ok(json!({ "cmd": "trip_answer", "id": "tr-1", "answer": "start" }));
    assert_eq!(phone.view("trip")["state"], "running");
    assert_eq!(phone.refused(json!({ "cmd": "parking_photo", "tripId": "tr-9", "photoId": "ph1" })), "not_found");
    assert_eq!(phone.refused(json!({ "cmd": "parking_photo", "tripId": "tr-1" })), "photo_missing");
    phone.ok(json!({ "cmd": "place_add", "tripId": "tr-1", "name": "School gate", "lat": 31.51, "lng": 74.34 }));
    phone.ok(json!({ "cmd": "parking_photo", "tripId": "tr-1", "photoId": "ph1", "fix": fix() }));
    assert_eq!(phone.count::<ParkedFix>(), 1);
    let trip = phone.view("trip");
    assert_eq!((trip["state"].as_str(), trip["parked"].clone(), trip["placeSaved"].as_str()), (Some("arrived"), json!({ "photo": true }), Some("pending")));

    // odometer and fuel
    assert_eq!(phone.view_with("fuel", json!({ "mode": "odometer" }))["when"], "start");
    assert_eq!(phone.refused(json!({ "cmd": "odometer_record", "when": "start", "km": 41_200 })), "photo_missing");
    phone.ok(json!({ "cmd": "odometer_record", "when": "start", "km": 41_200, "photoId": "odo1" }));
    assert!(phone.view("duty")["tasks"].as_array().expect("tasks").iter().all(|t| t["kind"] != "capture"), "the odometer task is done");
    assert_eq!(phone.view("fuel")["lastOdometerKm"], 41_200);
    let fill = json!({
        "cmd": "fuel_record", "shots": { "pump": "pu1", "odometer": "od2", "receipt": "re1" },
        "figures": { "litres": 20.5, "price": 270.0, "amount": null, "odometerKm": 41_260 }, "full": true,
    });
    let mut no_receipt = fill.clone();
    no_receipt["shots"]["receipt"] = Value::Null;
    assert_eq!(phone.refused(no_receipt), "photo_missing");
    phone.ok(fill.clone());
    assert_eq!(phone.refused(fill.clone()), "duplicate");
    let mut confirmed = fill.clone();
    confirmed["confirmDuplicate"] = json!(true);
    phone.ok(confirmed);
    let fills: Vec<FuelEventRecord> = phone.own_envs().iter().filter(|e| e.tag == FuelEventRecord::TAG).map(|e| e.payload_as().expect("fuel")).collect();
    assert_eq!(fills.len(), 2);
    assert_eq!((fills[0].millilitres, fills[0].amount.minor(), fills[0].odometer_km, fills[0].full), (20_500, 553_500, 41_260, true));
    assert_eq!(phone.view("fuel")["lastOdometerKm"], 41_260);

    // checklist: today's instance of the owner's template
    let list = phone.view("checklist");
    let list_id = list["id"].as_str().expect("today's checklist").to_owned();
    assert_eq!((list["title"]["en"].as_str(), list["state"].as_str(), list["steps"].as_array().map(Vec::len)), (Some("Before trip"), Some("in_progress"), Some(4)));
    assert_eq!(phone.view("duty")["tasks"].as_array().expect("tasks").iter().filter(|t| t["kind"] == "checklist").count(), 1);
    phone.ok(json!({ "cmd": "checklist_answer", "id": list_id, "stepId": "s1", "answer": true }));
    phone.ok(json!({ "cmd": "checklist_answer", "id": list_id, "stepId": "s2", "answer": "yes" }));
    phone.ok(json!({ "cmd": "checklist_answer", "id": list_id, "stepId": "s3", "answer": 41_260 }));
    assert_eq!(phone.refused(json!({ "cmd": "checklist_answer", "id": list_id, "stepId": "s9", "answer": true })), "not_found");
    // Finishing with the photo step open is allowed and shows the gap (WF-23).
    phone.ok(json!({ "cmd": "checklist_finish", "id": list_id }));
    assert_eq!(phone.count::<InstanceAnswer>(), 3);
    assert_eq!(phone.count::<InstanceFinished>(), 1);
    let list = phone.view_with("checklist", json!({ "id": list_id }));
    assert_eq!(list["state"], "done_with_gaps");
    assert_eq!(list["steps"][0]["answer"], true);
    assert_eq!(list["steps"][1]["answer"], "yes");
    assert_eq!(list["steps"][2]["answer"], 41_260);
    assert_eq!(list["steps"][3]["answer"], Value::Null);
    assert_eq!(phone.refused(json!({ "cmd": "checklist_answer", "id": list_id, "stepId": "s4", "answer": true, "photoId": "dash" })), "not_found");
    assert!(phone.ok(json!({ "cmd": "checklist_finish", "id": list_id })).is_empty(), "finishing twice writes nothing");
}

/// int_drv_duty_005: emergency and face_check write their records; an unknown command still errors; `join` (the host's) still answers not_built; an unbuilt replica answers notBuilt.
#[test]
fn int_drv_duty_005_emergency_and_face_check_are_written_and_unknown_commands_error() {
    let owner = Owner::new();
    let mut phone = Phone::new();
    phone.ok(profile_command("14 Mar 1990"));
    phone.driver_feed.push(owner.note(&ProfileAccepted, phone.now + 1_000));
    phone.now += 5_000;
    phone.ok(json!({ "cmd": "consent_decide", "purposes": ["location", "photos", "pay"] }));
    phone.ok(json!({ "cmd": "contract_sign" }));

    assert_eq!(phone.refused(json!({ "cmd": "emergency", "kind": "accident", "fix": fix() })), "not_on_duty");
    phone.ok(json!({ "cmd": "duty_start", "fix": fix() }));
    assert_eq!(phone.refused(json!({ "cmd": "emergency", "kind": "fire", "fix": fix() })), "bad_kind");
    phone.ok(json!({ "cmd": "emergency", "kind": "breakdown", "fix": fix() }));
    let event: EmergencyEvent = phone.own_envs().iter().find(|e| e.tag == EmergencyEvent::TAG).expect("the emergency record").payload_as().expect("decodes");
    assert_eq!((event.kind, event.fix.lat_e7, event.fix.lon_e7), (1, 315_204_000, 743_587_000));

    assert_eq!(phone.view("face-check")["state"], Value::Null);
    assert_eq!(phone.refused(json!({ "cmd": "face_check", "moves": ["left"], "frames": [] })), "bad_capture");
    phone.ok(json!({ "cmd": "face_check", "moves": ["left", "blink"], "frames": ["f1", "f2"], "ref": "selfie-ref" }));
    assert_eq!(phone.count::<FaceCheckResult>(), 1);
    let face = phone.view("face-check");
    assert_eq!((face["state"].as_str(), face["attemptsLeft"].clone()), (Some("passed"), json!(3)));

    // enrolment checks the shape of the code and the number of captures, and writes no record
    let before = phone.own.len();
    assert_eq!(phone.refused(json!({ "cmd": "face_enrol", "code": "12", "frames": ["a", "b", "c"] })), "bad_code");
    assert_eq!(phone.refused(json!({ "cmd": "face_enrol", "code": "4821", "frames": ["a"] })), "bad_capture");
    phone.ok(json!({ "cmd": "face_enrol", "code": "4821", "frames": ["a", "b", "c"] }));
    assert_eq!(phone.own.len(), before);

    // unknown names still answer None (the host says unknown command); `join` still says not_built
    let replica = phone.replica();
    let mut ctx = CommandCtx { now_ms: phone.now, writes: Vec::new() };
    assert_eq!(handle("sign_up", &json!({}), &replica, &mut ctx), None);
    assert_eq!(handle("duty_stop", &json!({}), &replica, &mut ctx), None);
    assert_eq!(handle("join", &json!({}), &replica, &mut ctx).map(|a| a.error), Some(Some("not_built".to_owned())), "join is the host's");
    assert!(handle("notice_seen", &json!({}), &replica, &mut ctx).is_some(), "the money half answers its own names");
    assert_eq!(query("nope", &json!({}), &replica), None);
    let unbuilt = DriverReplica::default();
    assert_eq!(query("duty", &json!({}), &unbuilt), Some(json!({ "notBuilt": true })));
    assert_eq!(handle("duty_start", &json!({}), &unbuilt, &mut ctx).map(|a| a.error), Some(Some("not_built".to_owned())));
    assert!(ctx.writes.is_empty());

    // a write the md-core builders refuse is an error, not a record: duty start before consent on a fresh chain
    let fresh = Phone::new();
    let book = workflow_book(DRIVER, fresh.now, &[]);
    let a = actor(DeviceRole::Driver, DRIVER);
    let env = WriteEnv { actor: &a, store: &fresh.store, keys: &fresh.keys, times: times(fresh.now), fix: None, book: &book };
    assert!(write_record(&json!({ "kind": "duty_started", "at": fresh.now, "fix": fix() }), &env).is_err());
    assert!(write_record(&json!({ "kind": "duty_started", "at": fresh.now }), &env).is_err(), "no fix at all");
    assert!(write_record(&json!({ "kind": "teleport", "at": fresh.now }), &env).is_err());
}
