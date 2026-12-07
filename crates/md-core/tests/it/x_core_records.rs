//! Owner unit: md-x-core-records. Invariant tests core_records_inv_001..005: the phone core writes the domain records.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use jiff::civil::{Weekday, date};
use md_attendance::duty::{DutyKind, DutyRecord, DutyStarted};
use md_attendance::geofence::{ArrivalWarning, Bssid, Fix as DutyFix};
use md_attendance::rules::{MinuteOfDay, RuleSet, Segment, WeekMask, ZoneId};
use md_attendance::x_record_kinds::DutyEnded;
use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_core::store::HouseholdStore;
use md_core::x_records::{self as xr, Actor, DeviceRole, RecordWriteError};
use md_face::records::{CheckRecord, Decision, FaceMode, FallbackOutcome, ModelVersion, ScoreBucket};
use md_face::x_record_kinds::FaceCheckResult;
use md_flags::engine::{FlagKind, Grade, IntegrityLevel};
use md_flags::evidence_gap::{CloseEvent, Subject};
use md_flags::packages::{Anchors, EvidencePackage, Proofs};
use md_flags::x_record_kinds::{FlagClosed, FlagRaised};
use md_ledger::final_pay::{FinalInput, LoanSettlement, settle};
use md_ledger::x_record_kinds::FinalPayRecord;
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_records::merkle::TreeHead;
use md_records::ports::Store;
use md_records::testkit::FakeStore;
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::money::Money;
use md_types::time::Timestamp;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};

const HOUSE: HouseholdId = HouseholdId::from_u128(0x40);
const DRIVER: DeviceId = DeviceId::from_u128(0xD1);
const OWNER: DeviceId = DeviceId::from_u128(0x0E);

fn ts(n: i64) -> Timestamp {
    Timestamp::from_unix_millis(1_700_000_000_000 + n)
}

fn times(n: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: 5_000 + n as u64, boot_id: 0xB007, wall: ts(n), gnss: None, last_anchor: None }
}

fn eid(n: u128) -> EventId {
    EventId::from_u128(n)
}

/// A real P-256 key behind the key-store port; counts how often it was asked to sign.
struct Keys {
    sk: SigningKey,
    signed: AtomicU32,
}

impl Keys {
    fn new(seed: u8) -> Self {
        Self { sk: SigningKey::from_slice(&[seed; 32]).unwrap(), signed: AtomicU32::new(0) }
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

fn actor(role: DeviceRole, device: DeviceId) -> Actor {
    Actor { role, device, household: HOUSE, author: AuthorId(0xA0), key: KeyId(1), rule_version: 1 }
}

fn store_for(device: DeviceId, keys: &Keys) -> HouseholdStore<FakeStore> {
    let mut s = HouseholdStore::new(FakeStore::default(), HOUSE);
    s.register_device(device, keys.public());
    s
}

fn pos() -> LatLon {
    LatLon::new(Latitude::from_e7(311_000_000).unwrap(), Longitude::from_e7(743_000_000).unwrap())
}

fn duty_fix(n: i64) -> DutyFix {
    DutyFix { at: ts(n), pos: pos(), accuracy: Some(Metres::new(12)), is_mock: false, bssid: Some(Bssid::parse("aa:bb:0c:0d:0e:0f").unwrap()) }
}

fn started(n: i64) -> DutyStarted {
    DutyStarted {
        record: DutyRecord { kind: DutyKind::Start, at: ts(n), fix: duty_fix(n) },
        warning: Some(ArrivalWarning { distance: Metres::new(400), radius: Metres::new(100) }),
    }
}

fn ended(n: i64) -> DutyEnded {
    DutyEnded { record: DutyRecord { kind: DutyKind::Stop, at: ts(n), fix: duty_fix(n) } }
}

fn face() -> FaceCheckResult {
    let check = CheckRecord {
        at: ts(3),
        mode: FaceMode::SelfieEvidence,
        liveness_passed: true,
        score_bucket: Some(ScoreBucket::from_score(800)),
        decision: Decision::Pass,
        model: ModelVersion(7),
        attempt_count: 1,
        fallback: FallbackOutcome::NotUsed,
    };
    FaceCheckResult { check, photo: Some([9; 32]) }
}

fn rules() -> RuleSet {
    let seg = Segment::new(MinuteOfDay::from_hm(9, 0).unwrap(), MinuteOfDay::from_hm(17, 30).unwrap()).unwrap();
    RuleSet::new(
        date(2026, 12, 7),
        WeekMask::from_days(&[Weekday::Monday, Weekday::Tuesday]).unwrap(),
        vec![seg],
        ZoneId::new("Asia/Karachi").unwrap(),
        Weekday::Sunday,
    )
    .unwrap()
}

fn raised() -> FlagRaised {
    FlagRaised {
        flag: eid(0xF1),
        kind: FlagKind::NoSelfie,
        grade: Grade::Soft,
        level: IntegrityLevel::Unlocked,
        at: ts(20),
        records: vec![RecordId::new(DRIVER, Seq::new(1))],
        media: vec![],
    }
}

fn closed() -> FlagClosed {
    FlagClosed { flag: eid(0xF1), close: CloseEvent::close(Subject::Errand(eid(0xE1)), ts(30), vec![eid(0xA1)]) }
}

fn package() -> EvidencePackage {
    let head = TreeHead { size: 8, root: [5; 32] };
    EvidencePackage {
        flag: eid(0xF1),
        kind: FlagKind::TimeGap,
        grade: Grade::Soft,
        level: IntegrityLevel::Software,
        at: ts(40),
        reason: "Soft grade for TimeGap on integrity level Software".to_owned(),
        records: vec![RecordId::new(DRIVER, Seq::new(1))],
        anchors: Anchors { before: ts(35), after: ts(45) },
        sent_to_driver: true,
        proofs: Proofs { records: vec![], head, employer_head: head, consistency: vec![] },
    }
}

fn pay_input() -> FinalInput {
    FinalInput {
        salary: Money::from_minor(6_000_000),
        period_days: 30,
        days_employed: 12,
        unpaid_expenses: Money::from_minor(150_000),
        float_held: Money::from_minor(50_000),
        advance_balance: Money::from_minor(1_000_000),
        loan_remainder: Money::from_minor(2_000_000),
        loan: LoanSettlement::Whole,
        floor: None,
        advance_grant: eid(0xA1),
        loan_plan: eid(0xA2),
        float_funding: eid(0xA3),
    }
}

/// The one envelope the store holds at `seq` for `device`, checked: signature verifies with the device's key.
fn envelope_at(store: &HouseholdStore<FakeStore>, device: DeviceId, seq: u64, keys: &Keys) -> Envelope {
    let bytes = store.store().get(RecordId::new(device, Seq::new(seq))).unwrap().expect("record is in the log");
    let env = Envelope::decode(&bytes).unwrap();
    env.verify(&keys.public()).expect("signature verifies with the device key");
    env
}

fn check<K: RecordKind + PartialEq + std::fmt::Debug>(env: &Envelope, want: &K) {
    assert_eq!(env.tag, K::TAG);
    assert_eq!(&env.payload_as::<K>().unwrap(), want);
}

/// Each action appends exactly one signed envelope of its kind to the household log; its signature verifies with the device's key and its payload decodes back to the input.
#[test]
fn core_records_inv_001() {
    let dk = Keys::new(1);
    let ds = store_for(DRIVER, &dk);
    let d = actor(DeviceRole::Driver, DRIVER);
    xr::duty_started(&d, &ds, &dk, times(1), &started(1)).unwrap();
    xr::duty_ended(&d, &ds, &dk, times(2), &ended(2)).unwrap();
    xr::face_check_result(&d, &ds, &dk, times(3), &face()).unwrap();
    check(&envelope_at(&ds, DRIVER, 1, &dk), &started(1));
    check(&envelope_at(&ds, DRIVER, 2, &dk), &ended(2));
    check(&envelope_at(&ds, DRIVER, 3, &dk), &face());
    assert_eq!(ds.store().last_seq(DRIVER).unwrap(), Some(Seq::new(3)));
    assert!(envelope_at(&ds, DRIVER, 1, &dk).place.is_some(), "duty records carry their place");

    let ok = Keys::new(2);
    let os = store_for(OWNER, &ok);
    let o = actor(DeviceRole::Owner, OWNER);
    xr::shift_plan_published(&o, &os, &ok, times(4), rules()).unwrap();
    xr::flag_raised(&o, &os, &ok, times(5), &raised()).unwrap();
    xr::flag_closed(&o, &os, &ok, times(6), &closed()).unwrap();
    xr::evidence_package(&o, &os, &ok, times(7), &package()).unwrap();
    let c = xr::final_pay(&o, &os, &ok, times(8), pay_input()).unwrap();
    assert_eq!(c.outcome, md_records::ports::Appended::New);
    check(&envelope_at(&os, OWNER, 1, &ok), &md_attendance::x_record_kinds::ShiftPlanPublished(rules()));
    check(&envelope_at(&os, OWNER, 2, &ok), &raised());
    check(&envelope_at(&os, OWNER, 3, &ok), &closed());
    check(&envelope_at(&os, OWNER, 4, &ok), &package());
    assert_eq!(os.store().last_seq(OWNER).unwrap(), Some(Seq::new(5)));
    assert_eq!(ok.signed.load(Ordering::SeqCst), 5, "one signature per record");
}

/// Successive actions on one device chain correctly: the sequence goes up by one and the previous hash is the last record's hash.
#[test]
fn core_records_inv_002() {
    let k = Keys::new(2);
    let s = store_for(OWNER, &k);
    let o = actor(DeviceRole::Owner, OWNER);
    xr::flag_raised(&o, &s, &k, times(1), &raised()).unwrap();
    xr::flag_closed(&o, &s, &k, times(2), &closed()).unwrap();
    xr::evidence_package(&o, &s, &k, times(3), &package()).unwrap();
    let envs: Vec<Envelope> = (1..=3).map(|n| envelope_at(&s, OWNER, n, &k)).collect();
    assert_eq!(envs[0].prev_hash, md_records::chain::GENESIS);
    for (i, w) in envs.windows(2).enumerate() {
        assert_eq!(w[1].id.seq().get(), w[0].id.seq().get() + 1, "sequence +1 at {i}");
        assert_eq!(w[1].prev_hash, w[0].hash().unwrap(), "previous hash at {i}");
        assert!(w[1].lamport > w[0].lamport);
    }
}

/// A driver device asking for a shift plan, a raised flag, a closed flag or final pay is refused; nothing is appended or signed.
#[test]
fn core_records_inv_003() {
    let k = Keys::new(1);
    let s = store_for(DRIVER, &k);
    let d = actor(DeviceRole::Driver, DRIVER);
    let refused = |r: Result<_, RecordWriteError>| matches!(r, Err(RecordWriteError::RoleRefused { role: DeviceRole::Driver, .. }));
    assert!(refused(xr::shift_plan_published(&d, &s, &k, times(1), rules()).map(drop)));
    assert!(refused(xr::flag_raised(&d, &s, &k, times(1), &raised()).map(drop)));
    assert!(refused(xr::flag_closed(&d, &s, &k, times(1), &closed()).map(drop)));
    assert!(refused(xr::evidence_package(&d, &s, &k, times(1), &package()).map(drop)));
    assert!(refused(xr::final_pay(&d, &s, &k, times(1), pay_input()).map(drop)));
    assert_eq!(k.signed.load(Ordering::SeqCst), 0, "nothing was signed");
    assert_eq!(s.store().last_seq(DRIVER).unwrap(), None, "nothing was appended");
    // The driver's own evidence still works afterwards.
    xr::duty_started(&d, &s, &k, times(2), &started(2)).unwrap();
}

/// The final-pay record's figure equals `final_pay::settle` of its `FinalInput`.
#[test]
fn core_records_inv_004() {
    let k = Keys::new(2);
    let s = store_for(OWNER, &k);
    let o = actor(DeviceRole::Owner, OWNER);
    let input = pay_input();
    xr::final_pay(&o, &s, &k, times(1), input).unwrap();
    let rec = envelope_at(&s, OWNER, 1, &k).payload_as::<FinalPayRecord>().unwrap();
    assert_eq!(rec.pay, settle(&input).unwrap());
    assert_eq!(rec.input, input);
}

struct FfiKeys(Keys);

impl md_ffi::bridge::SecureKeyStoreFfi for FfiKeys {
    fn public_key(&self) -> Result<Vec<u8>, md_ffi::errors::SecureKeyStoreFfiError> {
        Ok(self.0.public_key().unwrap())
    }
    fn sign(&self, message: Vec<u8>, auth: bool) -> Result<Vec<u8>, md_ffi::errors::SecureKeyStoreFfiError> {
        Ok(self.0.sign(&message, auth).unwrap())
    }
}

struct FfiClock;

impl md_ffi::bridge::ClockFfi for FfiClock {
    fn now_unix_ms(&self) -> Result<i64, md_ffi::errors::ClockFfiError> {
        Ok(ts(0).unix_millis())
    }
}

/// The md-ffi export for duty started, called as the app would, appends the same record as the md-core function.
#[test]
fn core_records_inv_005() {
    use md_ffi::bindings::*;
    use md_ffi::bridge::FfiPosition;
    let k = Keys::new(1);
    let s = store_for(DRIVER, &k);
    let d = actor(DeviceRole::Driver, DRIVER);
    xr::duty_started(&d, &s, &k, times(1), &started(1)).unwrap();
    let want = s.store().get(RecordId::new(DRIVER, Seq::new(1))).unwrap().unwrap();

    let id = |n: u128| n.to_be_bytes().to_vec();
    let store = md_ffi::bindings::Store::new();
    let core = Core::new(Arc::new(FfiClock), store.clone(), id(HOUSE.as_u128())).unwrap();
    core.register_device(id(DRIVER.as_u128()), k.public().to_sec1_point(false).as_bytes().to_vec()).unwrap();
    let session = core.session();
    let fresh = session
        .write_duty_started(
            Arc::new(FfiKeys(Keys::new(1))),
            FfiActor { role: FfiDeviceRole::Driver, device: id(DRIVER.as_u128()), household: id(HOUSE.as_u128()), author: id(0xA0), key_id: 1, rule_version: 1 },
            FfiTimes { elapsed_realtime_ms: 5_001, boot_id: id(0xB007), wall_unix_ms: ts(1).unix_millis() },
            FfiDutyStarted {
                at_unix_ms: ts(1).unix_millis(),
                position: FfiPosition { lat_e7: 311_000_000, lon_e7: 743_000_000 },
                accuracy_m: Some(12),
                is_mock: false,
                bssid: Some("aa:bb:0c:0d:0e:0f".to_owned()),
                warning: Some(FfiArrivalWarning { distance_m: 400, radius_m: 100 }),
            },
        )
        .unwrap();
    assert!(fresh);
    assert_eq!(store.record_count(), 1);
    let up = session.take_uploads();
    assert_eq!(up.len(), 1, "an upload is queued");
    assert_eq!(up[0].bytes, want, "the same record as the md-core function (ECDSA is deterministic)");
}
