//! Owner unit: md-x-int-ffi-app. Tests int_ffi_app_001 to 004.
//!
//! The server side is `Server`, an in-process stand-in that speaks the K8 envelope and the `/v1` shapes of md-wire and checks what the
//! real server checks about what these tests send: the passkey assertion is a raw 64-byte (r, s) signature over the nonce it issued
//! (single use), an invite is single use, every uploaded record is signed by the device that uploads it and continues that device's
//! chain, and only the owner pulls. md-ffi has no dev-dependency on md-server (the row allows path dependencies on md-client and
//! md-owner only), and md-server needs PostgreSQL, which this PC has none of; the same flow against the real router is
//! `int_host_005` (md-x-int-host).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md_client::Device;
use md_client::envelope::{Method, NetRequest, NetResponse};
use md_core::store::HouseholdStore;
use md_core::x_records::{Actor, DeviceRole, build_duty_started, duty_started_kind};
use md_ffi::bridge::{NetTransportBridge, NetTransportFfi, SecureKeyStoreBridge, SecureKeyStoreFfi};
use md_ffi::errors::{NetTransportFfiError, SecureKeyStoreFfiError};
use md_ffi::x_app::{DriverApp, FfiPasskeyAssertion, OwnerApp, PasskeyFfi, PasskeyFfiError, RP_ID};
use md_records::chain::sha256;
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::ports::{Appended, Store, StoreError};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, RecordId, Seq};
use md_types::time::Timestamp;
use p256::ecdsa::signature::{Signer, Verifier};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use serde_json::{Value, json};

const HOUSEHOLD: u128 = 0x1122_3344_5566_7788_99aa_bbcc_ddee_ff00;
/// 2026-12-08 08:05:00 +05:00 (a Tuesday), Unix milliseconds.
const DUTY_AT_MS: i64 = 1_796_699_100_000;

fn household_hex() -> String {
    format!("{HOUSEHOLD:032x}")
}

fn b64(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

// ------------------------------------------------------------------------------------------------------------------ scratch folder

struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("md-ffi-app-{name}-{}-{n}", std::process::id()));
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

/// A real P-256 device key: signs raw 64-byte (r, s), as the Android Keystore adapter does after converting DER.
struct TestKeys {
    key: SigningKey,
    /// (message length, require_user_auth) of every signature asked for.
    calls: Mutex<Vec<(usize, bool)>>,
}

impl TestKeys {
    fn new(seed: u8) -> Arc<Self> {
        Arc::new(Self { key: SigningKey::from_slice(&[seed; 32]).expect("key"), calls: Mutex::new(Vec::new()) })
    }
}

impl SecureKeyStoreFfi for TestKeys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
        Ok(self.key.verifying_key().to_sec1_point(false).as_bytes().to_vec())
    }

    fn sign(&self, message: Vec<u8>, require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
        lock(&self.calls).push((message.len(), require_user_auth));
        let signature: Signature = self.key.sign(&message);
        Ok(signature.to_bytes().to_vec())
    }
}

/// The software passkey: a key of its own that signs the challenge, raw (r, s).
struct SoftPasskey {
    key: SigningKey,
    asked: Mutex<Vec<String>>,
}

impl PasskeyFfi for SoftPasskey {
    fn create(&self, rp_id: String, challenge: Vec<u8>) -> Result<FfiPasskeyAssertion, PasskeyFfiError> {
        lock(&self.asked).push(rp_id);
        let signature: Signature = self.key.sign(&challenge);
        Ok(FfiPasskeyAssertion {
            credential_id: b"credential-1".to_vec(),
            public_key: self.key.verifying_key().to_sec1_point(false).as_bytes().to_vec(),
            signature: signature.to_bytes().to_vec(),
            client_data_json: None,
            authenticator_data: None,
        })
    }
}

fn passkey() -> Arc<SoftPasskey> {
    Arc::new(SoftPasskey { key: SigningKey::from_slice(&[99; 32]).expect("passkey"), asked: Mutex::new(Vec::new()) })
}

// ------------------------------------------------------------------------------------------------------------------------- server

#[derive(Default)]
struct ServerState {
    nonce_counter: u64,
    nonces: BTreeSet<Vec<u8>>,
    /// device hex -> (public key, role)
    devices: BTreeMap<String, (VerifyingKey, &'static str)>,
    /// access token -> device hex
    tokens: BTreeMap<String, String>,
    token_counter: u64,
    invite: Option<String>,
    invite_used: bool,
    /// (device hex, seq, the record's bytes)
    log: Vec<(String, u64, Vec<u8>)>,
    requests: Vec<String>,
    recovery_codes: Vec<String>,
}

struct Server {
    state: Mutex<ServerState>,
}

fn answer(status: u16, body: &Value) -> Vec<u8> {
    NetResponse::new(status).with_body(body.to_string().as_bytes()).to_bytes().expect("answer serialises")
}

fn problem(status: u16) -> Vec<u8> {
    answer(status, &json!({"code": "refused"}))
}

fn decode(text: &str) -> Option<Vec<u8>> {
    STANDARD.decode(text).ok()
}

impl Server {
    fn new() -> Arc<Self> {
        Arc::new(Self { state: Mutex::new(ServerState::default()) })
    }

    fn requests(&self) -> Vec<String> {
        lock(&self.state).requests.clone()
    }

    /// The uploaded records of one device, in order.
    fn records_of(&self, device_hex: &str) -> Vec<Envelope> {
        lock(&self.state).log.iter().filter(|(d, _, _)| d == device_hex).map(|(_, _, b)| Envelope::decode(b).expect("a stored record decodes")).collect()
    }

    fn owner_hex(&self) -> String {
        lock(&self.state).devices.iter().find(|(_, (_, role))| *role == "owner").map(|(d, _)| d.clone()).expect("an owner is enrolled")
    }

    fn issue_tokens(s: &mut ServerState, device: &str) -> Value {
        s.token_counter += 1;
        let (access, refresh) = (format!("acc-{}", s.token_counter), format!("ref-{}", s.token_counter));
        s.tokens.insert(access.clone(), device.to_owned());
        json!({"access_token": access, "refresh_token": refresh, "expires_in_s": 900, "household_id": household_hex()})
    }

    fn handle(&self, request: &NetRequest) -> Vec<u8> {
        let mut s = lock(&self.state);
        s.requests.push(format!("{:?} {}", request.method, request.path));
        if request.method != Method::Get && !request.headers.get("Idempotency-Key").is_some_and(|k| (1..=128).contains(&k.len())) {
            return problem(400);
        }
        let body: Value = serde_json::from_slice(&request.body_bytes().unwrap_or_default()).unwrap_or(Value::Null);
        let caller = request.headers.get("Authorization").and_then(|v| v.strip_prefix("Bearer ")).and_then(|t| s.tokens.get(t).cloned());
        let route = request.path.split('?').next().unwrap_or_default().to_owned();
        match (request.method, route.as_str()) {
            (Method::Post, "/v1/auth/nonce") => {
                s.nonce_counter += 1;
                let nonce = sha256(&s.nonce_counter.to_be_bytes()).to_vec();
                s.nonces.insert(nonce.clone());
                answer(200, &json!({"nonce": b64(&nonce)}))
            }
            (Method::Post, "/v1/enrol/owner") => Self::enrol_owner(&mut s, &body),
            (Method::Post, "/v1/enrol/driver") => {
                let wanted = s.invite.as_ref().map(|code| format!("mdinv1.{}.{code}", household_hex()));
                if s.invite_used || wanted.as_deref() != body.get("invite_code").and_then(Value::as_str) {
                    return problem(403);
                }
                let Some((device, key)) = Self::device_of(&body) else { return problem(400) };
                s.invite_used = true;
                s.devices.insert(device.clone(), (key, "driver"));
                answer(200, &Self::issue_tokens(&mut s, &device))
            }
            _ => {
                let Some(device) = caller else { return problem(401) };
                let role = s.devices.get(&device).map_or("", |(_, r)| *r);
                Self::household_route(&mut s, request, &route, &body, &device, role)
            }
        }
    }

    fn device_of(body: &Value) -> Option<(String, VerifyingKey)> {
        let id = body.get("device_id")?.as_str()?.to_owned();
        let key = VerifyingKey::from_sec1_bytes(&decode(body.get("device_public_key")?.as_str()?)?).ok()?;
        Some((id, key))
    }

    /// The owner's sign-up as md-server checks it: a valid credential, recovery codes, and the passkey's raw (r, s) signature over a
    /// nonce this server issued (used once).
    fn enrol_owner(s: &mut ServerState, body: &Value) -> Vec<u8> {
        let Some((device, device_key)) = Self::device_of(body) else { return problem(400) };
        let Some(credential) = body.get("passkey_credential").and_then(Value::as_str).and_then(|c| serde_json::from_str::<Value>(c).ok()) else {
            return problem(401);
        };
        let field = |name: &str| credential.get(name).and_then(Value::as_str).and_then(decode);
        let (Some(public), Some(nonce), Some(assertion)) = (field("public_key"), field("nonce"), field("assertion")) else { return problem(401) };
        let codes: Vec<String> = credential.get("recovery_codes").and_then(Value::as_array).map(|a| a.iter().filter_map(|c| c.as_str().map(str::to_owned)).collect()).unwrap_or_default();
        let codes_ok = !codes.is_empty() && codes.iter().all(|c| (8..=64).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_alphanumeric())) && codes.iter().collect::<BTreeSet<_>>().len() == codes.len();
        let signed = VerifyingKey::from_sec1_bytes(&public).ok().zip((assertion.len() == 64).then(|| Signature::from_slice(&assertion).ok()).flatten());
        let asserted = signed.is_some_and(|(key, sig)| key.verify(&nonce, &sig).is_ok());
        if !codes_ok || !asserted || !s.nonces.remove(&nonce) {
            return problem(401);
        }
        s.recovery_codes = codes;
        s.devices.insert(device.clone(), (device_key, "owner"));
        answer(200, &Self::issue_tokens(s, &device))
    }

    fn household_route(s: &mut ServerState, request: &NetRequest, route: &str, body: &Value, device: &str, role: &str) -> Vec<u8> {
        let base = format!("/v1/households/{}/", household_hex());
        let Some(tail) = route.strip_prefix(&base) else { return problem(404) };
        match (request.method, tail) {
            (Method::Post, "invites") if role == "owner" => {
                s.invite = Some("code0001".to_owned());
                s.invite_used = false;
                answer(200, &json!({"code": "code0001", "qr_payload": format!("mdinv1.{}.code0001", household_hex()), "expires_in_s": 600}))
            }
            (Method::Post, "records") => Self::upload(s, body, device),
            (Method::Get, "records") if role == "owner" => {
                let from = request.path.split_once("?cursor=").and_then(|(_, c)| c.parse::<usize>().ok()).unwrap_or(0).min(s.log.len());
                let records: Vec<String> = s.log[from..].iter().filter(|(d, _, _)| d != device).map(|(_, _, bytes)| b64(bytes)).collect();
                answer(200, &json!({"records": records, "next_cursor": s.log.len().to_string(), "more": false}))
            }
            _ => problem(404),
        }
    }

    /// An upload as md-server takes it: the records continue the device's chain and each is signed by the device's enrolled key.
    fn upload(s: &mut ServerState, body: &Value, device: &str) -> Vec<u8> {
        let first = body.get("first_seq").and_then(Value::as_u64).unwrap_or(0);
        let have = s.log.iter().filter(|(d, _, _)| d == device).count() as u64;
        let Some(records) = body.get("records").and_then(Value::as_array) else { return problem(400) };
        if body.get("device_id").and_then(Value::as_str) != Some(device) || first != have + 1 {
            return problem(409);
        }
        let Some((key, _)) = s.devices.get(device).cloned() else { return problem(401) };
        let mut accepted = Vec::new();
        for (i, text) in records.iter().enumerate() {
            let Some(bytes) = text.as_str().and_then(decode) else { return problem(400) };
            let Ok(env) = Envelope::decode(&bytes) else { return problem(400) };
            let right_chain = format!("{:032x}", env.id.device().as_u128()) == device && env.id.seq().get() == first + i as u64;
            if !right_chain || env.verify(&key).is_err() {
                return problem(422);
            }
            accepted.push((device.to_owned(), env.id.seq().get(), bytes));
        }
        let n = accepted.len();
        s.log.extend(accepted);
        answer(
            200,
            &json!({"accepted": n, "next_seq": first + n as u64, "tree_head": {"size": s.log.len(), "root": "00".repeat(32), "signature": b64(&[1; 64])}}),
        )
    }
}

/// What the shell's transport is: bytes in, bytes out. `panics` and `offline` make it misbehave.
struct Net {
    server: Arc<Server>,
    panics: AtomicBool,
    offline: AtomicBool,
}

impl Net {
    fn new(server: &Arc<Server>) -> Arc<Self> {
        Arc::new(Self { server: server.clone(), panics: AtomicBool::new(false), offline: AtomicBool::new(false) })
    }
}

impl NetTransportFfi for Net {
    fn send(&self, request: Vec<u8>) -> Result<Vec<u8>, NetTransportFfiError> {
        assert!(!self.panics.load(Ordering::SeqCst), "the shell's transport panicked");
        if self.offline.load(Ordering::SeqCst) {
            return Err(NetTransportFfiError::Unavailable);
        }
        let request = NetRequest::from_bytes(&request).map_err(|e| NetTransportFfiError::Refused { reason: e.to_string() })?;
        Ok(self.server.handle(&request))
    }
}

// ---------------------------------------------------------------------------------------------------------------------- helpers

fn owner_app(server: &Arc<Server>, tmp: &Tmp, keys: &Arc<TestKeys>) -> Arc<OwnerApp> {
    OwnerApp::new(Net::new(server), keys.clone(), tmp.path("owner")).expect("owner app opens")
}

fn driver_app(server: &Arc<Server>, tmp: &Tmp, keys: &Arc<TestKeys>) -> Arc<DriverApp> {
    DriverApp::new(Net::new(server), keys.clone(), tmp.path("driver")).expect("driver app opens")
}

fn sign_up(app: &OwnerApp) -> Value {
    let text = app.sign_up(passkey()).expect("owner signs up");
    serde_json::from_str(&text).expect("sign_up answers JSON")
}

fn json_of(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("not JSON ({e}): {text}"))
}

#[derive(Default)]
struct Mem(RefCell<BTreeMap<RecordId, Vec<u8>>>);

impl Store for Mem {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        self.0.borrow_mut().insert(id, bytes.to_vec());
        Ok(Appended::New)
    }

    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.0.borrow().get(&id).cloned())
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self.0.borrow().keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

/// Writes the driver's duty start (md-core's own writer, signed by the driver's key) into the driver's device folder, where
/// `DriverApp::sync` finds and uploads it. The driver's screens do not exist yet, so the test is the driver's writer.
fn driver_writes_duty_start(server: &Arc<Server>, tmp: &Tmp, keys: &Arc<TestKeys>, mock: bool) {
    let device = Device::open(tmp.path("driver"), NetTransportBridge::new(Net::new(server)), SecureKeyStoreBridge::new(keys.clone())).expect("folder opens");
    let me = device.device_id().expect("device id");
    let household = device.household().expect("enrolled driver");
    let actor = Actor { role: DeviceRole::Driver, device: me, household, author: AuthorId(me.as_u128()), key: KeyId(1), rule_version: 1 };
    let lahore = LatLon::new(Latitude::from_e7(315_173_000).expect("lat"), Longitude::from_e7(743_490_000).expect("lon"));
    let kind = duty_started_kind(Timestamp::from_unix_millis(DUTY_AT_MS), lahore, Some(Metres::new(12)), mock, None, None).expect("duty kind");
    let times = TimeFields { elapsed_realtime_ms: 1000, boot_id: 1, wall: Timestamp::from_unix_millis(DUTY_AT_MS), gnss: None, last_anchor: None };
    let bytes = build_duty_started(&actor, &HouseholdStore::new(Mem::default(), household), &SecureKeyStoreBridge::new(keys.clone()), times, &kind).expect("duty start");
    device.append_record(&bytes).expect("the record joins the driver's chain");
}

/// The fixture of tests 002 and 003: an owner who signed up and invited, a driver who enrolled with the code.
struct Pair {
    server: Arc<Server>,
    tmp: Tmp,
    owner_keys: Arc<TestKeys>,
    driver_keys: Arc<TestKeys>,
    owner: Arc<OwnerApp>,
    driver: Arc<DriverApp>,
}

fn pair(name: &str) -> Pair {
    let server = Server::new();
    let tmp = Tmp::new(name);
    let (owner_keys, driver_keys) = (TestKeys::new(1), TestKeys::new(2));
    let owner = owner_app(&server, &tmp, &owner_keys);
    sign_up(&owner);
    let code = owner.invite().expect("invite");
    let driver = driver_app(&server, &tmp, &driver_keys);
    driver.enrol(code).expect("driver enrols");
    Pair { server, tmp, owner_keys, driver_keys, owner, driver }
}

// ------------------------------------------------------------------------------------------------------------------------- tests

/// int_ffi_app_001: an `OwnerApp` over a fake `NetTransportFfi` and a test `SecureKeyStoreFfi` signs up (the nonce first, then the
/// shell's passkey signs it as raw r||s for the relying party `mydriver.cc`), invites and gets an `mdinv1.` code; the folder
/// remembers the sign-up; a second sign-up and an invite before sign-up are refused.
#[test]
fn int_ffi_app_001_owner_signs_up_and_invites() {
    let server = Server::new();
    let tmp = Tmp::new("001");
    let keys = TestKeys::new(1);
    let app = owner_app(&server, &tmp, &keys);

    assert!(app.invite().is_err(), "an invite needs a signed-up owner");
    assert_eq!(json_of(&app.sync()), json!({"ok": false, "error": "auth_needed"}));
    assert_eq!(json_of(&app.handle(r#"{"cmd":"sign_up","role":"owner"}"#.to_owned()))["error"], "auth_needed");

    let pk = passkey();
    let up: Value = json_of(&app.sign_up(pk.clone()).expect("sign up"));
    assert_eq!(up["household"], household_hex());
    let codes = up["recovery_codes"].as_array().expect("recovery codes");
    assert_eq!(codes.len(), 8);
    assert_eq!(codes.iter().map(Value::to_string).collect::<BTreeSet<_>>().len(), 8, "the codes differ");
    assert_eq!(*lock(&server.state).recovery_codes, codes.iter().map(|c| c.as_str().expect("text").to_owned()).collect::<Vec<_>>());
    assert_eq!(*lock(&pk.asked), vec![RP_ID.to_owned()]);
    let requests = server.requests();
    assert_eq!(requests, ["Post /v1/auth/nonce", "Post /v1/enrol/owner"], "the nonce first, then the enrolment");
    assert!(lock(&keys.calls).is_empty(), "enrolment needs no device signature");

    let code = app.invite().expect("invite");
    assert_eq!(code, format!("mdinv1.{}.code0001", household_hex()));
    assert!(code.starts_with("mdinv1."));
    assert_eq!(json_of(&app.handle(r#"{"cmd":"sign_up"}"#.to_owned()))["ok"], true, "the page's sign_up is answered once signed up");
    assert!(app.sign_up(passkey()).is_err(), "a second sign-up is refused");

    // The folder remembers: a new app on it is signed up, and the page's invite_driver command answers a fresh code.
    drop(app);
    let again = owner_app(&server, &tmp, &keys);
    let answer = json_of(&again.handle(r#"{"cmd":"invite_driver"}"#.to_owned()));
    assert_eq!(answer["ok"], true);
    assert!(answer["id"].as_str().is_some_and(|c| c.starts_with("mdinv1.")), "{answer}");
    // A driver's phone cannot open an owner's folder, and an owner's cannot open a driver's.
    assert!(DriverApp::new(Net::new(&server), keys.clone(), tmp.path("owner")).is_err());

    // A passkey whose signature is not the raw 64 bytes (DER, for one) never reaches the server.
    struct DerPasskey;
    impl PasskeyFfi for DerPasskey {
        fn create(&self, _: String, challenge: Vec<u8>) -> Result<FfiPasskeyAssertion, PasskeyFfiError> {
            let mut a = SoftPasskey { key: SigningKey::from_slice(&[99; 32]).expect("key"), asked: Mutex::new(Vec::new()) }.create(String::new(), challenge)?;
            a.signature = vec![0x30; 70];
            Ok(a)
        }
    }
    let other_server = Server::new();
    // The folder must outlive `other`: a temporary `Tmp` would be dropped (and the folder removed) at the end of this statement, before sign_up.
    let other_tmp = Tmp::new("001b");
    let other = owner_app(&other_server, &other_tmp, &TestKeys::new(5));
    assert!(other.sign_up(Arc::new(DerPasskey)).is_err());
    assert_eq!(other_server.requests(), ["Post /v1/auth/nonce"], "no enrolment was sent");
}

/// int_ffi_app_002: a `DriverApp` enrols with that code (once), refuses a wrong one, and `sync` uploads the driver's own record.
#[test]
fn int_ffi_app_002_driver_enrols_and_uploads_a_record() {
    let server = Server::new();
    let tmp = Tmp::new("002");
    let (owner_keys, driver_keys) = (TestKeys::new(1), TestKeys::new(2));
    let owner = owner_app(&server, &tmp, &owner_keys);
    sign_up(&owner);
    let code = owner.invite().expect("invite");

    let driver = driver_app(&server, &tmp, &driver_keys);
    assert_eq!(json_of(&driver.sync()), json!({"ok": false, "error": "auth_needed"}), "not enrolled yet");
    assert!(driver.enrol(format!("mdinv1.{}.wrong0001", household_hex())).is_err(), "a wrong code is refused");
    assert_eq!(driver.enrol(code.clone()).expect("the code works"), household_hex());
    assert!(driver.enrol(code).is_err(), "a device enrols once");

    // Nothing to send yet; then the driver's duty start is on the phone and the next sync sends it.
    assert_eq!(json_of(&driver.sync()), json!({"ok": true, "uploaded": 0, "pulled": 0, "notices": 0}));
    driver_writes_duty_start(&server, &tmp, &driver_keys, false);
    assert_eq!(json_of(&driver.sync()), json!({"ok": true, "uploaded": 1, "pulled": 0, "notices": 0}));
    assert_eq!(json_of(&driver.sync())["uploaded"], 0, "a record is sent once");

    let driver_hex = lock(&server.state).devices.iter().find(|(_, (_, role))| *role == "driver").map(|(d, _)| d.clone()).expect("a driver");
    let sent = server.records_of(&driver_hex);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].id.seq().get(), 1);
    assert_eq!(sent[0].household.as_u128(), HOUSEHOLD);
    // The driver pulls nothing and the driver's screens are not built.
    assert_eq!(json_of(&driver.query("home".to_owned(), "{}".to_owned())), json!({"notBuilt": true}));
    assert_eq!(json_of(&driver.handle(r#"{"cmd":"confirm_deduction"}"#.to_owned())), json!({"ok": false, "error": "not_built", "effects": []}));
}

/// int_ffi_app_003: `OwnerApp::sync` pulls that record and `query("day")` answers a non-empty day in the stand-in shape; the mock
/// location in it is a flag the owner's rule found, written after the sync as a `FlagRaised` record of the owner's own chain and
/// uploaded (once); `dismiss_flag` is signed (with user authentication) and uploaded by the cycle after the command.
#[test]
fn int_ffi_app_003_owner_pulls_the_day_and_writes_the_flag() {
    let p = pair("003");
    // Before any sync the day is empty and the home view says what the flag rule has found so far: nothing.
    let before = json_of(&p.owner.query("day".to_owned(), "{}".to_owned()));
    assert_eq!(before["events"], json!([]), "{before}");

    driver_writes_duty_start(&p.server, &p.tmp, &p.driver_keys, true);
    assert_eq!(json_of(&p.driver.sync())["uploaded"], 1);

    let synced = json_of(&p.owner.sync());
    assert_eq!(synced["ok"], true, "{synced}");
    assert_eq!(synced["pulled"], 1);
    assert_eq!(synced["uploaded"], 1, "the raised flag went up with the sync: {synced}");
    assert_eq!(synced["notices"], 0);

    // The day: the driver's duty start in the stand-in shape (date, today, events[time, kind, title{en,ur}, sub, mark], evidenceCount).
    let day = json_of(&p.owner.query("day".to_owned(), "{}".to_owned()));
    assert_eq!(day["date"], "2026-12-08", "{day}");
    let events = day["events"].as_array().expect("events");
    assert!(!events.is_empty(), "{day}");
    assert_eq!(events[0]["kind"], "duty");
    assert_eq!(events[0]["time"], "2026-12-08T08:05:00+05:00");
    assert!(events[0]["title"]["en"].is_string() && events[0]["title"]["ur"].is_string());
    assert_eq!(day["evidenceCount"], events.len());
    assert!(day["today"].is_object());
    assert_eq!(json_of(&p.owner.query("day".to_owned(), r#"{"date":"2026-12-08"}"#.to_owned())), day);

    // The pending raise is a record of the owner's chain now, signed by the owner's key (the server checked it), and the second
    // sync writes nothing more.
    let owner_hex = p.server.owner_hex();
    let written = p.server.records_of(&owner_hex);
    assert_eq!(written.len(), 1, "one FlagRaised record");
    assert_eq!(written[0].id.seq().get(), 1);
    assert_eq!(json_of(&p.owner.sync()), json!({"ok": true, "uploaded": 0, "pulled": 0, "notices": 0}));
    assert_eq!(p.server.records_of(&owner_hex).len(), 1);

    // The flag is in the inbox; confirming a deduction needs wages in the pay book first, and writes nothing when refused.
    let inbox = json_of(&p.owner.query("inbox".to_owned(), "{}".to_owned()));
    let flag_id = inbox.to_string().split("\"f-").nth(1).map(|rest| format!("f-{}", &rest[..32])).expect("the flag is in the inbox");
    let confirm = json_of(&p.owner.handle(json!({"cmd": "confirm_deduction", "flagId": flag_id, "amount": 500}).to_string()));
    assert_eq!(confirm["ok"], false);
    assert_eq!(confirm["error"], "insufficient_wages", "{confirm}");
    assert_eq!(p.server.records_of(&owner_hex).len(), 1);

    // Dismissing writes the closure with the owner's key asking for user authentication, and uploads it.
    let before_calls = lock(&p.owner_keys.calls).len();
    let dismissed = json_of(&p.owner.handle(json!({"cmd": "dismiss_flag", "flagId": flag_id}).to_string()));
    assert_eq!(dismissed["ok"], true, "{dismissed}");
    assert!(dismissed["effects"].as_array().expect("effects").iter().any(|e| e == "inbox"));
    assert_eq!(p.server.records_of(&owner_hex).len(), 2, "the FlagClosed record is on the server");
    let calls = lock(&p.owner_keys.calls).clone();
    assert_eq!(calls.len(), before_calls + 1);
    assert!(calls.last().is_some_and(|(_, auth)| *auth), "a flag closure asks for user authentication");
    let closed = json_of(&p.owner.query("flag".to_owned(), json!({"id": flag_id}).to_string()));
    assert_eq!(closed["status"], "dismissed", "{closed}");
    assert_eq!(json_of(&p.owner.handle(json!({"cmd": "dismiss_flag", "flagId": flag_id}).to_string()))["error"], "already_closed");
    assert_eq!(p.server.records_of(&owner_hex).len(), 2);

    // The other writes the commands ask for go through the same cycle: a shift plan and an errand request, each one record of the
    // owner's chain that the server accepted (signed, next in the chain), and the setup view reads the shift plan back.
    let shift = json!({"cmd": "save_shift", "days": ["work", "work", "work", "work", "work", "work", "rest"], "start": "08:00", "end": "16:00", "graceMin": 10});
    assert_eq!(json_of(&p.owner.handle(shift.to_string()))["ok"], true);
    assert_eq!(json_of(&p.owner.handle(json!({"cmd": "request_errand", "placeId": "place-1"}).to_string()))["ok"], true);
    let chain = p.server.records_of(&owner_hex);
    assert_eq!(chain.iter().map(|e| e.id.seq().get()).collect::<Vec<_>>(), [1, 2, 3, 4]);
    let setup = json_of(&p.owner.query("setup".to_owned(), "{}".to_owned()));
    let shifts = setup["steps"].as_array().and_then(|s| s.iter().find(|s| s["id"] == "shifts")).expect("the shifts step");
    assert_eq!(shifts["state"], "done", "{setup}");
}

/// int_ffi_app_004: a view the pages do not have answers `unknown_view`, a command outside the built slice or unknown answers
/// `not_built`, bad input answers an object, and a panic in the shell's own callbacks is contained: nothing unwinds across the FFI.
#[test]
fn int_ffi_app_004_unknown_view_and_command_and_no_panic_across_the_ffi() {
    let p = pair("004");
    let query = |view: &str, params: &str| json_of(&p.owner.query(view.to_owned(), params.to_owned()));
    let handle = |command: &str| json_of(&p.owner.handle(command.to_owned()));

    assert_eq!(query("no-such-view", "{}"), json!({"error": "unknown_view"}));
    assert_eq!(query("", "{}"), json!({"error": "unknown_view"}));
    assert_eq!(query(&"v".repeat(100_000), "{}"), json!({"error": "unknown_view"}));
    assert_eq!(query("home", "{not json"), json!({"error": "bad_params"}));
    assert_eq!(query("home", &" ".repeat(10)).get("error"), None, "empty parameters are an empty object");
    assert_eq!(query("home", &format!("\"{}\"", "x".repeat(300_000))), json!({"error": "bad_params"}), "oversized parameters are refused");
    assert!(query("face-checks", "{}").is_object(), "a known view answers an object, built or not");
    assert!(query("home", "{}").is_object());

    let not_built = json!({"ok": false, "error": "not_built", "effects": []});
    assert_eq!(handle(r#"{"cmd":"no_such_command"}"#), not_built, "a name no page sends");
    assert!(handle(r#"{"cmd":"run_pay"}"#).is_object(), "a known command answers an object, built or not");
    assert!(handle(r#"{"type":"end_employment"}"#).is_object(), "the name under another key");
    assert_eq!(handle("{not json")["error"], "bad_command");
    assert_eq!(handle("{}")["error"], "bad_command");
    assert_eq!(handle(&format!("{{\"cmd\":\"{}\"}}", "c".repeat(300_000)))["error"], "bad_command", "an oversized command is refused");
    assert_eq!(p.server.records_of(&p.server.owner_hex()).len(), 0, "no refused command wrote a record");

    // A panic in the shell's transport or key store, inside sync, handle or a constructor, is an answer, not an unwind.
    let net = Net::new(&p.server);
    let tmp = Tmp::new("004b");
    let keys = TestKeys::new(7);
    let app = OwnerApp::new(net.clone(), keys.clone(), tmp.path("owner")).expect("opens");
    sign_up(&app);
    net.panics.store(true, Ordering::SeqCst);
    let sync = json_of(&app.sync());
    assert_eq!(sync["ok"], false, "{sync}");
    assert!(app.invite().is_err(), "a panic in an export that returns a result is an error value");
    net.panics.store(false, Ordering::SeqCst);
    net.offline.store(true, Ordering::SeqCst);
    assert_eq!(json_of(&app.sync())["error"], "offline");
    net.offline.store(false, Ordering::SeqCst);
    assert_eq!(json_of(&app.sync())["ok"], true, "the app works again once the network does");

    // Opening a folder that is not a folder, or with an empty path, is an error value.
    assert!(OwnerApp::new(Net::new(&p.server), keys.clone(), String::new()).is_err());
    let file = tmp.path("a-file");
    std::fs::create_dir_all(&tmp.0).expect("dir");
    std::fs::write(&file, b"x").expect("file");
    assert!(DriverApp::new(Net::new(&p.server), keys, file).is_err());
}
