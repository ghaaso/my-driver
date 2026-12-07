//! Tests of `md-x-core-location`: the phone's use of md-location, end to end. Each end-to-end test calls the md-core function the
//! way the phone app does (`md_core::x_location`: role rule, sign through `SecureKeyStore`, apply through `HouseholdStore`),
//! uploads the signed record with `UploadRequest` to the running router and checks what the server shows: the owner's pull, an
//! outbox notice, the find signal. The PostgreSQL variant needs `MD_PG_URL` (run with `-- --include-ignored`).

use std::{
    cell::Cell,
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
use md_attendance::{duty::DutySession, geofence::Fix as DutyFix};
use md_core::{
    driver::live_tap,
    ports::{Clock, ClockError, LocationFix, LocationSource, LocationSourceError, SecureKeyStore, SecureKeyStoreError},
    store::HouseholdStore,
    x_location::{self as loc, EmergencyKind, FindNotice, LocationError, Step, Tracker},
    x_records::{Actor, DeviceRole},
};
use md_identity::roles::Role;
use md_location::{
    sampler::{Context, FAST_INTERVAL_MS, Priority, SamplerState, TRAIL_INTERVAL_MS},
    x_record_kinds::{EmergencyEvent, FindRecord, HarshDriving, LocationEvent, ParkedFix},
};
use md_records::{
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    kind::RecordKind,
    ports::{Appended, ServerSigner, Store, StoreError},
};
use md_sensing::harsh::{HarshEvent, HarshKind, HarshLevel};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{Api, Caller, Directory, PgDirectory, PgState, flags::{Flags, MemFlagStore}, router},
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    geometry::{LatLon, Latitude, Longitude, Metres},
    ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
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
    fn owns_car(&self, household: HouseholdId, car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async move { household.as_u128() == car })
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

/// The phone's clock port, fixed by the test.
struct Clk(AtomicI64);

impl Clock for Clk {
    fn now(&self) -> Result<Timestamp, ClockError> {
        Ok(Timestamp::from_unix_millis(self.0.load(Ordering::SeqCst)))
    }
}

/// The platform's location port; counts how often the core asks, and gives a fix 10 m further on each time.
struct Source {
    calls: Cell<u32>,
}

impl LocationSource for Source {
    fn poll(&self) -> Result<Option<LocationFix>, LocationSourceError> {
        let n = self.calls.get();
        self.calls.set(n + 1);
        Ok(Some(LocationFix { at: ts(i64::from(n) * 1000), position: pos(LAT + i32::try_from(n).expect("small") * 100), accuracy: Metres::new(10) }))
    }
}

fn pos(lat_e7: i32) -> LatLon {
    LatLon::new(Latitude::from_e7(lat_e7).expect("lat"), Longitude::from_e7(LON).expect("lon"))
}

fn ts(n: i64) -> Timestamp {
    Timestamp::from_unix_millis(START + n)
}

fn times(n: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: 5_000 + u64::try_from(n.max(0)).expect("small"), boot_id: 0xB007, wall: ts(n), gnss: None, last_anchor: None }
}

/// One phone: its key, its local log (the real md-core store), and how many records it already sent.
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
        Self::in_household(device, role, A, dev_key(device))
    }

    fn in_household(device: DeviceId, role: DeviceRole, house: HouseholdId, key: SigningKey) -> Self {
        let keys = Keys(key);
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
        let bytes = self.store.store().get(RecordId::new(self.device, Seq::new(seq))).expect("get").expect("in the log");
        Envelope::decode(&bytes).expect("decode")
    }

    /// Applies bytes built by md-core to the local log, as the phone's session does.
    fn apply(&self, bytes: Result<Vec<u8>, LocationError>) {
        loc::commit(&self.store, &bytes.expect("built")).expect("the local log takes it");
    }

    /// The JSON body that uploads everything not yet sent (`UploadRequest`).
    fn body(&mut self) -> String {
        let (from, to) = (self.sent + 1, self.last());
        let records = (from..=to).map(|n| codec::record_to_wire(&self.envelope(n)).expect("wire")).collect();
        self.sent = to;
        serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(self.device.as_u128()), first_seq: from, records, seen_head: None }).expect("json")
    }

    fn token(&self) -> &'static [u8] {
        match self.device {
            DRIVER_A => T_DRIVER_A,
            _ => T_OWNER_A,
        }
    }
}

struct Server {
    app: Router,
    api: Arc<Api>,
    flags: Arc<Flags>,
}

impl Server {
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
    async fn send(&self, phone: &mut Phone) {
        let body = phone.body();
        self.post_records(phone.token(), &body).await;
    }

    async fn post_records(&self, token: &[u8], body: &str) {
        let (st, b) = self.call(Method::POST, &uri("records"), token, body).await;
        assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    }

    /// The household log as the owner pulls it.
    async fn pull(&self) -> Vec<Envelope> {
        let (st, b) = self.call(Method::GET, &uri("records"), T_OWNER_A, "").await;
        assert_eq!(st, StatusCode::OK);
        let page: PullResponse = serde_json::from_slice(&b).expect("pull");
        page.records.iter().map(|w| Envelope::decode(&codec::b64_decode(w, "record", codec::MAX_RECORD_BYTES).expect("b64")).expect("envelope")).collect()
    }

    async fn notices(&self, token: &[u8]) -> Vec<NoticeDto> {
        let (st, b) = self.call(Method::GET, &uri("outbox"), token, "").await;
        assert_eq!(st, StatusCode::OK);
        serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices
    }

    async fn ack(&self, token: &[u8], up_to_seq: u64) {
        let (st, _) = self.call(Method::POST, &uri("outbox/ack"), token, &serde_json::to_string(&AckRequest { up_to_seq }).expect("json")).await;
        assert_eq!(st, StatusCode::OK);
    }
}

fn uri(tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(A.as_u128()))
}

fn car_uri(tail: &str) -> String {
    format!("/v1/households/{}/cars/{}/{tail}", codec::id_to_hex(A.as_u128()), codec::id_to_hex(A.as_u128()))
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
    let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(clock.load(Ordering::SeqCst)));
    let flags = Arc::new(Flags::new(Arc::new(MemFlagStore::default())).with_records());
    let api = Arc::new(
        Api::new(
            Arc::new(Dir(tokens)),
            Arc::new(MemStore::default()),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            now,
            "1.0.0",
        )
        .with_flags(flags.clone()),
    );
    Server { app: router(api.clone(), Arc::new(sessions)), api, flags }
}

fn open_duty(clock: &Clk) -> DutySession {
    let mut duty = DutySession::default();
    let at = clock.now().expect("now");
    duty.start(live_tap(clock).expect("tap"), DutyFix { at, pos: pos(LAT), accuracy: Some(Metres::new(12)), is_mock: false, bssid: None }, None).expect("duty starts");
    duty
}

/// Runs the tracker for `seconds` one-second steps on duty and returns it.
fn drive(tracker: &mut Tracker, src: &Source, clock: &Clk, from_s: u64, seconds: u64) {
    for s in from_s..from_s + seconds {
        tracker.step(true, false, s * 1000, src, clock).expect("step");
    }
}

/// core_location_inv_001: moving on duty, the sampler asks every 1 s and the stored trail keeps one fix about every 5 s (MOV-006, OA-11).
#[test]
fn core_location_inv_001() {
    let (src, clock) = (Source { calls: Cell::new(0) }, Clk(AtomicI64::new(START)));
    let mut tracker = Tracker::new(SamplerState::Moving);
    // The request itself: HIGH priority, every second.
    let ctx = Context { on_duty: true, employer_watching_live: false, find_open_since_ms: None };
    let req = tracker.sampler_mut().request(ctx, 0).expect("on duty");
    assert_eq!((req.priority, req.interval_ms), (Priority::High, FAST_INTERVAL_MS));
    assert_eq!(FAST_INTERVAL_MS, 1_000);

    drive(&mut tracker, &src, &clock, 0, 30);
    assert_eq!(src.calls.get(), 30, "one port call each second");
    let kept: Vec<u64> = tracker.trail().iter().map(|f| f.elapsed_ms).collect();
    assert_eq!(kept, vec![0, 5_000, 10_000, 15_000, 20_000, 25_000], "one stored fix about every 5 s");
    assert!(kept.windows(2).all(|w| w[1] - w[0] == TRAIL_INTERVAL_MS));

    // Half a second later nothing is asked; off duty with no find session nothing is asked at all.
    assert_eq!(tracker.step(true, false, 29_500, &src, &clock).expect("step"), Step::Waiting);
    assert_eq!(tracker.step(false, false, 40_000, &src, &clock).expect("step"), Step::Idle);
    assert_eq!(src.calls.get(), 30);
}

/// core_location_inv_002: duty start writes an event fix with accuracy and is_mock, and after upload the owner's pull shows it (MOV-001, end to end).
#[tokio::test]
async fn core_location_inv_002() {
    let s = server();
    let (src, clock) = (Source { calls: Cell::new(0) }, Clk(AtomicI64::new(START)));
    let mut drv = Phone::driver();
    let mut tracker = Tracker::new(SamplerState::Moving);
    let duty = open_duty(&clock);
    drive(&mut tracker, &src, &clock, 0, 1);
    // The latest fix, flagged mock by the platform, is what the duty tap records.
    let mut fix = *tracker.latest().expect("a fix");
    fix.is_mock = true;
    drv.apply(loc::duty_event(&drv.actor(), &drv.store, &drv.keys, times(1), &fix, Some([1, 2, 3, 4, 5, 6])));
    assert!(duty.open_since().is_some());
    s.send(&mut drv).await;

    let log = s.pull().await;
    let rec = log.iter().find(|e| e.tag == LocationEvent::TAG).expect("the owner's pull shows the event fix");
    let ev = rec.payload_as::<LocationEvent>().expect("decodes");
    assert_eq!((ev.fix.accuracy_m, ev.fix.is_mock, ev.bssid), (10, true, Some([1, 2, 3, 4, 5, 6])));
    assert_eq!((ev.fix.lat_e7, ev.fix.lon_e7), (LAT, LON));
    assert_eq!(rec.id.device(), DRIVER_A);
    assert_eq!(s.flags.pass(&s.api, A, None).await.expect("pass").skipped, 0, "the server reads it as the driver's own evidence");

    // An owner device may not write it: refused before anything is signed.
    let own = Phone::owner();
    assert!(matches!(loc::duty_event(&own.actor(), &own.store, &own.keys, times(2), &fix, None), Err(LocationError::RoleRefused(DeviceRole::Owner))));
    assert_eq!(own.last(), 0);
}

/// core_location_inv_003: a trip's last stop saves a parked fix with its photo id, and the owner reads it from the server (OA-5, FIND-006, end to end).
#[tokio::test]
async fn core_location_inv_003() {
    let s = server();
    let (src, clock) = (Source { calls: Cell::new(0) }, Clk(AtomicI64::new(START)));
    let mut drv = Phone::driver();
    let mut tracker = Tracker::new(SamplerState::Moving);
    drive(&mut tracker, &src, &clock, 0, 20);
    let trip = EventId::from_u128(0x7219);
    let photo = [0x42u8; 32];
    // The last stop began at 10 s; the trail has fixes at 10 s, 15 s: the best accuracy (equal here) and the earliest wins.
    let bytes = loc::parked_fix(&drv.actor(), &drv.store, &drv.keys, times(20), trip, tracker.trail(), 10_000, Some(photo)).expect("parked").expect("a usable fix");
    drv.apply(Ok(bytes));
    // A stop with no usable fix writes nothing.
    assert!(loc::parked_fix(&drv.actor(), &drv.store, &drv.keys, times(21), trip, tracker.trail(), 900_000, None).expect("parked").is_none());
    assert_eq!(drv.last(), 1);
    s.send(&mut drv).await;

    let log = s.pull().await;
    let rec = log.iter().find(|e| e.tag == ParkedFix::TAG).expect("the owner reads the parked fix");
    let parked = rec.payload_as::<ParkedFix>().expect("decodes");
    assert_eq!((parked.trip, parked.photo, parked.fix.lat_e7), (trip, Some(photo), LAT + 1000));
    assert_eq!(s.flags.pass(&s.api, A, None).await.expect("pass").skipped, 0);
}

/// core_location_inv_004: an owner opens a find session, the driver phone learns it from the server, its fixes become one find record when the session closes, and closing stops the signal (FIND-002, FIND-003, end to end).
#[tokio::test]
async fn core_location_inv_004() {
    let s = server();
    let (src, clock) = (Source { calls: Cell::new(0) }, Clk(AtomicI64::new(START)));
    let mut drv = Phone::driver();
    let mut tracker = Tracker::new(SamplerState::Stopped);
    // The server knows this driver device once it has uploaded (here: its duty event).
    let duty = open_duty(&clock);
    drv.apply(loc::duty_event(&drv.actor(), &drv.store, &drv.keys, times(0), &loc::clean_fix(&md_location::x_record_kinds::FixData { at: ts(0), lat_e7: LAT, lon_e7: LON, accuracy_m: 12, is_mock: false, provider: 2 }, 0).expect("fix"), None));
    s.send(&mut drv).await;
    drop(duty);

    // Before the owner asks: off duty, nothing is sampled.
    assert_eq!(tracker.step(false, false, 0, &src, &clock).expect("step"), Step::Idle);
    let (st, _) = s.call(Method::POST, &car_uri("find"), T_OWNER_A, "").await;
    assert_eq!(st, StatusCode::OK);
    // A driver device may not open one.
    let (st, _) = s.call(Method::POST, &car_uri("find"), T_DRIVER_A, "").await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // The driver phone polls its outbox and reads the signal.
    let notices = s.notices(T_DRIVER_A).await;
    let signals: Vec<FindNotice> = notices.iter().filter_map(|n| FindNotice::parse(&n.tier, &n.body)).collect();
    assert_eq!(signals.len(), 1);
    assert!(matches!(signals[0], FindNotice::Open { .. }));
    s.ack(T_DRIVER_A, notices.last().expect("notice").seq).await;
    assert!(s.notices(T_OWNER_A).await.is_empty(), "the signal goes to the driver phone only");
    assert!(tracker.on_find_notice(signals[0], 1_000).is_none());
    assert!(tracker.find_open());

    // Open: the sampler asks about every 5 s, off duty as well.
    for t in [1_000u64, 2_000, 6_000, 11_000] {
        tracker.step(false, true, t, &src, &clock).expect("step");
    }
    assert_eq!(src.calls.get(), 3, "fixes at 1 s, 6 s and 11 s; the 2 s step waits");

    let (st, _) = s.call(Method::POST, &car_uri("find/close"), T_OWNER_A, "").await;
    assert_eq!(st, StatusCode::OK);
    let notices = s.notices(T_DRIVER_A).await;
    let closed = notices.iter().filter_map(|n| FindNotice::parse(&n.tier, &n.body)).collect::<Vec<_>>();
    assert_eq!(closed, vec![FindNotice::Closed]);
    let record = tracker.on_find_notice(closed[0], 12_000).expect("closing gives the one record");
    assert_eq!(record.fixes.len(), 3);
    drv.apply(loc::find_record(&drv.actor(), &drv.store, &drv.keys, times(12), &record));
    s.send(&mut drv).await;
    // Closing stopped the signal: nothing is sampled again.
    assert!(!tracker.find_open());
    assert_eq!(tracker.step(false, false, 20_000, &src, &clock).expect("step"), Step::Idle);
    assert_eq!(src.calls.get(), 3);

    let log = s.pull().await;
    let found: Vec<FindRecord> = log.iter().filter(|e| e.tag == FindRecord::TAG).map(|e| e.payload_as::<FindRecord>().expect("decodes")).collect();
    assert_eq!(found.len(), 1, "one find record for the session");
    assert_eq!((found[0].session, found[0].fixes.len()), (record.session, 3));
    assert_eq!(s.flags.pass(&s.api, A, None).await.expect("pass").skipped, 0);
}

/// core_location_inv_005: an emergency on duty gives each owner device one urgent notice carrying the latest fix, and off duty it is refused with nothing appended (WATCH-009, end to end).
#[tokio::test]
async fn core_location_inv_005() {
    let s = server();
    let (src, clock) = (Source { calls: Cell::new(0) }, Clk(AtomicI64::new(START)));
    let mut drv = Phone::driver();
    let mut tracker = Tracker::new(SamplerState::Moving);
    let mut duty = open_duty(&clock);
    drive(&mut tracker, &src, &clock, 0, 3);
    let bytes = loc::emergency(&drv.actor(), &drv.store, &drv.keys, times(3), duty.open_since().is_some(), EmergencyKind::Accident, tracker.latest()).expect("on duty");
    drv.apply(Ok(bytes));
    let body = drv.body();
    s.post_records(T_DRIVER_A, &body).await;
    for t in [T_OWNER_A, T_OWNER_A2] {
        let notices = s.notices(t).await;
        assert_eq!(notices.len(), 1, "one notice for each owner device");
        assert_eq!(notices[0].tier, "urgent");
        assert!(notices[0].body.contains("accident") && notices[0].body.contains("31.1000200"), "{}", notices[0].body);
    }
    assert!(s.notices(T_DRIVER_A).await.is_empty(), "never to the driver");
    // The same upload again changes nothing and tells nobody twice.
    s.post_records(T_DRIVER_A, &body).await;
    assert_eq!(s.notices(T_OWNER_A).await.len(), 1);
    let rec = s.pull().await.into_iter().find(|e| e.tag == EmergencyEvent::TAG).expect("stored");
    assert_eq!(rec.payload_as::<EmergencyEvent>().expect("decodes").fix.lat_e7, LAT + 200);

    // Off duty: refused as today, nothing appended.
    duty.stop(live_tap(&clock).expect("tap"), DutyFix { at: ts(9), pos: pos(LAT), accuracy: Some(Metres::new(12)), is_mock: false, bssid: None }).expect("stops");
    let before = drv.last();
    let refused = loc::emergency(&drv.actor(), &drv.store, &drv.keys, times(10), duty.open_since().is_some(), EmergencyKind::Other, tracker.latest());
    assert_eq!(refused, Err(LocationError::NotOnDuty));
    assert_eq!(drv.last(), before, "nothing appended");
    // An owner device may not write it either.
    let own = Phone::owner();
    assert!(matches!(loc::emergency(&own.actor(), &own.store, &own.keys, times(10), true, EmergencyKind::Other, tracker.latest()), Err(LocationError::RoleRefused(_))));
    assert_eq!(s.notices(T_OWNER_A).await.len(), 1);
}

/// core_location_inv_006: a harsh-driving event record carries its trip and place and survives upload and pull (DRIVE-001).
#[tokio::test]
async fn core_location_inv_006() {
    let s = server();
    let (src, clock) = (Source { calls: Cell::new(0) }, Clk(AtomicI64::new(START)));
    let mut drv = Phone::driver();
    let mut tracker = Tracker::new(SamplerState::Moving);
    drive(&mut tracker, &src, &clock, 0, 2);
    let trip = EventId::from_u128(0x55);
    let event = HarshEvent { kind: HarshKind::Braking, level: HarshLevel::Harsh, start: ts(1_000), duration_ms: 800, peak_mg: 450 };
    let fix = *tracker.latest().expect("a fix");
    drv.apply(loc::harsh_driving(&drv.actor(), &drv.store, &drv.keys, times(2), trip, &event, &fix));
    s.send(&mut drv).await;
    let rec = s.pull().await.into_iter().find(|e| e.tag == HarshDriving::TAG).expect("survives the pull");
    let h = rec.payload_as::<HarshDriving>().expect("decodes");
    assert_eq!((h.trip, h.kind, h.peak_milli_g, h.duration_ms), (trip, 1, 450, 800));
    assert_eq!((h.fix.lat_e7, h.fix.lon_e7), (fix.position.lat().e7(), fix.position.lon().e7()));
    assert_eq!(s.flags.pass(&s.api, A, None).await.expect("pass").skipped, 0);
}

/// With PostgreSQL (ids 002 and 005): the driver's event fix and an emergency go up to the real store; the owner's pull shows the event fix, the owner's outbox holds one urgent notice carrying the latest fix, and the driver's holds none.
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn core_location_pg() {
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
    let mut driver_phone = Phone::in_household(drv, DeviceRole::Driver, house, dev_key(DRIVER_A));
    let owner_phone = Phone::in_household(owner, DeviceRole::Owner, house, dev_key(OWNER_A));
    for (phone, role, t) in [(&owner_phone, "owner", &t_owner), (&driver_phone, "driver", &t_drv)] {
        store.enrol_device(house, phone.device, role, &phone.keys.public_key().expect("public key")).await.expect("enrol");
        dir.issue_token(house, phone.device, t).await.expect("token");
        table.insert(t, Session { household: house });
    }
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let flags = Arc::new(Flags::new(state.clone()).with_records());
    let api = Arc::new(
        Api::with_state(
            Arc::new(dir),
            state,
            Arc::new(Ed25519Signer::from_seed(&[9; 32])),
            Arc::new(md_relay::channel::Relay::new()),
            Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst))),
            "1.0.0",
        )
        .with_flags(flags),
    );
    let s = Server { app: router(api.clone(), Arc::new(table)), api, flags: Arc::new(Flags::new(Arc::new(MemFlagStore::default()))) };
    let tail = |t: &str| format!("/v1/households/{}/{t}", codec::id_to_hex(house.as_u128()));

    let (src, clk) = (Source { calls: Cell::new(0) }, Clk(AtomicI64::new(START)));
    let mut tracker = Tracker::new(SamplerState::Moving);
    drive(&mut tracker, &src, &clk, 0, 3);
    let fix = *tracker.latest().expect("a fix");
    driver_phone.apply(loc::duty_event(&driver_phone.actor(), &driver_phone.store, &driver_phone.keys, times(1), &fix, None));
    driver_phone.apply(loc::emergency(&driver_phone.actor(), &driver_phone.store, &driver_phone.keys, times(3), true, EmergencyKind::Breakdown, Some(&fix)));
    let body = driver_phone.body();
    let (st, b) = s.call(Method::POST, &tail("records"), &t_drv, &body).await;
    assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));

    let (st, b) = s.call(Method::GET, &tail("records"), &t_owner, "").await;
    assert_eq!(st, StatusCode::OK);
    let page: PullResponse = serde_json::from_slice(&b).expect("pull");
    let tags: Vec<_> = page.records.iter().map(|w| Envelope::decode(&codec::b64_decode(w, "record", codec::MAX_RECORD_BYTES).expect("b64")).expect("envelope").tag).collect();
    assert!(tags.contains(&LocationEvent::TAG) && tags.contains(&EmergencyEvent::TAG));
    let (st, b) = s.call(Method::GET, &tail("outbox"), &t_owner, "").await;
    assert_eq!(st, StatusCode::OK);
    let owner_notices = serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices;
    assert_eq!(owner_notices.len(), 1);
    assert!(owner_notices[0].tier == "urgent" && owner_notices[0].body.contains("breakdown") && owner_notices[0].body.contains("31.1000200"));
    let (_, b) = s.call(Method::GET, &tail("outbox"), &t_drv, "").await;
    assert!(serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices.is_empty());
}
