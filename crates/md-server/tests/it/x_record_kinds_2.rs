//! Owner unit: md-x-record-kinds-2. Tests of the domain record kinds declared in md-location, md-fuel, md-integrity,
//! md-workflow, md-consent, md-rewards, md-ledger and md-identity: round trip, tag blocks, refusal of bad bytes, a signed
//! log, and (end to end) an upload to the running server and the owner's pull.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Debug,
    sync::{Arc, Mutex, PoisonError},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::future::BoxFuture;
use md_consent::x_record_kinds::{ConsentEntryRecord, ConsentWithdrawal, MonitoringContractSigned};
use md_core::{
    ports::{SecureKeyStore, SecureKeyStoreError},
    store::HouseholdStore,
};
use md_fuel::x_record_kinds::{FuelEventRecord, FuelEvidenceBundle};
use md_identity::{
    roles::Role,
    x_record_kinds::{NewDeviceApproval, TermsAccepted},
};
use md_integrity::x_record_kinds::{DeviceIntegritySignal, NewDeviceChain, TimeGap};
use md_ledger::x_record_kinds_2::{MismatchEvent, PayBookTransaction, StatementAnswer};
use md_location::x_record_kinds::{EmergencyEvent, FindRecord, FixData, HarshDriving, LocationEvent, ParkedFix};
use md_records::{
    cbor::{CborError, Reader, Writer},
    chain::{GENESIS, Hash},
    envelope::{AuthorId, Envelope, EnvelopeError, Fix, KeyId, TimeFields},
    kind::RecordKind,
    log::EventLog,
    ports::{Appended, ServerSigner, Store, StoreError},
    tags::{Tag, TagOwner},
};
use md_rewards::x_record_kinds::{BudgetPublished, GoalAccepted, GoalProposed, RewardEntry};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{Api, Caller, Directory, MemState, PgDirectory, PgState, router},
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    geometry::{LatLon, Latitude, Longitude, Metres},
    ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
    money::Money,
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use md_workflow::x_record_kinds::{ErrandTransition, InstanceAnswer, InstanceFinished, TemplatePublished, WaiverRecord};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use tower::ServiceExt;

const HOUSE: HouseholdId = HouseholdId::from_u128(0x40);
const OWNER: DeviceId = DeviceId::from_u128(0xd1);
const T_OWNER: &[u8] = b"token-owner-kinds2";
/// How many kinds this unit declares.
const KINDS: usize = 27;

fn ts(n: i64) -> Timestamp {
    Timestamp::from_unix_millis(1_700_000_000_000 + n)
}

fn eid(n: u128) -> EventId {
    EventId::from_u128(n)
}

fn hash(b: u8) -> [u8; 32] {
    [b; 32]
}

fn dev_key(device: DeviceId) -> SigningKey {
    let mut seed = [3u8; 32];
    seed[0] = u8::try_from(device.as_u128() & 0xFF).expect("low byte");
    SigningKey::from_slice(&seed).expect("seed")
}

fn fix(n: i64, mock: bool, provider: u8) -> FixData {
    FixData { at: ts(n), lat_e7: 311_000_000, lon_e7: 743_000_000, accuracy_m: 12, is_mock: mock, provider }
}

/// Called once per sample value with the block of the crate that owns its kind.
trait Visitor {
    fn visit<K: RecordKind + PartialEq + Debug>(&mut self, value: K, owner: TagOwner);
}

fn samples(v: &mut impl Visitor) {
    let l = TagOwner::Location;
    v.visit(LocationEvent { fix: fix(1, false, 0), bssid: Some([1, 2, 3, 4, 5, 6]) }, l);
    v.visit(LocationEvent { fix: fix(2, true, 3), bssid: None }, l);
    v.visit(ParkedFix { trip: eid(7), fix: fix(3, false, 2), photo: Some(hash(9)) }, l);
    v.visit(ParkedFix { trip: eid(8), fix: fix(3, false, 1), photo: None }, l);
    v.visit(FindRecord { session: eid(9), fixes: vec![fix(4, false, 0), fix(5, false, 0)] }, l);
    v.visit(FindRecord { session: eid(10), fixes: vec![] }, l);
    v.visit(HarshDriving { trip: eid(7), kind: 2, fix: fix(6, false, 0), peak_milli_g: 450, duration_ms: 900 }, l);
    v.visit(EmergencyEvent { kind: 1, fix: fix(7, false, 0) }, l);

    let f = TagOwner::Fuel;
    v.visit(
        FuelEventRecord {
            id: eid(20),
            vehicle: 5,
            driver: 6,
            millilitres: 35_000,
            amount: Money::from_minor(1_050_000),
            fuel_type: 1,
            full: true,
            odometer_km: 41_000,
            odometer_photo: hash(1),
            pump_photo: hash(2),
            receipt_photo: Some(hash(3)),
            at: ts(8),
            lat_e7: 311_000_000,
            lon_e7: 743_000_000,
            accuracy_m: 9,
            mock_location: false,
        },
        f,
    );
    v.visit(
        FuelEvidenceBundle {
            event: eid(20),
            raised_at: ts(9),
            photos: vec![hash(1), hash(2)],
            trace_summary: hash(4),
            baseline: 9_000,
            band_low: 8_000,
            band_high: 10_000,
            stratum: "city".into(),
            arithmetic: "35.0 L over 300 km".into(),
            rule_en: "More fuel than the band allows.".into(),
            rule_ur: "بینڈ سے زیادہ ایندھن".into(),
        },
        f,
    );

    let i = TagOwner::Integrity;
    v.visit(TimeGap { at: ts(10), kind: 0, gap_ms: 90_000, device_claimed: true }, i);
    v.visit(NewDeviceChain { at: ts(11), old_device: 0xd1, new_device: 0xd9, old_head: hash(5) }, i);
    v.visit(DeviceIntegritySignal { at: ts(12), kind: 3, layer: 1 }, i);

    let w = TagOwner::Workflow;
    v.visit(TemplatePublished { template: eid(30), version: 2, title: "Morning check".into(), steps: vec![(0, "Tyres".into()), (2, "Fuel level".into())], at: ts(13) }, w);
    v.visit(InstanceAnswer { instance: eid(31), step: 1, kind: 2, value: 42, at: ts(14) }, w);
    v.visit(InstanceFinished { instance: eid(31), template: eid(30), version: 2, status: 0, at: ts(15) }, w);
    // A valid path to waiting (WF-22: the server refuses a move replay refuses), so the same samples upload.
    for (n, state) in [0u8, 1, 2, 3].into_iter().enumerate() {
        v.visit(ErrandTransition { errand: eid(32), state, reason: None, at: ts(16 + i64::try_from(n).expect("small")) }, w);
    }
    v.visit(ErrandTransition { errand: eid(32), state: 4, reason: Some(2), at: ts(16) }, w);
    v.visit(ErrandTransition { errand: eid(32), state: 5, reason: None, at: ts(17) }, w);
    v.visit(WaiverRecord { instance: eid(31), step: Some(1), reason: "car in workshop".into(), at: ts(18) }, w);
    v.visit(WaiverRecord { instance: eid(31), step: None, reason: "holiday".into(), at: ts(19) }, w);

    let c = TagOwner::Consent;
    v.visit(ConsentEntryRecord { purpose: 6, decision: 0, at: ts(20), event_no: 1, prev: hash(0), hash: hash(6) }, c);
    v.visit(MonitoringContractSigned { version: 3, text_hash: hash(7), at: ts(21) }, c);
    v.visit(ConsentWithdrawal { purpose: 6, at: ts(22), effective_at: Some(ts(60)) }, c);

    let r = TagOwner::Rewards;
    v.visit(RewardEntry { id: eid(40), goal: Some(3), amount: Money::from_minor(50_000), earned_at: ts(23), payable_after: ts(70) }, r);
    v.visit(
        BudgetPublished {
            id: eid(41),
            period_start: ts(100),
            period_end: ts(200),
            budget: Money::from_minor(100_0000),
            cap: Money::from_minor(20_0000),
            rules: vec![(1, 0, 9_000, Money::from_minor(30_000)), (2, 1, 5, Money::from_minor(20_000))],
            published_at: ts(24),
        },
        r,
    );
    v.visit(GoalProposed { goal: 3, metric: 1, target: 5, at: ts(25) }, r);
    v.visit(GoalAccepted { goal: 3, at: ts(26) }, r);

    let g = TagOwner::Ledger;
    v.visit(
        PayBookTransaction {
            id: eid(50),
            sequence: 1,
            chain_version: 1,
            prev: hash(0),
            entries: vec![(0, 0, Money::from_minor(10_000)), (4, 1, Money::from_minor(10_000))],
            at: ts(27),
        },
        g,
    );
    v.visit(StatementAnswer { period_start: ts(0), period_end: ts(30), statement: hash(8), confirmed: false, at: ts(28) }, g);
    v.visit(MismatchEvent { run: eid(51), signed: Money::from_minor(10_000), recomputed: Money::from_minor(9_500), at: ts(29) }, g);

    let d = TagOwner::Identity;
    v.visit(TermsAccepted { version: 1, text_hash: hash(9), at: ts(30) }, d);
    // No replaced phone here: the server accepts an approval of a replacement only with its chain record (md-x-server-access).
    // Fresh per process: a shared database keeps the device row of an earlier run, and the server refuses an id of another household.
    static NEW_PHONE: std::sync::OnceLock<u128> = std::sync::OnceLock::new();
    let phone = *NEW_PHONE.get_or_init(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0xd9, |t| t.as_nanos()) | 1 << 126);
    v.visit(NewDeviceApproval { new_device: phone, new_device_key: dev_key(DeviceId::from_u128(phone)).verifying_key().to_sec1_bytes().to_vec(), old_device: None, at: ts(31) }, d);
}

fn payload<K: RecordKind>(k: &K) -> Vec<u8> {
    let mut w = Writer::new();
    k.encode(&mut w).expect("encode");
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
fn record_kinds2_inv_001() {
    struct V(usize);
    impl Visitor for V {
        fn visit<K: RecordKind + PartialEq + Debug>(&mut self, value: K, _: TagOwner) {
            let bytes = payload(&value);
            assert_eq!(decode::<K>(&bytes).as_ref(), Ok(&value));
            assert_eq!(payload(&value), bytes, "{value:?}");
            assert_eq!(payload(&decode::<K>(&bytes).expect("decode")), bytes);
            self.0 += 1;
        }
    }
    let mut v = V(0);
    samples(&mut v);
    assert_eq!(v.0, 36);
}

/// Every new kind's tag lies inside its owner's `TagOwner` block and no two kinds share a tag and version.
#[test]
fn record_kinds2_inv_002() {
    struct V(BTreeSet<(u16, u16)>, BTreeMap<u16, TagOwner>);
    impl Visitor for V {
        fn visit<K: RecordKind + PartialEq + Debug>(&mut self, _: K, owner: TagOwner) {
            let tag = K::TAG.get();
            assert_eq!(TagOwner::owner_of(tag), Some(owner));
            assert!((owner.first()..owner.first() + 100).contains(&tag));
            assert_eq!(K::SCHEMA_VERSION, 1);
            let _ = self.0.insert((tag, K::SCHEMA_VERSION));
            let _ = self.1.insert(tag, owner);
        }
    }
    let mut v = V(BTreeSet::new(), BTreeMap::new());
    samples(&mut v);
    // a shared tag would make fewer pairs; the tags of other units' kinds (attendance, face, flags, ledger offset 0) are not here
    assert_eq!(v.0.len(), KINDS);
    assert!(!v.1.contains_key(&TagOwner::Ledger.first()), "ledger offset 0 stays the final-pay record");
}

fn times() -> TimeFields {
    TimeFields { elapsed_realtime_ms: 1_000, boot_id: 0xB007, wall: ts(0), gnss: None, last_anchor: None }
}

fn place() -> Fix {
    Fix { position: LatLon::new(Latitude::from_e7(311_000_000).expect("lat"), Longitude::from_e7(743_000_000).expect("lon")), accuracy: Metres::new(10) }
}

fn rid(d: u128, s: u64) -> RecordId {
    RecordId::new(DeviceId::from_u128(d), Seq::new(s))
}

/// Decoding refuses trailing bytes, a wrong tag and a truncated payload, each with an error, never a panic.
#[test]
fn record_kinds2_inv_003() {
    struct V;
    impl Visitor for V {
        fn visit<K: RecordKind + PartialEq + Debug>(&mut self, value: K, _: TagOwner) {
            let bytes = payload(&value);
            let mut longer = bytes.clone();
            longer.push(0);
            assert_eq!(decode::<K>(&longer).err(), Some(CborError::Trailing(1)));
            for n in 0..bytes.len() {
                assert!(decode::<K>(&bytes[..n]).is_err(), "prefix of {n} bytes decoded for {value:?}");
            }
            let mut env = Envelope::new(rid(1, 1), 1, GENESIS, HOUSE, AuthorId(1), KeyId(1), 1, times(), Some(place()), None, &value).expect("envelope");
            assert_eq!(env.payload_as::<K>().as_ref(), Ok(&value));
            let right = env.tag;
            env.tag = Tag::new(TagOwner::Records, 99);
            assert!(matches!(env.payload_as::<K>(), Err(EnvelopeError::WrongKind { .. })));
            env.tag = right;
            env.payload.push(0);
            assert!(env.payload_as::<K>().is_err());
        }
    }
    samples(&mut V);

    // well-formed arrays holding a value of the wrong meaning are refused too
    let bad_lat = FindRecord { session: eid(1), fixes: vec![FixData { lat_e7: 900_000_001, ..fix(1, false, 0) }] };
    assert!(decode::<FindRecord>(&payload(&bad_lat)).is_err(), "a latitude past the pole");
    assert!(decode::<HarshDriving>(&payload(&HarshDriving { trip: eid(1), kind: 3, fix: fix(1, false, 0), peak_milli_g: 1, duration_ms: 1 })).is_err());
    assert!(decode::<WaiverRecord>(&payload(&WaiverRecord { instance: eid(1), step: None, reason: "  ".into(), at: ts(1) })).is_err(), "a waiver needs a reason");
    assert!(decode::<MismatchEvent>(&payload(&MismatchEvent { run: eid(1), signed: Money::from_minor(5), recomputed: Money::from_minor(5), at: ts(1) })).is_err());
    assert!(decode::<NewDeviceApproval>(&payload(&NewDeviceApproval { new_device: 1, new_device_key: vec![4; 65], old_device: Some(1), at: ts(1) })).is_err());
    let replacing = NewDeviceApproval { new_device: 0xd9, new_device_key: vec![4; 65], old_device: Some(0xd1), at: ts(31) };
    assert_eq!(decode::<NewDeviceApproval>(&payload(&replacing)).expect("a replacement round-trips"), replacing);
    assert!(decode::<NewDeviceApproval>(&payload(&NewDeviceApproval { new_device_key: vec![], ..replacing.clone() })).is_err(), "a key is needed");
    assert!(decode::<NewDeviceApproval>(&payload(&NewDeviceApproval { new_device_key: vec![4; 66], ..replacing })).is_err(), "a key is at most 65 bytes");
}

#[derive(Default)]
struct MemStore(Mutex<BTreeMap<RecordId, Vec<u8>>>);

impl Store for MemStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut m = self.0.lock().unwrap_or_else(PoisonError::into_inner);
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
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).get(&id).cloned())
    }
    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

/// Each kind sealed in an `Envelope`, signed with a test device key and appended to an `EventLog`, decodes back from the stored bytes.
#[test]
fn record_kinds2_inv_004() {
    struct V {
        log: EventLog<MemStore>,
        key: SigningKey,
        seq: u64,
        prev: Hash,
    }
    impl Visitor for V {
        fn visit<K: RecordKind + PartialEq + Debug>(&mut self, value: K, _: TagOwner) {
            self.seq += 1;
            let mut env = Envelope::new(rid(0xD1, self.seq), self.seq, self.prev, HOUSE, AuthorId(1), KeyId(1), 1, times(), None, None, &value).expect("a kind with no place requirement seals without one");
            let sig: Signature = self.key.sign(&env.signing_bytes().expect("bytes"));
            env.signature = sig.to_bytes().to_vec();
            let bytes = env.encode().expect("encode");
            assert_eq!(self.log.append(&bytes, self.key.verifying_key()), Ok(Appended::New));
            let stored = self.log.load(env.id).expect("load");
            assert_eq!(stored, env);
            assert_eq!(stored.payload_as::<K>().as_ref(), Ok(&value));
            self.prev = env.hash().expect("hash");
        }
    }
    let mut v = V { log: EventLog::new(MemStore::default(), HOUSE), key: SigningKey::from_slice(&[7u8; 32]).expect("key"), seq: 0, prev: GENESIS };
    samples(&mut v);
    assert_eq!(v.seq, 36);
}

// ---- end to end ----

/// A real P-256 device key behind the key-store port, as the phone signs.
struct Keys(SigningKey);

impl SecureKeyStore for Keys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(self.0.verifying_key().to_sec1_point(false).as_bytes().to_vec())
    }
    fn sign(&self, message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        let sig: Signature = self.0.sign(message);
        Ok(sig.to_bytes().to_vec())
    }
}

/// The owner's phone: the key store signs, `HouseholdStore::apply` stores in the local log. The new kinds have no md-core
/// writer yet (a later unit adds them), so the envelope is sealed here exactly as `md-core` seals one.
struct Phone {
    device: DeviceId,
    keys: Keys,
    store: HouseholdStore<MemStore>,
    house: HouseholdId,
    sent: Vec<Vec<u8>>,
}

impl Phone {
    fn new(device: DeviceId, house: HouseholdId) -> Self {
        let keys = Keys(dev_key(device));
        let mut store = HouseholdStore::new(MemStore::default(), house);
        store.register_device(device, *keys.0.verifying_key());
        Self { device, keys, store, house, sent: Vec::new() }
    }

    fn write<K: RecordKind>(&mut self, kind: &K) {
        let seq = self.sent.len() as u64 + 1;
        let prev = self.sent.last().map_or(GENESIS, |b| Envelope::decode(b).expect("own record").hash().expect("hash"));
        let mut env = Envelope::new(RecordId::new(self.device, Seq::new(seq)), seq, prev, self.house, AuthorId(1), KeyId(1), 1, times(), None, None, kind).expect("envelope");
        env.signature = self.keys.sign(&env.signing_bytes().expect("bytes"), false).expect("sign");
        let bytes = env.encode().expect("encode");
        self.store.apply(&bytes).expect("the local log takes it");
        self.sent.push(bytes);
    }

    fn body(&self) -> String {
        let records = self.sent.iter().map(|b| codec::record_to_wire(&Envelope::decode(b).expect("decode")).expect("wire")).collect();
        serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(self.device.as_u128()), first_seq: 1, records, seen_head: None }).expect("json")
    }
}

struct Writes(Phone, Vec<(u16, Vec<u8>)>);

impl Visitor for Writes {
    fn visit<K: RecordKind + PartialEq + Debug>(&mut self, value: K, _: TagOwner) {
        self.0.write(&value);
        self.1.push((K::TAG.get(), payload(&value)));
    }
}

struct MemDir;

impl Directory for MemDir {
    fn caller<'a>(&'a self, household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move { ct_eq(T_OWNER, token).then_some(Caller { household, device: OWNER, role: Role::Owner }) })
    }
    fn device_key(&self, _household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async move { (device == OWNER).then(|| *dev_key(device).verifying_key()) })
    }
    fn owns_car(&self, _household: HouseholdId, _car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn revoke(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn owner_devices(&self, _household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async { vec![OWNER] })
    }
    fn device_role(&self, _household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<Role>> {
        Box::pin(async move { (device == OWNER).then_some(Role::Owner) })
    }
    fn add_device(&self, _household: HouseholdId, _device: DeviceId, _key: VerifyingKey) -> BoxFuture<'_, bool> {
        Box::pin(async { true })
    }
}

async fn call(app: &Router, method: Method, uri: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", [b"Bearer ".as_slice(), token].concat())
        .header("Idempotency-Key", "k-kinds2")
        .body(Body::from(body.to_owned()))
        .expect("request");
    let res = app.clone().oneshot(req).await.expect("response");
    let status = res.status();
    (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
}

fn uri(h: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(h.as_u128()))
}

/// Writes every kind on a phone, uploads them with `UploadRequest`, pulls as the owner and checks each comes back byte-identical.
async fn upload_and_pull(app: &Router, house: HouseholdId, device: DeviceId, token: &[u8]) {
    let mut w = Writes(Phone::new(device, house), Vec::new());
    samples(&mut w);
    let (phone, expected) = (w.0, w.1);
    let (st, b) = call(app, Method::POST, &uri(house, "records"), token, &phone.body()).await;
    assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    let up: UploadResponse = serde_json::from_slice(&b).expect("upload response");
    assert_eq!(up.accepted as usize, phone.sent.len(), "every record accepted");

    let (st, b) = call(app, Method::GET, &uri(house, "records"), token, "").await;
    assert_eq!(st, StatusCode::OK);
    let page: PullResponse = serde_json::from_slice(&b).expect("pull");
    assert!(!page.more);
    assert_eq!(page.records.len(), phone.sent.len());
    for ((wire, sent), (tag, body)) in page.records.iter().zip(&phone.sent).zip(&expected) {
        let bytes = codec::b64_decode(wire, "record", codec::MAX_RECORD_BYTES).expect("b64");
        assert_eq!(&bytes, sent, "byte-identical to what the phone signed");
        let env = Envelope::decode(&bytes).expect("envelope");
        assert_eq!((env.tag.get(), &env.payload), (*tag, body));
    }
}

/// End to end: each new kind sealed and signed on a test device and uploaded to the running server is stored, comes back byte-identical in the owner's pull, and the upload succeeds.
#[tokio::test]
async fn record_kinds2_inv_005() {
    let mut sessions = Sessions::default();
    sessions.insert(T_OWNER, Session { household: HOUSE });
    let clock = Arc::new(|| ts(0));
    let api = Arc::new(Api::with_state(
        Arc::new(MemDir),
        Arc::new(MemState::new(Arc::new(MemStore::default()))),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
        Arc::new(md_relay::channel::Relay::new()),
        clock,
        "1.0.0",
    ));
    upload_and_pull(&router(api, Arc::new(sessions)), HOUSE, OWNER, T_OWNER).await;
}

/// Same as `record_kinds2_inv_005` over PostgreSQL (`MD_PG_URL`).
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn record_kinds2_pg() {
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let pool = connect(&url, 4).expect("pool");
    migrate(&pool).await.expect("migrate");
    let store = PgStore::new(pool);
    let dir = PgDirectory::new(store.clone());
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let house = HouseholdId::from_u128((nanos << 8) | (1 << 127));
    let device = DeviceId::from_u128((nanos << 8) | (1 << 127) | 1);
    let mut token = [0u8; 32];
    getrandom::fill(&mut token).expect("os random");
    let token: Vec<u8> = token.iter().flat_map(|b| format!("{b:02x}").into_bytes()).collect();
    let key = Keys(dev_key(device)).public_key().expect("public key");
    store.enrol_device(house, device, "owner", &key).await.expect("enrol");
    dir.issue_token(house, device, &token).await.expect("token");
    let mut sessions = Sessions::default();
    sessions.insert(&token, Session { household: house });
    let api = Arc::new(Api::with_state(
        Arc::new(dir),
        Arc::new(PgState::new(store)),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        Arc::new(|| ts(0)),
        "1.0.0",
    ));
    upload_and_pull(&router(api, Arc::new(sessions)), house, device, &token).await;
}
