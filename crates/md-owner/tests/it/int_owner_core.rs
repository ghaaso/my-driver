//! Owner unit: md-x-int-owner-core. Tests int_owner_core_001 to 005 are written here by that unit.
//!
//! The records are made by md-core's own writers where they are public (`build_duty_started`, `plain_transaction` and
//! `build_post_transaction`) and by a small chain helper for the kinds md-core only writes through a registered key
//! (`DutyEnded`, `ShiftPlanPublished`, `FlagClosed`). The key store signs with a dummy signature: a `Replica` trusts the signatures
//! the log already checked, and md-owner has no P-256 dependency to check them with.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use jiff::civil::{Weekday, date};
use md_attendance::duty::{DutyKind, DutyRecord};
use md_attendance::geofence::Fix as DutyFix;
use md_attendance::rules::{MinuteOfDay, RuleSet, Segment, WeekMask, ZoneId};
use md_attendance::x_record_kinds::{DutyEnded, ShiftPlanPublished};
use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_core::store::HouseholdStore;
use md_core::x_pay::{build_post_transaction, driver_ref, plain_transaction};
use md_core::x_records::{Actor, DeviceRole, build_duty_started, duty_started_kind};
use md_flags::engine::{FlagKind, IntegrityLevel};
use md_ledger::book::deduction_id;
use md_owner::commands::home::{parse_flag_closed, parse_pay_transaction};
use md_owner::replica::flag_page_id;
use md_owner::{CommandCtx, Replica, handle, query};
use md_records::chain::GENESIS;
use md_records::envelope::{AuthorId, Envelope, Fix, KeyId, TimeFields};
use md_records::kind::RecordKind;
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

fn duty_fix(at_ms: i64, mock: bool) -> DutyFix {
    DutyFix { at: Timestamp::from_unix_millis(at_ms), pos: lahore(), accuracy: Some(Metres::new(12)), is_mock: mock, bssid: None }
}

impl Device {
    fn new(role: DeviceRole, device: DeviceId) -> Self {
        let actor = Actor { role, device, household: HOUSEHOLD, author: AuthorId(device.as_u128()), key: KeyId(1), rule_version: 1 };
        Self { store: HouseholdStore::new(Mem::default(), HOUSEHOLD), actor }
    }

    /// Keeps `bytes` (a record this device just built) in its log and returns them.
    fn keep(&self, bytes: Vec<u8>) -> Vec<u8> {
        let env = Envelope::decode(&bytes).expect("decode what was just built");
        self.store.store().append(env.id, &bytes).expect("append");
        bytes
    }

    /// The next record of this device's chain, signed with the dummy key (what md-core's private `build` does).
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

    /// Driver: a duty start through md-core's writer.
    fn duty_start(&self, at_ms: i64, mock: bool) -> Vec<u8> {
        let kind = duty_started_kind(Timestamp::from_unix_millis(at_ms), lahore(), Some(Metres::new(12)), mock, None, None).expect("duty kind");
        let bytes = build_duty_started(&self.actor, &self.store, &DummyKeys, times(at_ms), &kind).expect("build_duty_started");
        self.keep(bytes)
    }

    fn duty_end(&self, at_ms: i64) -> Vec<u8> {
        let ended = DutyEnded { record: DutyRecord { kind: DutyKind::Stop, at: Timestamp::from_unix_millis(at_ms), fix: duty_fix(at_ms, false) } };
        self.put(at_ms, Some(Fix { position: lahore(), accuracy: Metres::new(12) }), &ended)
    }

    /// Owner: a pay-book transaction through md-core's writer (the book's own checks run: balanced, noted, no overdraft).
    fn pay(&self, wall_ms: i64, id: EventId, entries: &[(u8, u8, i64)], note: &str) -> Vec<u8> {
        let who = driver_ref(DRIVER);
        let tx = plain_transaction(&self.actor, who, id, Timestamp::from_unix_millis(wall_ms), entries, note).expect("plain_transaction");
        let bytes = build_post_transaction(&self.actor, &self.store, &DummyKeys, times(wall_ms), who, &tx).expect("build_post_transaction");
        self.keep(bytes)
    }
}

/// 2026-12-08 (a Tuesday) at `hh:mm` local time, as Unix milliseconds.
fn at(hh: u32, mm: u32) -> i64 {
    format!("2026-12-08T{hh:02}:{mm:02}:00+05:00").parse::<jiff::Timestamp>().expect("timestamp").as_millisecond()
}

/// Monday to Saturday, 08:00 to 16:00, valid from 1 December: the default grace is 10 minutes.
fn shift_plan() -> ShiftPlanPublished {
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

fn sorted_keys(v: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = v.as_object().expect("an object").keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

/// The day of a household whose driver started duty with a mock location at 08:05, as the scenario `flag-day.json` does.
fn mock_day() -> (Vec<Vec<u8>>, i64) {
    let driver = Device::new(DeviceRole::Driver, DRIVER);
    (vec![driver.duty_start(at(8, 5), true)], at(9, 0))
}

// ---- the tests ----------------------------------------------------------------------------------------------------------------

/// int_owner_core_001: records written by md-core's driver writers, applied to a `Replica`, give the home and setup views in the
/// stand-in shape (stand-in.js:20-98).
#[test]
fn int_owner_core_001_records_give_home_and_setup_in_stand_in_shape() {
    let owner = Device::new(DeviceRole::Owner, OWNER);
    let driver = Device::new(DeviceRole::Driver, DRIVER);
    let records = vec![owner.put(at(7, 0), None, &shift_plan()), driver.duty_start(at(8, 25), false)];
    let now = at(9, 0);
    let r = replica(&records, now);

    let home = q(&r, "home", json!({}));
    assert_eq!(sorted_keys(&home), ["driver", "emergency", "mode", "money", "needs", "offline", "setup", "stage", "today"]);
    assert_eq!(home["mode"], "day");
    assert_eq!(home["stage"], "live");
    // The shift began at 08:00 with 10 minutes of grace; he started at 08:25. On duty, but no record says if the car moves.
    assert_eq!(sorted_keys(&home["today"]), ["lastSyncMin", "lateMin", "neutral", "place", "state", "verdict"]);
    assert_eq!(home["today"]["state"], "unknown");
    assert_eq!(home["today"]["verdict"], "late");
    assert_eq!(home["today"]["lateMin"], 25);
    assert_eq!(home["today"]["lastSyncMin"], 35);
    assert_eq!(home["today"]["neutral"], false);
    assert_eq!(home["needs"], json!({ "urgent": 0, "daily": 0, "record": 0, "top": null }));
    assert_eq!(home["driver"], json!({ "name": null, "joined": true, "whatsapp": false, "phone": null }));
    assert_eq!(home["money"], json!({ "waiting": 0, "worst": "none", "payday": null }));
    assert_eq!(home["emergency"], Value::Null);
    assert_eq!(home["setup"], q(&r, "setup", json!({})), "home carries the setup object, always");

    let setup = q(&r, "setup", json!({}));
    assert_eq!(sorted_keys(&setup), ["done", "steps", "total"]);
    let steps = setup["steps"].as_array().expect("steps");
    let ids: Vec<&str> = steps.iter().map(|s| s["id"].as_str().expect("id")).collect();
    assert_eq!(ids, ["signup", "invite", "profile", "contract", "places", "shifts", "vehicle", "pay", "face"]);
    let states: Vec<&str> = steps.iter().map(|s| s["state"].as_str().expect("state")).collect();
    assert_eq!(states, ["done", "done", "done", "available", "available", "done", "available", "available", "blocked"]);
    for s in steps {
        assert_eq!(sorted_keys(s).iter().filter(|k| **k != "notNeeded").count(), 6, "step {s}");
        assert!(s["title"]["en"].is_string() && s["title"]["ur"].is_string() && s["sub"]["en"].is_string());
        assert!(s["page"].is_string() && s["params"].is_object());
    }
    assert_eq!(steps[8]["notNeeded"], true);
    assert_eq!((setup["done"].as_i64(), setup["total"].as_i64()), (Some(4), Some(8)), "the face step is not counted");

    // Before the driver joins: setup mode, the invite step open, nothing on today's line.
    let alone = replica(&[owner.put(at(7, 1), None, &shift_plan())], now);
    let home = q(&alone, "home", json!({}));
    assert_eq!(home["mode"], "setup");
    assert_eq!(home["driver"]["joined"], false);
    assert_eq!(home["today"], json!({ "state": null, "place": null, "verdict": null, "lateMin": null, "lastSyncMin": null, "neutral": true }));
    assert_eq!(q(&alone, "setup", json!({}))["steps"][1]["state"], "available");
    assert_eq!(q(&alone, "setup", json!({}))["steps"][2]["state"], "blocked");

    // A day that ended: the duty is off.
    let ended = replica(&[records[1].clone(), driver.duty_end(at(8, 40))], at(9, 0));
    assert_eq!(q(&ended, "home", json!({}))["today"]["state"], "off");

    // A replica that was never built answers notBuilt, as the skeleton's tests expect.
    for view in ["home", "setup", "inbox", "flag", "evidence"] {
        assert_eq!(md_owner::query(view, &json!({}), &Replica::default()), Some(json!({ "notBuilt": true })), "view {view}");
    }
}

/// int_owner_core_002: the scenario of `flag-day.json` raises one flag, of the kind its header names, and the inbox lists it.
#[test]
fn int_owner_core_002_flag_day_scenario_raises_one_flag_listed_in_the_inbox() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ops/vm-test/scenarios/flag-day.json");
    let scenario: Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("read flag-day.json")).expect("flag-day.json is JSON");
    let flag_kind = scenario["flag_kind"].as_str().expect("the header names flag_kind (K7)");
    let steps = scenario["steps"].as_array().expect("steps");
    let writes: Vec<&Value> = steps.iter().filter(|s| s.get("write").is_some()).collect();
    assert_eq!(writes.len(), 1, "one driver write");
    assert_eq!(writes[0]["write"], "write_duty_started");

    // Play it as the simulator would: the arguments are write_duty_started's, the time is relative to the run's start.
    let args = &writes[0]["args"];
    let run_start = at(8, 0);
    let minutes: i64 = args["at"].as_str().and_then(|s| s.strip_prefix('+')).and_then(|s| s.strip_suffix('m')).and_then(|s| s.parse().ok()).expect("at is +<n>m");
    let driver = Device::new(DeviceRole::Driver, DRIVER);
    let kind = duty_started_kind(
        Timestamp::from_unix_millis(run_start + minutes * 60_000),
        LatLon::new(
            Latitude::from_e7(i32::try_from(args["position"]["lat_e7"].as_i64().expect("lat_e7")).expect("i32")).expect("lat"),
            Longitude::from_e7(i32::try_from(args["position"]["lon_e7"].as_i64().expect("lon_e7")).expect("i32")).expect("lon"),
        ),
        args["accuracy_m"].as_u64().map(|m| Metres::new(u32::try_from(m).expect("u32"))),
        args["is_mock"].as_bool().expect("is_mock"),
        None,
        None,
    )
    .expect("duty kind");
    let at_ms = run_start + minutes * 60_000;
    let bytes = driver.keep(build_duty_started(&driver.actor, &driver.store, &DummyKeys, times(at_ms), &kind).expect("build_duty_started"));

    let r = replica(&[bytes], at(9, 0));
    assert_eq!(r.flags.len(), 1, "one flag");
    assert_eq!(r.pending_raises.len(), 1, "it is waiting to be written as a FlagRaised record");
    assert_eq!(r.pending_raises[0].kind, FlagKind::MockLocation);
    assert_eq!(r.pending_raises[0].flag, r.flags[0].id);

    let inbox = q(&r, "inbox", json!({}));
    assert_eq!(sorted_keys(&inbox), ["daily", "record", "urgent"]);
    let all: Vec<&Value> = ["urgent", "daily", "record"].iter().flat_map(|t| inbox[*t].as_array().expect("list").iter()).collect();
    assert_eq!(all.len(), 1, "the inbox lists exactly that flag");
    let item = all[0];
    assert_eq!(item["kind"], flag_kind, "the kind named in flag-day.json's header");
    assert_eq!(item["id"], flag_page_id(r.flags[0].id));
    assert_eq!(item["status"], "open");
    assert_eq!(item["tier"], "daily");
    assert_eq!(inbox["daily"][0]["id"], item["id"]);
    assert_eq!(item["go"], json!(["flag", { "id": item["id"] }]));
    assert!(item["title"]["en"].is_string() && item["title"]["ur"].is_string());
    assert!(item["time"].as_str().expect("time").ends_with("+05:00"));

    let home = q(&r, "home", json!({}));
    assert_eq!(home["needs"]["daily"], 1);
    assert_eq!(home["needs"]["top"]["kind"], flag_kind);
    assert_eq!(home["needs"]["top"]["id"], item["id"]);
}

/// int_owner_core_003: the flag and evidence views return the flag's evidence in the stand-in shape; an unknown flag id answers a
/// not-found value (JSON `null`, which the pages show as their unavailable page).
#[test]
fn int_owner_core_003_flag_and_evidence_views_and_unknown_flag() {
    let (records, now) = mock_day();
    let r = replica(&records, now);
    let id = flag_page_id(r.flags[0].id);

    let flag = q(&r, "flag", json!({ "id": id }));
    assert_eq!(sorted_keys(&flag), ["amount", "eligible", "grade", "group", "id", "kind", "level", "rule", "status", "tier", "time", "title"]);
    assert_eq!(flag["id"], id);
    assert_eq!(flag["kind"], "mock_location");
    assert_eq!(flag["group"], "integrity");
    assert_eq!(flag["grade"], "soft", "a mock fix is soft below L-hardware");
    assert_eq!(flag["level"], "L-software");
    assert_eq!(flag["status"], "open");
    assert_eq!(flag["tier"], "daily");
    assert_eq!(flag["amount"], Value::Null, "no rule proposes an amount");
    assert_eq!(flag["eligible"], false);
    assert_eq!(flag["time"], "2026-12-08T08:05:00+05:00");
    assert!(flag["title"]["en"].is_string() && flag["rule"]["ur"].is_string());
    assert_eq!(q(&r, "flag", json!({ "flagId": id })), flag, "the evidence page names it flagId");
    assert_eq!(q(&r, "flag", json!({})), flag, "no id names the first open flag");

    let evidence = q(&r, "evidence", json!({ "flagId": id }));
    assert_eq!(sorted_keys(&evidence), ["explanation", "flagId", "photos", "proofs", "readings", "records"]);
    assert_eq!(evidence["flagId"], id);
    let lines = evidence["records"].as_array().expect("records");
    assert_eq!(lines.len(), 2, "the flag itself and the duty start it cites");
    for rec in lines {
        assert_eq!(sorted_keys(rec), ["label", "time", "value"]);
    }
    assert!(lines[0]["label"]["en"].as_str().expect("label").starts_with("Flag raised"));
    assert_eq!(lines[1]["label"]["en"], "Duty started");
    assert_eq!(lines[1]["time"], "2026-12-08T08:05:00+05:00");
    let value = lines[1]["value"].as_str().expect("value");
    assert!(value.contains("31.51730, 74.34900") && value.contains("mock location"), "{value}");
    assert_eq!(evidence["proofs"], json!({ "integrity": "L-software", "witnessed": false, "chainOk": true }));
    assert_eq!(evidence["photos"], json!([]));
    assert_eq!(evidence["readings"], json!([]));
    assert!(evidence["explanation"]["en"].as_str().expect("en").contains("does not decide"));

    // The same duty start on a device with a hardware key is a hard flag, urgent, with witnessed proof.
    let hard = Replica::from_records_at_level(OWNER, HOUSEHOLD, &records, Timestamp::from_unix_millis(now), IntegrityLevel::Hardware).expect("replica");
    let flag = q(&hard, "flag", json!({}));
    assert_eq!((flag["grade"].as_str(), flag["level"].as_str(), flag["tier"].as_str()), (Some("hard"), Some("L-hardware"), Some("urgent")));
    assert_eq!(q(&hard, "evidence", json!({}))["proofs"]["witnessed"], true);
    assert_eq!(q(&hard, "home", json!({}))["needs"]["top"]["tier"], "urgent");

    // An amount the owner's rules propose makes the flag eligible, in whole rupees.
    let mut proposing = replica(&records, now);
    proposing.proposals.insert(FlagKind::MockLocation, 1500);
    let flag = q(&proposing, "flag", json!({}));
    assert_eq!((flag["amount"].as_i64(), flag["eligible"].as_bool()), (Some(1500), Some(true)));

    // An unknown flag id, and one that is no id at all: a not-found value, not the unknown-view `None`.
    for bad in ["f-00000000000000000000000000000000", "nope", ""] {
        assert_eq!(query("flag", &json!({ "id": bad }), &r), Some(Value::Null), "flag {bad:?}");
        assert_eq!(query("evidence", &json!({ "flagId": bad }), &r), Some(Value::Null), "evidence {bad:?}");
    }
    // A household with no flag has nothing to show for either view.
    let calm = replica(&[Device::new(DeviceRole::Driver, DRIVER).duty_start(at(8, 5), false)], now);
    assert_eq!(query("flag", &json!({}), &calm), Some(Value::Null));
    assert_eq!(q(&calm, "inbox", json!({})), json!({ "urgent": [], "daily": [], "record": [] }));
    // A record that does not follow its predecessor (a forked chain): the evidence says the chain is not intact.
    let honest = Device::new(DeviceRole::Driver, DRIVER);
    let first = honest.duty_start(at(8, 1), false);
    let fork = Device::new(DeviceRole::Driver, DRIVER);
    let _other_first = fork.duty_start(at(8, 2), false);
    let second = fork.duty_start(at(8, 5), true);
    let broken = replica(&[first, second], now);
    assert_eq!(q(&broken, "evidence", json!({}))["proofs"]["chainOk"], false);
}

/// What the host does with the writes of a command, in order, on the owner's device.
fn apply(owner: &Device, ctx: &CommandCtx) -> Vec<Vec<u8>> {
    ctx.writes
        .iter()
        .map(|w| match w["write"].as_str().expect("a write names itself") {
            "pay_transaction" => {
                let p = parse_pay_transaction(w).expect("pay write");
                owner.pay(p.occurred.unix_millis(), p.id, &p.entries, &p.note)
            }
            "flag_closed" => {
                let closed = parse_flag_closed(w).expect("flag_closed write");
                owner.put(w["closedAtMs"].as_i64().expect("closedAtMs"), None, &closed)
            }
            other => panic!("unexpected write {other}"),
        })
        .collect()
}

/// int_owner_core_004: confirm_deduction writes a pay transaction whose entries balance to zero and a `FlagClosed` record; md-core's
/// own pay writer and the pay book accept the transaction (V5).
#[test]
fn int_owner_core_004_confirm_deduction_writes_balanced_pay_and_flag_closed() {
    let owner = Device::new(DeviceRole::Owner, OWNER);
    let driver = Device::new(DeviceRole::Driver, DRIVER);
    let mut records = vec![driver.duty_start(at(8, 5), true)];
    // The driver is owed Rs 5,000 in wages (an earning: wages expense debited, wages payable credited).
    records.push(owner.pay(at(8, 30), EventId::from_u128(0xe1), &[(0, 0, 500_000), (7, 1, 500_000)], "Earnings for the week"));
    let now = at(9, 0);
    let r = replica(&records, now);
    let flag_id = flag_page_id(r.flags[0].id);
    assert_eq!(r.pay.as_ref().map(md_core::x_pay::PayReplica::len), Some(1), "the pay book is read into the replica");

    // Refusals write nothing.
    let mut ctx = CommandCtx { now_ms: now, writes: Vec::new() };
    let refused = |cmd: Value, ctx: &mut CommandCtx| handle("confirm_deduction", &cmd, &r, ctx).expect("handled").to_json();
    assert_eq!(refused(json!({ "cmd": "confirm_deduction", "flagId": "f-00000000000000000000000000000000", "amount": 1500 }), &mut ctx)["error"], "not_found");
    assert_eq!(refused(json!({ "cmd": "confirm_deduction", "flagId": flag_id }), &mut ctx)["error"], "amount_required");
    assert_eq!(refused(json!({ "cmd": "confirm_deduction", "flagId": flag_id, "amount": null }), &mut ctx)["error"], "amount_required");
    assert_eq!(refused(json!({ "cmd": "confirm_deduction", "flagId": flag_id, "amount": -5 }), &mut ctx)["error"], "bad_amount");
    assert_eq!(refused(json!({ "cmd": "confirm_deduction", "flagId": flag_id, "amount": "1500" }), &mut ctx)["error"], "bad_amount");
    assert_eq!(refused(json!({ "cmd": "confirm_deduction", "flagId": flag_id, "amount": 5001 }), &mut ctx)["error"], "insufficient_wages");
    assert!(ctx.writes.is_empty(), "a refused command writes nothing");

    let answer = handle("confirm_deduction", &json!({ "cmd": "confirm_deduction", "flagId": flag_id, "amount": 1500 }), &r, &mut ctx).expect("handled");
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.id.as_deref(), Some(flag_id.as_str()));
    for effect in ["flag", "inbox", "home", "ledger", "money", "balances"] {
        assert!(answer.effects.iter().any(|e| e == effect), "effect {effect}");
    }
    assert_eq!(ctx.writes.len(), 2, "a pay transaction and a flag closure");
    assert_eq!(ctx.writes[0]["write"], "pay_transaction", "the transaction first: a closure alone would read as a dismissal");
    assert_eq!(ctx.writes[1]["write"], "flag_closed");

    let pay = parse_pay_transaction(&ctx.writes[0]).expect("pay write");
    assert_eq!(pay.driver, DRIVER);
    assert_eq!(pay.id, deduction_id(r.flags[0].id), "the id comes from the flag, so a repeat is the same record");
    assert_eq!(pay.occurred.unix_millis(), now);
    let signed: i64 = pay.entries.iter().map(|(_, side, minor)| if *side == 0 { *minor } else { -*minor }).sum();
    assert_eq!(signed, 0, "debits and credits balance to zero");
    assert_eq!(pay.entries, [(7, 0, 150_000), (3, 1, 150_000)], "Rs 1,500 is 150,000 paisa: wages payable debited, deductions recovered credited");
    let closed = parse_flag_closed(&ctx.writes[1]).expect("flag_closed write");
    assert_eq!(closed.flag, r.flags[0].id);
    assert_eq!(closed.close.closed_at.unix_millis(), now);

    // The host applies them: md-core's writer checks the book and the replica reads the result back.
    records.extend(apply(&owner, &ctx));
    let after = replica(&records, now + 60_000);
    assert_eq!(after.pay.as_ref().map(md_core::x_pay::PayReplica::len), Some(2));
    let flag = q(&after, "flag", json!({ "id": flag_id }));
    assert_eq!((flag["status"].as_str(), flag["amount"].as_i64(), flag["tier"].as_str(), flag["eligible"].as_bool()), (Some("confirmed"), Some(1500), Some("record"), Some(false)));
    let inbox = q(&after, "inbox", json!({}));
    assert_eq!((inbox["urgent"].as_array().map(Vec::len), inbox["daily"].as_array().map(Vec::len)), (Some(0), Some(0)), "no open item is left");
    assert_eq!(inbox["record"][0]["status"], "confirmed", "the closed flag stays on the record");
    assert_eq!(q(&after, "home", json!({}))["needs"], json!({ "urgent": 0, "daily": 0, "record": 0, "top": null }));

    // A second confirmation, and a dismissal of it, are refused: the flag is closed.
    let mut again = CommandCtx { now_ms: now, writes: Vec::new() };
    for cmd in ["confirm_deduction", "dismiss_flag"] {
        let a = handle(cmd, &json!({ "cmd": cmd, "flagId": flag_id, "amount": 1500 }), &after, &mut again).expect("handled");
        assert_eq!((a.ok, a.error.as_deref()), (false, Some("already_closed")), "{cmd}");
    }
    assert!(again.writes.is_empty());

    // Another amount has to fit the wages left: 3,500 remain, so 3,501 is refused and 3,500 is not.
    let mut fresh = replica(&records, now + 60_000);
    fresh.flags[0].status = md_owner::replica::FlagStatus::Open;
    let a = handle("confirm_deduction", &json!({ "flagId": flag_id, "amount": 3501 }), &fresh, &mut again).expect("handled");
    assert_eq!(a.error.as_deref(), Some("insufficient_wages"));
    let a = handle("confirm_deduction", &json!({ "flagId": flag_id, "amount": 3500 }), &fresh, &mut again).expect("handled");
    assert!(a.ok);
}

/// int_owner_core_005: dismiss_flag writes `FlagClosed` and no pay transaction, and the inbox no longer lists the flag as an open
/// item (the closed flag stays on the record tier with status `dismissed`, as the stand-in's inbox keeps closed flags).
#[test]
fn int_owner_core_005_dismiss_flag_writes_flag_closed_only() {
    let owner = Device::new(DeviceRole::Owner, OWNER);
    let (mut records, now) = mock_day();
    let r = replica(&records, now);
    let flag_id = flag_page_id(r.flags[0].id);
    assert_eq!(q(&r, "inbox", json!({}))["daily"][0]["id"], flag_id, "listed before");

    let mut ctx = CommandCtx { now_ms: now, writes: Vec::new() };
    let answer = handle("dismiss_flag", &json!({ "cmd": "dismiss_flag", "flagId": flag_id }), &r, &mut ctx).expect("handled");
    assert_eq!(answer.to_json(), json!({ "ok": true, "effects": ["flag", "inbox", "home"], "id": flag_id }));
    assert_eq!(ctx.writes.len(), 1);
    assert!(ctx.writes.iter().all(|w| w["write"] != "pay_transaction"), "no pay transaction");
    let closed = parse_flag_closed(&ctx.writes[0]).expect("flag_closed write");
    assert_eq!(closed.flag, r.flags[0].id);
    assert!(closed.close.pending.is_empty());

    let unknown = handle("dismiss_flag", &json!({ "cmd": "dismiss_flag", "flagId": "f-ffffffffffffffffffffffffffffffff" }), &r, &mut ctx).expect("handled");
    assert_eq!(unknown.error.as_deref(), Some("not_found"));
    assert_eq!(ctx.writes.len(), 1, "a refusal writes nothing");

    records.extend(apply(&owner, &ctx));
    let after = replica(&records, now + 60_000);
    assert!(after.pay.is_none(), "no pay-book record exists");
    let inbox = q(&after, "inbox", json!({}));
    assert_eq!(inbox["urgent"], json!([]));
    assert_eq!(inbox["daily"], json!([]), "the flag is no longer listed as an item to act on");
    assert_eq!(inbox["record"][0]["id"], flag_id);
    assert_eq!(inbox["record"][0]["status"], "dismissed");
    let flag = q(&after, "flag", json!({ "id": flag_id }));
    assert_eq!((flag["status"].as_str(), flag["amount"].clone(), flag["eligible"].as_bool()), (Some("dismissed"), Value::Null, Some(false)));
    assert_eq!(q(&after, "home", json!({}))["needs"], json!({ "urgent": 0, "daily": 0, "record": 0, "top": null }));

    // A driver device cannot close a flag: a FlagClosed record from another device is not read.
    let driver = Device::new(DeviceRole::Driver, DRIVER);
    let forged = driver.put(at(9, 5), None, &closed);
    let mut spoofed = vec![records[0].clone()];
    spoofed.push(forged);
    let still = replica(&spoofed, now + 120_000);
    assert_eq!(q(&still, "flag", json!({ "id": flag_id }))["status"], "open", "only the owner's device closes a flag");
}
