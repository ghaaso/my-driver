//! Tests of `md-x-ffi-session`: the phone app's session object and pay exports of md-ffi, called as the app calls them (a foreign
//! clock, key store and location port, through `DriverDuty` and the `Session` exports), the queued uploads sent with
//! `UploadRequest` to the running router, and what the server shows: the owner's pull, an outbox notice, the pay-book route, the
//! archive. The PostgreSQL variant needs `MD_PG_URL` (run with `-- --include-ignored`).

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicI64, AtomicU32, AtomicU64, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::future::BoxFuture;
use md_archive::objects::{Archive, MemoryBackend, ObjectId, StaticKeys};
use md_attendance::duty::DutyStarted;
use md_ffi::{
    bindings::{Core, FfiActor, FfiDeviceRole, FfiTimes, Session, Store as FfiStore},
    bridge::{ClockFfi, FfiLocationFix, FfiPosition, LocationSourceFfi, SecureKeyStoreFfi},
    errors::{ClockFfiError, FfiError, LocationSourceFfiError, SecureKeyStoreFfiError},
    x_consent::{consent_decide, contract_sign, terms_accept},
    x_session::DriverDuty,
    x_session_pay::{FfiBudgetRule, FfiPayInput, FfiPayLine, FfiPayPayment, FfiRewardInput, FfiStatement},
};
use md_identity::roles::Role;
use md_ledger::x_record_kinds_2::{MismatchEvent, PayBookTransaction, StatementAnswer};
use md_location::{compress, x_record_kinds::{EmergencyEvent, LocationEvent}};
use md_notify::tiers::Kind;
use md_records::{
    envelope::Envelope,
    kind::RecordKind,
    ports::{Appended, ServerSigner, Store, StoreError},
};
use md_rewards::x_record_kinds::RewardEntry;
use md_server::{
    auth::{Session as AuthSession, Sessions, ct_eq},
    routes::{
        Api, Caller, Directory, PgDirectory, PgState, ServerClock, router,
        flags::{FlagStore, Flags, MemFlagStore},
    },
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId, Seq},
    time::Timestamp,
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
const DAY: i64 = 86_400_000;
const LAT: i32 = 311_000_000;
const LON: i32 = 743_000_000;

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

// ---- the shell's side: what the app's platform code gives the Rust core -------------------------------------------------

/// A real P-256 device key behind the foreign key-store trait.
struct Keys(SigningKey);

impl SecureKeyStoreFfi for Keys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
        Ok(self.0.verifying_key().to_sec1_point(false).as_bytes().to_vec())
    }
    fn sign(&self, message: Vec<u8>, _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
        let sig: Signature = self.0.sign(&message);
        Ok(sig.to_bytes().to_vec())
    }
}

/// The phone's clock, set by the test.
struct Clk(AtomicI64);

impl ClockFfi for Clk {
    fn now_unix_ms(&self) -> Result<i64, ClockFfiError> {
        Ok(self.0.load(Ordering::SeqCst))
    }
}

/// The platform's location port: counts how often the core asks and gives a fix 10 m further on each time.
#[derive(Default)]
struct Source(AtomicU32);

impl Source {
    fn calls(&self) -> u32 {
        self.0.load(Ordering::SeqCst)
    }
}

impl LocationSourceFfi for Source {
    fn poll(&self) -> Result<Option<FfiLocationFix>, LocationSourceFfiError> {
        let n = i32::try_from(self.0.fetch_add(1, Ordering::SeqCst)).expect("small");
        Ok(Some(FfiLocationFix { at_unix_ms: START + i64::from(n) * 1000, position: FfiPosition { lat_e7: LAT + n * 100, lon_e7: LON }, accuracy_m: 10 }))
    }
}

fn id(n: u128) -> Vec<u8> {
    n.to_be_bytes().to_vec()
}

/// One phone: the md-ffi core and session, its key, and the shell's clock.
struct Phone {
    device: DeviceId,
    owner: bool,
    house: HouseholdId,
    keys: Arc<Keys>,
    clock: Arc<Clk>,
    store: Arc<FfiStore>,
    session: Arc<Session>,
}

impl Phone {
    fn new(device: DeviceId, owner: bool) -> Self {
        Self::in_household(device, owner, A)
    }

    fn in_household(device: DeviceId, owner: bool, house: HouseholdId) -> Self {
        let keys = Arc::new(Keys(dev_key(device)));
        let clock = Arc::new(Clk(AtomicI64::new(START + 5)));
        let store = FfiStore::new();
        let core = Core::new(clock.clone(), store.clone(), id(house.as_u128())).expect("core");
        core.register_device(id(device.as_u128()), SecureKeyStoreFfi::public_key(&*keys).expect("public key")).expect("register");
        Self { device, owner, house, keys, clock, store, session: core.session() }
    }

    fn driver() -> Self {
        Self::new(DRIVER_A, false)
    }

    fn owner() -> Self {
        Self::new(OWNER_A, true)
    }

    fn actor(&self) -> FfiActor {
        FfiActor { role: if self.owner { FfiDeviceRole::Owner } else { FfiDeviceRole::Driver }, device: id(self.device.as_u128()), household: id(self.house.as_u128()), author: id(1), key_id: 1, rule_version: 1 }
    }

    fn keys(&self) -> Arc<dyn SecureKeyStoreFfi> {
        self.keys.clone()
    }

    /// Wall time `ms` after START; the monotonic clock is the same figure.
    fn at(&self, ms: i64) -> FfiTimes {
        FfiTimes { elapsed_realtime_ms: u64::try_from(ms).expect("not negative"), boot_id: id(0xB007), wall_unix_ms: START + ms }
    }

    /// The three consent steps a driver takes before the first duty (all through md-ffi).
    fn consent(&self) {
        let (a, k) = (self.actor(), self.keys());
        assert!(consent_decide(self.session.clone(), k.clone(), self.actor(), self.at(1), 6, true, START).expect("consent"));
        assert!(contract_sign(self.session.clone(), k.clone(), self.actor(), self.at(2), START).expect("contract"));
        assert!(terms_accept(self.session.clone(), k, a, self.at(3), START).expect("terms"));
    }

    fn duty(&self, src: &Arc<Source>) -> Arc<DriverDuty> {
        DriverDuty::new(self.session.clone(), src.clone(), self.clock.clone())
    }

    /// The JSON body (`UploadRequest`) of everything the session queued since the last call; `None` when nothing is queued.
    fn body(&self) -> Option<String> {
        let ups = self.session.take_uploads();
        let first = ups.first()?;
        let records = ups.iter().map(|u| codec::record_to_wire(&Envelope::decode(&u.bytes).expect("envelope")).expect("wire")).collect();
        Some(serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(self.device.as_u128()), first_seq: first.seq, records, seen_head: None }).expect("json"))
    }
}

// ---- the server -----------------------------------------------------------------------------------------------------------

struct Server {
    app: Router,
    api: Arc<Api>,
    flags: Arc<Flags>,
    store: Arc<MemFlagStore>,
    clock: Arc<AtomicI64>,
    archive: Arc<Archive<MemoryBackend, StaticKeys, ServerClock>>,
}

impl Server {
    async fn call(&self, method: Method, uri: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
        call(&self.app, method, uri, token, body).await
    }

    /// Uploads what `phone` has queued, if anything.
    async fn send(&self, phone: &Phone, token: &[u8]) {
        if let Some(body) = phone.body() {
            self.post(token, "records", &body).await;
        }
    }

    async fn post(&self, token: &[u8], tail: &str, body: &str) {
        let (st, b) = self.call(Method::POST, &uri(A, tail), token, body).await;
        assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    }

    /// The household log as the owner pulls it.
    async fn pull(&self) -> Vec<Envelope> {
        pull(&self.app, A, T_OWNER_A).await
    }

    async fn notices(&self, token: &[u8]) -> Vec<NoticeDto> {
        notices(&self.app, A, token).await
    }

    async fn pay_book(&self, token: &[u8]) -> Vec<PayBookTransaction> {
        let (st, b) = self.call(Method::GET, &uri(A, "pay-book"), token, "").await;
        assert_eq!(st, StatusCode::OK);
        let v: serde_json::Value = serde_json::from_slice(&b).expect("json");
        v["records"]
            .as_array()
            .expect("records")
            .iter()
            .map(|r| Envelope::decode(&codec::b64_decode(r.as_str().expect("text"), "record", 1 << 20).expect("b64")).expect("envelope").payload_as::<PayBookTransaction>().expect("a pay-book record"))
            .collect()
    }
}

async fn call(app: &Router, method: Method, uri: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
    static N: AtomicU64 = AtomicU64::new(0);
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", [b"Bearer ".as_slice(), token].concat())
        .header("Idempotency-Key", format!("k{}", N.fetch_add(1, Ordering::Relaxed)))
        .body(Body::from(body.to_owned()))
        .expect("request");
    let res = app.clone().oneshot(req).await.expect("response");
    let status = res.status();
    (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
}

async fn pull(app: &Router, house: HouseholdId, token: &[u8]) -> Vec<Envelope> {
    let (st, b) = call(app, Method::GET, &uri(house, "records"), token, "").await;
    assert_eq!(st, StatusCode::OK);
    let page: PullResponse = serde_json::from_slice(&b).expect("pull");
    page.records.iter().map(|w| Envelope::decode(&codec::b64_decode(w, "record", codec::MAX_RECORD_BYTES).expect("b64")).expect("envelope")).collect()
}

async fn notices(app: &Router, house: HouseholdId, token: &[u8]) -> Vec<NoticeDto> {
    let (st, b) = call(app, Method::GET, &uri(house, "outbox"), token, "").await;
    assert_eq!(st, StatusCode::OK);
    serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices
}

fn uri(house: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(house.as_u128()))
}

fn server() -> Server {
    let tokens = vec![
        (T_OWNER_A, Caller { household: A, device: OWNER_A, role: Role::Owner }),
        (T_DRIVER_A, Caller { household: A, device: DRIVER_A, role: Role::Driver }),
        (T_OWNER_A2, Caller { household: A, device: OWNER_A2, role: Role::Owner }),
    ];
    let mut sessions = Sessions::default();
    for (t, c) in &tokens {
        sessions.insert(t, AuthSession { household: c.household });
    }
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst)));
    let store = Arc::new(MemFlagStore::default());
    let flags = Arc::new(Flags::new(store.clone()).with_records());
    let keys = StaticKeys([(A.as_u128(), [7u8; 32])].into_iter().collect());
    let archive = Arc::new(Archive::new(MemoryBackend::default(), keys, ServerClock(now.clone())));
    let api = Arc::new(
        Api::new(Arc::new(Dir(tokens)), Arc::new(MemStore::default()), Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>, Arc::new(md_relay::channel::Relay::new()), now, "1.0.0")
            .with_flags(flags.clone())
            .with_archive(archive.clone()),
    );
    Server { app: router(api.clone(), Arc::new(sessions)), api, flags, store, clock, archive }
}

/// The server's text for a coordinate, as an emergency notice prints it.
fn deg(e7: i32) -> String {
    format!("{}.{:07}", e7 / 10_000_000, e7 % 10_000_000)
}

/// A driver phone on duty: consent given, duty started through the session object, the port asked once.
fn on_duty() -> (Phone, Arc<Source>, Arc<DriverDuty>) {
    let drv = Phone::driver();
    let src = Arc::new(Source::default());
    drv.consent();
    let duty = drv.duty(&src);
    assert!(duty.start(drv.keys(), drv.actor(), drv.at(0)).expect("duty starts"));
    assert!(duty.on_duty());
    (drv, src, duty)
}

/// ffi_session_inv_001 (end to end): through the md-ffi session object with a fake foreign location port, duty starts, the sampler asks every 1 s and stores about one fix per 5 s, and after upload the owner sees the duty start and the trail (MOV-006, OA-11).
#[tokio::test]
async fn ffi_session_inv_001() {
    let s = server();
    let drv = Phone::driver();
    let src = Arc::new(Source::default());
    let duty = drv.duty(&src);
    // Duty start goes through the consent check: with none given it is refused and the port is not asked.
    assert!(matches!(duty.start(drv.keys(), drv.actor(), drv.at(0)), Err(FfiError::Core(_))));
    assert_eq!((src.calls(), duty.on_duty()), (0, false));
    drv.consent();
    assert!(duty.start(drv.keys(), drv.actor(), drv.at(0)).expect("duty starts"));
    assert_eq!(src.calls(), 1, "the start asked the port once");

    let mut asked = 1;
    for sec in 1..30 {
        let tick = duty.tick(drv.at(sec * 1000)).expect("tick");
        assert!(tick.asked && tick.got_fix, "asked every second");
        asked += 1;
        assert_eq!(tick.kept, sec % 5 == 0, "a fix is stored about every 5 s");
    }
    assert_eq!((src.calls(), asked), (30, 30), "one port call each second");
    assert!(!duty.tick(drv.at(29_500)).expect("tick").asked, "half a second later nothing is asked");
    assert!(duty.take_chunks().is_empty(), "the trail chunk seals at the end of duty (300 samples or 5 minutes)");

    drv.clock.0.store(START + 30_000, Ordering::SeqCst);
    assert!(duty.end(drv.keys(), drv.actor(), drv.at(30_000)).expect("duty ends"));
    let chunks = duty.take_chunks();
    assert_eq!(chunks.len(), 1);
    // The app uploads the queued records and the trail chunk.
    s.send(&drv, T_DRIVER_A).await;
    let chunk_id = 0xC001;
    let body = serde_json::to_string(&ChunkUploadRequest { device_id: codec::id_to_hex(DRIVER_A.as_u128()), chunk_id: codec::id_to_hex(chunk_id), sealed: codec::b64_encode(&chunks[0]) }).expect("json");
    let (st, b) = s.call(Method::POST, &uri(A, "chunks"), T_DRIVER_A, &body).await;
    assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    assert!(serde_json::from_slice::<ChunkUploadResponse>(&b).expect("response").stored);

    // The owner's pull shows the duty start (consent first) and the stop event fix; the server reads them as the driver's evidence.
    let log = s.pull().await;
    let start = log.iter().find(|e| e.tag == DutyStarted::TAG).expect("the owner sees the duty start");
    assert_eq!(start.id.device(), DRIVER_A);
    let stop = log.iter().find(|e| e.tag == LocationEvent::TAG).expect("the owner sees the stop event");
    assert_eq!(stop.payload_as::<LocationEvent>().expect("decodes").fix.accuracy_m, 10);
    assert_eq!(s.flags.pass(&s.api, A, None).await.expect("pass").skipped, 0);
    // The trail: the archive holds the sealed chunk, and it decodes to the fixes the sampler stored, 5 s apart.
    let stored = s.archive.get(A, ObjectId::of(&chunks[0])).await.expect("archive").expect("the household's archive holds the trail chunk");
    let fixes = compress::decode(&stored).expect("decodes");
    assert_eq!(fixes.iter().map(|f| f.elapsed_ms).collect::<Vec<_>>(), vec![0, 5_000, 10_000, 15_000, 20_000, 25_000]);
    // Only the driver's own device uploads a trail.
    let (st, _) = s.call(Method::POST, &uri(A, "chunks"), T_OWNER_A, &body).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
}

/// ffi_session_inv_002 (end to end): an emergency through the session on duty gives each owner device one urgent notice with the latest fix; off duty it is refused with nothing appended, with no on_duty flag from the app (WATCH-009).
#[tokio::test]
async fn ffi_session_inv_002() {
    let s = server();
    let drv = Phone::driver();
    let src = Arc::new(Source::default());
    let duty = drv.duty(&src);
    // Before the start the session is off duty: refused, nothing appended.
    let before = drv.store.record_count();
    assert!(matches!(duty.emergency(drv.keys(), drv.actor(), drv.at(1), 0), Err(FfiError::Core(_))));
    assert_eq!(drv.store.record_count(), before);
    drv.consent();
    assert!(duty.start(drv.keys(), drv.actor(), drv.at(0)).expect("duty starts"));
    for sec in 1..=3 {
        duty.tick(drv.at(sec * 1000)).expect("tick");
    }
    assert!(duty.emergency(drv.keys(), drv.actor(), drv.at(3_500), 0).expect("on duty"));
    let body = drv.body().expect("queued");
    s.post(T_DRIVER_A, "records", &body).await;
    let latest = LAT + 3 * 100;
    for t in [T_OWNER_A, T_OWNER_A2] {
        let n = s.notices(t).await;
        assert_eq!(n.len(), 1, "one notice for each owner device");
        assert_eq!(n[0].tier, "urgent");
        assert!(n[0].body.contains("accident") && n[0].body.contains(&deg(latest)), "{}", n[0].body);
    }
    assert!(s.notices(T_DRIVER_A).await.is_empty(), "never to the driver");
    s.post(T_DRIVER_A, "records", &body).await;
    assert_eq!(s.notices(T_OWNER_A).await.len(), 1, "the same upload again tells nobody twice");
    let rec = s.pull().await.into_iter().find(|e| e.tag == EmergencyEvent::TAG).expect("stored");
    assert_eq!(rec.payload_as::<EmergencyEvent>().expect("decodes").fix.lat_e7, latest);

    // An owner's device may not write it; an unknown kind is an input error. Nothing is appended by either.
    let own = Phone::owner();
    let own_duty = own.duty(&src);
    assert!(matches!(own_duty.emergency(own.keys(), own.actor(), own.at(1), 0), Err(FfiError::Core(_))));
    let n = drv.store.record_count();
    assert!(matches!(duty.emergency(drv.keys(), drv.actor(), drv.at(4_000), 9), Err(FfiError::InvalidInput(_))));
    // After duty ends it is off duty again: refused, nothing appended.
    duty.end(drv.keys(), drv.actor(), drv.at(5_000)).expect("ends");
    let after_end = drv.store.record_count();
    assert_eq!(after_end, n + 1, "only the stop event fix was added");
    assert!(matches!(duty.emergency(drv.keys(), drv.actor(), drv.at(6_000), 1), Err(FfiError::Core(_))));
    assert_eq!(drv.store.record_count(), after_end);
    assert_eq!(s.notices(T_OWNER_A).await.len(), 1);
}

/// ffi_session_inv_003 (end to end): two emergencies 10 minutes apart give two notices to each owner device, while two routine alerts in 10 minutes stay grouped (WATCH-009).
#[tokio::test]
async fn ffi_session_inv_003() {
    let s = server();
    let (drv, _src, duty) = on_duty();
    duty.tick(drv.at(1_000)).expect("tick");
    assert!(duty.emergency(drv.keys(), drv.actor(), drv.at(2_000), 0).expect("first"));
    s.send(&drv, T_DRIVER_A).await;
    s.clock.store(START + 10 * 60_000, Ordering::SeqCst);
    assert!(duty.emergency(drv.keys(), drv.actor(), drv.at(10 * 60_000), 1).expect("second"));
    s.send(&drv, T_DRIVER_A).await;
    for t in [T_OWNER_A, T_OWNER_A2] {
        let n = s.notices(t).await;
        assert_eq!(n.len(), 2, "every emergency pushes: two notices for each owner device");
        assert!(n[0].body.contains("accident") && n[1].body.contains("breakdown"), "{:?}", n.iter().map(|n| &n.body).collect::<Vec<_>>());
    }
    assert_eq!(s.flags.counted(Kind::DriverEmergency), 2);

    // Routine alerts of one kind about one driver stay grouped: the second, 10 minutes later, queues nothing.
    let r = server();
    assert_eq!(r.flags.observe(&r.api, A, Kind::HardIntegrityFlag, DRIVER_A, "routine alert").await, 2, "one notice for each owner device");
    r.clock.store(START + 10 * 60_000, Ordering::SeqCst);
    assert_eq!(r.flags.observe(&r.api, A, Kind::HardIntegrityFlag, DRIVER_A, "routine alert").await, 0, "grouped into the first push");
    for t in [T_OWNER_A, T_OWNER_A2] {
        assert_eq!(r.notices(t).await.len(), 1);
    }
}

fn pay_input(base: i64) -> FfiPayInput {
    FfiPayInput { base_minor: base, rewards_minor: 0, expenses_minor: 0, terms: vec![], deductions: vec![], paid: vec![], floor_minor: None }
}

/// ffi_session_inv_004 (end to end): through md-ffi, a pay mismatch becomes a signed event and one owner flag, a statement answer reaches the driver's record in the household log, and a reward posts to the ledger (PAY-038, PAY-044, RWD-06).
#[tokio::test]
async fn ffi_session_inv_004() {
    let s = server();
    let (owner, drv) = (Phone::owner(), Phone::driver());
    let run = id(0x77);
    // PAY-038: the same figure writes nothing; a different one is a signed mismatch event; an owner device never writes the check.
    assert!(!drv.session.write_pay_check(drv.keys(), drv.actor(), drv.at(5), run.clone(), 100_000, pay_input(100_000)).expect("check"));
    assert!(drv.session.take_uploads().is_empty());
    assert!(matches!(owner.session.write_pay_check(owner.keys(), owner.actor(), owner.at(5), run.clone(), 1, pay_input(100_000)), Err(FfiError::Core(_))));
    assert!(drv.session.write_pay_check(drv.keys(), drv.actor(), drv.at(5), run, 75_000, pay_input(100_000)).expect("check"));
    s.send(&drv, T_DRIVER_A).await;
    assert_eq!(s.notices(T_OWNER_A).await.iter().map(|n| n.body.clone()).collect::<Vec<_>>(), vec!["The pay check on the driver's phone found a different figure than the signed pay run.".to_owned()], "one notice to the owner");
    assert_eq!(s.store.list(A, false).await.expect("list").iter().filter(|f| f.kind == "HardIntegrityFlag").count(), 1, "one integrity flag");
    assert!(s.notices(T_DRIVER_A).await.is_empty(), "never to the driver");
    let log = s.pull().await;
    let m = log.iter().find(|e| e.tag == MismatchEvent::TAG).expect("the signed mismatch event");
    assert_eq!((m.id.device(), m.payload_as::<MismatchEvent>().expect("decodes").recomputed.minor()), (DRIVER_A, 100_000));
    m.verify(dev_key(DRIVER_A).verifying_key()).expect("signed by the driver device");

    // PAY-044: the driver answers a statement "Not confirmed"; it is signed by the driver, and the server raises the one digest item.
    let statement = || FfiStatement { household: id(A.as_u128()), period_from_unix_ms: START, period_cut_unix_ms: START + 30 * DAY, revision: 1, lines: vec![FfiPayLine { kind: 0, source: None, basis: None, amount_minor: 100_000, applied_minor: 100_000, carried_minor: 0 }], payments: vec![FfiPayPayment { id: id(5), amount_minor: 0 }], advance_balance_minor: 0, loan_balance_minor: 0 };
    assert!(matches!(owner.session.write_statement_answer(owner.keys(), owner.actor(), owner.at(6), statement(), false), Err(FfiError::Core(_))), "the owner device cannot answer for the driver");
    assert!(drv.session.write_statement_answer(drv.keys(), drv.actor(), drv.at(6), statement(), false).expect("answer"));
    s.send(&drv, T_DRIVER_A).await;
    let log = s.pull().await;
    let ans = log.iter().find(|e| e.tag == StatementAnswer::TAG).expect("the answer is in the household log");
    ans.verify(dev_key(DRIVER_A).verifying_key()).expect("signed by the driver device");
    assert!(!ans.payload_as::<StatementAnswer>().expect("decodes").confirmed);
    assert_eq!(s.flags.counted(Kind::PaymentUnanswered), 1, "one digest item");

    // RWD-06: the owner publishes the budget before the period, then approves a reward: it posts to the ledger the driver reads.
    let (start, end) = (10 * DAY, 17 * DAY);
    let rule = || vec![FfiBudgetRule { id: 1, metric: 0, threshold: 9_000, reward_minor: 50_000 }];
    assert!(matches!(drv.session.write_reward_budget(drv.keys(), drv.actor(), drv.at(0), id(1), START + start, START + end, 100_000, 60_000, rule()), Err(FfiError::Core(_))));
    assert!(owner.session.write_reward_budget(owner.keys(), owner.actor(), owner.at(0), id(1), START + start, START + end, 100_000, 60_000, rule()).expect("budget"));
    let reward = |amount: i64| FfiRewardInput { id: id(0x40), goal: None, kind: 0, amount_minor: amount, events: vec![id(100)], week_close_unix_ms: START + end, flag_window_minutes: 2 * 24 * 60 };
    assert!(matches!(owner.session.write_reward(owner.keys(), owner.actor(), owner.at(12 * DAY), id(DRIVER_A.as_u128()), reward(60_001)), Err(FfiError::Core(_))), "over the cap");
    assert!(owner.session.write_reward(owner.keys(), owner.actor(), owner.at(12 * DAY), id(DRIVER_A.as_u128()), reward(50_000)).expect("reward"));
    assert!(matches!(drv.session.write_reward(drv.keys(), drv.actor(), drv.at(12 * DAY), id(DRIVER_A.as_u128()), reward(1)), Err(FfiError::Core(_))));
    s.send(&owner, T_OWNER_A).await;
    let book = s.pay_book(T_DRIVER_A).await;
    assert_eq!(book.len(), 1, "one ledger transaction");
    let wages_payable = book[0].entries.iter().find(|(account, side, _)| (*account, *side) == (7, 1)).expect("wages payable credited");
    assert_eq!(wages_payable.2.minor(), 50_000);
    let rec = s.pull().await.into_iter().find(|e| e.tag == RewardEntry::TAG).expect("the reward record");
    assert_eq!(rec.payload_as::<RewardEntry>().expect("decodes").amount.minor(), 50_000);
}

/// ffi_session_inv_005: the session refuses a second duty start and any duty call after duty end, with an error, never a panic.
#[test]
fn ffi_session_inv_005() {
    let (drv, src, duty) = on_duty();
    let n = drv.store.record_count();
    let calls = src.calls();
    assert!(matches!(duty.start(drv.keys(), drv.actor(), drv.at(1_000)), Err(FfiError::InvalidInput(_))), "a second start");
    assert_eq!((drv.store.record_count(), src.calls()), (n, calls), "nothing written, nothing asked");
    // A malformed boot id is an input error, not a panic.
    let mut bad = drv.at(1_000);
    bad.boot_id = vec![1, 2, 3];
    assert!(matches!(duty.emergency(drv.keys(), drv.actor(), bad, 0), Err(FfiError::InvalidInput(_))));
    duty.end(drv.keys(), drv.actor(), drv.at(2_000)).expect("ends");
    let n = drv.store.record_count();
    let calls = src.calls();
    assert!(matches!(duty.end(drv.keys(), drv.actor(), drv.at(3_000)), Err(FfiError::InvalidInput(_))), "a second end");
    assert!(matches!(duty.tick(drv.at(3_000)), Err(FfiError::InvalidInput(_))), "a tick after the end");
    assert!(matches!(duty.start(drv.keys(), drv.actor(), drv.at(3_000)), Err(FfiError::InvalidInput(_))), "a start after the end");
    assert!(matches!(duty.emergency(drv.keys(), drv.actor(), drv.at(3_000), 0), Err(FfiError::Core(_))), "an emergency after the end");
    assert_eq!((drv.store.record_count(), src.calls(), duty.on_duty()), (n, calls, false));
    // An owner's device cannot start duty.
    let own = Phone::owner();
    let own_duty = own.duty(&src);
    assert!(own_duty.start(own.keys(), own.actor(), own.at(0)).is_err());
}

/// With PostgreSQL (ids 002 and 003): the driver's duty and two emergencies 10 minutes apart go up to the real store; the owner's pull shows the duty start and both emergencies, and the owner's outbox holds two urgent notices.
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn ffi_session_pg() {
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
    let (owner, drv) = (DeviceId::from_u128(fresh()), DeviceId::from_u128(fresh())); // fresh ids: a shared database keeps the rows of earlier runs
    let (t_owner, t_drv) = (format!("tok-{:x}", fresh()).into_bytes(), format!("tok-{:x}", fresh()).into_bytes());
    let dir = PgDirectory::new(store.clone());
    let mut table = Sessions::default();
    let driver_phone = Phone::in_household(drv, false, house);
    for (device, role, t) in [(owner, "owner", &t_owner), (drv, "driver", &t_drv)] {
        let public = Keys(dev_key(device)).public_key().expect("public key");
        store.enrol_device(house, device, role, &public).await.expect("enrol");
        dir.issue_token(house, device, t).await.expect("token");
        table.insert(t, AuthSession { household: house });
    }
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let flags = Arc::new(Flags::new(state.clone()).with_records());
    let api = Arc::new(
        Api::with_state(Arc::new(dir), state, Arc::new(Ed25519Signer::from_seed(&[9; 32])), Arc::new(md_relay::channel::Relay::new()), Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst))), "1.0.0").with_flags(flags),
    );
    let app = router(api, Arc::new(table));
    let src = Arc::new(Source::default());
    driver_phone.consent();
    let duty = driver_phone.duty(&src);
    duty.start(driver_phone.keys(), driver_phone.actor(), driver_phone.at(0)).expect("duty starts");
    duty.tick(driver_phone.at(1_000)).expect("tick");
    duty.emergency(driver_phone.keys(), driver_phone.actor(), driver_phone.at(2_000), 0).expect("first");
    let send = |body: String, t: Vec<u8>| {
        let (app, house) = (app.clone(), house);
        async move {
            let (st, b) = call(&app, Method::POST, &uri(house, "records"), &t, &body).await;
            assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
        }
    };
    send(driver_phone.body().expect("queued"), t_drv.clone()).await;
    clock.store(START + 10 * 60_000, Ordering::SeqCst);
    duty.emergency(driver_phone.keys(), driver_phone.actor(), driver_phone.at(10 * 60_000), 1).expect("second");
    send(driver_phone.body().expect("queued"), t_drv.clone()).await;

    let tags: Vec<_> = pull(&app, house, &t_owner).await.iter().map(|e| e.tag).collect();
    assert!(tags.contains(&DutyStarted::TAG));
    assert_eq!(tags.iter().filter(|t| **t == EmergencyEvent::TAG).count(), 2);
    let owner_notices = notices(&app, house, &t_owner).await;
    assert_eq!(owner_notices.len(), 2, "every emergency pushes");
    assert!(owner_notices.iter().all(|n| n.tier == "urgent"));
    assert!(notices(&app, house, &t_drv).await.is_empty());
}
