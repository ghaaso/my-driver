//! Tests of `md-x-core-consent` (PRV-005, PRV-006, PRV-017..019, PRV-024, PRV-025, PROF-002): the phone's consent, contract,
//! terms, withdrawal and breach records are written by md-core's own functions, uploaded to the running server with
//! `UploadRequest`, and the server's answers are checked (the owner's pull, the consent-flag route, the two exports, the breach
//! route). The PostgreSQL test needs `MD_PG_URL` (run with `-- --include-ignored`).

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
use md_attendance::{
    duty::{DutyKind, DutyRecord, DutyStarted},
    geofence::Fix as DutyFix,
};
use md_consent::{
    log::Decision,
    minors::{Date, DriverAgeError},
    notices::Purpose,
    retention::BreachRecord,
    x_consent::BreachNoticeRecord,
    x_record_kinds::{ConsentEntryRecord, ConsentWithdrawal, MonitoringContractSigned},
};
use md_core::{
    ports::{SecureKeyStore, SecureKeyStoreError},
    store::HouseholdStore,
    x_consent::{self as cx, ConsentWriteError, DutyStartRefused, JoinError},
    x_records::{Actor, DeviceRole, RecordWriteError},
};
use md_identity::{
    profile::{CameraImage, ImageSource, JoinItems, Licence, NicNumber},
    roles::Role,
    x_record_kinds::TermsAccepted,
};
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

const START: i64 = 1_700_000_000_000;
const HOUR: i64 = 3_600_000;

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
    fn new(device: DeviceId, role: DeviceRole, house: HouseholdId) -> Self {
        let keys = Keys(dev_key(device));
        let mut store = HouseholdStore::new(MemStore::default(), house);
        store.register_device(device, *keys.0.verifying_key());
        Self { device, role, keys, store, house, sent: 0 }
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

    /// The phone app's step: a built record is applied to the local log (the shell then uploads it).
    fn apply(&self, built: Result<Vec<u8>, ConsentWriteError>) {
        self.store.apply(&built.expect("built")).expect("the local log takes it");
    }

    /// The next envelope of this chain around `kind`, built directly so it can be one md-core would refuse (the wrong role).
    fn direct<K: RecordKind>(&self, kind: &K) {
        let last = self.last();
        let (prev, lamport) = if last == 0 { (GENESIS, 1) } else { (self.envelope(last).hash().expect("hash"), self.envelope(last).lamport + 1) };
        let mut env = Envelope::new(RecordId::new(self.device, Seq::new(last + 1)), lamport, prev, self.house, AuthorId(1), KeyId(1), 1, times(1), None, None, kind).expect("envelope");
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
    house: HouseholdId,
    clock: Arc<AtomicI64>,
    owner: DeviceId,
    driver: DeviceId,
    driver2: DeviceId,
    t_owner: Vec<u8>,
    t_driver: Vec<u8>,
    t_driver2: Vec<u8>,
}

impl Server {
    fn owner_phone(&self) -> Phone {
        Phone::new(self.owner, DeviceRole::Owner, self.house)
    }
    fn driver_phone(&self) -> Phone {
        Phone::new(self.driver, DeviceRole::Driver, self.house)
    }
    fn driver2_phone(&self) -> Phone {
        Phone::new(self.driver2, DeviceRole::Driver, self.house)
    }

    fn token(&self, device: DeviceId) -> &[u8] {
        [(self.owner, &self.t_owner), (self.driver, &self.t_driver), (self.driver2, &self.t_driver2)].into_iter().find(|(d, _)| *d == device).map(|(_, t)| t.as_slice()).expect("a known device")
    }

    async fn call(&self, method: Method, tail: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
        static N: AtomicU64 = AtomicU64::new(0);
        let req = Request::builder()
            .method(method)
            .uri(format!("/v1/households/{}/{tail}", codec::id_to_hex(self.house.as_u128())))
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
        let (st, b) = self.call(Method::POST, "records", self.token(phone.device), &body).await;
        assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    }

    async fn get_json(&self, tail: &str, token: &[u8]) -> (StatusCode, serde_json::Value) {
        let (st, b) = self.call(Method::GET, tail, token, "").await;
        (st, serde_json::from_slice(&b).unwrap_or(serde_json::Value::Null))
    }

    /// The owner's pull of the household log, decoded.
    async fn pulled(&self) -> Vec<Envelope> {
        let (st, b) = self.call(Method::GET, "records", &self.t_owner, "").await;
        assert_eq!(st, StatusCode::OK);
        let page: PullResponse = serde_json::from_slice(&b).expect("pull");
        page.records.iter().map(|r| Envelope::decode(&codec::b64_decode(r, "record", 1 << 20).expect("b64")).expect("envelope")).collect()
    }
}

fn sessions(tokens: &[(Vec<u8>, Caller)]) -> Sessions {
    let mut s = Sessions::default();
    for (t, c) in tokens {
        s.insert(t, Session { household: c.household });
    }
    s
}

fn memory_server() -> Server {
    let house = HouseholdId::from_u128(0xa);
    let (owner, driver, driver2) = (DeviceId::from_u128(0xd1), DeviceId::from_u128(0xd2), DeviceId::from_u128(0xd4));
    let (t_owner, t_driver, t_driver2) = (b"token-owner".to_vec(), b"token-driver".to_vec(), b"token-driver2".to_vec());
    let tokens = vec![
        (t_owner.clone(), Caller { household: house, device: owner, role: Role::Owner }),
        (t_driver.clone(), Caller { household: house, device: driver, role: Role::Driver }),
        (t_driver2.clone(), Caller { household: house, device: driver2, role: Role::Driver }),
    ];
    let table = sessions(&tokens);
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst)));
    let api = Arc::new(Api::new(Arc::new(Dir(tokens)), Arc::new(MemStore::default()), Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>, Arc::new(md_relay::channel::Relay::new()), now, "1.0.0"));
    Server { app: router(api, Arc::new(table)), house, clock, owner, driver, driver2, t_owner, t_driver, t_driver2 }
}

fn duty(at: Timestamp) -> DutyStarted {
    let pos = LatLon::new(Latitude::from_e7(311_000_000).expect("lat"), Longitude::from_e7(743_000_000).expect("lon"));
    DutyStarted { record: DutyRecord { kind: DutyKind::Start, at, fix: DutyFix { at, pos, accuracy: Some(Metres::new(12)), is_mock: false, bssid: None } }, warning: None }
}

/// A driver phone with the given parts of what duty needs already written.
fn driver_with(s: &Server, consent: bool, contract: bool, terms: bool) -> Phone {
    let p = s.driver_phone();
    if consent {
        p.apply(cx::build_consent(&p.actor(), &p.store, &p.keys, times(1), Purpose::Monitoring, Decision::Given, ts(1)));
    }
    if contract {
        p.apply(cx::build_contract(&p.actor(), &p.store, &p.keys, times(2), ts(2)));
    }
    if terms {
        p.apply(cx::build_terms(&p.actor(), &p.store, &p.keys, times(3), ts(3)));
    }
    p
}

/// core_consent_inv_001 (end to end): a driver with consent, a signed contract and the accepted terms starts duty, and the records reach the owner through the server; without any one of them duty start is refused (PRV-024, PROF-002).
#[tokio::test]
async fn core_consent_inv_001() {
    let s = memory_server();
    let at = ts(10);
    for (consent, contract, terms, want) in [
        (false, true, true, DutyStartRefused::Consent(md_consent::monitoring::DutyRefusal::NoConsent)),
        (true, false, true, DutyStartRefused::Consent(md_consent::monitoring::DutyRefusal::NoContract)),
        (true, true, false, DutyStartRefused::NoTerms),
    ] {
        let p = driver_with(&s, consent, contract, terms);
        let before = p.last();
        let r = cx::build_duty_started_checked(&p.actor(), &p.store, &p.keys, times(10), &duty(at));
        assert_eq!(r, Err(want), "consent {consent}, contract {contract}, terms {terms}");
        assert_eq!(p.last(), before, "a refused start writes nothing");
    }
    // An owner device is refused the driver's own records before anything is signed.
    let owner = s.owner_phone();
    assert!(matches!(cx::build_consent(&owner.actor(), &owner.store, &owner.keys, times(1), Purpose::Monitoring, Decision::Given, ts(1)), Err(ConsentWriteError::Write(RecordWriteError::RoleRefused { .. }))));
    assert_eq!(owner.last(), 0);

    let mut drv = driver_with(&s, true, true, true);
    let bytes = cx::build_duty_started_checked(&drv.actor(), &drv.store, &drv.keys, times(10), &duty(at)).expect("duty start passes the gate");
    drv.store.apply(&bytes).expect("applied");
    s.send(&mut drv).await;
    let tags: Vec<_> = s.pulled().await.iter().map(|e| e.tag).collect();
    for want in [ConsentEntryRecord::TAG, MonitoringContractSigned::TAG, TermsAccepted::TAG, DutyStarted::TAG] {
        assert!(tags.contains(&want), "the owner's pull holds tag {want:?}");
    }
}

/// core_consent_inv_002 (end to end): a monitoring withdrawal by the driver gives one owner-visible flag, and the driver can no longer start duty (PRV-006).
#[tokio::test]
async fn core_consent_inv_002() {
    let s = memory_server();
    withdrawal_scenario(&s).await;
}

async fn withdrawal_scenario(s: &Server) {
    let mut drv = driver_with(s, true, true, true);
    cx::check_duty_start(&drv.actor(), &drv.store, ts(10)).expect("duty may start before the withdrawal");
    // The flag record is refused while consent is still given.
    assert_eq!(cx::build_withdrawal_flag(&drv.actor(), &drv.store, &drv.keys, times(11), ts(11), true), Err(ConsentWriteError::NotWithdrawn));
    cx::withdraw_monitoring(&drv.actor(), &drv.store, &drv.keys, times(11), ts(11), true).expect("withdrawn");
    s.send(&mut drv).await;
    let (st, flags) = s.get_json("consent-flags", &s.t_owner).await;
    assert_eq!(st, StatusCode::OK);
    let list = flags["flags"].as_array().expect("flags");
    assert_eq!(list.len(), 1, "one flag for one withdrawal: {flags}");
    assert_eq!(list[0]["driver"], codec::id_to_hex(s.driver.as_u128()));
    assert_eq!(list[0]["purpose"], "monitoring");
    assert_eq!(list[0]["at_ms"], START + 11);
    assert_eq!(list[0]["capture_until_duty_end"], true);
    assert_eq!(s.get_json("consent-flags", &s.t_owner).await.1["flags"].as_array().map(Vec::len), Some(1), "a second read shows the same one flag");
    assert!(s.pulled().await.iter().any(|e| e.tag == ConsentWithdrawal::TAG));
    // The driver may not read the owner's flags, and an owner device may not write a withdrawal.
    assert_eq!(s.get_json("consent-flags", &s.t_driver).await.0, StatusCode::FORBIDDEN);
    let owner = s.owner_phone();
    assert!(matches!(cx::build_withdrawal_flag(&owner.actor(), &owner.store, &owner.keys, times(1), ts(1), false), Err(ConsentWriteError::Write(RecordWriteError::RoleRefused { .. }))));
    // After the withdrawal duty start is refused.
    assert_eq!(cx::check_duty_start(&drv.actor(), &drv.store, ts(12)), Err(DutyStartRefused::Consent(md_consent::monitoring::DutyRefusal::NoConsent)));
    // A withdrawal signed by a device that is not a driver is not a flag (the server applies the role rule again).
    let mut forged = s.owner_phone();
    forged.direct(&ConsentWithdrawal { purpose: 6, at: ts(20), effective_at: None });
    s.send(&mut forged).await;
    assert_eq!(s.get_json("consent-flags", &s.t_owner).await.1["flags"].as_array().map(Vec::len), Some(1));
}

fn img() -> CameraImage {
    CameraImage::new(ImageSource::AppCamera, vec![1, 2, 3]).expect("image")
}

fn items() -> JoinItems {
    JoinItems {
        photos: vec![img()],
        nic_number: Some(NicNumber::new("1234567890123").expect("nic")),
        nic_front: Some(img()),
        nic_back: Some(img()),
        licence: Some(Licence::new("L-1", Timestamp::from_unix_millis(1_000), img(), img()).expect("licence")),
        selfie: Some(img()),
    }
}

/// core_consent_inv_003: a join request carries a date of birth and an under-18 driver is refused at admission (PRV-025).
#[test]
fn core_consent_inv_003() {
    let now = ts(0); // 2023-11-14 (UTC)
    let today = cx::date_of(now).expect("date");
    assert_eq!(today, Date::new(2023, 11, 14).expect("date"));
    let dob = |y, m, d| Date::new(y, m, d).expect("date");
    assert_eq!(cx::join_request(items(), dob(2006, 11, 15), now), Err(JoinError::Age(DriverAgeError::Under18)), "17 years, 364 days");
    assert_eq!(cx::join_request(items(), dob(2015, 1, 1), now), Err(JoinError::Age(DriverAgeError::Under18)));
    assert_eq!(cx::join_request(items(), dob(2030, 1, 1), now), Err(JoinError::Age(DriverAgeError::BornInFuture)));
    let ok = cx::join_request(items(), dob(2005, 11, 14), now).expect("exactly 18 today is admitted");
    assert_eq!(ok.date_of_birth, dob(2005, 11, 14), "the request carries the date of birth");
    assert!(cx::join_request(JoinItems::default(), dob(1990, 1, 1), now).is_err(), "an incomplete request is still refused");
    assert_eq!(Date::new(2001, 2, 29), Err(DriverAgeError::BadDate));
}

/// core_consent_inv_004 (end to end): the driver gets their own export and the owner the household export through the server, and neither gets the other's (PRV-017, PRV-018).
#[tokio::test]
async fn core_consent_inv_004() {
    let s = memory_server();
    export_scenario(&s).await;
}

async fn export_scenario(s: &Server) {
    let (mut a, mut b) = (driver_with(s, true, true, true), s.driver2_phone());
    b.apply(cx::build_terms(&b.actor(), &b.store, &b.keys, times(3), ts(3)));
    let mut owner = s.owner_phone();
    owner.apply(cx::build_breach(&owner.actor(), &owner.store, &owner.keys, times(4), &BreachRecord::open(ts(4)).expect("breach")));
    let (na, nb, no) = (a.last(), b.last(), owner.last());
    for p in [&mut a, &mut b, &mut owner] {
        s.send(p).await;
    }
    let hex = |d: DeviceId| codec::id_to_hex(d.as_u128());

    // The driver's own export: only their own records, and each is one row.
    let (st, mine) = s.get_json("exports/driver", &s.t_driver).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(mine["summary"], format!("{na} records"));
    let json = mine["json"].as_str().expect("json");
    assert!(json.contains(&hex(s.driver)) && !json.contains(&hex(s.driver2)) && !json.contains(&hex(s.owner)), "{json}");
    assert!(!mine["csv"].as_str().expect("csv").contains(&hex(s.owner)));
    let (_, theirs) = s.get_json("exports/driver", &s.t_driver2).await;
    assert_eq!(theirs["summary"], format!("{nb} records"), "a second driver gets only their own");
    assert!(!theirs["json"].as_str().expect("json").contains(&hex(s.driver)));

    // The owner's household export holds every device's records.
    let (st, all) = s.get_json("exports/household", &s.t_owner).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(all["summary"], format!("{} records", na + nb + no));
    let json = all["json"].as_str().expect("json");
    assert!(json.contains(&hex(s.driver)) && json.contains(&hex(s.driver2)) && json.contains(&hex(s.owner)));
    assert!(json.contains("breach-notice") && json.contains("consent-entry"));

    // Neither gets the other's.
    assert_eq!(s.get_json("exports/household", &s.t_driver).await.0, StatusCode::FORBIDDEN);
    assert_eq!(s.get_json("exports/driver", &s.t_owner).await.0, StatusCode::FORBIDDEN);
    // The same through md-core's own functions: another device's record is refused from a driver export.
    let own_bytes: Vec<Vec<u8>> = (1..=na).map(|n| a.envelope(n).encode().expect("encode")).collect();
    assert!(cx::export_for_driver(s.driver, &own_bytes).is_ok());
    assert!(cx::export_for_driver(s.driver2, &own_bytes).is_err());
}

/// core_consent_inv_005: a breach notice record is stored, and its notices are due within 72 hours (PRV-019).
#[tokio::test]
async fn core_consent_inv_005() {
    let s = memory_server();
    breach_scenario(&s).await;
}

async fn breach_scenario(s: &Server) {
    let mut owner = s.owner_phone();
    let open = BreachRecord::open(ts(0)).expect("breach");
    assert_eq!(open.notify_by, ts(72 * HOUR));
    owner.apply(cx::build_breach(&owner.actor(), &owner.store, &owner.keys, times(0), &open));
    s.send(&mut owner).await;
    let stored = s.pulled().await.into_iter().filter(|e| e.tag == BreachNoticeRecord::TAG).count();
    assert_eq!(stored, 1, "the breach record is stored");
    let list = |v: &serde_json::Value| v["breaches"].as_array().expect("breaches").clone();
    let (st, v) = s.get_json("breaches", &s.t_owner).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list(&v).len(), 1);
    assert_eq!(list(&v)[0]["notify_by_ms"], START + 72 * HOUR, "the notices are due 72 hours after detection");
    assert_eq!(list(&v)[0]["overdue"], false);
    s.clock.store(START + 72 * HOUR + 1, Ordering::SeqCst);
    assert_eq!(list(&s.get_json("breaches", &s.t_owner).await.1)[0]["overdue"], true, "no notice by the deadline is overdue");
    // The notices go out in time: the record is written again with the time.
    let mut done = open.clone();
    done.record_notice(ts(71 * HOUR));
    owner.apply(cx::build_breach(&owner.actor(), &owner.store, &owner.keys, times(71 * HOUR), &done));
    s.send(&mut owner).await;
    let (_, v) = s.get_json("breaches", &s.t_owner).await;
    assert_eq!(list(&v).len(), 1, "one breach, updated");
    assert_eq!((list(&v)[0]["notified_in_time"].clone(), list(&v)[0]["overdue"].clone()), (true.into(), false.into()));
    // A driver device writes no breach record (md-core refuses; one forced through is ignored by the server) and reads no breach list.
    let mut drv = s.driver_phone();
    assert!(matches!(cx::build_breach(&drv.actor(), &drv.store, &drv.keys, times(1), &open), Err(ConsentWriteError::Write(RecordWriteError::RoleRefused { .. }))));
    drv.direct(&BreachNoticeRecord { detected_at: ts(5), notify_by: ts(5 + 72 * HOUR), notified_at: None });
    s.send(&mut drv).await;
    assert_eq!(list(&s.get_json("breaches", &s.t_owner).await.1).len(), 1);
    assert_eq!(s.get_json("breaches", &s.t_driver).await.0, StatusCode::FORBIDDEN);
    // A deadline that is not 72 hours is not a breach record.
    let bad = BreachNoticeRecord { detected_at: ts(0), notify_by: ts(HOUR), notified_at: None };
    assert!(md_consent::x_consent::breach_of(&bad).is_err());
}

/// The conversions round-trip: each domain struct to its record kind and back.
#[test]
fn core_consent_round_trip() {
    use md_consent::{log::ConsentLog, monitoring::{MonitoringWithdrawal, WithdrawalFlag}, x_consent as w};
    let mut log = ConsentLog::new();
    let mut recs = Vec::new();
    for (i, (p, d)) in [(Purpose::Monitoring, Decision::Given), (Purpose::Camera, Decision::Given), (Purpose::Monitoring, Decision::Withdrawn)].into_iter().enumerate() {
        log.append(p, d, ts(i as i64), (i as u64) / 2 + 1).expect("append");
        recs.push(w::entry_record(&log).expect("record"));
    }
    assert_eq!(w::log_from_records(&recs).expect("replay"), log);
    recs[1].prev[0] ^= 1;
    assert!(w::log_from_records(&recs).is_err(), "a broken chain is refused");
    let c = w::contract_signed(ts(5));
    assert_eq!(w::contract_of(&c).expect("contract").accepted_at, ts(5));
    assert!(w::contract_of(&MonitoringContractSigned { text_hash: [0; 32], ..c }).is_err());
    for active in [true, false] {
        let m = MonitoringWithdrawal { flag: WithdrawalFlag { purpose: Purpose::Monitoring, at: ts(7) }, capture_until_duty_end: active };
        assert_eq!(w::withdrawal_of(&w::withdrawal_record(&m)).expect("withdrawal"), m);
    }
    let b = BreachRecord::open(ts(9)).expect("breach");
    assert_eq!(w::breach_of(&w::breach_record(&b)).expect("breach"), b);
}

/// With PostgreSQL: roles come from `md_devices`; the withdrawal flag, both exports and the breach list work over the stored log.
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn core_consent_pg() {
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
    let dir = PgDirectory::new(store.clone());
    let mut table = Sessions::default();
    let mk = |tag: &str| (DeviceId::from_u128(fresh()), format!("tok-{tag}-{:x}", fresh()).into_bytes());
    let ((owner, t_owner), (driver, t_driver), (driver2, t_driver2)) = (mk("o"), mk("d"), mk("e"));
    for (device, role, t) in [(owner, "owner", &t_owner), (driver, "driver", &t_driver), (driver2, "driver", &t_driver2)] {
        store.enrol_device(house, device, role, &Keys(dev_key(device)).public_key().expect("public key")).await.expect("enrol");
        dir.issue_token(house, device, t).await.expect("token");
        table.insert(t, Session { household: house });
    }
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let api = Arc::new(Api::with_state(Arc::new(dir), state, Arc::new(Ed25519Signer::from_seed(&[9; 32])), Arc::new(md_relay::channel::Relay::new()), Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst))), "1.0.0"));
    let s = Server { app: router(api, Arc::new(table)), house, clock, owner, driver, driver2, t_owner, t_driver, t_driver2 };
    withdrawal_scenario(&s).await;
    s.clock.store(START, Ordering::SeqCst);
    export_scenario_pg(&s).await;
}

/// The PostgreSQL household already holds the withdrawal scenario's records, so the export is checked by membership, not by count.
async fn export_scenario_pg(s: &Server) {
    let mut b = s.driver2_phone();
    b.apply(cx::build_terms(&b.actor(), &b.store, &b.keys, times(3), ts(3)));
    s.send(&mut b).await;
    let hex = |d: DeviceId| codec::id_to_hex(d.as_u128());
    let (st, mine) = s.get_json("exports/driver", &s.t_driver).await;
    assert_eq!(st, StatusCode::OK);
    assert!(!mine["json"].as_str().expect("json").contains(&hex(s.driver2)));
    let (_, all) = s.get_json("exports/household", &s.t_owner).await;
    assert!(all["json"].as_str().expect("json").contains(&hex(s.driver2)));
    assert_eq!(s.get_json("exports/household", &s.t_driver).await.0, StatusCode::FORBIDDEN);
    breach_scenario(s).await;
}
