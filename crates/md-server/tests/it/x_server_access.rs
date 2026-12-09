//! Tests of `md-x-server-access` (PRV-017, PRV-024, PRV-025, PROF-010, UR-28, INT-16): consent enforced by the server, the
//! under-18 rule on the join path and the server, the driver export across a replaced phone, and the owner's approval of a new
//! phone. Every record is written by md-core's own functions, uploaded with `UploadRequest` to the running server, and the
//! server's answer is checked. The PostgreSQL tests need `MD_PG_URL` (run with `-- --include-ignored`).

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
    response::IntoResponse,
};
use futures_util::future::BoxFuture;
use md_attendance::{
    duty::{DutyKind, DutyRecord, DutyStarted},
    geofence::Fix as DutyFix,
};
use md_consent::{log::Decision, notices::Purpose};
use md_core::{
    ports::{SecureKeyStore, SecureKeyStoreError},
    store::HouseholdStore,
    x_access as ax,
    x_consent::{self as cx, ConsentWriteError},
    x_records::{self as xr, Actor, DeviceRole},
};
use md_identity::{roles::Role, x_record_kinds::NewDeviceApproval};
use md_integrity::x_record_kinds::NewDeviceChain;
use md_records::{
    chain::GENESIS,
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    kind::RecordKind,
    ports::{Appended, ServerSigner, Store, StoreError},
};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{Api, Caller, Directory, PgDirectory, PgState, router},
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    geometry::{LatLon, Latitude, Longitude, Metres},
    ids::{DeviceId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use tower::ServiceExt;

const START: i64 = 1_700_000_000_000; // 2023-11-14 (UTC)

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

type Devices = HashMap<(HouseholdId, DeviceId), (Role, VerifyingKey, bool)>;

/// The in-memory device directory: fixed tokens, devices that can be added and revoked.
struct Dir {
    tokens: Vec<(Vec<u8>, Caller)>,
    devices: Mutex<Devices>,
}

impl Dir {
    fn new(tokens: Vec<(Vec<u8>, Caller)>, active: &[(DeviceId, HouseholdId, Role)]) -> Self {
        let devices = active.iter().map(|(d, h, r)| ((*h, *d), (*r, *dev_key(*d).verifying_key(), false))).collect();
        Self { tokens, devices: Mutex::new(devices) }
    }
    fn devs(&self) -> std::sync::MutexGuard<'_, Devices> {
        self.devices.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Directory for Dir {
    fn caller<'a>(&'a self, _household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move {
            let c = self.tokens.iter().find(|(t, _)| ct_eq(t, token)).map(|(_, c)| *c)?;
            let revoked = self.devs().get(&(c.household, c.device)).is_some_and(|d| d.2);
            (!revoked).then_some(c)
        })
    }
    fn device_key(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async move { self.devs().get(&(household, device)).filter(|d| !d.2).map(|d| d.1) })
    }
    fn owns_car(&self, _household: HouseholdId, _car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn revoke(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async move { self.devs().get_mut(&(household, device)).filter(|d| !d.2).map(|d| d.2 = true).is_some() })
    }
    fn owner_devices(&self, household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async move { self.devs().iter().filter(|((h, _), d)| *h == household && d.0 == Role::Owner).map(|((_, dev), _)| *dev).collect() })
    }
    fn device_role(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<Role>> {
        Box::pin(async move { self.devs().get(&(household, device)).map(|d| d.0) })
    }
    fn add_device(&self, household: HouseholdId, device: DeviceId, key: VerifyingKey) -> BoxFuture<'_, bool> {
        Box::pin(async move {
            let mut m = self.devs();
            m.entry((household, device)).or_insert((Role::Driver, key, false)).1 == key
        })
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
    /// A phone that signs with `key` (the device's own key unless a test forges).
    fn with_key(device: DeviceId, role: DeviceRole, house: HouseholdId, key: SigningKey) -> Self {
        let keys = Keys(key);
        let mut store = HouseholdStore::new(MemStore::default(), house);
        store.register_device(device, *keys.0.verifying_key());
        Self { device, role, keys, store, house, sent: 0 }
    }

    fn new(device: DeviceId, role: DeviceRole, house: HouseholdId) -> Self {
        Self::with_key(device, role, house, dev_key(device))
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

    /// Every record of this phone's own chain, as bytes.
    fn own_bytes(&self) -> Vec<Vec<u8>> {
        (1..=self.last()).map(|n| self.envelope(n).encode().expect("encode")).collect()
    }

    /// The phone app's step: a built record is applied to the local log (the shell then uploads it).
    fn apply(&self, built: Result<Vec<u8>, ConsentWriteError>) {
        self.store.apply(&built.expect("built")).expect("the local log takes it");
    }

    /// The next envelope of this chain around `kind`, built directly so it can be one md-core would refuse.
    fn direct<K: RecordKind>(&self, kind: &K) {
        let last = self.last();
        let (prev, lamport) = if last == 0 { (GENESIS, 1) } else { (self.envelope(last).hash().expect("hash"), self.envelope(last).lamport + 1) };
        let mut env = Envelope::new(RecordId::new(self.device, Seq::new(last + 1)), lamport, prev, self.house, AuthorId(1), KeyId(1), 1, times(1), None, None, kind).expect("envelope");
        env.signature = self.keys.sign(&env.signing_bytes().expect("bytes"), false).expect("sign");
        self.store.apply(&env.encode().expect("encode")).expect("the local log takes it");
    }

    /// The consent, contract and terms records and then a duty start, each through md-core.
    fn consent_trio(&self) {
        self.apply(cx::build_consent(&self.actor(), &self.store, &self.keys, times(1), Purpose::Monitoring, Decision::Given, ts(1)));
        self.apply(cx::build_contract(&self.actor(), &self.store, &self.keys, times(2), ts(2)));
        self.apply(cx::build_terms(&self.actor(), &self.store, &self.keys, times(3), ts(3)));
    }

    fn start_duty(&self, n: i64) {
        xr::duty_started(&self.actor(), &self.store, &self.keys, times(n), &duty(ts(n))).expect("duty record");
    }

    /// The JSON body that uploads everything not yet sent.
    fn body(&mut self) -> String {
        let (from, to) = (self.sent + 1, self.last());
        let records = (from..=to).map(|n| codec::record_to_wire(&self.envelope(n)).expect("wire")).collect();
        self.sent = to;
        serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(self.device.as_u128()), first_seq: from, records, seen_head: None }).expect("json")
    }
}

fn duty(at: Timestamp) -> DutyStarted {
    let pos = LatLon::new(Latitude::from_e7(311_000_000).expect("lat"), Longitude::from_e7(743_000_000).expect("lon"));
    DutyStarted { record: DutyRecord { kind: DutyKind::Start, at, fix: DutyFix { at, pos, accuracy: Some(Metres::new(12)), is_mock: false, bssid: None } }, warning: None }
}

struct Server {
    app: Router,
    house: HouseholdId,
    house_b: HouseholdId,
    owner: DeviceId,
    driver: DeviceId,
    driver2: DeviceId,
    new_phone: DeviceId,
    owner_b: DeviceId,
    tokens: Vec<(DeviceId, Vec<u8>)>,
    /// Set with PostgreSQL: the new phone's token can only be stored once its device exists.
    pg: Option<PgDirectory>,
}

impl Server {
    fn phone(&self, device: DeviceId) -> Phone {
        let (role, house) = if device == self.owner { (DeviceRole::Owner, self.house) } else if device == self.owner_b { (DeviceRole::Owner, self.house_b) } else { (DeviceRole::Driver, self.house) };
        Phone::new(device, role, house)
    }

    fn token(&self, device: DeviceId) -> &[u8] {
        self.tokens.iter().find(|(d, _)| *d == device).map(|(_, t)| t.as_slice()).expect("a known device")
    }

    async fn call_in(&self, house: HouseholdId, method: Method, tail: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
        static N: AtomicU64 = AtomicU64::new(0);
        let req = Request::builder()
            .method(method)
            .uri(format!("/v1/households/{}/{tail}", codec::id_to_hex(house.as_u128())))
            .header("authorization", [b"Bearer ".as_slice(), token].concat())
            .header("Idempotency-Key", format!("k{}", N.fetch_add(1, Ordering::Relaxed)))
            .body(Body::from(body.to_owned()))
            .expect("request");
        let res = self.app.clone().oneshot(req).await.expect("response");
        let status = res.status();
        (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
    }

    /// Uploads what `phone` has not sent yet to its own household; the status and the answer's text.
    async fn try_send(&self, phone: &mut Phone) -> (StatusCode, String) {
        let body = phone.body();
        let (st, b) = self.call_in(phone.house, Method::POST, "records", self.token(phone.device), &body).await;
        (st, String::from_utf8_lossy(&b).into_owned())
    }

    async fn send(&self, phone: &mut Phone) {
        let (st, b) = self.try_send(phone).await;
        assert_eq!(st, StatusCode::OK, "{b}");
    }

    async fn get_json(&self, tail: &str, token: &[u8]) -> (StatusCode, serde_json::Value) {
        let (st, b) = self.call_in(self.house, Method::GET, tail, token, "").await;
        (st, serde_json::from_slice(&b).unwrap_or(serde_json::Value::Null))
    }

    /// The owner's pull of the household log, decoded.
    async fn pulled(&self) -> Vec<Envelope> {
        let (st, b) = self.call_in(self.house, Method::GET, "records", self.token(self.owner), "").await;
        assert_eq!(st, StatusCode::OK);
        let page: PullResponse = serde_json::from_slice(&b).expect("pull");
        page.records.iter().map(|r| Envelope::decode(&codec::b64_decode(r, "record", 1 << 20).expect("b64")).expect("envelope")).collect()
    }

    async fn tags(&self) -> Vec<md_records::tags::Tag> {
        self.pulled().await.iter().map(|e| e.tag).collect()
    }

    /// After an approval on PostgreSQL the new phone gets its token (its device row exists now).
    async fn new_phone_signs_in(&self) {
        if let Some(dir) = &self.pg {
            dir.issue_token(self.house, self.new_phone, self.token(self.new_phone)).await.expect("token");
        }
    }
}

fn memory_server() -> Server {
    let (house, house_b) = (HouseholdId::from_u128(0xa), HouseholdId::from_u128(0xb));
    let [owner, driver, driver2, new_phone, owner_b] = [0xd1, 0xd2, 0xd4, 0xd5, 0xdb].map(DeviceId::from_u128);
    let who = [(owner, house, Role::Owner), (driver, house, Role::Driver), (driver2, house, Role::Driver), (new_phone, house, Role::Driver), (owner_b, house_b, Role::Owner)];
    let tokens: Vec<(DeviceId, Vec<u8>)> = who.iter().map(|(d, ..)| (*d, format!("token-{:x}", d.as_u128()).into_bytes())).collect();
    let callers: Vec<(Vec<u8>, Caller)> = who.iter().zip(&tokens).map(|((d, h, r), (_, t))| (t.clone(), Caller { household: *h, device: *d, role: *r })).collect();
    let mut table = Sessions::default();
    for (t, c) in &callers {
        table.insert(t, Session { household: c.household });
    }
    // The new phone is not a device of the household until the owner approves it.
    let active: Vec<_> = who.iter().filter(|(d, ..)| *d != new_phone).copied().collect();
    let clock = Arc::new(AtomicI64::new(START));
    let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(clock.load(Ordering::SeqCst)));
    let api = Arc::new(Api::new(Arc::new(Dir::new(callers, &active)), Arc::new(MemStore::default()), Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>, Arc::new(md_relay::channel::Relay::new()), now, "1.0.0"));
    Server { app: router(api, Arc::new(table)), house, house_b, owner, driver, driver2, new_phone, owner_b, tokens, pg: None }
}

/// A PostgreSQL-backed server over a fresh household (its own devices and tokens).
async fn pg_server(url: &str) -> Server {
    static N: AtomicU64 = AtomicU64::new(0);
    let fresh = || {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        ((nanos << 16) | u128::from(N.fetch_add(1, Ordering::Relaxed) + 1)) | (1 << 127)
    };
    let pool = connect(url, 8).expect("pool");
    migrate(&pool).await.expect("migrate");
    md_server::routes::idem::migrate_edge(&pool).await.expect("migrate edge");
    let store = PgStore::new(pool);
    let (house, house_b) = (HouseholdId::from_u128(fresh()), HouseholdId::from_u128(fresh()));
    let dir = PgDirectory::new(store.clone());
    let mut table = Sessions::default();
    let mut tokens = Vec::new();
    let [owner, driver, driver2, new_phone, owner_b] = [(); 5].map(|()| DeviceId::from_u128(fresh()));
    for (device, role, h) in [(owner, "owner", house), (driver, "driver", house), (driver2, "driver", house), (owner_b, "owner", house_b)] {
        store.enrol_device(h, device, role, &Keys(dev_key(device)).public_key().expect("public key")).await.expect("enrol");
    }
    for (device, h) in [(owner, house), (driver, house), (driver2, house), (new_phone, house), (owner_b, house_b)] {
        let t = format!("tok-{:x}", fresh()).into_bytes();
        if device != new_phone {
            dir.issue_token(h, device, &t).await.expect("token");
        }
        table.insert(&t, Session { household: h });
        tokens.push((device, t));
    }
    let clock = Arc::new(AtomicI64::new(START));
    let api = Arc::new(Api::with_state(Arc::new(dir.clone()), Arc::new(PgState::new(store)), Arc::new(Ed25519Signer::from_seed(&[9; 32])), Arc::new(md_relay::channel::Relay::new()), Arc::new(move || Timestamp::from_unix_millis(clock.load(Ordering::SeqCst))), "1.0.0"));
    Server { app: router(api, Arc::new(table)), house, house_b, owner, driver, driver2, new_phone, owner_b, tokens, pg: Some(dir) }
}

fn nd(device: DeviceId, key: &[u8], replaces: Option<DeviceId>, at: i64) -> ax::NewDevice {
    ax::NewDevice { device, key: key.to_vec(), replaces, at: ts(at) }
}

fn body_has(text: &str, what: &str) -> bool {
    text.contains(what)
}

/// server_access_inv_001 (end to end): a DutyStarted uploaded without the driver's consent, contract or terms is refused and nothing changes; with all three, including in the same upload before it, it is accepted and the owner sees the duty start (PRV-024).
#[tokio::test]
async fn server_access_inv_001() {
    duty_scenario(&memory_server()).await;
}

async fn duty_scenario(first: &Server) {
    // Each of the three missing in turn, the other two written before the duty start: refused with a clear error, nothing stored.
    for missing in 0..3 {
        let s = if missing == 0 { None } else { Some(memory_server()) };
        let s = s.as_ref().unwrap_or(first);
        let mut p = s.phone(s.driver);
        if missing != 0 {
            p.apply(cx::build_consent(&p.actor(), &p.store, &p.keys, times(1), Purpose::Monitoring, Decision::Given, ts(1)));
        }
        if missing != 1 {
            p.apply(cx::build_contract(&p.actor(), &p.store, &p.keys, times(2), ts(2)));
        }
        if missing != 2 {
            p.apply(cx::build_terms(&p.actor(), &p.store, &p.keys, times(3), ts(3)));
        }
        p.start_duty(10);
        let (st, text) = s.try_send(&mut p).await;
        assert_eq!(st, StatusCode::FORBIDDEN, "missing {missing}: {text}");
        assert!(body_has(&text, "consent-required") && body_has(&text, "Duty cannot start"), "{text}");
        assert!(s.pulled().await.is_empty(), "nothing was applied, not even the consent records of the same upload");
    }
    // Consent written after the duty start does not count.
    let s = memory_server();
    let mut p = s.phone(s.driver);
    p.start_duty(1);
    p.consent_trio();
    let (st, text) = s.try_send(&mut p).await;
    assert_eq!(st, StatusCode::FORBIDDEN, "{text}");
    assert!(s.pulled().await.is_empty());
    // A withdrawn consent does not count.
    let s = memory_server();
    let mut p = s.phone(s.driver);
    p.consent_trio();
    cx::withdraw_monitoring(&p.actor(), &p.store, &p.keys, times(4), ts(4), false).expect("withdrawn");
    p.start_duty(10);
    assert_eq!(s.try_send(&mut p).await.0, StatusCode::FORBIDDEN);
    assert!(s.pulled().await.is_empty());

    // All three before the duty start in the same upload: accepted, and the owner's pull holds the duty start.
    let s = memory_server();
    let mut p = s.phone(s.driver);
    p.consent_trio();
    p.start_duty(10);
    s.send(&mut p).await;
    let tags = s.tags().await;
    assert_eq!(tags.len(), 4);
    assert!(tags.contains(&DutyStarted::TAG), "the owner sees the duty start");
    // All three stored by an earlier upload, the duty start alone later: accepted.
    let s = memory_server();
    let mut p = s.phone(s.driver);
    p.consent_trio();
    s.send(&mut p).await;
    p.start_duty(10);
    s.send(&mut p).await;
    assert!(s.tags().await.contains(&DutyStarted::TAG));
    // The rule is per driver device: a second driver without consent is refused while the first is accepted.
    let mut q = s.phone(s.driver2);
    q.start_duty(11);
    assert_eq!(s.try_send(&mut q).await.0, StatusCode::FORBIDDEN);
}

/// server_access_inv_002 (end to end): an under-18 date of birth is refused at admission through the exported join path and by the server, and an 18-year-old is admitted (PRV-025). The server's HTTP enrolment is `server_access_inv_002_pg` (it needs PostgreSQL).
#[test]
fn server_access_inv_002() {
    use md_ffi::{errors::FfiError, x_server_access::join_driver};
    let join = |y, m, d| join_driver(vec![7; 16], vec![4; 65], "invite".to_owned(), y, m, d, START);
    // The exported join path: 17 years 364 days is refused, exactly 18 today is admitted, with the date the server checks.
    assert!(matches!(join(2005, 11, 15), Err(FfiError::Core(_))), "17 years, 364 days");
    assert!(matches!(join(2030, 1, 1), Err(FfiError::Core(_))), "born in the future");
    assert!(matches!(join(2001, 2, 29), Err(FfiError::InvalidInput(_))), "not a date");
    let ok = join(2005, 11, 14).expect("exactly 18 on the UTC date");
    assert_eq!(ok.date_of_birth, "2005-11-14");
    assert!(matches!(join_driver(vec![7; 15], vec![4; 65], "i".to_owned(), 1990, 1, 1, START), Err(FfiError::InvalidInput(_))), "a short id");
    assert!(matches!(join_driver(vec![7; 16], vec![4; 66], "i".to_owned(), 1990, 1, 1, START), Err(FfiError::InvalidInput(_))), "an oversize key");
    // The server's own check of what the phone sends: the same rule, and no text that is not a date passes.
    let check = |dob: &str| md_server::x_server_access::check_driver_age(dob, START).map_err(|e| e.into_response().status());
    assert_eq!(check(&ok.date_of_birth), Ok(()));
    assert_eq!(check("1990-01-31"), Ok(()));
    assert_eq!(check("2005-11-15"), Err(StatusCode::FORBIDDEN));
    assert_eq!(check("2023-11-14"), Err(StatusCode::FORBIDDEN));
    assert_eq!(check("2030-01-01"), Err(StatusCode::BAD_REQUEST));
    for bad in ["", "2005-11-1", "20051114", "2005/11/14", "+005-11-14", "2005-13-14", "2001-02-29", "2005-11-14 ", "-005-11-14", "2005-1１-14"] {
        assert_eq!(check(bad), Err(StatusCode::BAD_REQUEST), "{bad:?}");
    }
}

/// The PostgreSQL half of `server_access_inv_002` (end to end): the real enrolment route refuses an under-18 date of birth
/// before the invite is spent, and admits the 18-year-old the join path produced.
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_access_inv_002_pg() {
    use md_server::routes::signin::SignIn;
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let pool = connect(&url, 8).expect("pool");
    migrate(&pool).await.expect("migrate");
    let store = PgStore::new(pool);
    let clock_fn: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(|| Timestamp::from_unix_millis(START));
    let sessions = Arc::new(Sessions::default().with_sign_in(Arc::new(SignIn::new(store.clone(), clock_fn.clone()))));
    let api = Arc::new(Api::with_state(Arc::new(PgDirectory::new(store.clone())), Arc::new(PgState::new(store.clone())), Arc::new(Ed25519Signer::from_seed(&[9; 32])), Arc::new(md_relay::channel::Relay::new()), clock_fn, "1.0.0"));
    let app = router(api, sessions);
    let call = |method: Method, uri: String, bearer: Option<String>, body: String| {
        let app = app.clone();
        async move {
            let mut req = Request::builder().method(method).uri(uri).header("Idempotency-Key", "k-1");
            if let Some(t) = bearer {
                req = req.header("authorization", format!("Bearer {t}"));
            }
            let res = app.oneshot(req.body(Body::from(body)).expect("request")).await.expect("response");
            let status = res.status();
            (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
        }
    };
    let random_key = || {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).expect("os random");
        SigningKey::from_slice(&seed).expect("seed")
    };
    static N: AtomicU64 = AtomicU64::new(0);
    let fresh = || {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        ((nanos << 16) | u128::from(N.fetch_add(1, Ordering::Relaxed) + 1)) | (1 << 127)
    };
    let b64 = |k: &SigningKey| codec::b64_encode(&k.verifying_key().to_sec1_bytes());
    // The owner enrols with a passkey, then makes an invite.
    let (passkey, owner_key, owner_dev) = (random_key(), random_key(), DeviceId::from_u128(fresh()));
    let (_, nonce_body) = call(Method::POST, "/v1/auth/nonce".into(), None, "{}".into()).await;
    let nonce = codec::b64_decode(&serde_json::from_slice::<NonceResponse>(&nonce_body).expect("nonce").nonce, "nonce", 64).expect("b64");
    let assertion: Signature = passkey.sign(&nonce);
    let credential = serde_json::json!({
        "credential_id": codec::b64_encode(&fresh().to_be_bytes()), "public_key": b64(&passkey), "recovery_codes": ["RECOVER0001", "RECOVER0002"],
        "nonce": codec::b64_encode(&nonce), "assertion": codec::b64_encode(&assertion.to_bytes()),
    })
    .to_string();
    let owner_req = EnrolOwnerRequest { device_id: codec::id_to_hex(owner_dev.as_u128()), device_public_key: b64(&owner_key), passkey_credential: credential, attestation: None };
    let (st, body) = call(Method::POST, "/v1/enrol/owner".into(), None, serde_json::to_string(&owner_req).expect("json")).await;
    assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let owner: SessionTokens = serde_json::from_slice(&body).expect("tokens");
    let (st, body) = call(Method::POST, format!("/v1/households/{}/invites", owner.household_id), Some(owner.access_token.clone()), "{}".into()).await;
    assert_eq!(st, StatusCode::OK);
    let invite: InviteResponse = serde_json::from_slice(&body).expect("invite");

    let (device, key) = (DeviceId::from_u128(fresh()), random_key());
    let enrol = |dob: String| {
        let req = EnrolDriverRequest { device_id: codec::id_to_hex(device.as_u128()), device_public_key: b64(&key), invite_code: invite.qr_payload.clone(), attestation: None, date_of_birth: dob };
        call(Method::POST, "/v1/enrol/driver".into(), None, serde_json::to_string(&req).expect("json"))
    };
    // Under 18 on the UTC date: refused, no device created, the invite is not spent.
    let (st, body) = enrol("2005-11-15".into()).await;
    assert_eq!(st, StatusCode::FORBIDDEN, "{}", String::from_utf8_lossy(&body));
    assert!(String::from_utf8_lossy(&body).contains("driver-under-18"));
    assert_eq!(store.device_household(device).await.expect("db"), None, "no device was created");
    assert_eq!(enrol("not a date".into()).await.0, StatusCode::BAD_REQUEST);
    // The join path's own output for exactly 18 is admitted, with the very invite the refused tries left unspent.
    let join = md_ffi::x_server_access::join_driver(device.as_u128().to_be_bytes().to_vec(), key.verifying_key().to_sec1_bytes().to_vec(), invite.qr_payload.clone(), 2005, 11, 14, START).expect("18 today");
    let (st, body) = enrol(join.date_of_birth).await;
    assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    assert_eq!(serde_json::from_slice::<SessionTokens>(&body).expect("tokens").household_id, owner.household_id);
}

/// What `replace_phone` leaves behind.
struct Replaced {
    old: Phone,
    new: Phone,
    other: Phone,
    owner: Phone,
}

/// The whole replacement: the old driver phone and a second driver upload; the new phone is refused; the owner approves it
/// (replacing the old one) through md-core; the new phone then uploads its own records.
async fn replace_phone(s: &Server) -> Replaced {
    let (mut old, mut other, mut owner, mut new) = (s.phone(s.driver), s.phone(s.driver2), s.phone(s.owner), s.phone(s.new_phone));
    old.consent_trio();
    old.start_duty(10);
    other.consent_trio();
    for p in [&mut old, &mut other] {
        s.send(p).await;
    }
    // Before the approval the new phone is no device of the household.
    new.consent_trio();
    assert!(matches!(s.try_send(&mut new).await.0, StatusCode::FORBIDDEN | StatusCode::UNAUTHORIZED), "a phone nobody approved cannot upload");
    new.sent = 0;
    // The owner's phone holds the old phone's records (the pull), then approves the new phone in person.
    owner.store.register_device(s.driver, *dev_key(s.driver).verifying_key());
    for b in old.own_bytes() {
        owner.store.apply(&b).expect("the owner merged the old phone's records");
    }
    let key = new.keys.public_key().expect("key");
    ax::approve_new_device(&owner.actor(), &owner.store, &owner.keys, times(20), &nd(s.new_phone, &key, Some(s.driver), 20)).expect("approved");
    s.send(&mut owner).await;
    s.new_phone_signs_in().await;
    Replaced { old, new, other, owner }
}

/// server_access_inv_003 (end to end): after a phone replacement the driver's export holds the records of both devices and none of another driver's (PRV-017).
#[tokio::test]
async fn server_access_inv_003() {
    export_scenario(&memory_server()).await;
}

async fn export_scenario(s: &Server) {
    let mut r = replace_phone(s).await;
    r.new.start_duty(30);
    s.send(&mut r.new).await;
    let (n_old, n_new, n_other) = (r.old.last(), r.new.last(), r.other.last());
    let hex = |d: DeviceId| codec::id_to_hex(d.as_u128());
    // The new phone's export holds both phones' records, the second driver's and the owner's none.
    let (st, mine) = s.get_json("exports/driver", s.token(s.new_phone)).await;
    assert_eq!(st, StatusCode::OK, "{mine}");
    assert_eq!(mine["summary"], format!("{} records", n_old + n_new));
    let json = mine["json"].as_str().expect("json");
    assert!(json.contains(&hex(s.driver)) && json.contains(&hex(s.new_phone)), "{json}");
    assert!(!json.contains(&hex(s.driver2)) && !json.contains(&hex(s.owner)), "{json}");
    // The second driver's export is theirs alone: the replacement of another phone adds nothing to it.
    let (_, theirs) = s.get_json("exports/driver", s.token(s.driver2)).await;
    assert_eq!(theirs["summary"], format!("{n_other} records"));
    assert!(!theirs["json"].as_str().expect("json").contains(&hex(s.driver)));
    // The old phone is revoked: it can no longer ask for anything.
    assert_ne!(s.get_json("exports/driver", s.token(s.driver)).await.0, StatusCode::OK);
    // The same through the exported function the phone app calls over the records it holds.
    let all: Vec<Vec<u8>> = s.pulled().await.iter().map(|e| e.encode().expect("encode")).collect();
    let owners = vec![s.owner.as_u128().to_be_bytes().to_vec()];
    let f = md_ffi::x_server_access::driver_export_all(s.new_phone.as_u128().to_be_bytes().to_vec(), owners, all.clone()).expect("export");
    assert_eq!(f.summary, mine["summary"].as_str().expect("summary"));
    // A driver cannot link another driver's phone to its own: a forged chain record from a driver device is not believed.
    let owners_none: Vec<Vec<u8>> = vec![];
    let none = md_ffi::x_server_access::driver_export_all(s.new_phone.as_u128().to_be_bytes().to_vec(), owners_none, all).expect("export");
    assert_eq!(none.summary, format!("{n_new} records"), "without an owner to vouch for the link only the phone's own records");
    let forged = NewDeviceChain { at: ts(40), old_device: s.driver2.as_u128(), new_device: s.new_phone.as_u128(), old_head: [0; 32] };
    r.new.direct(&forged);
    s.send(&mut r.new).await;
    let (_, again) = s.get_json("exports/driver", s.token(s.new_phone)).await;
    assert_eq!(again["summary"], format!("{} records", n_old + n_new + 1), "the forged link adds the second driver's records to nothing");
    assert!(!again["json"].as_str().expect("json").contains(&hex(s.driver2)));
    // Owners and drivers of other households get nothing of it.
    assert_eq!(s.get_json("exports/driver", s.token(s.owner)).await.0, StatusCode::FORBIDDEN);
    assert_eq!(s.call_in(s.house, Method::GET, "exports/driver", s.token(s.owner_b), "").await.0, StatusCode::FORBIDDEN, "another household's caller is refused");
}

/// server_access_inv_004 (end to end): an owner-approved new phone gets its key added, the chain record and household log entry are written, and the new phone's upload is accepted (PROF-010, UR-28, INT-16).
#[tokio::test]
async fn server_access_inv_004() {
    approval_scenario(&memory_server()).await;
}

async fn approval_scenario(s: &Server) {
    let mut r = replace_phone(s).await;
    // The household log holds the approval (the log entry) and the signed chain record: old device, new device, old head.
    let envs = s.pulled().await;
    let approval = envs.iter().find(|e| e.tag == NewDeviceApproval::TAG).expect("the approval is in the household log");
    let a = approval.payload_as::<NewDeviceApproval>().expect("decodes");
    assert_eq!((a.new_device, a.old_device), (s.new_phone.as_u128(), Some(s.driver.as_u128())));
    assert_eq!(a.new_device_key, r.new.keys.public_key().expect("key"));
    assert_eq!(approval.id.device(), s.owner, "signed by the owner's device");
    let chain = envs.iter().find(|e| e.tag == NewDeviceChain::TAG).expect("the chain record is in the household log");
    let c = chain.payload_as::<NewDeviceChain>().expect("decodes");
    let old_head = envs.iter().filter(|e| e.id.device() == s.driver).max_by_key(|e| e.id.seq()).expect("old chain").hash().expect("hash");
    assert_eq!((c.old_device, c.new_device, c.old_head), (s.driver.as_u128(), s.new_phone.as_u128(), old_head));
    assert_eq!(chain.id.device(), s.owner, "signed by the owner's device");
    // The new phone can now upload what it wrote before, and the old phone, replaced, cannot.
    s.send(&mut r.new).await;
    assert!(s.pulled().await.iter().any(|e| e.id.device() == s.new_phone));
    r.old.start_duty(50);
    assert_ne!(s.try_send(&mut r.old).await.0, StatusCode::OK, "the replaced phone is revoked");
    // A repeat of the approval upload changes nothing (retry after a lost answer).
    let before = s.pulled().await.len();
    s.send(&mut r.owner).await;
    assert_eq!(s.pulled().await.len(), before);
}

/// server_access_inv_005: an approval with a bad owner signature, and one from another household, are refused with nothing changed.
#[tokio::test]
async fn server_access_inv_005() {
    let s = memory_server();
    let (mut old, mut new) = (s.phone(s.driver), s.phone(s.new_phone));
    old.consent_trio();
    s.send(&mut old).await;
    let key = new.keys.public_key().expect("key");
    let log_size = s.pulled().await.len();

    // 1. A signature that is not the owner's: a forger holds the owner's device id but another key.
    let mut forger = Phone::with_key(s.owner, DeviceRole::Owner, s.house, SigningKey::from_slice(&[77u8; 32]).expect("seed"));
    forger.store.register_device(s.driver, *dev_key(s.driver).verifying_key());
    for b in old.own_bytes() {
        forger.store.apply(&b).expect("merged");
    }
    ax::approve_new_device(&forger.actor(), &forger.store, &forger.keys, times(20), &nd(s.new_phone, &key, Some(s.driver), 20)).expect("built locally");
    let (st, text) = s.try_send_as(&mut forger, s.owner).await;
    assert!(st.is_client_error(), "{st} {text}");
    assert_eq!(s.pulled().await.len(), log_size, "a bad signature stores nothing");

    // 2. A driver device's approval is not the owner's.
    old.direct(&NewDeviceApproval { new_device: s.new_phone.as_u128(), new_device_key: key.clone(), old_device: None, at: ts(21) });
    let (st, text) = s.try_send(&mut old).await;
    assert_eq!(st, StatusCode::FORBIDDEN, "{text}");
    assert!(text.contains("approval-refused"));
    assert_eq!(s.pulled().await.len(), log_size);

    // 3. The owner of another household: to this household's route, and with this household's driver named as the old phone.
    let mut ob = s.phone(s.owner_b);
    ax::approve_new_device(&ob.actor(), &ob.store, &ob.keys, times(22), &nd(s.new_phone, &key, Some(s.driver), 22)).expect("built locally");
    let body = ob.body();
    let (st, _) = s.call_in(s.house, Method::POST, "records", s.token(s.owner_b), &body).await;
    assert_eq!(st, StatusCode::FORBIDDEN, "another household's owner cannot write to this household");
    let (st, text) = s.call_in(s.house_b, Method::POST, "records", s.token(s.owner_b), &body).await;
    let text = String::from_utf8_lossy(&text).into_owned();
    assert_eq!(st, StatusCode::CONFLICT, "{text}");
    assert!(text.contains("device-conflict"), "the named old phone is not a driver of the owner's own household: {text}");
    assert_eq!(s.pulled().await.len(), log_size);

    // 4. An approval whose chain record is missing or names another head is refused.
    let mut owner = s.phone(s.owner);
    owner.store.register_device(s.driver, *dev_key(s.driver).verifying_key());
    for b in old.own_bytes() {
        owner.store.apply(&b).expect("merged");
    }
    let approval = ax::build_new_device_approval(&owner.actor(), &owner.store, &owner.keys, times(23), &nd(s.new_phone, &key, Some(s.driver), 23)).expect("built");
    owner.store.apply(&approval).expect("applied");
    let (st, text) = s.try_send(&mut owner).await;
    assert_eq!(st, StatusCode::CONFLICT, "an approval without its chain record: {text}");
    assert!(text.contains("chain-mismatch"));
    assert_eq!(s.pulled().await.len(), log_size);

    // After all of that the new phone still cannot upload and the old one still can.
    new.consent_trio();
    assert!(matches!(s.try_send(&mut new).await.0, StatusCode::FORBIDDEN | StatusCode::UNAUTHORIZED), "the new phone was never added");
    assert_eq!(s.get_json("exports/driver", s.token(s.driver)).await.0, StatusCode::OK, "the old phone was never revoked");

    // A role rule on the phone too: a driver device writes no approval, and a key that is no P-256 point is refused.
    assert!(matches!(ax::build_new_device_approval(&old.actor(), &old.store, &old.keys, times(24), &nd(s.new_phone, &key, None, 24)), Err(ax::AccessError::Write(_))));
    assert_eq!(ax::build_new_device_approval(&owner.actor(), &owner.store, &owner.keys, times(24), &nd(s.new_phone, &[1, 2, 3], None, 24)), Err(ax::AccessError::BadKey));
    assert_eq!(ax::build_new_device_approval(&owner.actor(), &owner.store, &owner.keys, times(24), &nd(s.driver, &key, Some(s.driver), 24)), Err(ax::AccessError::SameDevice));
}

impl Server {
    /// Uploads `phone`'s unsent records with the token of `as_device`.
    async fn try_send_as(&self, phone: &mut Phone, as_device: DeviceId) -> (StatusCode, String) {
        let body = phone.body();
        let (st, b) = self.call_in(phone.house, Method::POST, "records", self.token(as_device), &body).await;
        (st, String::from_utf8_lossy(&b).into_owned())
    }
}

/// With PostgreSQL: the duty gate, the export across a replaced phone and the approval work over the stored log, and the new
/// device row is added by the approval (each scenario on its own household).
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_access_inv_004_pg() {
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    approval_scenario(&pg_server(&url).await).await;
    export_scenario(&pg_server(&url).await).await;
    let s = pg_server(&url).await;
    let mut p = s.phone(s.driver);
    p.start_duty(10);
    let (st, text) = s.try_send(&mut p).await;
    assert_eq!(st, StatusCode::FORBIDDEN, "{text}");
    assert!(s.pulled().await.is_empty());
    let mut q = s.phone(s.driver2);
    q.consent_trio();
    q.start_duty(11);
    s.send(&mut q).await;
    assert_eq!(s.pulled().await.len(), 4);
}
