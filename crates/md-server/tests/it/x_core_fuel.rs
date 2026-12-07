//! Tests of `md-x-core-fuel` (FUEL-011, FUEL-012, FUEL-016, FUEL-025, FUEL-029, FUEL-038): md-fuel wired through md-core (the
//! driver phone's `FuelPhone`, called the way the phone app calls it), the signed records uploaded with `UploadRequest` to the
//! running router, and what the server then shows: the owner's pull, the flag store, the stations route. The PostgreSQL test
//! needs `MD_PG_URL` (run with `-- --include-ignored`).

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
use md_core::{
    ports::{SecureKeyStore, SecureKeyStoreError},
    store::HouseholdStore,
    x_fuel::{FillContext, FuelPhone, event_to_record, record_to_event, TraceFix, haversine_m, FuelStationMarked, FuelWriteError, Sha256Chain, build_fuel_record, chain_of_records, gps_distance, mark_fuel_station},
    x_records::{Actor, DeviceRole, RecordWriteError},
};
use md_fuel::{
    baseline::{Baseline, LitresPer100Km, Season, Stratum, UrbanBand},
    events::{CaptureStamp, CapturedPhoto, ChainHash, ElapsedMs, FuelEventDraft, FuelLog, GENESIS as FUEL_GENESIS, Millilitres, PhotoHash, PhotoSource},
    gaps::{RuleFlag, RuleParams, ShiftWindow, StationCheck},
    odometer::{OdometerGpsFlag, OdometerKm},
    vehicles::{DriverId, FuelType, ReferencePhotos, Vehicle, VehicleId},
    x_record_kinds::{FuelEventRecord, FuelEvidenceBundle},
};
use md_identity::roles::Role;
use md_records::{
    chain::sha256,
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    kind::RecordKind,
    ports::{Appended, ServerSigner, Store, StoreError},
};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{
        Api, Caller, Directory, PgDirectory, PgState, router,
        flags::{FlagStore, Flags, MemFlagStore},
    },
    signing::Ed25519Signer,
    x_fuel::FuelStationsResponse,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    geometry::{LatLon, Latitude, Longitude, Metres},
    ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
    money::Money,
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use tower::ServiceExt;

const START: i64 = 1_700_000_000_000;
const MIN: i64 = 60_000;
const HOUR: i64 = 3_600_000;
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

struct Dir(Vec<(Vec<u8>, Caller)>);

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

/// One phone: its device key, its local log (the real md-core store), the fuel state, and how many records it already sent.
struct Phone {
    device: DeviceId,
    role: DeviceRole,
    keys: Keys,
    store: HouseholdStore<MemStore>,
    house: HouseholdId,
    sent: u64,
    fuel: FuelPhone,
}

impl Phone {
    fn new(device: DeviceId, role: DeviceRole, house: HouseholdId) -> Self {
        let keys = Keys(dev_key(device));
        let mut store = HouseholdStore::new(MemStore::default(), house);
        store.register_device(device, *keys.0.verifying_key());
        Self { device, role, keys, store, house, sent: 0, fuel: FuelPhone::default() }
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

    /// The JSON body that uploads everything not yet sent; `commit` is false to keep the records unsent (a failed upload).
    fn body(&mut self, commit: bool) -> String {
        let (from, to) = (self.sent + 1, self.last());
        let records = (from..=to).map(|n| codec::record_to_wire(&self.envelope(n)).expect("wire")).collect();
        if commit {
            self.sent = to;
        }
        serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(self.device.as_u128()), first_seq: from, records, seen_head: None }).expect("json")
    }

    fn fill(&mut self, draft: FuelEventDraft, ctx: &FillContext<'_>, at: i64) -> md_core::x_fuel::FillOutcome {
        let a = self.actor();
        self.fuel.record_fill(&a, &self.store, &self.keys, times(at), draft, ctx).expect("fill")
    }
}

struct World {
    app: Router,
    house: HouseholdId,
    owner: DeviceId,
    drv: DeviceId,
    t_owner: Vec<u8>,
    t_drv: Vec<u8>,
    flags: Arc<dyn FlagStore>,
}

impl World {
    fn owner_phone(&self) -> Phone {
        Phone::new(self.owner, DeviceRole::Owner, self.house)
    }

    fn driver_phone(&self) -> Phone {
        Phone::new(self.drv, DeviceRole::Driver, self.house)
    }

    fn token(&self, p: &Phone) -> Vec<u8> {
        if p.device == self.drv { self.t_drv.clone() } else { self.t_owner.clone() }
    }

    async fn call(&self, method: Method, tail: &str, token: &[u8], body: String) -> (StatusCode, Vec<u8>) {
        static N: AtomicU64 = AtomicU64::new(0);
        let req = Request::builder()
            .method(method)
            .uri(format!("/v1/households/{}/{tail}", codec::id_to_hex(self.house.as_u128())))
            .header("authorization", [b"Bearer ".as_slice(), token].concat())
            .header("Idempotency-Key", format!("k{}-{}", self.house.as_u128(), N.fetch_add(1, Ordering::Relaxed)))
            .body(Body::from(body))
            .expect("request");
        let res = self.app.clone().oneshot(req).await.expect("response");
        let status = res.status();
        (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
    }

    /// Uploads what `phone` has not sent yet, with `token`.
    async fn send_with(&self, phone: &mut Phone, token: &[u8], commit: bool) -> (StatusCode, Vec<u8>) {
        let body = phone.body(commit);
        self.call(Method::POST, "records", token, body).await
    }

    /// Uploads, requires success and returns the server's answer.
    async fn send_ok(&self, phone: &mut Phone) -> UploadResponse {
        let token = self.token(phone);
        let (st, b) = self.send_with(phone, &token, true).await;
        assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
        serde_json::from_slice(&b).expect("upload response")
    }

    /// The owner's pull of the whole household log.
    async fn pull(&self) -> Vec<Envelope> {
        let (st, b) = self.call(Method::GET, "records", &self.t_owner, String::new()).await;
        assert_eq!(st, StatusCode::OK);
        codec::pull_records(&serde_json::from_slice::<PullResponse>(&b).expect("pull")).expect("records")
    }

    async fn stations(&self, token: &[u8]) -> (StatusCode, Vec<md_server::x_fuel::FuelStationDto>) {
        let (st, b) = self.call(Method::GET, "fuel-stations", token, String::new()).await;
        let stations = if st == StatusCode::OK { serde_json::from_slice::<FuelStationsResponse>(&b).expect("stations").stations } else { Vec::new() };
        (st, stations)
    }

    async fn flags(&self) -> Vec<md_server::routes::flags::StoredFlag> {
        self.flags.list(self.house, false).await.expect("flags")
    }
}

fn world_mem() -> World {
    static H: AtomicU64 = AtomicU64::new(0xA00);
    let house = HouseholdId::from_u128(u128::from(H.fetch_add(1, Ordering::Relaxed)));
    let (owner, drv) = (DeviceId::from_u128(0xd1), DeviceId::from_u128(0xd2));
    let (t_owner, t_drv) = (b"token-owner".to_vec(), b"token-driver".to_vec());
    let tokens = vec![(t_owner.clone(), Caller { household: house, device: owner, role: Role::Owner }), (t_drv.clone(), Caller { household: house, device: drv, role: Role::Driver })];
    let mut sessions = Sessions::default();
    for (t, c) in &tokens {
        sessions.insert(t, Session { household: c.household });
    }
    let clock = Arc::new(AtomicI64::new(START));
    let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(clock.load(Ordering::SeqCst)));
    let store = Arc::new(MemFlagStore::default());
    let flags = Arc::new(Flags::new(store.clone()).with_records());
    let api = Arc::new(
        Api::new(
            Arc::new(Dir(tokens)),
            Arc::new(MemStore::default()),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            now,
            "1.0.0",
        )
        .with_flags(flags),
    );
    World { app: router(api, Arc::new(sessions)), house, owner, drv, t_owner, t_drv, flags: store }
}

async fn world_pg() -> World {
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
    for (device, role, token) in [(owner, "owner", &t_owner), (drv, "driver", &t_drv)] {
        store.enrol_device(house, device, role, dev_key(device).verifying_key().to_sec1_point(false).as_bytes()).await.expect("enrol");
        dir.issue_token(house, device, token).await.expect("token");
        table.insert(token, Session { household: house });
    }
    let flags = Arc::new(Flags::new(state.clone()).with_records());
    let api = Arc::new(
        Api::with_state(
            Arc::new(dir),
            state.clone(),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])),
            Arc::new(md_relay::channel::Relay::new()),
            Arc::new(|| Timestamp::from_unix_millis(START)),
            "1.0.0",
        )
        .with_flags(flags),
    );
    World { app: router(api, Arc::new(table)), house, owner, drv, t_owner, t_drv, flags: state }
}

// ---- fixtures ----

fn at(lat_e7: i32, lon_e7: i32) -> LatLon {
    LatLon::new(Latitude::from_e7(lat_e7).expect("lat"), Longitude::from_e7(lon_e7).expect("lon"))
}

/// The pump the owner marks.
fn pump() -> LatLon {
    at(311_000_000, 743_000_000)
}

fn vehicle() -> Vehicle {
    Vehicle::new(
        VehicleId::from_u128(0xCA),
        Millilitres::from_litres(40),
        FuelType::Petrol,
        LitresPer100Km::new(8.0).expect("rated"),
        ReferencePhotos { plate: PhotoHash([1; 32]), dashboard: PhotoHash([2; 32]) },
    )
    .expect("vehicle")
}

fn camera(n: u8) -> CapturedPhoto {
    CapturedPhoto { hash: PhotoHash([n; 32]), source: PhotoSource::InAppCamera }
}

/// A full-tank fill of `ml` millilitres at `odo` km, `when` ms after START, at `place`.
fn draft(id: u128, ml: u32, odo: u32, when: i64, place: LatLon) -> FuelEventDraft {
    FuelEventDraft {
        id: EventId::from_u128(id),
        vehicle: VehicleId::from_u128(0xCA),
        driver: DriverId::from_u128(0xDD),
        litres: Millilitres::new(ml),
        amount: Money::from_minor(i64::from(ml) * 28),
        fuel_type: FuelType::Petrol,
        full: true,
        odometer_km: OdometerKm::new(odo),
        odometer_photo: camera(10 + u8::try_from(id & 0x3F).expect("small")),
        pump_photo: camera(20 + u8::try_from(id & 0x3F).expect("small")),
        receipt_photo: None,
        capture: CaptureStamp { elapsed: ElapsedMs(0), at: ts(when), location: place, accuracy: Metres::new(10), mock_location: false },
    }
}

fn ctx<'a>(v: &'a Vehicle, trace: &'a [TraceFix]) -> FillContext<'a> {
    let stratum = Stratum { urban: UrbanBand::Urban, season: Season::Hot };
    let estimate = Baseline::new(v.rated_economy()).estimate(stratum);
    FillContext { vehicle: v, stratum, estimate, trace, shift: Some(ShiftWindow { start: ts(0), end: ts(DAY) }), notified_price: None, params: RuleParams::default() }
}

fn driver_records(all: &[Envelope], device: DeviceId) -> Vec<Envelope> {
    all.iter().filter(|e| e.id.device() == device).cloned().collect()
}

// ---- the tests ----

/// core_fuel_inv_001 (end to end, FUEL-016): a fuel event written on the driver phone is uploaded, the owner's pull shows it, and its chain verifies with SHA-256.
#[tokio::test]
async fn core_fuel_inv_001() {
    scenario_001(&world_mem()).await;
}

async fn scenario_001(w: &World) {
    let (v, mut phone) = (vehicle(), w.driver_phone());
    let c = ctx(&v, &[]);
    let first = phone.fill(draft(1, 30_000, 10_000, HOUR, pump()), &c, 1);
    let second = phone.fill(draft(2, 25_000, 10_300, 5 * HOUR, pump()), &c, 2);
    assert!(first.flags.is_empty() && second.flags.is_empty(), "no check failed: {:?} {:?}", first.flags, second.flags);
    assert_eq!((first.event_record, second.event_record), (RecordId::new(w.drv, Seq::new(1)), RecordId::new(w.drv, Seq::new(2))));
    w.send_ok(&mut phone).await;

    // The owner's pull shows both fills, byte for byte as the phone signed them.
    let pulled = driver_records(&w.pull().await, w.drv);
    assert_eq!(pulled.len(), 2);
    for (n, env) in pulled.iter().enumerate() {
        assert_eq!(env.encode().expect("encode"), phone.envelope(u64::try_from(n).expect("small") + 1).encode().expect("encode"));
        assert_eq!(env.tag, FuelEventRecord::TAG);
    }
    let shown = pulled[0].payload_as::<FuelEventRecord>().expect("fuel record");
    assert_eq!((shown.millilitres, shown.odometer_km, shown.id), (30_000, 10_000, EventId::from_u128(1)));

    // The owner rebuilds the chain from the pulled records; it equals the phone's, link for link, and each link is SHA-256 of the one before and the entry.
    let owner_log = chain_of_records(&pulled).expect("the chain verifies");
    assert_eq!(owner_log, *phone.fuel.log());
    assert_eq!(owner_log.entries().len(), 2);
    let e = &owner_log.entries();
    let mut input = FUEL_GENESIS.to_vec();
    input.extend(e[0].event.canonical_bytes());
    assert_eq!(e[0].link, sha256(&input), "the first link is SHA-256 of genesis and the first entry");
    let mut input = e[0].link.to_vec();
    input.extend(e[1].event.canonical_bytes());
    assert_eq!(e[1].link, sha256(&input));
    assert_eq!(Sha256Chain.link(&FUEL_GENESIS, &e[0].event.canonical_bytes()), e[0].link);
    assert_eq!(FuelLog::from_entries(e.to_vec(), &Sha256Chain).expect("verifies"), owner_log);

    // A tampered entry no longer verifies.
    let mut broken = e.to_vec();
    broken[1].link[0] ^= 1;
    assert!(FuelLog::from_entries(broken, &Sha256Chain).is_err());
    // An owner device cannot write a fill.
    let mut own = w.owner_phone();
    let a = own.actor();
    let refused = own.fuel.record_fill(&a, &own.store, &own.keys, times(3), draft(3, 10_000, 1, HOUR, pump()), &c);
    assert!(matches!(refused, Err(FuelWriteError::Record(RecordWriteError::RoleRefused { .. }))));
    assert_eq!(own.last(), 0, "nothing was signed");
}

/// core_fuel_inv_002 (end to end, FUEL-029): the pending flag stays set until the server acknowledges the upload and clears after.
#[tokio::test]
async fn core_fuel_inv_002() {
    let w = world_mem();
    let (v, mut phone) = (vehicle(), w.driver_phone());
    let c = ctx(&v, &[]);
    phone.fill(draft(1, 30_000, 10_000, HOUR, pump()), &c, 1);
    assert_eq!(phone.fuel.pending().expect("pending"), 1, "written, not sent: pending");
    // An upload the server refuses (an unknown token) is no acknowledgement: nothing to acknowledge, still pending.
    let (st, _) = w.send_with(&mut phone, b"not-a-token", false).await;
    assert_ne!(st, StatusCode::OK);
    assert_eq!(phone.fuel.pending().expect("pending"), 1);
    // Even sent, a stale answer (the server expects sequence 1 next: it has none of ours) clears nothing.
    assert_eq!(phone.fuel.acknowledge(w.drv, 1).expect("ack"), 0);
    assert_eq!(phone.fuel.pending().expect("pending"), 1);
    // A different device's acknowledgement is not ours.
    assert_eq!(phone.fuel.acknowledge(w.owner, 99).expect("ack"), 0);
    assert_eq!(phone.fuel.pending().expect("pending"), 1);
    // The server accepts: its answer says it expects sequence 2 next. Now the flag clears.
    let answer = w.send_ok(&mut phone).await;
    assert_eq!((answer.accepted, answer.next_seq), (1, 2));
    assert_eq!(phone.fuel.pending().expect("pending"), 1, "uploaded but not yet acknowledged by the phone's own step");
    assert_eq!(phone.fuel.acknowledge(w.drv, answer.next_seq).expect("ack"), 1);
    assert_eq!(phone.fuel.pending().expect("pending"), 0);
    // A second fill is pending again until its own answer.
    phone.fill(draft(2, 20_000, 10_200, 3 * HOUR, pump()), &c, 2);
    assert_eq!(phone.fuel.pending().expect("pending"), 1);
    let answer = w.send_ok(&mut phone).await;
    assert_eq!(phone.fuel.acknowledge(w.drv, answer.next_seq).expect("ack"), 1);
    assert_eq!(phone.fuel.pending().expect("pending"), 0);
}

/// core_fuel_inv_003 (end to end, FUEL-011, FUEL-012): a fuel event that fails its checks gives an evidence-bundle record and one owner-visible flag citing it.
#[tokio::test]
async fn core_fuel_inv_003() {
    scenario_003(&world_mem()).await;
}

async fn scenario_003(w: &World) {
    let (v, mut phone) = (vehicle(), w.driver_phone());
    let c = ctx(&v, &[]);
    // 45 litres into a 40 litre tank.
    let bad = phone.fill(draft(7, 45_000, 10_000, HOUR, pump()), &c, 1);
    assert_eq!(bad.flags, vec![RuleFlag::OverTankCapacity]);
    assert_eq!(bad.bundle_records.len(), 1, "one evidence-bundle record for the one failed check");
    assert!(phone.fuel.sealed().get(EventId::from_u128(7), RuleFlag::OverTankCapacity.code()).is_some(), "sealed on the phone too");
    // A good fill after it raises nothing.
    let good = phone.fill(draft(8, 20_000, 10_200, 6 * HOUR, pump()), &c, 2);
    assert!(good.flags.is_empty() && good.bundle_records.is_empty());
    w.send_ok(&mut phone).await;

    // The owner's pull shows the bundle record, bilingual, citing the fill.
    let pulled = driver_records(&w.pull().await, w.drv);
    assert_eq!(pulled.len(), 3);
    let bundle = pulled[1].payload_as::<FuelEvidenceBundle>().expect("the second record is the bundle");
    assert_eq!(pulled[1].id, bad.bundle_records[0]);
    assert_eq!(bundle.event, EventId::from_u128(7));
    assert!(!bundle.rule_en.is_empty() && !bundle.rule_ur.is_empty() && bundle.band_low <= bundle.band_high);
    assert_eq!(bundle.photos.len(), 2, "the odometer and the pump photo");

    // One owner-visible flag, a FuelBundle flag citing the fill's record, and none for the good fill.
    let flags = w.flags().await;
    assert_eq!(flags.len(), 1, "{flags:?}");
    assert_eq!((flags[0].kind.as_str(), flags[0].cites.clone(), flags[0].driver), ("FuelBundle", vec![bad.event_record], w.drv));
    // Another upload (the pass runs again over the whole log) does not make a second flag.
    phone.fill(draft(9, 10_000, 10_300, 8 * HOUR, pump()), &c, 3);
    w.send_ok(&mut phone).await;
    assert_eq!(w.flags().await.len(), 1);
}

/// core_fuel_inv_004 (FUEL-025): the odometer check uses the filtered trip distance.
#[tokio::test]
async fn core_fuel_inv_004() {
    let (v, mut phone) = (vehicle(), world_mem().driver_phone());
    // 11 fixes a minute apart, 0.01 degree of longitude (about 950 m) each: a 9.5 km trip at 16 m/s. Two fixes in the middle are
    // noise: a mocked one and an inaccurate one, each 190 km away. Added up raw they make the trip hundreds of kilometres.
    let fix = |i: i64, lon_e7: i32, accuracy: u32, mock: bool| TraceFix { pos: at(311_000_000, lon_e7), accuracy: Metres::new(accuracy), elapsed_ms: i * MIN, speed_mps: None, mock };
    let mut trace: Vec<TraceFix> = (0..=10).map(|i| fix(i, 743_000_000 + 100_000 * i32::try_from(i).expect("small"), 10, false)).collect();
    trace.insert(5, fix(4, 743_000_000 + 20_000_000, 10, true));
    trace.insert(7, fix(5, 743_000_000 + 20_000_000, 5_000, false));
    for (i, f) in trace.iter_mut().enumerate() {
        f.elapsed_ms = i64::try_from(i).expect("small") * MIN;
    }
    let raw: f64 = trace.windows(2).map(|w| haversine_m(w[0].pos, w[1].pos)).sum();
    assert!(raw > 300_000.0, "the raw sum is polluted: {raw}");
    let filtered = gps_distance(&trace).expect("enough trusted fixes");
    assert!((9_000..10_000).contains(&filtered.metres), "the filtered distance is the real trip: {}", filtered.metres);

    let c = ctx(&v, &[]);
    phone.fill(draft(1, 30_000, 10_000, HOUR, pump()), &c, 1);
    // The odometer moved 10 km; the phone's filtered trip is 9.5 km: they agree, no odometer-versus-GPS flag.
    let c = ctx(&v, &trace);
    let agree = phone.fill(draft(2, 30_000, 10_010, 4 * HOUR, pump()), &c, 2);
    assert!(!agree.flags.iter().any(|f| matches!(f, RuleFlag::OdometerGpsBand(_))), "{:?}", agree.flags);
    // The odometer moved 40 km against the same 9.5 km: the phone was not with the car.
    let far = phone.fill(draft(3, 30_000, 10_050, 8 * HOUR, pump()), &c, 3);
    assert!(far.flags.contains(&RuleFlag::OdometerGpsBand(OdometerGpsFlag::PhoneNotWithCar)), "{:?}", far.flags);
}

/// core_fuel_inv_005 (end to end, FUEL-038): a place the owner marks as a station is accepted by the driver phone's station check after sync.
#[tokio::test]
async fn core_fuel_inv_005() {
    scenario_005(&world_mem()).await;
}

async fn scenario_005(w: &World) {
    let (v, mut driver, mut owner) = (vehicle(), w.driver_phone(), w.owner_phone());
    let c = ctx(&v, &[]);
    // Before the owner marks anything the driver's phone has no station: the check is skipped.
    let (st, none) = w.stations(&w.t_drv).await;
    assert_eq!((st, none.len()), (StatusCode::OK, 0));
    let before = driver.fill(draft(1, 30_000, 10_000, HOUR, pump()), &c, 1);
    assert_eq!(before.station_check, StationCheck::Skipped);

    // The owner marks the pump (a driver device may not).
    let mark = FuelStationMarked::new(7, "Shell Gulberg", pump(), Metres::new(150), true).expect("mark");
    let refused = mark_fuel_station(&driver.actor(), &driver.store, &driver.keys, times(2), &mark);
    assert!(matches!(refused, Err(FuelWriteError::Record(RecordWriteError::RoleRefused { .. }))));
    mark_fuel_station(&owner.actor(), &owner.store, &owner.keys, times(2), &mark).expect("owner marks");
    w.send_ok(&mut owner).await;
    w.send_ok(&mut driver).await;

    // A driver device's own station mark (built around the role rule) is stored and ignored: the server applies the role rule again.
    let fake = FuelStationMarked::new(8, "Not a pump", at(310_000_000, 740_000_000), Metres::new(150), true).expect("mark");
    let a = Actor { role: DeviceRole::Owner, ..driver.actor() };
    let (_, bytes) = build_fuel_record(&a, &driver.store, &driver.keys, times(3), None, &fake).expect("built");
    driver.store.apply(&bytes).expect("local log takes it");
    w.send_ok(&mut driver).await;

    // The driver phone syncs the stations through its route: exactly the owner's one.
    let (st, list) = w.stations(&w.t_drv).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list.len(), 1, "{list:?}");
    assert_eq!((list[0].place, list[0].name.as_str(), list[0].radius_m), (7, "Shell Gulberg", 150));
    let circles = list.iter().map(|s| FuelStationMarked { place: s.place, name: s.name.clone(), lat_e7: s.lat_e7, lon_e7: s.lon_e7, radius_m: s.radius_m, active: true }.place_circle().map(|p| (s.place, p)));
    driver.fuel.set_stations(circles.collect::<Result<Vec<_>, _>>().expect("circles"));
    assert_eq!(driver.fuel.stations().len(), 1);

    // A fill at the pump passes the station check; one 5 km away does not and is flagged.
    let at_pump = driver.fill(draft(2, 20_000, 10_100, 5 * HOUR, pump()), &c, 4);
    assert_eq!(at_pump.station_check, StationCheck::AtStation);
    assert!(at_pump.flags.is_empty(), "{:?}", at_pump.flags);
    let away = driver.fill(draft(3, 20_000, 10_200, 9 * HOUR, at(311_450_000, 743_000_000)), &c, 5);
    assert_eq!(away.station_check, StationCheck::NotAtStation);
    assert_eq!(away.flags, vec![RuleFlag::LocationSuspect]);

    // The owner takes the mark off: the route drops it.
    let off = FuelStationMarked::new(7, "Shell Gulberg", pump(), Metres::new(150), false).expect("mark");
    mark_fuel_station(&owner.actor(), &owner.store, &owner.keys, times(6), &off).expect("owner unmarks");
    w.send_ok(&mut owner).await;
    assert!(w.stations(&w.t_drv).await.1.is_empty());
    // Another household's caller (a wrong token) gets nothing.
    assert_ne!(w.stations(b"not-a-token").await.0, StatusCode::OK);
}

/// With PostgreSQL: the same upload, pull, flag and stations flows over the real store (ids 001, 003, 005).
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn core_fuel_pg() {
    scenario_001(&world_pg().await).await;
    scenario_003(&world_pg().await).await;
    scenario_005(&world_pg().await).await;
}

/// Extra: the two conversions between the domain event and the record kind are a round trip, and a station mark survives its own wire form; a mark outside the rules does not decode.
#[test]
fn core_fuel_roundtrip() {
    let v = vehicle();
    let mut d = draft(5, 30_000, 12_345, HOUR, pump());
    d.capture.elapsed = ElapsedMs(777);
    d.receipt_photo = Some(camera(99));
    let event = md_fuel::events::FuelEvent::record(d).expect("event");
    let rec = event_to_record(&event);
    assert_eq!(record_to_event(&rec, 777).expect("back"), event);
    let again = event_to_record(&record_to_event(&rec, 777).expect("back"));
    assert_eq!(again, rec);
    assert_eq!(v.id(), VehicleId::from_u128(rec.vehicle));
    let mark = FuelStationMarked::new(3, "Pump", pump(), Metres::new(200), true).expect("mark");
    let mut w = md_records::cbor::Writer::new();
    mark.encode(&mut w).expect("encode");
    let bytes = w.finish();
    assert_eq!(FuelStationMarked::decode(&mut md_records::cbor::Reader::new(&bytes)).expect("decode"), mark);
    assert!(FuelStationMarked::new(3, "Pump", pump(), Metres::new(99), true).is_err(), "a radius under 100 m is refused");
    assert!(FuelStationMarked::new(3, &"x".repeat(121), pump(), Metres::new(200), true).is_err(), "a long name is refused");
}
