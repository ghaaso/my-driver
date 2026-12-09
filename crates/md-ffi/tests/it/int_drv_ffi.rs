//! Owner unit: md-x-int-drv-ffi. Tests int_drv_ffi_001 to 004: the driver's phone (`DriverApp`) against md-server's own router, run in
//! process over its in-memory state. PostgreSQL (`build_server`) is not on this PC, and its sign-in is the only part that needs it,
//! so the one route `/v1/enrol/driver` is answered by the test (it checks the typed code and registers the device); every other
//! request goes through the real router: signed uploads checked against the device key, the pay book, the workflow records, the
//! outbox and the K-D5 driver feed. The owner is a second device whose records the test writes with md-core's builders.

use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md_attendance::duty::DutyStarted;
use md_client::envelope::{Method, NetRequest, NetResponse};
use md_core::store::HouseholdStore;
use md_core::x_fuel::build_fuel_record;
use md_core::x_pay::{build_post_transaction, driver_ref, plain_transaction};
use md_core::x_records::{Actor, DeviceRole};
use md_core::x_workflow::{Time, WorkflowBook, WorkflowConfig, build_errand_transition, build_template_from_parts};
use md_driver::fold_money::DriverMoneyEvent;
use md_integrity::x_record_kinds::DeviceIntegritySignal;
use md_location::x_record_kinds::{FindRecord, ParkedFix};
use md_ffi::bridge::{NetTransportFfi, SecureKeyStoreBridge, SecureKeyStoreFfi};
use md_ffi::errors::{NetTransportFfiError, SecureKeyStoreFfiError};
use md_ffi::x_app::DriverApp;
use md_identity::roles::Role;
use md_owner::cycle::MemLog;
use md_records::cbor::{Reader, Writer};
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_records::ports::{Appended, ServerSigner, Store, StoreError};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_server::auth::{Session, Sessions, ct_eq};
use md_server::routes::{Api, Caller, Directory, router};
use md_server::signing::Ed25519Signer;
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use md_workflow::errands::ErrandState;
use md_workflow::x_record_kinds::ErrandTransition;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use serde_json::{Value, json};
use tower::ServiceExt;

const HOUSE: HouseholdId = HouseholdId::from_u128(0x1122_3344_5566_7788_99aa_bbcc_ddee_ff00);
const OWNER: DeviceId = DeviceId::from_u128(0x0E);
const OWNER_TOKEN: &[u8] = b"token-owner";
const DRIVER_TOKEN: &[u8] = b"token-driver";
/// The invite code the owner's phone shows; the driver types it with a space in the middle.
const CODE: &str = "12345678";
const TYPED: &str = "1234 5678";

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0))
}

fn hex(id: u128) -> String {
    format!("{id:032x}")
}

fn json_of(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("not JSON ({e}): {text}"))
}

// ------------------------------------------------------------------------------------------------------------------ scratch folder

struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("md-ffi-drv-{name}-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
        let _ = std::fs::remove_dir_all(&dir);
        Self(dir)
    }

    fn path(&self, sub: &str) -> String {
        self.0.join(sub).to_string_lossy().into_owned()
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// ---------------------------------------------------------------------------------------------------------------------- key store

/// A real P-256 device key, signing raw 64-byte (r, s) as the Android Keystore adapter does.
struct TestKeys(SigningKey);

impl TestKeys {
    fn new(seed: u8) -> Arc<Self> {
        Arc::new(Self(SigningKey::from_slice(&[seed; 32]).expect("key")))
    }
}

impl SecureKeyStoreFfi for TestKeys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
        Ok(self.0.verifying_key().to_sec1_point(false).as_bytes().to_vec())
    }

    fn sign(&self, message: Vec<u8>, _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
        let signature: Signature = self.0.sign(&message);
        Ok(signature.to_bytes().to_vec())
    }
}

// ------------------------------------------------------------------------------------------------------------------------- server

type Fut<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The server's record store: a map (the router checks the signatures and chains before it appends).
#[derive(Default)]
struct MemStore(Mutex<HashMap<RecordId, Vec<u8>>>);

impl Store for MemStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut map = lock(&self.0);
        match map.get(&id) {
            Some(old) if old == bytes => Ok(Appended::Duplicate),
            Some(_) => Err(StoreError::Conflict(id)),
            None => {
                map.insert(id, bytes.to_vec());
                Ok(Appended::New)
            }
        }
    }

    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(lock(&self.0).get(&id).cloned())
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(lock(&self.0).keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

/// The enrolled devices of the one household: the owner from the start, the driver once it has joined.
struct Dir(Mutex<Vec<(DeviceId, Role, VerifyingKey)>>);

impl Dir {
    fn device_of(&self, role: Role) -> Option<DeviceId> {
        lock(&self.0).iter().find(|(_, r, _)| *r == role).map(|(d, _, _)| *d)
    }
}

impl Directory for Dir {
    fn caller<'a>(&'a self, household: HouseholdId, token: &'a [u8]) -> Fut<'a, Option<Caller>> {
        Box::pin(async move {
            let role = if ct_eq(token, OWNER_TOKEN) {
                Role::Owner
            } else if ct_eq(token, DRIVER_TOKEN) {
                Role::Driver
            } else {
                return None;
            };
            self.device_of(role).map(|device| Caller { household, device, role })
        })
    }

    fn device_key(&self, _household: HouseholdId, device: DeviceId) -> Fut<'_, Option<VerifyingKey>> {
        Box::pin(async move { lock(&self.0).iter().find(|(d, _, _)| *d == device).map(|(_, _, k)| *k) })
    }

    fn owns_car(&self, household: HouseholdId, car: u128) -> Fut<'_, bool> {
        Box::pin(async move { household == HOUSE && car == HOUSE.as_u128() })
    }

    fn revoke(&self, _household: HouseholdId, _device: DeviceId) -> Fut<'_, bool> {
        Box::pin(async { false })
    }

    fn device_role(&self, _household: HouseholdId, device: DeviceId) -> Fut<'_, Option<Role>> {
        Box::pin(async move { lock(&self.0).iter().find(|(d, _, _)| *d == device).map(|(_, r, _)| *r) })
    }
}

/// The transport the shell would give: the router in process, a switch for "no network", and the enrolment answered here.
struct Net {
    app: Router,
    rt: tokio::runtime::Runtime,
    dir: Arc<Dir>,
    offline: AtomicBool,
    /// The invite codes the enrolment route was asked with.
    codes: Mutex<Vec<String>>,
    requests: AtomicU64,
}

impl Net {
    fn new(owner_key: &VerifyingKey) -> Arc<Self> {
        let dir = Arc::new(Dir(Mutex::new(vec![(OWNER, Role::Owner, *owner_key)])));
        let mut sessions = Sessions::default();
        sessions.insert(OWNER_TOKEN, Session { household: HOUSE });
        sessions.insert(DRIVER_TOKEN, Session { household: HOUSE });
        let clock: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(|| Timestamp::from_unix_millis(now()));
        let api = Arc::new(Api::new(
            dir.clone(),
            Arc::new(MemStore::default()),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            clock,
            "1.0.0",
        ));
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("runtime");
        Arc::new(Self { app: router(api, Arc::new(sessions)), rt, dir, offline: AtomicBool::new(false), codes: Mutex::new(Vec::new()), requests: AtomicU64::new(0) })
    }

    fn raw(&self, method: &str, path: &str, headers: &BTreeMap<String, String>, body: Vec<u8>) -> (u16, Vec<u8>) {
        let mut builder = Request::builder().method(method).uri(path);
        for (k, v) in headers {
            builder = builder.header(k.as_str(), v.as_str());
        }
        let request = builder.body(Body::from(body)).expect("request");
        self.rt.block_on(async {
            let response = self.app.clone().oneshot(request).await.expect("response");
            let status = response.status().as_u16();
            (status, to_bytes(response.into_body(), usize::MAX).await.expect("body").to_vec())
        })
    }

    /// The owner's phone talking to the server directly (it is not under test).
    fn as_owner(&self, method: &str, tail: &str, body: &Value) -> (u16, Value) {
        let key = self.requests.fetch_add(1, Ordering::SeqCst);
        let headers = BTreeMap::from([
            ("Authorization".to_owned(), format!("Bearer {}", String::from_utf8_lossy(OWNER_TOKEN))),
            ("Idempotency-Key".to_owned(), format!("owner-{key}")),
            ("Content-Type".to_owned(), "application/json".to_owned()),
        ]);
        let (status, bytes) = self.raw(method, &format!("/v1/households/{}/{tail}", hex(HOUSE.as_u128())), &headers, body.to_string().into_bytes());
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    /// The enrolment of a driver: the typed code is checked, the device is registered, the session tokens come back.
    fn enrol_driver(&self, request: &NetRequest) -> NetResponse {
        let body: Value = serde_json::from_slice(&request.body_bytes().expect("body")).expect("enrolment json");
        let code = body["invite_code"].as_str().expect("code").to_owned();
        lock(&self.codes).push(code.clone());
        if code != CODE {
            return NetResponse::new(403).with_body(br#"{"title":"refused"}"#);
        }
        let device = DeviceId::from_u128(u128::from_str_radix(body["device_id"].as_str().expect("device"), 16).expect("hex id"));
        let key = STANDARD.decode(body["device_public_key"].as_str().expect("key")).expect("base64 key");
        lock(&self.dir.0).push((device, Role::Driver, VerifyingKey::from_sec1_bytes(&key).expect("a P-256 point")));
        let tokens = json!({ "access_token": String::from_utf8_lossy(DRIVER_TOKEN), "refresh_token": "refresh-driver-0001", "expires_in_s": 3600, "household_id": hex(HOUSE.as_u128()) });
        NetResponse::new(200).with_body(tokens.to_string().as_bytes())
    }

    /// Every record the driver's chain holds on the server.
    fn driver_records(&self) -> Vec<Envelope> {
        let driver = self.dir.device_of(Role::Driver).expect("a driver joined");
        let (status, answer) = self.as_owner("GET", "records", &Value::Null);
        assert_eq!(status, 200, "{answer}");
        assert_eq!(answer["more"], false, "the test log fits one page");
        answer["records"]
            .as_array()
            .expect("records")
            .iter()
            .map(|r| Envelope::decode(&STANDARD.decode(r.as_str().expect("text")).expect("base64")).expect("a record"))
            .filter(|e| e.id.device() == driver)
            .collect()
    }

    fn driver_has<R: RecordKind>(&self) -> usize {
        self.driver_records().iter().filter(|e| e.tag == R::TAG).count()
    }
}

/// The shell's side of the transport; the driver's app holds it.
struct Shell(Arc<Net>);

impl NetTransportFfi for Shell {
    fn send(&self, request: Vec<u8>) -> Result<Vec<u8>, NetTransportFfiError> {
        if self.0.offline.load(Ordering::SeqCst) {
            return Err(NetTransportFfiError::Unavailable);
        }
        let request = NetRequest::from_bytes(&request).map_err(|e| NetTransportFfiError::Refused { reason: e.to_string() })?;
        self.0.requests.fetch_add(1, Ordering::SeqCst);
        let response = if request.path == "/v1/enrol/driver" {
            self.0.enrol_driver(&request)
        } else {
            let method = match request.method {
                Method::Get => "GET",
                Method::Post => "POST",
                Method::Put => "PUT",
                Method::Delete => "DELETE",
            };
            let (status, body) = self.0.raw(method, &request.path, &request.headers, request.body_bytes().map_err(|e| NetTransportFfiError::Refused { reason: e.to_string() })?);
            NetResponse::new(status).with_body(&body)
        };
        response.to_bytes().map_err(|e| NetTransportFfiError::Refused { reason: e.to_string() })
    }
}

// ------------------------------------------------------------------------------------------------------------------------- owner

/// The owner's profile decision as the driver reads it from the K-D5 feed: only the tag (Notify block, offset 0) matters.
struct ProfileAccepted;
record_kind!(ProfileAccepted, owner: TagOwner::Notify, offset: 0, version: 1, requires_place: false,
    encode: |_: &ProfileAccepted, w: &mut Writer| w.array(0).map(drop),
    decode: |r: &mut Reader<'_>| { r.array(0)?; Ok(ProfileAccepted) });

fn times(ms: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: 5_000, boot_id: 1, wall: Timestamp::from_unix_millis(ms), gnss: None, last_anchor: None }
}

/// The owner's phone: its chain is written with md-core's builders and sent to the server as it is written.
struct Owner {
    keys: SecureKeyStoreBridge,
    log: HouseholdStore<MemLog>,
    book: WorkflowBook,
    sent: u64,
    unsent: Vec<Vec<u8>>,
}

impl Owner {
    fn new(key: &SigningKey) -> Self {
        let mut log = HouseholdStore::new(MemLog::default(), HOUSE);
        log.register_device(OWNER, *key.verifying_key());
        let book = WorkflowBook::new(WorkflowConfig { zone: "Asia/Karachi".to_owned(), at: Time::midnight(), horizon_days: 1 });
        Self { keys: SecureKeyStoreBridge::new(Arc::new(TestKeys(key.clone()))), log, book, sent: 0, unsent: Vec::new() }
    }

    fn actor(&self) -> Actor {
        Actor { role: DeviceRole::Owner, device: OWNER, household: HOUSE, author: AuthorId(OWNER.as_u128()), key: KeyId(1), rule_version: 1 }
    }

    fn keep(&mut self, bytes: Vec<u8>) {
        self.log.apply(&bytes).expect("the owner's chain takes the record");
        self.unsent.push(bytes);
    }

    fn note<R: RecordKind>(&mut self, kind: &R, at: i64) {
        let (_, bytes) = build_fuel_record(&self.actor(), &self.log, &self.keys, times(at), None, kind).expect("record");
        self.keep(bytes);
    }

    fn template(&mut self, at: i64) {
        let steps = vec![(0, "Tyres look fine".to_owned()), (1, "Fuel is enough".to_owned())];
        let at_ts = Timestamp::from_unix_millis(at);
        let bytes = build_template_from_parts(&self.actor(), &self.log, &self.keys, times(at), &self.book, EventId::from_u128(0x7E), "Before trip", &steps, at_ts).expect("template");
        self.keep(bytes);
    }

    fn errand_requested(&mut self, id: u128, at: i64) {
        let at_ts = Timestamp::from_unix_millis(at);
        let bytes = build_errand_transition(&self.actor(), &self.log, &self.keys, times(at), &self.book, EventId::from_u128(id), ErrandState::Requested, None, at_ts).expect("errand");
        self.keep(bytes);
    }

    /// One pay-book transaction of the household's driver: (account code, side 0 debit / 1 credit, minor units).
    fn pay(&mut self, driver: DeviceId, id: u128, entries: &[(u8, u8, i64)], at: i64) {
        let actor = self.actor();
        let tx = plain_transaction(&actor, driver_ref(driver), EventId::from_u128(id), Timestamp::from_unix_millis(at), entries, "pay").expect("transaction");
        let bytes = build_post_transaction(&actor, &self.log, &self.keys, times(at), driver_ref(driver), &tx).expect("signed");
        self.keep(bytes);
    }

    /// Sends what was written since the last call.
    fn send(&mut self, net: &Net) {
        let records: Vec<String> = self.unsent.drain(..).map(|b| STANDARD.encode(b)).collect();
        let count = u64::try_from(records.len()).expect("small");
        let body = json!({ "device_id": hex(OWNER.as_u128()), "first_seq": self.sent + 1, "records": records, "seen_head": null });
        let (status, answer) = net.as_owner("POST", "records", &body);
        assert_eq!(status, 200, "{answer}");
        self.sent += count;
    }
}

// ------------------------------------------------------------------------------------------------------------------------- world

struct World {
    net: Arc<Net>,
    owner: Owner,
    tmp: Tmp,
}

impl World {
    fn new(name: &str) -> Self {
        let owner_key = SigningKey::from_slice(&[2; 32]).expect("owner key");
        Self { net: Net::new(owner_key.verifying_key()), owner: Owner::new(&owner_key), tmp: Tmp::new(name) }
    }

    fn app(&self) -> Arc<DriverApp> {
        DriverApp::new(Arc::new(Shell(self.net.clone())), TestKeys::new(1), self.tmp.path("driver")).expect("driver app opens")
    }

    fn driver_device(&self) -> DeviceId {
        self.net.dir.device_of(Role::Driver).expect("a driver joined")
    }
}

fn command(app: &DriverApp, c: &Value) -> Value {
    json_of(&app.handle(c.to_string()))
}

fn view(app: &DriverApp, id: &str, params: &Value) -> Value {
    json_of(&app.query(id.to_owned(), params.to_string()))
}

fn sync(app: &DriverApp) -> Value {
    json_of(&app.sync())
}

fn fix() -> Value {
    json!({ "lat": 31.5204, "lng": 74.3587, "accuracy": 12.0 })
}

fn profile_command() -> Value {
    json!({
        "cmd": "send_profile",
        "photos": { "nic_front": "p1", "nic_back": "p2", "licence": "p3", "selfie": "p4", "photo": "p5" },
        "fields": { "nic": "3520212345671", "licence": "LHR-123", "expiry": "12 Mar 2029", "dob": "14 Mar 1990" },
    })
}

fn ok(app: &DriverApp, c: &Value) -> Value {
    let answer = command(app, c);
    assert_eq!(answer["ok"], true, "{c} answered {answer}");
    answer
}

/// Joins, sends the profile, has the owner accept it, consents and signs the contract: the state a driver is in before duty.
fn paired(w: &mut World, app: &DriverApp) {
    assert_eq!(ok(app, &json!({ "cmd": "join", "code": TYPED }))["effects"], json!(["shell", "join", "profile"]));
    ok(app, &profile_command());
    w.owner.note(&ProfileAccepted, now() + 1_000);
    w.owner.send(&w.net);
    assert_eq!(sync(app)["ok"], true);
    assert_eq!(view(app, "status", &json!({}))["state"], "accepted");
    ok(app, &json!({ "cmd": "consent_decide", "purposes": ["location", "photos", "pay"] }));
    ok(app, &json!({ "cmd": "contract_sign" }));
}

/// int_drv_ffi_001: the `join` command enrols the phone with the typed code (spaces dropped, the server finds the household); a code
/// that is not 8 digits, a code the server refuses and no network each answer their own code; afterwards the replica is built.
#[test]
fn int_drv_ffi_001_join_enrols_with_the_typed_code_and_builds_the_replica() {
    let w = World::new("join");
    let app = w.app();
    assert_eq!(view(&app, "duty", &json!({})), json!({ "notBuilt": true }), "nothing is built before the phone is enrolled");
    assert_eq!(sync(&app), json!({ "ok": false, "error": "auth_needed" }));

    assert_eq!(command(&app, &json!({ "cmd": "join", "code": "12" })), json!({ "ok": false, "error": "wrong_code", "effects": [] }));
    assert_eq!(command(&app, &json!({ "cmd": "join" })), json!({ "ok": false, "error": "wrong_code", "effects": [] }));
    assert!(lock(&w.net.codes).is_empty(), "a code that is not 8 digits never reaches the server");
    assert_eq!(command(&app, &json!({ "cmd": "join", "code": "8765 4321" })), json!({ "ok": false, "error": "code_dead", "effects": [] }));
    w.net.offline.store(true, Ordering::SeqCst);
    assert_eq!(command(&app, &json!({ "cmd": "join", "code": TYPED })), json!({ "ok": false, "error": "offline", "effects": [] }));
    w.net.offline.store(false, Ordering::SeqCst);

    assert_eq!(command(&app, &json!({ "cmd": "join", "code": TYPED })), json!({ "ok": true, "effects": ["shell", "join", "profile"] }));
    assert_eq!(*lock(&w.net.codes), ["87654321", CODE], "the server was asked with the bare digits");
    assert!(w.net.dir.device_of(Role::Driver).is_some(), "the driver device is registered");
    let duty = view(&app, "duty", &json!({}));
    assert_eq!((duty["notBuilt"].clone(), duty["neutral"].clone()), (Value::Null, json!(true)), "the replica is built: duty waits for the owner");
    assert_eq!(command(&app, &json!({ "cmd": "join", "code": TYPED }))["ok"], true, "a second join of an enrolled phone moves on");
    assert_eq!(sync(&app), json!({ "ok": true, "uploaded": 0, "pulled": 0, "notices": 0 }));
    assert_eq!(command(&app, &json!({ "cmd": "sign_up" }))["error"], "not_built", "a name no page sends is not built");
    assert_eq!(command(&app, &json!({ "type": "nope" }))["error"], "not_built");
    assert_eq!(command(&app, &json!({ "nothing": 1 }))["error"], "bad_command");
    assert_eq!(view(&app, "nope", &json!({})), json!({ "error": "unknown_view" }));
}

/// int_drv_ffi_002: a command with no network is signed on the phone and answers `queued`; the duty view already shows on duty;
/// the next sync uploads the signed record, which the server checked against the device key.
#[test]
fn int_drv_ffi_002_duty_start_is_signed_queued_and_uploaded_by_the_next_sync() {
    let mut w = World::new("duty");
    let app = w.app();
    paired(&mut w, &app);
    assert_eq!(w.net.driver_has::<DutyStarted>(), 0);
    assert_eq!(view(&app, "duty", &json!({}))["status"], "off");

    w.net.offline.store(true, Ordering::SeqCst);
    let answer = ok(&app, &json!({ "cmd": "duty_start", "fix": fix() }));
    assert_eq!(answer["queued"], true, "{answer}");
    assert_eq!(view(&app, "duty", &json!({}))["status"], "on");
    assert_eq!(sync(&app)["error"], "offline");
    w.net.offline.store(false, Ordering::SeqCst);
    assert_eq!(w.net.driver_has::<DutyStarted>(), 0, "nothing reached the server while the phone was offline");

    let report = sync(&app);
    assert_eq!(report["ok"], true, "{report}");
    assert!(report["uploaded"].as_u64().is_some_and(|n| n >= 1), "{report}");
    assert_eq!(w.net.driver_has::<DutyStarted>(), 1, "the signed duty record reached the server");
    assert_eq!(view(&app, "duty", &json!({}))["status"], "on");
    let again = ok(&app, &json!({ "cmd": "duty_end", "fix": fix() }));
    assert!(again.get("queued").is_none(), "online, a command is sent at once: {again}");
    assert_eq!(view(&app, "duty", &json!({}))["status"], "off");

    // The shell's own records: a parked fix, an integrity signal and a find record are signed and sent.
    let shell_fix = json!({ "at_unix_ms": now(), "lat_e7": 315_204_000, "lon_e7": 743_587_000, "accuracy_m": 9, "is_mock": false, "provider": 2, "elapsed_ms": 1_000 });
    ok(&app, &json!({ "cmd": "parked_fix", "fix": shell_fix }));
    ok(&app, &json!({ "cmd": "integrity_signal", "kind": 2, "layer": 0, "at_unix_ms": now() }));
    assert_eq!(command(&app, &json!({ "cmd": "integrity_signal", "kind": 9, "layer": 0 }))["ok"], false);
    assert_eq!(command(&app, &json!({ "cmd": "parked_fix", "fix": { "lat_e7": 999_999_999 } }))["ok"], false);
    assert_eq!(w.net.driver_has::<ParkedFix>(), 1);
    assert_eq!(w.net.driver_has::<DeviceIntegritySignal>(), 1);

    // The owner opens a find session: the notice is in the sync answer's `notices`, then the close replaces it.
    assert_eq!(w.net.as_owner("POST", &format!("cars/{}/find", hex(HOUSE.as_u128())), &json!({})).0, 200);
    let report = sync(&app);
    let find: Vec<&Value> = report["notices"].as_array().expect("a list").iter().filter(|n| n["tier"] == "find").collect();
    assert_eq!(find.len(), 1, "{report}");
    let session = find[0]["body"].as_str().and_then(|b| b.strip_prefix("open ")).expect("an open notice").to_owned();
    ok(&app, &json!({ "cmd": "find_record", "session": session, "fixes": [shell_fix] }));
    assert_eq!(w.net.driver_has::<FindRecord>(), 1);
    assert_eq!(w.net.as_owner("POST", &format!("cars/{}/find/close", hex(HOUSE.as_u128())), &json!({})).0, 200);
    let report = sync(&app);
    let find: Vec<&Value> = report["notices"].as_array().expect("a list").iter().filter(|n| n["tier"] == "find").collect();
    assert_eq!((find.len(), find[0]["body"].clone()), (1, json!("closed")), "{report}");
    assert_eq!(command(&app, &json!({ "cmd": "find_record", "session": "zz", "fixes": [] }))["ok"], false);
}

/// int_drv_ffi_003: the owner's errand arrives through the workflow projection, the driver's step is signed against it and reaches
/// the server, and the errand view shows the step.
#[test]
fn int_drv_ffi_003_errand_step_reaches_the_server_and_shows() {
    let mut w = World::new("errand");
    w.owner.template(now() - 3_600_000);
    w.owner.errand_requested(0xE1, now() - 1_000);
    w.owner.send(&w.net);
    let app = w.app();
    paired(&mut w, &app);
    ok(&app, &json!({ "cmd": "duty_start", "fix": fix() }));
    assert_eq!(sync(&app)["ok"], true);

    let errand = view(&app, "errand", &json!({}));
    assert_eq!(errand["state"], "requested", "{errand}");
    let id = errand["id"].as_str().expect("the owner's errand").to_owned();
    assert_eq!(command(&app, &json!({ "cmd": "errand_step", "id": id, "to": "done" }))["error"], "bad_transition");
    ok(&app, &json!({ "cmd": "errand_step", "id": id, "to": "accepted" }));
    assert_eq!(sync(&app)["ok"], true);
    assert_eq!(w.net.driver_has::<ErrandTransition>(), 1, "the driver's step is on the server");
    assert_eq!(view(&app, "errand", &json!({ "id": id }))["state"], "accepted");
}

/// int_drv_ffi_004: the owner's deduction reaches the driver through the pay book, `notice_seen` writes the seen record, the server
/// has it, and after the next sync the notice reads as seen.
#[test]
fn int_drv_ffi_004_pay_notice_is_read_and_notice_seen_uploads_the_seen_record() {
    let mut w = World::new("pay");
    let app = w.app();
    ok(&app, &json!({ "cmd": "join", "code": TYPED }));
    let driver = w.driver_device();
    let at = now();
    w.owner.pay(driver, 0x101, &[(0, 0, 9_000_000), (7, 1, 9_000_000)], at - 60_000);
    w.owner.pay(driver, 0x102, &[(7, 0, 80_000), (3, 1, 80_000)], at);
    w.owner.send(&w.net);
    assert_eq!(sync(&app)["ok"], true);

    let notice_id = hex(0x102);
    let pay = view(&app, "pay", &json!({}));
    assert_eq!(pay["answer"]["kind"], "notice", "{pay}");
    assert_eq!(pay["answer"]["id"], notice_id);
    let notice = view(&app, "pay-notice", &json!({ "id": notice_id }));
    assert_eq!((notice["amount"].clone(), notice["seen"].clone()), (json!(800), json!(false)), "{notice}");

    assert_eq!(w.net.driver_has::<DriverMoneyEvent>(), 0);
    let answer = ok(&app, &json!({ "cmd": "notice_seen", "id": notice_id }));
    assert_eq!(answer["effects"], json!(["pay", "pay-notice", "pay-book"]));
    assert_eq!(w.net.driver_has::<DriverMoneyEvent>(), 1, "the seen record is on the server");
    assert_eq!(sync(&app)["ok"], true);
    assert_eq!(view(&app, "pay-notice", &json!({ "id": notice_id }))["seen"], true);
    assert_eq!(view(&app, "pay", &json!({}))["answer"], json!({ "kind": "none" }));
    assert_eq!(command(&app, &json!({ "cmd": "notice_seen", "id": hex(0x999) }))["error"], "unknown_notice");
}
