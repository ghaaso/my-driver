//! Tests of `md-x-server-evidence` (ADR-009 AD-8 conflicts 6 and 7): the server reads the household's domain records, written
//! here by md-core's own functions (so what a real phone writes is what the server reads), through the flag pass. Duty and
//! face-check records are the driver device's, the shift plan, flags and evidence package the owner device's; a final-pay figure
//! is recomputed before anything is stored. The PostgreSQL test needs `MD_PG_URL` (run with `-- --include-ignored`).

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicI64, AtomicU64, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::future::BoxFuture;
use jiff::civil::{Weekday, date};
use md_archive::objects::{Archive, MemoryBackend, ObjectId, ObjectKind, StaticKeys};
use md_attendance::{
    duty::{DutyKind, DutyRecord, DutyStarted},
    geofence::Fix as DutyFix,
    rules::{MinuteOfDay, RuleSet, Segment, WeekMask, ZoneId},
    x_record_kinds::{DutyEnded, ShiftPlanPublished},
};
use md_core::{
    ports::{SecureKeyStore, SecureKeyStoreError},
    store::HouseholdStore,
    x_records::{self as xr, Actor, DeviceRole, RecordWriteError},
};
use md_face::{
    records::{CheckRecord, Decision, FaceMode, FallbackOutcome, ModelVersion, ScoreBucket},
    x_record_kinds::FaceCheckResult,
};
use md_flags::{
    citations::EvidenceKind,
    engine::{FlagKind, Grade, IntegrityLevel},
    evidence_gap::{CloseEvent, Subject},
    packages::{Anchors, EvidencePackage, Proofs},
    x_record_kinds::{CitedMedia, FlagClosed, FlagRaised},
};
use md_identity::roles::Role;
use md_ledger::{
    final_pay::{FinalInput, LoanSettlement, settle},
    x_record_kinds::FinalPayRecord,
};
use md_notify::tiers::Kind;
use md_records::{
    chain::GENESIS,
    envelope::{AuthorId, Envelope, Fix, KeyId, TimeFields},
    kind::RecordKind,
    merkle::TreeHead,
    ports::{Appended, ServerSigner, Store, StoreError},
    tags::{Tag, TagOwner},
};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{
        Api, Caller, Directory, PgDirectory, PgState, ServerState, ServerClock, router,
        evidence::read_evidence,
        flags::{FlagStore, Flags, MemFlagStore},
        media::{Media, MemMediaMeta},
    },
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    geometry::{LatLon, Latitude, Longitude, Metres},
    ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
    money::Money,
    time::{Minutes, Timestamp},
};
use md_wire::{codec, dto::*};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const OWNER_A: DeviceId = DeviceId::from_u128(0xd1);
const DRIVER_A: DeviceId = DeviceId::from_u128(0xd2);
const OWNER_A2: DeviceId = DeviceId::from_u128(0xd3);
const T_OWNER_A: &[u8] = b"token-owner-a";
const T_DRIVER_A: &[u8] = b"token-driver-a";
const T_OWNER_A2: &[u8] = b"token-owner-a2";
const START: i64 = 1_700_000_000_000;
const MIN: i64 = 60_000;
const DAY: i64 = 86_400_000;

fn dev_key(device: DeviceId) -> SigningKey {
    let mut seed = [3u8; 32];
    seed[0] = u8::try_from(device.as_u128() & 0xFF).expect("low byte");
    SigningKey::from_slice(&seed).expect("seed")
}

#[derive(Default)]
struct MemStore(Mutex<HashMap<RecordId, Vec<u8>>>);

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

struct Dir(Vec<(&'static [u8], Caller)>);

impl Directory for Dir {
    fn caller<'a>(&'a self, _household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move { self.0.iter().find(|(t, _)| ct_eq(t, token)).map(|(_, c)| *c) })
    }
    fn device_key(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async move { self.0.iter().any(|(_, c)| c.household == household && c.device == device).then(|| *dev_key(device).verifying_key()) })
    }
    fn owns_car(&self, _household: HouseholdId, _car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn revoke(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn owner_devices(&self, household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async move { self.0.iter().filter(|(_, c)| c.household == household && c.role == Role::Owner).map(|(_, c)| c.device).collect() })
    }
    fn device_role(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<Role>> {
        Box::pin(async move { self.0.iter().find(|(_, c)| c.household == household && c.device == device).map(|(_, c)| c.role) })
    }
}

/// A real P-256 device key behind the key-store port.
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

fn ts(n: i64) -> Timestamp {
    Timestamp::from_unix_millis(START + n)
}

fn times(n: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: 5_000 + u64::try_from(n.max(0)).expect("small"), boot_id: 0xB007, wall: ts(n), gnss: None, last_anchor: None }
}

fn eid(n: u128) -> EventId {
    EventId::from_u128(n)
}

/// One phone: its device key, its local log (the real md-core store), and how many records it already sent.
struct Phone {
    device: DeviceId,
    role: DeviceRole,
    keys: Keys,
    store: HouseholdStore<MemStore>,
    house: HouseholdId,
    sent: u64,
}

impl Phone {
    fn new(device: DeviceId, role: DeviceRole) -> Self {
        Self::in_household(device, role, A)
    }

    fn in_household(device: DeviceId, role: DeviceRole, house: HouseholdId) -> Self {
        let keys = Keys(dev_key(device));
        let mut store = HouseholdStore::new(MemStore::default(), house);
        store.register_device(device, *keys.0.verifying_key());
        Self { device, role, keys, store, house, sent: 0 }
    }

    fn driver() -> Self {
        Self::new(DRIVER_A, DeviceRole::Driver)
    }

    fn owner() -> Self {
        Self::new(OWNER_A, DeviceRole::Owner)
    }

    fn actor(&self) -> Actor {
        Actor { role: self.role, device: self.device, household: self.house, author: AuthorId(1), key: KeyId(1), rule_version: 1 }
    }

    fn last(&self) -> u64 {
        self.store.store().last_seq(self.device).expect("last").map_or(0, Seq::get)
    }

    fn envelope(&self, seq: u64) -> Envelope {
        let bytes = self.store.store().get(RecordId::new(self.device, Seq::new(seq))).expect("get").expect("the record is in the log");
        Envelope::decode(&bytes).expect("decode")
    }

    /// The next envelope of this device's chain around `kind`, signed by the device's key, appended to the local log: built
    /// directly, so it can be a record md-core would refuse (the wrong role) or carry another version.
    fn direct<K: RecordKind>(&self, place: Option<Fix>, version: Option<u16>, kind: &K) {
        let last = self.last();
        let (prev, lamport) = if last == 0 { (GENESIS, 1) } else { (self.envelope(last).hash().expect("hash"), self.envelope(last).lamport + 1) };
        let mut env = Envelope::new(RecordId::new(self.device, Seq::new(last + 1)), lamport, prev, self.house, AuthorId(1), KeyId(1), 1, times(1), place, None, kind).expect("envelope");
        if let Some(v) = version {
            env.schema_version = v;
        }
        self.sign_and_store(env);
    }

    /// The next envelope with any tag, version and payload bytes.
    fn raw(&self, tag: Tag, version: u16, payload: Vec<u8>) {
        let last = self.last();
        let (prev, lamport) = if last == 0 { (GENESIS, 1) } else { (self.envelope(last).hash().expect("hash"), self.envelope(last).lamport + 1) };
        let env = Envelope {
            id: RecordId::new(self.device, Seq::new(last + 1)),
            lamport,
            prev_hash: prev,
            schema_version: version,
            tag,
            household: self.house,
            author: AuthorId(1),
            key: KeyId(1),
            rule_version: 1,
            times: times(1),
            place: None,
            tree_head_seen: None,
            payload,
            signature: Vec::new(),
        };
        self.sign_and_store(env);
    }

    fn sign_and_store(&self, mut env: Envelope) {
        env.signature = self.keys.sign(&env.signing_bytes().expect("bytes"), false).expect("sign");
        self.store.apply(&env.encode().expect("encode")).expect("the local log takes it");
    }

    /// The JSON body that uploads everything not yet sent.
    fn body(&mut self) -> String {
        let (from, to) = (self.sent + 1, self.last());
        let records = (from..=to).map(|n| codec::record_to_wire(&self.envelope(n)).expect("wire")).collect();
        self.sent = to;
        serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(self.device.as_u128()), first_seq: from, records, seen_head: None }).expect("json")
    }
}

struct Server {
    app: Router,
    api: Arc<Api>,
    flags: Arc<Flags>,
    store: Arc<MemFlagStore>,
    media: Arc<Media>,
    clock: Arc<AtomicI64>,
}

impl Server {
    fn set(&self, ms: i64) {
        self.clock.store(ms, Ordering::SeqCst);
    }

    async fn call(&self, method: Method, uri: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
        static N: AtomicU64 = AtomicU64::new(0);
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("authorization", [b"Bearer ".as_slice(), token].concat())
            .header("Idempotency-Key", format!("k{}", N.fetch_add(1, Ordering::Relaxed)))
            .body(Body::from(body.to_owned()))
            .expect("request");
        let res = self.app.clone().oneshot(req).await.expect("response");
        let status = res.status();
        (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
    }

    /// Uploads what `phone` has not sent yet.
    async fn send(&self, phone: &mut Phone) -> (StatusCode, String) {
        let token = if phone.device == DRIVER_A { T_DRIVER_A } else { T_OWNER_A };
        let body = phone.body();
        let (st, b) = self.call(Method::POST, &uri(A, "records"), token, &body).await;
        (st, String::from_utf8_lossy(&b).into_owned())
    }

    async fn send_ok(&self, phone: &mut Phone) {
        let (st, b) = self.send(phone).await;
        assert_eq!(st, StatusCode::OK, "{b}");
    }

    async fn notices(&self, token: &[u8]) -> Vec<String> {
        let (st, b) = self.call(Method::GET, &uri(A, "outbox"), token, "").await;
        assert_eq!(st, StatusCode::OK);
        serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices.into_iter().map(|n| n.body).collect()
    }

    async fn log_size(&self) -> u64 {
        let (st, b) = self.call(Method::GET, &uri(A, "tree-head"), T_OWNER_A, "").await;
        assert_eq!(st, StatusCode::OK);
        serde_json::from_slice::<TreeHeadDto>(&b).expect("head").size
    }
}

fn uri(h: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(h.as_u128()))
}

fn server() -> Server {
    let tokens = vec![
        (T_OWNER_A, Caller { household: A, device: OWNER_A, role: Role::Owner }),
        (T_DRIVER_A, Caller { household: A, device: DRIVER_A, role: Role::Driver }),
        (T_OWNER_A2, Caller { household: A, device: OWNER_A2, role: Role::Owner }),
    ];
    let mut sessions = Sessions::default();
    for (t, c) in &tokens {
        sessions.insert(t, Session { household: c.household });
    }
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst)));
    let store = Arc::new(MemFlagStore::default());
    let flags = Arc::new(Flags::new(store.clone()).with_records());
    let keys = StaticKeys([(A.as_u128(), [7u8; 32])].into_iter().collect());
    let archive = Arc::new(Archive::new(MemoryBackend::default(), keys, ServerClock(now.clone())));
    let media = Arc::new(Media::new(archive, Arc::new(MemMediaMeta::default()), store.clone(), now.clone()));
    let api = Arc::new(
        Api::new(
            Arc::new(Dir(tokens)),
            Arc::new(MemStore::default()),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            now,
            "1.0.0",
        )
        .with_flags(flags.clone())
        .with_media(media.clone()),
    );
    Server { app: router(api.clone(), Arc::new(sessions)), api, flags, store, media, clock }
}

fn pos() -> LatLon {
    LatLon::new(Latitude::from_e7(311_000_000).expect("lat"), Longitude::from_e7(743_000_000).expect("lon"))
}

fn duty_fix(at: Timestamp) -> DutyFix {
    DutyFix { at, pos: pos(), accuracy: Some(Metres::new(12)), is_mock: false, bssid: None }
}

fn started_at(at: Timestamp) -> DutyStarted {
    DutyStarted { record: DutyRecord { kind: DutyKind::Start, at, fix: duty_fix(at) }, warning: None }
}

fn place() -> Fix {
    Fix { position: pos(), accuracy: Metres::new(12) }
}

fn face(decision: Decision, photo: Option<[u8; 32]>) -> FaceCheckResult {
    let check = CheckRecord {
        at: ts(3),
        mode: FaceMode::SelfieEvidence,
        liveness_passed: true,
        score_bucket: Some(ScoreBucket::from_score(800)),
        decision,
        model: ModelVersion(7),
        attempt_count: 1,
        fallback: FallbackOutcome::NotUsed,
    };
    FaceCheckResult { check, photo }
}

/// A seven-day shift plan from 09:00 to 17:30 (Asia/Karachi), valid long before the test clock.
fn plan() -> RuleSet {
    let seg = Segment::new(MinuteOfDay::from_hm(9, 0).expect("hm"), MinuteOfDay::from_hm(17, 30).expect("hm")).expect("segment");
    let all = [Weekday::Monday, Weekday::Tuesday, Weekday::Wednesday, Weekday::Thursday, Weekday::Friday, Weekday::Saturday, Weekday::Sunday];
    RuleSet::new(date(2023, 1, 2), WeekMask::from_days(&all).expect("mask"), vec![seg], ZoneId::new("Asia/Karachi").expect("zone"), Weekday::Sunday)
        .expect("rules")
        .with_grace(Minutes::new(10))
}

/// The planned start of today's shift (the local day START falls on) and the instant a missing start is noticed (start + grace), in ms.
fn planned() -> (i64, i64) {
    let p = plan();
    let today = p.local_date(ts(0)).expect("date");
    let start = p.planned_segments(today).expect("segments")[0].0.unix_millis();
    (start, start + 10 * MIN)
}

fn raised(flag: u128, records: Vec<RecordId>, media: Vec<CitedMedia>) -> FlagRaised {
    FlagRaised { flag: eid(flag), kind: FlagKind::NoSelfie, grade: Grade::Soft, level: IntegrityLevel::Unlocked, at: ts(20), records, media }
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

/// A package that does not verify: it cites a record and holds no proof of it.
fn bad_package() -> EvidencePackage {
    let head = TreeHead { size: 8, root: [5; 32] };
    EvidencePackage {
        flag: eid(0xF1),
        kind: FlagKind::TimeGap,
        grade: Grade::Soft,
        level: IntegrityLevel::Software,
        at: ts(40),
        reason: "Soft grade for TimeGap on integrity level Software".to_owned(),
        records: vec![RecordId::new(DRIVER_A, Seq::new(1))],
        anchors: Anchors { before: ts(35), after: ts(45) },
        sent_to_driver: true,
        proofs: Proofs { records: vec![], head, employer_head: head, consistency: vec![] },
    }
}

/// server_evidence_inv_001: a flag raised then closed by the owner's device gives stored open and close times, and a face-check photo it cites is kept while the flag is open and deleted 30 days after the close (injected clock).
#[tokio::test]
async fn server_evidence_inv_001() {
    let s = server();
    let photo = b"FACE-CHECK-PHOTO-BYTES".to_vec();
    let photo_id = ObjectId::of(&photo);
    let mut drv = Phone::driver();
    xr::face_check_result(&drv.actor(), &drv.store, &drv.keys, times(3), &face(Decision::Pass, Some(photo_id.0))).expect("face result");
    let face_record = RecordId::new(DRIVER_A, Seq::new(1));
    s.send_ok(&mut drv).await;
    s.media.put(A, ObjectKind::FaceCheckPhoto, Some(face_record), &photo).await.expect("photo");

    // The owner's flag cites the photo by its content id, as the app does; the server finds the record that holds it.
    let mut own = Phone::owner();
    let cited = CitedMedia { content_id: photo_id.0, kind: EvidenceKind::FaceCheckPhoto };
    xr::flag_raised(&own.actor(), &own.store, &own.keys, times(20), &raised(0xF1, vec![], vec![cited])).expect("raised");
    s.send_ok(&mut own).await;
    let stored = s.store.list(A, false).await.expect("list");
    assert_eq!(stored.len(), 1);
    assert_eq!((stored[0].id, stored[0].opened, stored[0].closed), (eid(0xF1), ts(20), None), "open time is the raised record's time");
    assert_eq!(stored[0].cites, vec![face_record]);
    assert_eq!(stored[0].driver, DRIVER_A);

    // Open flag: kept, however old (the 30-days-after-upload backstop is only for photos no flag cites).
    s.set(START + 60 * DAY);
    assert!(s.media.sweep().await.expect("sweep").is_empty(), "kept while the flag is open");

    // The owner closes it at day 60.
    let closed_at = ts(60 * DAY);
    let close = FlagClosed { flag: eid(0xF1), close: CloseEvent::close(Subject::Errand(eid(0xE1)), closed_at, vec![]) };
    xr::flag_closed(&own.actor(), &own.store, &own.keys, times(60 * DAY), &close).expect("closed");
    s.send_ok(&mut own).await;
    let stored = s.store.list(A, false).await.expect("list");
    assert_eq!((stored[0].opened, stored[0].closed), (ts(20), Some(closed_at)), "open and close times are stored");

    s.set(closed_at.unix_millis() + 29 * DAY);
    assert!(s.media.sweep().await.expect("sweep").is_empty(), "29 days after the close: kept");
    s.set(closed_at.unix_millis() + 30 * DAY);
    let done = s.media.sweep().await.expect("sweep");
    assert_eq!(done.iter().map(|d| d.id).collect::<Vec<_>>(), vec![photo_id], "30 days after the close: deleted");
}

/// server_evidence_inv_002: with a shift plan and no duty start by the planned time, each owner device gets one NoDutyStart notice, and none when duty started in time.
#[tokio::test]
async fn server_evidence_inv_002() {
    let (start, due) = planned();
    let s = server();
    let mut own = Phone::owner();
    xr::shift_plan_published(&own.actor(), &own.store, &own.keys, times(1), plan()).expect("plan");
    s.set(due - MIN);
    s.send_ok(&mut own).await;
    for t in [T_OWNER_A, T_OWNER_A2] {
        assert!(s.notices(t).await.is_empty(), "before the planned time plus grace: nothing");
    }
    // No upload comes; the sweep finds the missing start (the household has a plan, so it is looked at).
    s.set(due + MIN);
    assert_eq!(s.flags.sweep(&s.api).await, 1);
    for t in [T_OWNER_A, T_OWNER_A2] {
        assert_eq!(s.notices(t).await.len(), 1, "one NoDutyStart notice for each owner device");
    }
    assert!(s.notices(T_DRIVER_A).await.is_empty(), "never to the driver");
    s.flags.sweep(&s.api).await;
    assert_eq!(s.notices(T_OWNER_A).await.len(), 1, "the same missing start is told once");
    assert_eq!(s.flags.counted(Kind::NoDutyStart), 1, "raised once: the second look is deduplicated by its flag row");

    // Duty started in time (before the planned time plus grace): no notice.
    let s = server();
    let mut own = Phone::owner();
    let mut drv = Phone::driver();
    xr::shift_plan_published(&own.actor(), &own.store, &own.keys, times(1), plan()).expect("plan");
    let at = Timestamp::from_unix_millis(start + 2 * MIN);
    // The server refuses a driver's duty start without consent, contract and terms before it (md-x-server-access).
    let (a, now) = (drv.actor(), Timestamp::from_unix_millis(start));
    let put = |rec: Result<Vec<u8>, md_core::x_consent::ConsentWriteError>| drv.store.apply(&rec.expect("consent record")).map(drop).expect("applied");
    put(md_core::x_consent::build_consent(&a, &drv.store, &drv.keys, times(1), md_consent::notices::Purpose::Monitoring, md_consent::log::Decision::Given, now));
    put(md_core::x_consent::build_contract(&a, &drv.store, &drv.keys, times(1), now));
    put(md_core::x_consent::build_terms(&a, &drv.store, &drv.keys, times(1), now));
    xr::duty_started(&drv.actor(), &drv.store, &drv.keys, times(2), &started_at(at)).expect("duty");
    s.set(due + MIN);
    s.send_ok(&mut drv).await;
    s.send_ok(&mut own).await;
    s.flags.sweep(&s.api).await;
    for t in [T_OWNER_A, T_OWNER_A2] {
        assert!(s.notices(t).await.is_empty(), "duty started in time: no notice");
    }
}

/// server_evidence_inv_003: a failed face-check result gives one FailedFaceCheck notice.
#[tokio::test]
async fn server_evidence_inv_003() {
    let s = server();
    let mut drv = Phone::driver();
    xr::face_check_result(&drv.actor(), &drv.store, &drv.keys, times(1), &face(Decision::Pass, None)).expect("pass");
    s.send_ok(&mut drv).await;
    assert!(s.notices(T_OWNER_A).await.is_empty(), "a check that passed raises nothing");
    xr::face_check_result(&drv.actor(), &drv.store, &drv.keys, times(2), &face(Decision::Fail, None)).expect("fail");
    s.send_ok(&mut drv).await;
    for t in [T_OWNER_A, T_OWNER_A2] {
        assert_eq!(s.notices(t).await.len(), 1, "one notice for each owner device");
    }
    assert!(s.notices(T_DRIVER_A).await.is_empty());
    assert_eq!(s.flags.counted(Kind::FailedFaceCheck), 1);
    // Later passes, long after the watchdog's window, do not tell it again.
    s.set(START + 2 * 60 * MIN);
    xr::duty_ended(&drv.actor(), &drv.store, &drv.keys, times(3), &DutyEnded { record: DutyRecord { kind: DutyKind::Stop, at: ts(3), fix: duty_fix(ts(3)) } }).expect("ended");
    s.send_ok(&mut drv).await;
    assert_eq!(s.notices(T_OWNER_A).await.len(), 1);
}

/// server_evidence_inv_004: an evidence package that fails `verify` gives a hard observation and is not trusted.
#[tokio::test]
async fn server_evidence_inv_004() {
    let s = server();
    let mut own = Phone::owner();
    let package = bad_package();
    assert!(package.verify().is_err());
    xr::evidence_package(&own.actor(), &own.store, &own.keys, times(1), &package).expect("package");
    // The reader on its own: no package reaches md-flags, and the failed check is a hard observation about the carrying record.
    let envs = vec![own.envelope(1)];
    let roles = HashMap::from([(OWNER_A, Role::Owner)]);
    let read = read_evidence(A, &envs, &roles, ts(0));
    assert!(read.evidence.packages.is_empty(), "never trusted");
    assert_eq!(read.evidence.observations.len(), 1);
    assert_eq!(read.evidence.observations[0].kind, FlagKind::ConsistencyProofFailed);
    assert_eq!(read.evidence.observations[0].evidence, vec![RecordId::new(OWNER_A, Seq::new(1))]);
    // Through the server: a hard notice for each owner device, and no flag stored under the package's own flag id.
    s.send_ok(&mut own).await;
    for t in [T_OWNER_A, T_OWNER_A2] {
        assert_eq!(s.notices(t).await.len(), 1, "a hard integrity notice for each owner device");
    }
    assert_eq!(s.flags.counted(Kind::HardIntegrityFlag), 1);
    let stored = s.store.list(A, false).await.expect("list");
    assert!(stored.iter().all(|f| f.id != package.flag), "the package's flag was not opened from it");
    assert_eq!(stored.iter().map(|f| f.kind.as_str()).collect::<Vec<_>>(), vec!["ConsistencyProofFailed"]);
}

/// server_evidence_inv_005: an upload whose final-pay figure differs from `settle` of its input is refused with 409 and nothing is stored, while a matching one is accepted, and a final-pay record the server cannot decode (a newer version or a bad payload) is also refused with 409 and nothing is stored.
#[tokio::test]
async fn server_evidence_inv_005() {
    let s = server();
    let input = pay_input();
    let good = FinalPayRecord { input, pay: settle(&input).expect("settle") };
    let mut wrong = good.clone();
    wrong.pay.payable = Money::from_minor(wrong.pay.payable.minor() + 1);

    // A differing figure, after a valid record in the same upload: the whole upload is refused.
    let mut own = Phone::owner();
    xr::flag_raised(&own.actor(), &own.store, &own.keys, times(1), &raised(0xF1, vec![RecordId::new(DRIVER_A, Seq::new(1))], vec![])).expect("raised");
    own.direct(None, None, &wrong);
    let (st, body) = s.send(&mut own).await;
    assert_eq!(st, StatusCode::CONFLICT, "{body}");
    assert!(body.contains("final-pay-mismatch"), "a stable problem type: {body}");
    assert_eq!(s.log_size().await, 0, "nothing from the upload is stored");
    assert!(s.store.list(A, false).await.expect("list").is_empty());

    // A newer version, and a payload that does not decode: refused the same way.
    for (version, payload) in [(2u16, None), (1u16, Some(vec![0x81, 0x01]))] {
        let mut own = Phone::owner();
        match payload {
            None => own.direct(None, Some(version), &good),
            Some(p) => own.raw(FinalPayRecord::TAG, version, p),
        }
        let (st, body) = s.send(&mut own).await;
        assert_eq!(st, StatusCode::CONFLICT, "version {version}: {body}");
        assert!(body.contains("final-pay-mismatch"));
        assert_eq!(s.log_size().await, 0);
    }

    // The figure md-core wrote, which is `settle` of the input: accepted and stored.
    let mut own = Phone::owner();
    xr::final_pay(&own.actor(), &own.store, &own.keys, times(1), input).expect("final pay");
    s.send_ok(&mut own).await;
    assert_eq!(s.log_size().await, 1);
}

/// server_evidence_inv_006: a record of an unknown kind or newer version is stored and skipped, and the upload succeeds; so is a record of a known kind and version whose payload fails to decode, and it is counted as an observation.
#[tokio::test]
async fn server_evidence_inv_006() {
    let s = server();
    let mut own = Phone::owner();
    own.raw(Tag::new(TagOwner::Flags, 99), 1, vec![0x81, 0x01]); // a kind this server does not know
    own.direct(None, Some(2), &raised(0xF2, vec![RecordId::new(DRIVER_A, Seq::new(1))], vec![])); // a newer version of a known kind
    let (st, body) = s.send(&mut own).await;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(s.log_size().await, 2, "both are stored");
    assert!(s.store.list(A, false).await.expect("list").is_empty(), "and skipped: no flag came of them");
    assert_eq!(s.flags.counted(Kind::OtherNotice), 0, "an unknown kind or a newer version is no observation");

    // A known kind and version with a bad payload: stored, skipped, counted; the upload still succeeds.
    own.raw(FlagRaised::TAG, 1, vec![0x81, 0x01]);
    let (st, body) = s.send(&mut own).await;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(s.log_size().await, 3);
    assert!(s.store.list(A, false).await.expect("list").iter().all(|f| f.kind == "SkippedRecord"), "no raised flag came of it");
    assert_eq!(s.flags.counted(Kind::OtherNotice), 1, "counted as one observation");
    for t in [T_OWNER_A, T_OWNER_A2] {
        assert!(s.notices(t).await.is_empty(), "an observation of this tier is counted, not pushed");
    }
    // A good record after them still works, and the bad one is not counted again.
    xr::flag_raised(&own.actor(), &own.store, &own.keys, times(5), &raised(0xF3, vec![RecordId::new(DRIVER_A, Seq::new(1))], vec![])).expect("raised");
    s.send_ok(&mut own).await;
    assert_eq!(s.flags.counted(Kind::OtherNotice), 1);
    assert!(s.store.list(A, false).await.expect("list").iter().any(|f| f.id == eid(0xF3)));
}

/// server_evidence_inv_007: md-core refuses duty started, duty ended and face-check result on an owner device and appends nothing; and a duty started envelope signed by an owner device, built directly, is stored, skipped by the reader (it does not stop a NoDutyStart notice) and counted.
#[tokio::test]
async fn server_evidence_inv_007() {
    let (start, due) = planned();
    let own = Phone::owner();
    let a = own.actor();
    let refused = |r: Result<_, RecordWriteError>| matches!(r, Err(RecordWriteError::RoleRefused { role: DeviceRole::Owner, .. }));
    let ended = DutyEnded { record: DutyRecord { kind: DutyKind::Stop, at: ts(3), fix: duty_fix(ts(3)) } };
    assert!(refused(xr::duty_started(&a, &own.store, &own.keys, times(1), &started_at(ts(1))).map(drop)));
    assert!(refused(xr::duty_ended(&a, &own.store, &own.keys, times(1), &ended).map(drop)));
    assert!(refused(xr::face_check_result(&a, &own.store, &own.keys, times(1), &face(Decision::Pass, None)).map(drop)));
    assert!(refused(xr::build_duty_started(&a, &own.store, &own.keys, times(1), &started_at(ts(1))).map(drop)));
    assert_eq!(own.last(), 0, "nothing was appended");

    // The server applies the rule again: an owner device's duty start does not count as a start.
    let s = server();
    let mut own = Phone::owner();
    xr::shift_plan_published(&own.actor(), &own.store, &own.keys, times(1), plan()).expect("plan");
    own.direct(Some(place()), None, &started_at(Timestamp::from_unix_millis(start + MIN)));
    own.direct(None, None, &face(Decision::Fail, None));
    s.set(due + MIN);
    s.send_ok(&mut own).await;
    assert_eq!(s.log_size().await, 3, "all stored");
    for t in [T_OWNER_A, T_OWNER_A2] {
        let told = s.notices(t).await;
        assert_eq!(told.len(), 1, "the missing start is still noticed, and the owner-signed face check raises nothing: {told:?}");
    }
    assert_eq!(s.flags.counted(Kind::NoDutyStart), 1);
    assert_eq!(s.flags.counted(Kind::FailedFaceCheck), 0);
    assert_eq!(s.flags.counted(Kind::OtherNotice), 2, "the two skipped records are counted");

    // And the other way: a driver device's shift plan or raised flag is skipped too.
    let mut drv = Phone::driver();
    drv.direct(None, None, &ShiftPlanPublished(plan()));
    drv.direct(None, None, &raised(0xF9, vec![], vec![]));
    s.send_ok(&mut drv).await;
    assert_eq!(s.flags.counted(Kind::OtherNotice), 4);
    assert!(s.store.list(A, false).await.expect("list").iter().all(|f| f.id != eid(0xF9)));
}

/// With PostgreSQL: the roles come from `md_devices`, a failed face check reaches the owner's outbox, a final-pay figure that differs is refused with 409 and nothing stored, and a raised flag is kept with its times (ids 001, 003, 005).
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_evidence_pg() {
    static N: AtomicU64 = AtomicU64::new(0);
    let fresh = || {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        ((nanos << 16) | u128::from(N.fetch_add(1, Ordering::Relaxed) + 1)) | (1 << 127)
    };
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let pool = connect(&url, 8).expect("pool");
    migrate(&pool).await.expect("migrate");
    md_server::routes::idem::migrate_edge(&pool).await.expect("migrate edge");
    let store = PgStore::new(pool);
    let state = Arc::new(PgState::new(store.clone()));
    let house = HouseholdId::from_u128(fresh());
    let (owner, drv) = (DeviceId::from_u128(fresh()), DeviceId::from_u128(fresh()));
    let (t_owner, t_drv) = (format!("tok-{:x}", fresh()).into_bytes(), format!("tok-{:x}", fresh()).into_bytes());
    let dir = PgDirectory::new(store.clone());
    let mut table = Sessions::default();
    let mut owner_phone = Phone::in_household(owner, DeviceRole::Owner, house);
    let mut driver_phone = Phone::in_household(drv, DeviceRole::Driver, house);
    for (phone, role, t) in [(&owner_phone, "owner", &t_owner), (&driver_phone, "driver", &t_drv)] {
        store.enrol_device(house, phone.device, role, &phone.keys.public_key().expect("public key")).await.expect("enrol");
        dir.issue_token(house, phone.device, t).await.expect("token");
        table.insert(t, Session { household: house });
    }
    assert_eq!(dir.device_role(house, owner).await, Some(Role::Owner));
    assert_eq!(dir.device_role(house, drv).await, Some(Role::Driver));
    assert_eq!(dir.device_role(HouseholdId::from_u128(fresh()), drv).await, None, "a device has no role in another household");
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let flags = Arc::new(Flags::new(state.clone()).with_records());
    let api = Arc::new(
        Api::with_state(
            Arc::new(dir),
            state.clone(),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])),
            Arc::new(md_relay::channel::Relay::new()),
            Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst))),
            "1.0.0",
        )
        .with_flags(flags.clone()),
    );
    let app = router(api, Arc::new(table));
    let call = |method: Method, tail: String, token: Vec<u8>, body: String| {
        let app = app.clone();
        async move {
            let req = Request::builder()
                .method(method)
                .uri(format!("/v1/households/{}/{tail}", codec::id_to_hex(house.as_u128())))
                .header("authorization", [b"Bearer ".as_slice(), &token].concat())
                .header("Idempotency-Key", format!("k{:x}", fresh()))
                .body(Body::from(body))
                .expect("request");
            let res = app.oneshot(req).await.expect("response");
            let st = res.status();
            (st, String::from_utf8_lossy(&to_bytes(res.into_body(), usize::MAX).await.expect("body")).into_owned())
        }
    };
    // A failed face check by the driver device: one notice in the owner's outbox.
    xr::face_check_result(&driver_phone.actor(), &driver_phone.store, &driver_phone.keys, times(1), &face(Decision::Fail, None)).expect("fail");
    let (st, b) = call(Method::POST, "records".to_owned(), t_drv.clone(), driver_phone.body()).await;
    assert_eq!(st, StatusCode::OK, "{b}");
    assert_eq!(state.outbox(house, owner).await.expect("outbox").len(), 1, "one FailedFaceCheck notice for the owner");
    assert!(state.outbox(house, drv).await.expect("outbox").is_empty());

    // A raised flag keeps its open time.
    let rec = RecordId::new(drv, Seq::new(1));
    xr::flag_raised(&owner_phone.actor(), &owner_phone.store, &owner_phone.keys, times(20), &raised(0xF1, vec![rec], vec![])).expect("raised");
    let (st, b) = call(Method::POST, "records".to_owned(), t_owner.clone(), owner_phone.body()).await;
    assert_eq!(st, StatusCode::OK, "{b}");
    let kept: Vec<_> = state.list(house, false).await.expect("list").into_iter().filter(|f| f.id == eid(0xF1)).collect();
    assert_eq!(kept.len(), 1);
    assert_eq!((kept[0].opened, kept[0].closed, kept[0].cites.clone()), (ts(20), None, vec![rec]));

    // A final-pay figure that differs: 409, nothing stored.
    let input = pay_input();
    let mut wrong = FinalPayRecord { input, pay: settle(&input).expect("settle") };
    wrong.pay.payable = Money::from_minor(wrong.pay.payable.minor() + 1);
    owner_phone.direct(None, None, &wrong);
    let before = state.records(house).await.expect("records").len();
    let (st, b) = call(Method::POST, "records".to_owned(), t_owner.clone(), owner_phone.body()).await;
    assert_eq!(st, StatusCode::CONFLICT, "{b}");
    assert!(b.contains("final-pay-mismatch"));
    assert_eq!(state.records(house).await.expect("records").len(), before, "nothing stored");
}
