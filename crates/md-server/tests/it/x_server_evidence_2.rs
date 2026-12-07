//! Tests of `md-x-server-evidence-2`: after a restart a household with a shift plan is still swept (its missing duty start is
//! noticed with no new upload), and a record signed by a since-revoked owner device keeps that device's role (a flag it raised
//! still counts and holds its face-check photo), while a record signed by a device never in the household is skipped and counted.

use std::{
    collections::{HashMap, HashSet},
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
    rules::{MinuteOfDay, RuleSet, Segment, WeekMask, ZoneId},
};
use md_core::{
    ports::{SecureKeyStore, SecureKeyStoreError},
    store::HouseholdStore,
    x_records::{self as xr, Actor, DeviceRole},
};
use md_face::{
    records::{CheckRecord, Decision, FaceMode, FallbackOutcome, ModelVersion, ScoreBucket},
    x_record_kinds::FaceCheckResult,
};
use md_flags::{
    citations::EvidenceKind,
    engine::{FlagKind, Grade, IntegrityLevel},
    x_record_kinds::{CitedMedia, FlagRaised},
};
use md_identity::roles::Role;
use md_notify::tiers::Kind;
use md_records::{
    chain::GENESIS,
    envelope::{AuthorId, Envelope, Fix, KeyId, TimeFields},
    kind::RecordKind,
    ports::{Appended, ServerSigner, Store, StoreError},
};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{
        Api, Caller, Directory, MemState, PgDirectory, ServerClock, router,
        flags::{FlagStore, Flags, MemFlagStore},
        media::{Media, MemMediaMeta},
    },
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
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

const T_STRANGER: &[u8] = b"token-stranger";
const STRANGER: DeviceId = DeviceId::from_u128(0xee);

/// Fixed tokens; `revoked` devices lose their token and key (as a revoked device does) but keep their role for the evidence
/// reader, and `STRANGER` has a token but is no device of the household (no role).
struct Dir {
    tokens: Vec<(&'static [u8], Caller)>,
    revoked: Mutex<HashSet<DeviceId>>,
}

impl Directory for Dir {
    fn caller<'a>(&'a self, _household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move {
            let found = self.tokens.iter().find(|(t, _)| ct_eq(t, token)).map(|(_, c)| *c)?;
            (!self.revoked.lock().unwrap_or_else(PoisonError::into_inner).contains(&found.device)).then_some(found)
        })
    }
    fn device_key(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async move {
            let live = !self.revoked.lock().unwrap_or_else(PoisonError::into_inner).contains(&device);
            (live && self.tokens.iter().any(|(_, c)| c.household == household && c.device == device)).then(|| *dev_key(device).verifying_key())
        })
    }
    fn owns_car(&self, _household: HouseholdId, _car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn revoke(&self, _household: HouseholdId, device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async move { self.revoked.lock().unwrap_or_else(PoisonError::into_inner).insert(device) })
    }
    fn owner_devices(&self, household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async move {
            let revoked = self.revoked.lock().unwrap_or_else(PoisonError::into_inner).clone();
            self.tokens.iter().filter(|(_, c)| c.household == household && c.role == Role::Owner && !revoked.contains(&c.device)).map(|(_, c)| c.device).collect()
        })
    }
    fn device_role(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<Role>> {
        Box::pin(async move { self.tokens.iter().find(|(_, c)| c.household == household && c.device == device && c.device != STRANGER).map(|(_, c)| c.role) })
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


/// What survives a restart: the household log and its server state (the database's part), the device directory and the photo archive; everything a server keeps in memory is new.
#[derive(Clone)]
struct Shared {
    state: Arc<MemState>,
    dir: Arc<Dir>,
    archive: Arc<Archive<MemoryBackend, StaticKeys, ServerClock>>,
    meta: Arc<MemMediaMeta>,
}

impl Shared {
    fn new(clock: Arc<AtomicI64>) -> Self {
        let tokens = vec![
            (T_OWNER_A, Caller { household: A, device: OWNER_A, role: Role::Owner }),
            (T_DRIVER_A, Caller { household: A, device: DRIVER_A, role: Role::Driver }),
            (T_OWNER_A2, Caller { household: A, device: OWNER_A2, role: Role::Owner }),
            (T_STRANGER, Caller { household: A, device: STRANGER, role: Role::Owner }),
        ];
        let keys = StaticKeys([(A.as_u128(), [7u8; 32])].into_iter().collect());
        let archive = Arc::new(Archive::new(MemoryBackend::default(), keys, ServerClock(now_fn(clock))));
        Self { state: Arc::new(MemState::new(Arc::new(MemStore::default()))), dir: Arc::new(Dir { tokens, revoked: Mutex::default() }), archive, meta: Arc::default() }
    }
}

fn now_fn(clock: Arc<AtomicI64>) -> Arc<dyn Fn() -> Timestamp + Send + Sync> {
    Arc::new(move || Timestamp::from_unix_millis(clock.load(Ordering::SeqCst)))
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

    /// Uploads what `phone` has not sent yet, with `token`.
    async fn send_with(&self, phone: &mut Phone, token: &[u8]) {
        let body = phone.body();
        let (st, b) = self.call(Method::POST, &uri(A, "records"), token, &body).await;
        assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    }

    async fn send_ok(&self, phone: &mut Phone) {
        let token = if phone.device == DRIVER_A { T_DRIVER_A } else { T_OWNER_A };
        self.send_with(phone, token).await;
    }

    async fn notices(&self, token: &[u8]) -> Vec<String> {
        let (st, b) = self.call(Method::GET, &uri(A, "outbox"), token, "").await;
        assert_eq!(st, StatusCode::OK);
        serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices.into_iter().map(|n| n.body).collect()
    }
}

fn uri(h: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(h.as_u128()))
}

/// A server with nothing in memory over `shared` (a restart is a second call with the same `shared` and clock).
fn server_over(shared: &Shared, clock: &Arc<AtomicI64>) -> Server {
    let mut sessions = Sessions::default();
    for (t, c) in &shared.dir.tokens {
        sessions.insert(t, Session { household: c.household });
    }
    let now = now_fn(clock.clone());
    let store = Arc::new(MemFlagStore::default());
    let flags = Arc::new(Flags::new(store.clone()).with_records());
    let media = Arc::new(Media::new(shared.archive.clone(), shared.meta.clone(), store.clone(), now.clone()));
    let api = Arc::new(
        Api::with_state(
            shared.dir.clone(),
            shared.state.clone(),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            now,
            "1.0.0",
        )
        .with_flags(flags.clone())
        .with_media(media.clone()),
    );
    Server { app: router(api.clone(), Arc::new(sessions)), api, flags, store, media, clock: clock.clone() }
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

/// server_evidence2_inv_001: after a restart (a new server over the same store, injected clock), a household with a shift plan and no duty start by the planned time gets its NoDutyStart notice on the first sweep with no new upload.
#[tokio::test]
async fn server_evidence2_inv_001() {
    let (_, due) = planned();
    let clock = Arc::new(AtomicI64::new(START));
    let shared = Shared::new(clock.clone());
    let before = server_over(&shared, &clock);
    let mut own = Phone::owner();
    xr::shift_plan_published(&own.actor(), &own.store, &own.keys, times(1), plan()).expect("plan");
    before.send_ok(&mut own).await;

    // The server restarts: same log, empty memory. Unseeded, its sweep has nothing to look at.
    before.set(due + MIN);
    let after = server_over(&shared, &clock);
    assert_eq!(after.flags.sweep(&after.api).await, 0, "the restart forgot the household");
    assert!(after.notices(T_OWNER_A).await.is_empty());

    // Seeded from the stored households, the first sweep covers it and no upload is needed.
    after.flags.seed(&after.api, &[A]).await;
    assert_eq!(after.flags.sweep(&after.api).await, 1);
    for t in [T_OWNER_A, T_OWNER_A2] {
        assert_eq!(after.notices(t).await.len(), 1, "one NoDutyStart notice for each owner device");
    }
    assert!(after.notices(T_DRIVER_A).await.is_empty(), "never to the driver");
    assert_eq!(after.flags.counted(Kind::NoDutyStart), 1);

    // A household without a plan is seeded too and adds nothing; an unreadable or unknown household is not an error.
    after.flags.seed(&after.api, &[HouseholdId::from_u128(0xb), A]).await;
    assert_eq!(after.flags.sweep(&after.api).await, 1);
    assert_eq!(after.notices(T_OWNER_A).await.len(), 1, "told once");
}

/// server_evidence2_inv_002: a flag raised by an owner device that is revoked afterwards still counts, and a face-check photo it cites is kept while the flag is open, while a record signed by a device never in the household is skipped and counted.
#[tokio::test]
async fn server_evidence2_inv_002() {
    let clock = Arc::new(AtomicI64::new(START));
    let shared = Shared::new(clock.clone());
    let s = server_over(&shared, &clock);
    let photo = b"FACE-CHECK-PHOTO-BYTES".to_vec();
    let photo_id = ObjectId::of(&photo);
    let mut drv = Phone::driver();
    xr::face_check_result(&drv.actor(), &drv.store, &drv.keys, times(3), &face(Decision::Pass, Some(photo_id.0))).expect("face result");
    let face_record = RecordId::new(DRIVER_A, Seq::new(1));
    s.send_ok(&mut drv).await;
    s.media.put(A, ObjectKind::FaceCheckPhoto, Some(face_record), &photo).await.expect("photo");

    // The owner's phone raises a flag citing the photo; the server stores it.
    let mut own = Phone::owner();
    let cited = CitedMedia { content_id: photo_id.0, kind: EvidenceKind::FaceCheckPhoto };
    xr::flag_raised(&own.actor(), &own.store, &own.keys, times(20), &raised(0xF1, vec![], vec![cited])).expect("raised");
    s.send_ok(&mut own).await;

    // The phone is replaced: the old owner device is revoked and can no longer upload.
    assert!(s.api.directory.revoke(A, OWNER_A).await);
    let body = own.body();
    assert_eq!(s.call(Method::POST, &uri(A, "records"), T_OWNER_A, &body).await.0, StatusCode::UNAUTHORIZED);

    // A later pass over the log (the flag rows are rebuilt from it here) still counts the flag, with its citation.
    let later = server_over(&shared, &clock);
    later.set(START + 60 * DAY);
    later.media.put(A, ObjectKind::FaceCheckPhoto, Some(face_record), &photo).await.expect("same photo again");
    later.flags.seed(&later.api, &[A]).await;
    let report = later.flags.pass(&later.api, A, None).await.expect("pass");
    assert_eq!(report.skipped, 0, "nothing the revoked device signed is skipped");
    let stored = later.store.list(A, false).await.expect("list");
    assert_eq!(stored.len(), 1);
    assert_eq!((stored[0].id, stored[0].opened, stored[0].closed, stored[0].driver), (eid(0xF1), ts(20), None, DRIVER_A));
    assert_eq!(stored[0].cites, vec![face_record]);
    assert!(later.media.sweep().await.expect("sweep").is_empty(), "the photo is kept while the flag is open");

    // A record signed by a device that was never in the household is stored, skipped and counted.
    let mut stranger = Phone::new(STRANGER, DeviceRole::Owner);
    stranger.direct(None, None, &raised(0xF9, vec![], vec![]));
    later.send_with(&mut stranger, T_STRANGER).await;
    assert_eq!(later.flags.counted(Kind::OtherNotice), 1, "counted once");
    assert!(later.store.list(A, false).await.expect("list").iter().all(|f| f.id != eid(0xF9)), "and not used");
}

/// With PostgreSQL (ids 001 and 002): a revoked device keeps its role for the evidence reader, a device of another household has none, and the household appears in the start-up list the sweep is seeded from.
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_evidence2_pg() {
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let pool = connect(&url, 4).expect("pool");
    migrate(&pool).await.expect("migrate");
    md_server::routes::idem::migrate_edge(&pool).await.expect("migrate edge");
    let store = PgStore::new(pool);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let (house, other) = (HouseholdId::from_u128((nanos << 8) | (1 << 127)), HouseholdId::from_u128((nanos << 8) | (1 << 127) | 1));
    let (owner, drv) = (DeviceId::from_u128((nanos << 8) | (1 << 127) | 2), DeviceId::from_u128((nanos << 8) | (1 << 127) | 3));
    let key = Keys(dev_key(owner)).public_key().expect("public key");
    store.enrol_device(house, owner, "owner", &key).await.expect("enrol");
    store.enrol_device(house, drv, "driver", &key).await.expect("enrol");
    let dir = PgDirectory::new(store.clone());
    assert!(dir.revoke(house, owner).await);
    assert!(dir.device_key(house, owner).await.is_none(), "a revoked device has no key: it cannot upload");
    assert_eq!(dir.device_role(house, owner).await, Some(Role::Owner), "but the records it signed while active keep its role");
    assert_eq!(dir.device_role(house, drv).await, Some(Role::Driver));
    assert_eq!(dir.device_role(other, owner).await, None, "a device has no role in another household");
    assert_eq!(dir.device_role(house, DeviceId::from_u128(0xdead)).await, None, "a device never in the household has none");
    let all = md_server::routes::idem::all_households(&store).await.expect("households");
    assert!(all.contains(&house) && !all.contains(&other));
}
