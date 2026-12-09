//! Owner unit: md-x-record-kinds. Tests of the domain record kinds declared in md-attendance, md-face, md-flags and md-ledger.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::sync::Mutex;

use jiff::civil::{Weekday, date};
use md_attendance::duty::{DutyKind, DutyRecord, DutyStarted};
use md_attendance::geofence::{ArrivalWarning, Bssid, Fix as DutyFix};
use md_attendance::rules::{MinuteOfDay, RuleSet, Segment, WaitingPolicy, WeekMask, ZoneId};
use md_attendance::x_record_kinds::{DutyEnded, ShiftPlanPublished};
use md_face::records::{CheckRecord, Decision, FaceMode, FallbackOutcome, ModelVersion, ScoreBucket};
use md_face::x_record_kinds::FaceCheckResult;
use md_flags::citations::EvidenceKind;
use md_flags::engine::{FlagKind, Grade, IntegrityLevel};
use md_flags::evidence_gap::{CloseEvent, Subject};
use md_flags::packages::{Anchors, EvidencePackage, Proofs, RecordProof};
use md_flags::x_record_kinds::{CitedMedia, FlagClosed, FlagRaised};
use md_ledger::final_pay::{FinalInput, LoanSettlement, settle};
use md_ledger::pay::{Floor, LegalBasis, LineKind, PayLine, Source};
use md_ledger::x_record_kinds::FinalPayRecord;
use md_records::cbor::{CborError, Reader, Writer};
use md_records::chain::{GENESIS, Hash};
use md_records::envelope::{AuthorId, Envelope, EnvelopeError, Fix, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_records::log::EventLog;
use md_records::merkle::TreeHead;
use md_records::ports::{Appended, Store, StoreError};
use md_records::tags::{Tag, TagOwner};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::money::Money;
use md_types::time::{Minutes, Timestamp};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};

fn ts(n: i64) -> Timestamp {
    Timestamp::from_unix_millis(1_700_000_000_000 + n)
}

fn pos() -> LatLon {
    LatLon::new(Latitude::from_e7(311_000_000).unwrap(), Longitude::from_e7(743_000_000).unwrap())
}

fn duty_fix(mock: bool, with_extras: bool) -> DutyFix {
    DutyFix {
        at: ts(5),
        pos: pos(),
        accuracy: with_extras.then(|| Metres::new(12)),
        is_mock: mock,
        bssid: with_extras.then(|| Bssid::parse("AA:bb:0c:0d:0e:0f").unwrap()),
    }
}

fn hash(b: u8) -> Hash {
    [b; 32]
}

fn eid(n: u128) -> EventId {
    EventId::from_u128(n)
}

fn rid(d: u128, s: u64) -> RecordId {
    RecordId::new(DeviceId::from_u128(d), Seq::new(s))
}

/// Called once per sample value, with the block of the crate that owns its kind.
trait Visitor {
    fn visit<K: RecordKind + PartialEq + Debug>(&mut self, value: K, owner: TagOwner);
}

fn samples(v: &mut impl Visitor) {
    let a = TagOwner::Attendance;
    let warn = Some(ArrivalWarning { distance: Metres::new(400), radius: Metres::new(100) });
    for (warning, fix) in [(warn, duty_fix(false, true)), (None, duty_fix(true, false))] {
        let record = DutyRecord { kind: DutyKind::Start, at: ts(1), fix };
        v.visit(DutyStarted { record, warning }, a);
    }
    v.visit(DutyEnded { record: DutyRecord { kind: DutyKind::Stop, at: ts(9), fix: duty_fix(false, true) } }, a);
    v.visit(shift_plan(), a);

    let check = CheckRecord {
        at: ts(3),
        mode: FaceMode::SelfieEvidence,
        liveness_passed: true,
        score_bucket: Some(ScoreBucket::from_score(800)),
        decision: Decision::Pass,
        model: ModelVersion(7),
        attempt_count: 2,
        fallback: FallbackOutcome::NotUsed,
    };
    v.visit(FaceCheckResult { check, photo: Some(hash(9)) }, TagOwner::Face);
    let failed = CheckRecord { score_bucket: None, decision: Decision::Fail, ..check }.resolved_by_employer();
    v.visit(FaceCheckResult { check: failed, photo: None }, TagOwner::Face);

    let f = TagOwner::Flags;
    v.visit(
        FlagRaised {
            flag: eid(0xF1),
            kind: FlagKind::NoSelfie,
            grade: Grade::Soft,
            level: IntegrityLevel::Unlocked,
            at: ts(20),
            records: vec![rid(0xD1, 4), rid(0xD2, 9)],
            media: vec![
                CitedMedia { content_id: hash(1), kind: EvidenceKind::FaceCheckPhoto },
                CitedMedia { content_id: hash(2), kind: EvidenceKind::Other },
            ],
        },
        f,
    );
    v.visit(
        FlagRaised {
            flag: eid(0xF2),
            kind: FlagKind::ChainBreak,
            grade: Grade::Hard,
            level: IntegrityLevel::None,
            at: ts(21),
            records: vec![],
            media: vec![],
        },
        f,
    );
    let close = CloseEvent::close(Subject::Errand(eid(0xE1)), ts(30), vec![eid(0xA1), eid(0xA2)]);
    v.visit(FlagClosed { flag: eid(0xF1), close }, f);
    v.visit(package(), f);

    v.visit(final_pay(true), TagOwner::Ledger);
    v.visit(final_pay(false), TagOwner::Ledger);
}

fn shift_plan() -> ShiftPlanPublished {
    let days = [Weekday::Monday, Weekday::Tuesday, Weekday::Saturday];
    let segments = vec![
        Segment::new(MinuteOfDay::from_hm(9, 0).unwrap(), MinuteOfDay::from_hm(17, 30).unwrap()).unwrap(),
        Segment::new(MinuteOfDay::from_hm(22, 0).unwrap(), MinuteOfDay::from_hm(2, 0).unwrap()).unwrap(),
    ];
    let rules = RuleSet::new(
        date(2026, 12, 7),
        WeekMask::from_days(&days).unwrap(),
        segments,
        ZoneId::new("Asia/Karachi").unwrap(),
        Weekday::Sunday,
    )
    .unwrap()
    .with_grace(Minutes::new(15))
    .with_waiting(WaitingPolicy::NotCounted);
    ShiftPlanPublished(rules)
}

fn package() -> EvidencePackage {
    let head = |size, b| TreeHead { size, root: hash(b) };
    EvidencePackage {
        flag: eid(0xF1),
        kind: FlagKind::TimeGap,
        grade: Grade::Soft,
        level: IntegrityLevel::Software,
        at: ts(40),
        reason: "Soft grade for TimeGap on integrity level Software".to_owned(),
        records: vec![rid(0xD1, 1), rid(0xD1, 2)],
        anchors: Anchors { before: ts(35), after: ts(45) },
        sent_to_driver: true,
        proofs: Proofs {
            records: vec![
                RecordProof { envelope: vec![1, 2, 3], index: 0, path: vec![hash(3), hash(4)] },
                RecordProof { envelope: vec![], index: 1, path: vec![] },
            ],
            head: head(8, 5),
            employer_head: head(4, 6),
            consistency: vec![hash(7)],
        },
    }
}

fn final_pay(floor: bool) -> FinalPayRecord {
    let input = FinalInput {
        salary: Money::from_minor(6_000_000),
        period_days: 30,
        days_employed: 12,
        unpaid_expenses: Money::from_minor(150_000),
        float_held: Money::from_minor(50_000),
        advance_balance: Money::from_minor(1_000_000),
        loan_remainder: Money::from_minor(2_000_000),
        loan: if floor { LoanSettlement::InstalmentsDue(Money::from_minor(500_000)) } else { LoanSettlement::Whole },
        floor: floor.then(|| Floor::new(Money::from_minor(200_000)).unwrap()),
        advance_grant: eid(0xA1),
        loan_plan: eid(0xA2),
        float_funding: eid(0xA3),
    };
    let mut pay = settle(&input).unwrap();
    if floor {
        // Lines of every source and basis shape, as other pay runs make them.
        let line = |kind, source, basis, n| PayLine {
            kind,
            source,
            basis,
            amount: Money::from_minor(n),
            applied: Money::from_minor(n - 1),
            carried: Money::from_minor(1),
        };
        pay.lines.extend([
            line(LineKind::Base, None, None, 10),
            line(LineKind::Paid, Some(Source::Payment(eid(1))), Some(LegalBasis::Statute), 11),
            line(LineKind::Rewards, Some(Source::Flag(eid(2))), Some(LegalBasis::ContractTerm), 12),
            line(LineKind::Expenses, Some(Source::Plan { loan: eid(3), version: 4 }), Some(LegalBasis::WrittenConsent), 13),
            line(LineKind::Base, None, Some(LegalBasis::EmployerConfirmation(eid(5))), 14),
        ]);
    }
    FinalPayRecord { input, pay }
}

fn payload<K: RecordKind>(k: &K) -> Vec<u8> {
    let mut w = Writer::new();
    k.encode(&mut w).unwrap();
    w.finish()
}

fn decode<K: RecordKind>(bytes: &[u8]) -> Result<K, CborError> {
    let mut r = Reader::new(bytes);
    let k = K::decode(&mut r)?;
    r.finish()?;
    Ok(k)
}

/// Every new kind encodes and decodes back to an equal value, and encoding twice gives byte-identical canonical CBOR.
#[test]
fn record_kinds_inv_001() {
    struct V(usize);
    impl Visitor for V {
        fn visit<K: RecordKind + PartialEq + Debug>(&mut self, value: K, _: TagOwner) {
            let bytes = payload(&value);
            assert_eq!(decode::<K>(&bytes).as_ref(), Ok(&value));
            assert_eq!(payload(&value), bytes, "{value:?}");
            // decode then encode again is the same bytes: there is one encoding per value
            assert_eq!(payload(&decode::<K>(&bytes).unwrap()), bytes);
            self.0 += 1;
        }
    }
    let mut v = V(0);
    samples(&mut v);
    assert_eq!(v.0, 12);
}

/// Every new kind's tag lies inside its owner's `TagOwner` block and no two kinds share a tag and version.
#[test]
fn record_kinds_inv_002() {
    struct V(BTreeSet<(u16, u16)>);
    impl Visitor for V {
        fn visit<K: RecordKind + PartialEq + Debug>(&mut self, _: K, owner: TagOwner) {
            let tag = K::TAG.get();
            assert_eq!(TagOwner::owner_of(tag), Some(owner));
            assert!((owner.first()..owner.first() + 100).contains(&tag));
            assert_eq!(K::SCHEMA_VERSION, 1);
            // the samples hold several values of one kind: only a different kind may add a pair
            let _ = self.0.insert((tag, K::SCHEMA_VERSION));
        }
    }
    let mut v = V(BTreeSet::new());
    samples(&mut v);
    // 8 kinds: 3 attendance, 1 face, 3 flags, 1 ledger; a shared tag would make fewer pairs
    assert_eq!(v.0.len(), 8);
}

/// Decoding refuses trailing bytes, a wrong tag and a truncated payload, each with an error, never a panic.
#[test]
fn record_kinds_inv_003() {
    struct V;
    impl Visitor for V {
        fn visit<K: RecordKind + PartialEq + Debug>(&mut self, value: K, _: TagOwner) {
            let bytes = payload(&value);
            let mut longer = bytes.clone();
            longer.push(0);
            assert_eq!(decode::<K>(&longer).err(), Some(CborError::Trailing(1)));

            // every strict prefix is refused (a panic here fails the test)
            for n in 0..bytes.len() {
                assert!(decode::<K>(&bytes[..n]).is_err(), "prefix of {n} bytes decoded for {value:?}");
            }

            // through an envelope: trailing bytes and a tag of another kind
            let mut env = Envelope::new(
                rid(1, 1),
                1,
                GENESIS,
                HouseholdId::from_u128(0x40),
                AuthorId(1),
                KeyId(1),
                1,
                times(),
                Some(place()),
                None,
                &value,
            )
            .unwrap();
            assert_eq!(env.payload_as::<K>().as_ref(), Ok(&value));
            let other = Tag::new(TagOwner::Records, 99);
            let right = env.tag;
            env.tag = other;
            assert!(matches!(env.payload_as::<K>(), Err(EnvelopeError::WrongKind { .. })));
            env.tag = right;
            env.payload.push(0);
            assert!(env.payload_as::<K>().is_err());
        }
    }
    samples(&mut V);

    // a well-formed array holding a value of the wrong meaning is refused too
    let started = DutyStarted {
        record: DutyRecord { kind: DutyKind::Stop, at: ts(1), fix: duty_fix(false, true) },
        warning: None,
    };
    assert!(decode::<DutyStarted>(&payload(&started)).is_err(), "a stop is not a duty start");
}

fn times() -> TimeFields {
    TimeFields { elapsed_realtime_ms: 1_000, boot_id: 0xB007, wall: ts(0), gnss: None, last_anchor: None }
}

fn place() -> Fix {
    Fix { position: pos(), accuracy: Metres::new(10) }
}

#[derive(Default)]
struct MemStore(Mutex<BTreeMap<RecordId, Vec<u8>>>);

impl Store for MemStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut m = self.0.lock().unwrap();
        match m.get(&id) {
            Some(old) if old == bytes => Ok(Appended::Duplicate),
            Some(_) => Err(StoreError::Conflict(id)),
            None => {
                m.insert(id, bytes.to_vec());
                Ok(Appended::New)
            }
        }
    }
    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.0.lock().unwrap().get(&id).cloned())
    }
    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self.0.lock().unwrap().keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

/// Each kind sealed in an `Envelope`, signed with a test device key and appended to an `EventLog`, decodes back from the stored bytes.
#[test]
fn record_kinds_inv_004() {
    struct V {
        log: EventLog<MemStore>,
        key: SigningKey,
        seq: u64,
        prev: Hash,
    }
    impl Visitor for V {
        fn visit<K: RecordKind + PartialEq + Debug>(&mut self, value: K, _: TagOwner) {
            // a kind that needs a place is refused without one (WF-03)
            let build = |place, seq, prev| {
                Envelope::new(
                    rid(0xD1, seq),
                    seq,
                    prev,
                    HouseholdId::from_u128(0x40),
                    AuthorId(1),
                    KeyId(1),
                    1,
                    times(),
                    place,
                    None,
                    &value,
                )
            };
            self.seq += 1;
            if K::REQUIRES_PLACE {
                assert_eq!(build(None, self.seq, self.prev).err(), Some(EnvelopeError::PlaceRequired));
            }
            let mut env = build(Some(place()), self.seq, self.prev).unwrap();
            let sig: Signature = self.key.sign(&env.signing_bytes().unwrap());
            env.signature = sig.to_bytes().to_vec();
            let bytes = env.encode().unwrap();
            assert_eq!(self.log.append(&bytes, self.key.verifying_key()), Ok(Appended::New));
            let stored = self.log.load(env.id).unwrap();
            assert_eq!(stored, env);
            assert_eq!(stored.payload_as::<K>().as_ref(), Ok(&value));
            self.prev = env.hash().unwrap();
        }
    }
    let mut v = V {
        log: EventLog::new(MemStore::default(), HouseholdId::from_u128(0x40)),
        key: SigningKey::from_slice(&[7u8; 32]).unwrap(),
        seq: 0,
        prev: GENESIS,
    };
    samples(&mut v);
    assert_eq!(v.seq, 12);
}
