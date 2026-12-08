//! Owner unit: md-x-int-client. Tests int_client_001 to 005.
//!
//! The server side of these tests is `FakeServer`, an in-process stand-in that speaks the K8 envelope and the `/v1` shapes of md-wire
//! (nonce, enrol, refresh, invites, upload, pull with a cursor, outbox and ack) and checks what a real server checks about them
//! (bearer tokens, owner-only routes, contiguous sequence numbers, single-use refresh tokens, single-use invites). The end-to-end
//! run against md-server's `build_server` needs dev-dependencies this crate does not declare; see HANDBACK.md.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use md_client::envelope::{Method, NetRequest, NetResponse};
use md_client::scenario::{Step, WRITERS};
use md_client::{ClientError, Device, Notice, Role, Scenario};
use md_core::ports::{NetTransport, NetTransportError, SecureKeyStore, SecureKeyStoreError};
use md_identity::x_record_kinds::TermsAccepted;
use md_records::chain::{GENESIS, sha256};
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use md_wire::dto::{
    EnrolDriverRequest, EnrolOwnerRequest, NoticeDto, OutboxResponse, PullResponse, RefreshRequest, SessionTokens, TreeHeadDto, UploadRequest,
    UploadResponse,
};
use serde_json::{Value, json};

const HOUSEHOLD: u128 = 0x1122_3344_5566_7788_99aa_bbcc_ddee_ff00;

fn household_hex() -> String {
    format!("{HOUSEHOLD:032x}")
}

fn b64(bytes: &[u8]) -> String {
    md_wire::codec::b64_encode(bytes)
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---------------------------------------------------------------------------------------------------------------- scratch folder

struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("md-client-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// ------------------------------------------------------------------------------------------------------------------- key store

fn fake_pub(seed: u8) -> Vec<u8> {
    let mut key = vec![0x04];
    key.extend((0..64u8).map(|i| seed.wrapping_add(i)));
    key
}

/// What the fake key store signs and the fake server expects: a function of the public key and the message, 64 bytes.
fn fake_sign(public_key: &[u8], message: &[u8]) -> Vec<u8> {
    let mut a = public_key.to_vec();
    a.extend_from_slice(message);
    let mut b = message.to_vec();
    b.extend_from_slice(public_key);
    let mut out = sha256(&a).to_vec();
    out.extend_from_slice(&sha256(&b));
    out
}

struct TestKeys {
    public: Vec<u8>,
    calls: Mutex<Vec<(Vec<u8>, bool)>>,
}

impl TestKeys {
    fn new(seed: u8) -> Self {
        Self { public: fake_pub(seed), calls: Mutex::new(Vec::new()) }
    }

    fn calls(&self) -> Vec<(Vec<u8>, bool)> {
        lock(&self.calls).clone()
    }
}

impl SecureKeyStore for TestKeys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(self.public.clone())
    }

    fn sign(&self, message: &[u8], require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        lock(&self.calls).push((message.to_vec(), require_user_auth));
        Ok(fake_sign(&self.public, message))
    }
}

// ------------------------------------------------------------------------------------------------------------------ fake server

#[derive(Default)]
struct ServerState {
    nonce_counter: u64,
    nonces: BTreeSet<Vec<u8>>,
    last_nonce: Vec<u8>,
    /// device hex -> (public key, role)
    devices: BTreeMap<String, (Vec<u8>, &'static str)>,
    /// token -> (device hex, is a refresh token)
    tokens: BTreeMap<String, (String, bool)>,
    token_counter: u64,
    invite: Option<String>,
    invite_used: bool,
    /// (device hex, seq, base64 of the record)
    log: Vec<(String, u64, String)>,
    notices: Vec<(u64, String, String)>,
    acked: u64,
    page_size: usize,
    idempotency_keys: Vec<String>,
    requests: Vec<String>,
    refreshes: u32,
}

struct FakeServer {
    state: Mutex<ServerState>,
    /// When set, the next request is answered with these bytes instead of by the server.
    script: Mutex<Option<Vec<u8>>>,
}

fn answer(status: u16, body: &Value) -> Vec<u8> {
    NetResponse::new(status).with_body(body.to_string().as_bytes()).to_bytes().expect("answer serialises")
}

fn problem(status: u16) -> Vec<u8> {
    answer(status, &json!({"code": "refused"}))
}

fn bearer(request: &NetRequest) -> Option<String> {
    request.headers.get("Authorization").and_then(|v| v.strip_prefix("Bearer ")).map(str::to_owned)
}

fn query_cursor(path: &str) -> u64 {
    path.split_once("?cursor=").and_then(|(_, c)| c.parse().ok()).unwrap_or(0)
}

fn tokens_json(tokens: &SessionTokens) -> Value {
    serde_json::to_value(tokens).expect("tokens serialise")
}

impl FakeServer {
    fn new(page_size: usize) -> Arc<Self> {
        Arc::new(Self { state: Mutex::new(ServerState { page_size, ..ServerState::default() }), script: Mutex::new(None) })
    }

    fn script_next(&self, bytes: Vec<u8>) {
        *lock(&self.script) = Some(bytes);
    }

    fn revoke_access_tokens(&self) {
        lock(&self.state).tokens.retain(|_, (_, is_refresh)| *is_refresh);
    }

    fn push_notice(&self, seq: u64, tier: &str, body: &str) {
        lock(&self.state).notices.push((seq, tier.to_owned(), body.to_owned()));
    }

    fn requests(&self) -> Vec<String> {
        lock(&self.state).requests.clone()
    }

    fn issue_tokens(s: &mut ServerState, device: &str) -> SessionTokens {
        s.token_counter += 1;
        let (access, refresh) = (format!("acc-{}", s.token_counter), format!("ref-{}", s.token_counter));
        s.tokens.insert(access.clone(), (device.to_owned(), false));
        s.tokens.insert(refresh.clone(), (device.to_owned(), true));
        SessionTokens { access_token: access, refresh_token: refresh, expires_in_s: 900, household_id: household_hex() }
    }

    fn handle(&self, request: &NetRequest) -> Vec<u8> {
        let mut s = lock(&self.state);
        s.requests.push(format!("{:?} {}", request.method, request.path));
        if request.method != Method::Get {
            match request.headers.get("Idempotency-Key") {
                Some(k) if (1..=128).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_graphic()) => s.idempotency_keys.push(k.clone()),
                _ => return problem(400),
            }
        }
        let body = request.body_bytes().unwrap_or_default();
        let caller = bearer(request).and_then(|t| s.tokens.get(&t).cloned());
        let route = request.path.split('?').next().unwrap_or_default().to_owned();
        match (request.method, route.as_str()) {
            (Method::Post, "/v1/auth/nonce") => {
                s.nonce_counter += 1;
                let nonce = sha256(&s.nonce_counter.to_be_bytes()).to_vec();
                s.nonces.insert(nonce.clone());
                s.last_nonce.clone_from(&nonce);
                answer(200, &json!({"nonce": b64(&nonce)}))
            }
            (Method::Post, "/v1/enrol/owner") => {
                let Ok(req) = serde_json::from_slice::<EnrolOwnerRequest>(&body) else { return problem(400) };
                let Ok(credential) = serde_json::from_str::<Value>(&req.passkey_credential) else { return problem(401) };
                let nonce = credential.get("nonce").and_then(Value::as_str).and_then(|n| md_wire::codec::b64_decode(n, "nonce", 64).ok());
                if !nonce.is_some_and(|n| s.nonces.remove(&n)) {
                    return problem(401);
                }
                let Ok(key) = md_wire::codec::b64_decode(&req.device_public_key, "key", 128) else { return problem(400) };
                s.devices.insert(req.device_id.clone(), (key, "owner"));
                answer(200, &tokens_json(&Self::issue_tokens(&mut s, &req.device_id)))
            }
            (Method::Post, "/v1/enrol/driver") => {
                let Ok(req) = serde_json::from_slice::<EnrolDriverRequest>(&body) else { return problem(400) };
                let wanted = s.invite.as_ref().map(|code| format!("mdinv1.{}.{code}", household_hex()));
                if s.invite_used || wanted.as_deref() != Some(req.invite_code.as_str()) {
                    return problem(403);
                }
                s.invite_used = true;
                let Ok(key) = md_wire::codec::b64_decode(&req.device_public_key, "key", 128) else { return problem(400) };
                s.devices.insert(req.device_id.clone(), (key, "driver"));
                answer(200, &tokens_json(&Self::issue_tokens(&mut s, &req.device_id)))
            }
            (Method::Post, "/v1/auth/refresh") => {
                let Some((device, true)) = caller else { return problem(401) };
                let Ok(req) = serde_json::from_slice::<RefreshRequest>(&body) else { return problem(400) };
                let nonce = md_wire::codec::b64_decode(&req.nonce, "nonce", 64).unwrap_or_default();
                let signature = md_wire::codec::b64_decode(&req.signature, "signature", 128).unwrap_or_default();
                let key = s.devices.get(&device).map(|(k, _)| k.clone()).unwrap_or_default();
                if req.device_id != device || !s.nonces.remove(&nonce) || signature != fake_sign(&key, &nonce) {
                    return problem(401);
                }
                s.tokens.remove(&bearer(request).unwrap_or_default());
                s.refreshes += 1;
                answer(200, &tokens_json(&Self::issue_tokens(&mut s, &device)))
            }
            _ => {
                let Some((device, false)) = caller else { return problem(401) };
                let role = s.devices.get(&device).map_or("", |(_, r)| *r);
                Self::household_route(&mut s, request, &route, &body, &device, role)
            }
        }
    }

    fn household_route(s: &mut ServerState, request: &NetRequest, route: &str, body: &[u8], device: &str, role: &str) -> Vec<u8> {
        let base = format!("/v1/households/{}/", household_hex());
        let Some(tail) = route.strip_prefix(&base) else { return problem(404) };
        match (request.method, tail) {
            (Method::Post, "invites") if role == "owner" => {
                s.invite = Some("code0001".to_owned());
                s.invite_used = false;
                answer(200, &json!({"code": "code0001", "qr_payload": format!("mdinv1.{}.code0001", household_hex()), "expires_in_s": 600}))
            }
            (Method::Post, "records") => {
                let Ok(req) = serde_json::from_slice::<UploadRequest>(body) else { return problem(400) };
                let have = s.log.iter().filter(|(d, _, _)| d == device).count() as u64;
                if req.device_id != device || req.first_seq != have + 1 {
                    return problem(409);
                }
                for (i, r) in req.records.iter().enumerate() {
                    s.log.push((device.to_owned(), req.first_seq + i as u64, r.clone()));
                }
                let head = TreeHeadDto { size: s.log.len() as u64, root: "00".repeat(32), signature: b64(&[1; 64]) };
                let accepted = u32::try_from(req.records.len()).unwrap_or(u32::MAX);
                let out = UploadResponse { accepted, next_seq: req.first_seq + req.records.len() as u64, tree_head: head, consistency_proof: None };
                answer(200, &serde_json::to_value(out).expect("upload answer"))
            }
            (Method::Get, "records") if role == "owner" => {
                let from = usize::try_from(query_cursor(&request.path)).unwrap_or(usize::MAX).min(s.log.len());
                let to = from.saturating_add(s.page_size).min(s.log.len());
                let records = s.log.iter().skip(from).take(to - from).map(|(_, _, r)| r.clone()).collect();
                let out = PullResponse { records, next_cursor: to.to_string(), more: to < s.log.len(), tree_head: None, consistency_proof: None };
                answer(200, &serde_json::to_value(out).expect("pull answer"))
            }
            (Method::Get, "outbox") => {
                let acked = s.acked;
                let notices = s.notices.iter().filter(|(q, _, _)| *q > acked).map(|(q, t, b)| NoticeDto { seq: *q, tier: t.clone(), body: b.clone() }).collect();
                answer(200, &serde_json::to_value(OutboxResponse { notices }).expect("outbox"))
            }
            (Method::Post, "outbox/ack") => {
                let up_to = serde_json::from_slice::<Value>(body).ok().and_then(|v| v.get("up_to_seq").and_then(Value::as_u64)).unwrap_or(0);
                s.acked = s.acked.max(up_to);
                answer(200, &json!({}))
            }
            _ if matches!(tail, "invites" | "records") => problem(403),
            _ => problem(404),
        }
    }
}

/// The transport a `Device` gets: it shares one `FakeServer` between the owner's and the driver's devices.
#[derive(Clone)]
struct Link(Arc<FakeServer>);

impl NetTransport for Link {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        if let Some(bytes) = lock(&self.0.script).take() {
            return Ok(bytes);
        }
        let request = NetRequest::from_bytes(request).map_err(|e| NetTransportError::Refused(e.to_string()))?;
        Ok(self.0.handle(&request))
    }
}

// ------------------------------------------------------------------------------------------------------------------- helpers

type TestDevice = Device<Link, TestKeys>;

fn open(dir: &Path, server: &Arc<FakeServer>, seed: u8) -> TestDevice {
    Device::open(dir, Link(server.clone()), TestKeys::new(seed)).expect("device opens")
}

fn credential(nonce: &[u8]) -> Vec<u8> {
    json!({
        "credential_id": b64(b"credential-1"),
        "public_key": b64(&fake_pub(200)),
        "recovery_codes": ["RECOVER0001"],
        "nonce": b64(nonce),
        "assertion": b64(&fake_sign(&fake_pub(200), nonce)),
    })
    .to_string()
    .into_bytes()
}

fn enrol_owner(device: &mut TestDevice) {
    let nonce = device.begin_owner_enrolment().expect("nonce");
    device.enrol_owner(&credential(&nonce)).expect("owner enrols");
}

fn record_of(device: DeviceId, household: HouseholdId, seq: u64, prev_hash: [u8; 32]) -> Envelope {
    let wall = Timestamp::from_unix_millis(1_800_000_000_000 + i64::try_from(seq).unwrap_or(0) * 1000);
    let times = TimeFields { elapsed_realtime_ms: seq * 1000, boot_id: 1, wall, gnss: None, last_anchor: None };
    let kind = TermsAccepted { version: 1, text_hash: [7; 32], at: Timestamp::from_unix_millis(1_800_000_000_000) };
    let id = RecordId::new(device, Seq::new(seq));
    let mut env = Envelope::new(id, seq, prev_hash, household, AuthorId(9), KeyId(1), 1, times, None, None, &kind).expect("envelope");
    env.signature = vec![0xAB; 64];
    env
}

/// `n` records of `device`'s chain in the test household, each linked to the one before.
fn chain(device: DeviceId, n: u64) -> Vec<Envelope> {
    let household = HouseholdId::from_u128(HOUSEHOLD);
    let mut out: Vec<Envelope> = Vec::new();
    for seq in 1..=n {
        let prev = out.last().map_or(GENESIS, |p| p.hash().expect("hash"));
        out.push(record_of(device, household, seq, prev));
    }
    out
}

fn bytes_of(envs: &[Envelope]) -> Vec<Vec<u8>> {
    envs.iter().map(|e| e.encode().expect("encode")).collect()
}

fn enrol_driver(server: &Arc<FakeServer>, owner: &mut TestDevice, dir: &Path, seed: u8) -> TestDevice {
    let invite = owner.invite().expect("invite");
    let mut driver = open(dir, server, seed);
    driver.enrol_driver(&invite).expect("driver enrols");
    driver
}

// ----------------------------------------------------------------------------------------------------------------------- tests

/// int_client_001: the key store port is what signs (the refresh nonce, without user authentication) and what names the device;
/// identity, tokens and counters survive reopening the folder; a corrupt or foreign state file is refused and left alone.
#[test]
fn int_client_001_key_store_signs_and_the_folder_survives_reopening() {
    let tmp = Tmp::new("001");
    let server = FakeServer::new(2);
    let mut owner = open(&tmp.path().join("owner"), &server, 1);
    let id = owner.device_id().expect("id");
    assert_eq!(id, open(&tmp.path().join("other"), &server, 1).device_id().expect("same key, same id"));
    assert_ne!(id, open(&tmp.path().join("third"), &server, 2).device_id().expect("another key, another id"));
    enrol_owner(&mut owner);
    assert!(owner.keys().calls().is_empty(), "enrolment needs no device signature from the key store");

    // A dead access token: the call refreshes through the key store (it signs exactly the server's nonce, no user auth) and goes on.
    server.revoke_access_tokens();
    assert_eq!(owner.outbox().expect("outbox after a refresh"), Vec::new());
    let nonce = lock(&server.state).last_nonce.clone();
    assert_eq!(owner.keys().calls(), vec![(nonce, false)]);
    assert_eq!(lock(&server.state).refreshes, 1);
    let household = owner.household();
    drop(owner);

    // Reopen: same id, same household and role, working tokens, and idempotency keys that never repeat.
    let mut again = open(&tmp.path().join("owner"), &server, 1);
    assert_eq!(again.device_id().expect("id"), id);
    assert_eq!((again.household(), again.role()), (household, Some(Role::Owner)));
    assert_eq!(again.outbox().expect("tokens survived"), Vec::new());
    let keys = lock(&server.state).idempotency_keys.clone();
    assert_eq!(keys.iter().collect::<BTreeSet<_>>().len(), keys.len(), "no Idempotency-Key is used twice: {keys:?}");
    drop(again);

    // A key store that reports a key that is not a P-256 point is refused, not used.
    struct BadKeys;
    impl SecureKeyStore for BadKeys {
        fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
            Ok(vec![1, 2, 3])
        }
        fn sign(&self, _: &[u8], _: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
            Err(SecureKeyStoreError::Unavailable)
        }
    }
    let bad = Device::open(tmp.path().join("bad-keys"), Link(server.clone()), BadKeys).expect("opens");
    assert!(matches!(bad.device_id(), Err(ClientError::Key(_))));

    // Corrupt, foreign or half-written state files are refused with a folder error, and the file is left as it was.
    let state = tmp.path().join("owner").join("device.json");
    for junk in ["{not json", "", "{\"version\":2}", "{\"version\":1,\"cursor\":\"abc\"}", "{\"version\":1,\"household\":\"00\"}", "{\"version\":1,\"extra\":1}"] {
        std::fs::write(&state, junk).expect("write junk");
        let refused = Device::open(tmp.path().join("owner"), Link(server.clone()), TestKeys::new(1));
        assert!(matches!(refused, Err(ClientError::Folder(_))), "{junk:?}");
        assert_eq!(std::fs::read_to_string(&state).expect("read"), junk, "a refused folder is not overwritten");
    }
    // A records.db that is not a database is refused the same way.
    let broken = tmp.path().join("broken");
    std::fs::create_dir_all(&broken).expect("dir");
    std::fs::write(broken.join("records.db"), b"this is not an sqlite database, it is plain text padding ".repeat(80)).expect("write");
    assert!(matches!(Device::open(&broken, Link(server.clone()), TestKeys::new(1)), Err(ClientError::Folder(_))));
    // The folder path being a file is refused too.
    assert!(matches!(Device::open(&state, Link(server.clone()), TestKeys::new(1)), Err(ClientError::Folder(_))));
}

/// int_client_002: own and pulled records go through records.db (md-store-sqlite) and, with the pull cursor, survive `Device::open`.
#[test]
fn int_client_002_records_and_cursor_survive_reopening() {
    let tmp = Tmp::new("002");
    let server = FakeServer::new(2);
    let mut owner = open(&tmp.path().join("owner"), &server, 1);
    enrol_owner(&mut owner);
    let driver = enrol_driver(&server, &mut owner, &tmp.path().join("driver"), 2);
    let me = driver.device_id().expect("id");
    let envs = chain(me, 5);
    let wire = bytes_of(&envs);

    // Own chain: only the next record of this device is taken; a gap, a repeat and a stranger's record are refused.
    assert_eq!(driver.append_record(&wire[0]).expect("first"), envs[0].id);
    assert!(matches!(driver.append_record(&wire[2]), Err(ClientError::Refused(_))), "a gap is refused");
    assert!(matches!(driver.append_record(&wire[0]), Err(ClientError::Refused(_))), "a repeat is refused");
    let stranger = bytes_of(&chain(DeviceId::from_u128(77), 1));
    assert!(matches!(driver.append_record(&stranger[0]), Err(ClientError::Refused(_))));
    assert!(matches!(driver.append_record(b"garbage"), Err(ClientError::Malformed(_))));
    for w in &wire[1..] {
        driver.append_record(w).expect("next");
    }
    drop(driver);

    // Reopened, the driver still holds the five records and uploads them.
    let mut driver = open(&tmp.path().join("driver"), &server, 2);
    assert_eq!(driver.records_of(me).expect("records"), wire);
    assert_eq!(driver.known_devices().expect("devices"), vec![me]);
    assert_eq!(driver.upload().expect("upload"), 5);
    assert_eq!(driver.uploaded_seq(), 5);
    drop(driver);
    let mut driver = open(&tmp.path().join("driver"), &server, 2);
    assert_eq!(driver.uploaded_seq(), 5, "the upload mark survives");
    assert_eq!(driver.upload().expect("nothing new"), 0);

    // The owner's pull comes in three pages; the cursor and the records are on disk afterwards.
    assert_eq!(owner.cursor(), "");
    assert_eq!(owner.pull().expect("pull"), 5);
    assert_eq!(owner.cursor(), "5");
    drop(owner);
    let mut owner = open(&tmp.path().join("owner"), &server, 1);
    assert_eq!(owner.cursor(), "5");
    assert_eq!(owner.records_of(me).expect("records"), wire);
    assert!(owner.known_devices().expect("devices").contains(&me));
    let before = server.requests().len();
    assert_eq!(owner.pull().expect("nothing new"), 0);
    assert!(server.requests()[before].ends_with("records?cursor=5"), "the pull starts at the stored cursor: {:?}", server.requests().last());
    assert_eq!(owner.cursor(), "5");
}

/// int_client_003: ordinary-day.json is a K5 scenario; an unknown writer, a malformed time or any other wrong shape is refused as
/// `Malformed` (md-driver-sim, which plays it, turns that into exit status 2).
#[test]
fn int_client_003_ordinary_day_is_a_k5_scenario_and_bad_ones_are_refused() {
    let text = include_str!("../../../../ops/vm-test/scenarios/ordinary-day.json");
    let day = Scenario::parse(text).expect("ordinary-day.json parses");
    assert!(day.steps.len() >= 10);
    assert!(day.steps.iter().any(|s| matches!(s, Step::Upload)));
    assert!(day.steps.iter().any(|s| matches!(s, Step::Wait { .. })));
    let writers: BTreeSet<&str> = day.steps.iter().filter_map(|s| if let Step::Write { writer, .. } = s { Some(writer.as_str()) } else { None }).collect();
    let known: BTreeSet<&str> = WRITERS.iter().copied().collect();
    assert!(writers.is_subset(&known), "{writers:?}");
    for must in ["terms_accept", "contract_sign", "consent_decide", "write_duty_started", "write_instance_answer", "write_instance_finished"] {
        assert!(writers.contains(must), "{must}");
    }

    let step = |s: &str| format!(r#"{{"steps":[{s}]}}"#);
    for ok in [r#"{"write":"terms_accept","at":"+5m"}"#, r#"{"write":"record_fill","args":{"litres":10}}"#, r#"{"upload":true}"#, r#"{"wait_ms":0}"#] {
        assert!(Scenario::parse(&step(ok)).is_ok(), "{ok}");
    }
    for refused in [
        r#"{"write":"launch_missiles"}"#,
        r#"{"write":"terms_accept","at":"5m"}"#,
        r#"{"write":"terms_accept","at":"+5 minutes"}"#,
        r#"{"write":"terms_accept","at":"+5x"}"#,
        r#"{"write":"terms_accept","at":"-5m"}"#,
        r#"{"write":"terms_accept","at":"+99999999h"}"#,
        r#"{"write":"terms_accept","args":[1]}"#,
        r#"{"write":"terms_accept","upload":true}"#,
        r#"{"upload":false}"#,
        r#"{"wait_ms":86400001}"#,
        r#"{"wait_ms":-1}"#,
        r#"{"wait_ms":10,"at":"+1m"}"#,
        r#"{"write":"terms_accept","colour":"red"}"#,
        r"{}",
    ] {
        assert!(matches!(Scenario::parse(&step(refused)), Err(ClientError::Malformed(_))), "{refused}");
    }
    for refused in ["", "[]", r#"{"steps":"none"}"#, r#"{"steps":[1]}"#, "not json", r#"{"stepz":[]}"#] {
        assert!(matches!(Scenario::parse(refused), Err(ClientError::Malformed(_))), "{refused}");
    }
    let many = format!(r#"{{"steps":[{}]}}"#, vec![r#"{"upload":true}"#; 10_001].join(","));
    assert!(matches!(Scenario::parse(&many), Err(ClientError::Malformed(_))), "too many steps");
}

/// int_client_004: an answer of bad shape or an undecodable pulled record is a `ClientError`, not a panic, and changes nothing on
/// disk; plain http to a non-loopback address (and any other absolute or odd path) is refused before anything is sent.
#[test]
fn int_client_004_bad_answers_and_paths_are_errors_not_panics() {
    let tmp = Tmp::new("004");
    let server = FakeServer::new(10);
    let mut owner = open(&tmp.path().join("owner"), &server, 1);

    // Paths: refused before the transport is touched.
    for (path, plain_http) in [
        ("http://example.com/v1/min-version", true),
        ("HTTP://203.0.113.9/v1/min-version", true),
        ("http://127.0.0.1@evil.example/v1/x", true),
        ("http://localhost.evil.example/v1/x", true),
        ("http://127.0.0.1:8080/v1/min-version", false),
        ("http://[::1]:8080/v1/min-version", false),
        ("https://example.com/v1/min-version", false),
        ("//example.com/v1/x", false),
        ("v1/min-version", false),
        ("/v2/min-version", false),
        ("/v1/../admin", false),
        ("/v1/./x", false),
        ("/v1//x", false),
        ("/v1/x%2e%2e/y", false),
        ("/v1/x\\y", false),
        ("/v1/x y", false),
        ("/v1/x#frag", false),
        ("/v1/x\r\nHost: evil", false),
        ("", false),
    ] {
        match owner.get_json(path) {
            Err(ClientError::Refused(why)) => assert_eq!(why.contains("plain http"), plain_http, "{path}: {why}"),
            other => panic!("{path}: {other:?}"),
        }
        assert!(matches!(owner.post_json(path, &json!({})), Err(ClientError::Refused(_))), "{path}");
    }
    assert!(server.requests().is_empty(), "nothing was sent: {:?}", server.requests());

    // Answers of bad shape through get_json.
    let envelope = |status: u16, body: &[u8]| NetResponse::new(status).with_body(body).to_bytes().expect("bytes");
    let scripted: Vec<(&str, Vec<u8>)> = vec![
        ("not an envelope", b"this is not json".to_vec()),
        ("empty", Vec::new()),
        ("an array", b"[1,2,3]".to_vec()),
        ("body not json", envelope(200, b"<html>")),
        ("status 99", br#"{"status":99}"#.to_vec()),
        ("status 700", br#"{"status":700}"#.to_vec()),
        ("status too big", br#"{"status":70000}"#.to_vec()),
        ("body not base64", br#"{"status":200,"body":"@@@@"}"#.to_vec()),
        ("deep json", envelope(200, "[".repeat(100_000).as_bytes())),
        ("huge body", format!(r#"{{"status":200,"body":"{}"}}"#, "A".repeat(23_000_000)).into_bytes()),
        ("envelope over the limit", vec![b' '; 25 * 1024 * 1024]),
    ];
    for (what, bytes) in scripted {
        server.script_next(bytes);
        assert!(matches!(owner.get_json("/v1/min-version"), Err(ClientError::Malformed(_))), "{what}");
    }
    server.script_next(envelope(500, b"{}"));
    assert_eq!(owner.get_json("/v1/min-version"), Err(ClientError::Status(500)));
    server.script_next(br#"{"status":204}"#.to_vec());
    assert_eq!(owner.get_json("/v1/min-version"), Ok(Value::Null));

    // Bad shapes in typed answers: enrolment, then pulls with undecodable records.
    let nonce = owner.begin_owner_enrolment().expect("nonce");
    server.script_next(envelope(200, br#"{"access_token":"a","refresh_token":"b","expires_in_s":1,"household_id":"zz"}"#));
    assert!(matches!(owner.enrol_owner(&credential(&nonce)), Err(ClientError::Malformed(_))));
    server.script_next(envelope(200, br#"{"access_token":"a b","refresh_token":"b","expires_in_s":1,"household_id":"11223344556677889900aabbccddeeff"}"#));
    assert!(matches!(owner.enrol_owner(&credential(&nonce)), Err(ClientError::Malformed(_))), "a token with a space cannot go into a header");
    assert_eq!(owner.role(), None, "a refused enrolment leaves the device unenrolled");
    for odd in [b"".as_slice(), b"not json", b"{}", b"[]"] {
        assert!(matches!(owner.enrol_owner(odd), Err(ClientError::Refused(_))), "{odd:?}");
    }
    assert!(matches!(owner.enrol_driver("not-an-invite"), Err(ClientError::Refused(_))));
    assert!(matches!(owner.enrol_driver(&"mdinv1.".repeat(100)), Err(ClientError::Refused(_))));
    assert!(matches!(owner.pull(), Err(ClientError::Refused(_))), "not enrolled yet");
    enrol_owner(&mut owner);

    let me = DeviceId::from_u128(0x55);
    let good = bytes_of(&chain(me, 2));
    let other_household = record_of(me, HouseholdId::from_u128(1), 1, GENESIS).encode().expect("encode");
    let mut non_canonical = good[0].clone();
    non_canonical.extend_from_slice(&[0]);
    let page = |records: Vec<String>, cursor: &str, more: bool| envelope(200, json!({"records": records, "next_cursor": cursor, "more": more}).to_string().as_bytes());
    let (g0, g1) = (b64(&good[0]), b64(&good[1]));
    let pages: Vec<(&str, Vec<u8>)> = vec![
        ("bad base64", page(vec![g0.clone(), "@@@".to_owned()], "2", false)),
        ("not a record", page(vec![g0.clone(), b64(b"not a record")], "2", false)),
        ("trailing bytes", page(vec![g0.clone(), b64(&non_canonical)], "2", false)),
        ("another household", page(vec![g0.clone(), b64(&other_household)], "2", false)),
        ("no cursor", page(vec![g0.clone()], "", false)),
        ("cursor not a number", page(vec![g0.clone()], "abc", false)),
        ("cursor negative", page(vec![g0.clone()], "-4", false)),
        ("cursor too long", page(vec![g0.clone()], "123456789012345678901", false)),
        ("more without progress", page(vec![g0.clone()], "0", true)),
        ("records field missing", envelope(200, br#"{"next_cursor":"1","more":false}"#)),
        ("records of the wrong type", envelope(200, br#"{"records":[1,2],"next_cursor":"1","more":false}"#)),
    ];
    for (what, bytes) in pages {
        server.script_next(bytes);
        assert!(matches!(owner.pull(), Err(ClientError::Malformed(_))), "{what}");
        assert_eq!(owner.cursor(), "", "{what}: the cursor did not move");
        assert!(owner.records_of(me).expect("records").is_empty(), "{what}: nothing was stored");
        assert!(owner.known_devices().expect("devices").iter().all(|d| *d != me), "{what}");
    }
    // A good page after the bad ones still works, and a cursor that moves back is refused afterwards.
    server.script_next(page(vec![g0, g1], "2", false));
    assert_eq!(owner.pull().expect("good page"), 2);
    assert_eq!(owner.cursor(), "2");
    server.script_next(page(vec![], "1", false));
    assert!(matches!(owner.pull(), Err(ClientError::Malformed(_))), "a cursor never moves back");
    assert_eq!(owner.cursor(), "2");

    // A server that refuses answers with Status; a transport that fails answers with Transport.
    server.script_next(envelope(403, b"{}"));
    assert_eq!(owner.invite(), Err(ClientError::Status(403)));
    struct Down;
    impl NetTransport for Down {
        fn send(&self, _: &[u8]) -> Result<Vec<u8>, NetTransportError> {
            Err(NetTransportError::Unavailable)
        }
    }
    let mut offline = Device::open(tmp.path().join("offline"), Down, TestKeys::new(3)).expect("opens");
    assert_eq!(offline.get_json("/v1/min-version"), Err(ClientError::Transport(NetTransportError::Unavailable)));
}

/// int_client_005: the whole path of V2 and V3 in process: the owner enrols, issues an invite, the driver enrols with it, uploads
/// records and the owner pulls them; an expired access token is refreshed on the way.
/// (Against md-server's `build_server` this needs the dev-dependencies listed in HANDBACK.md.)
#[test]
fn int_client_005_owner_invite_driver_upload_pull() {
    let tmp = Tmp::new("005");
    let server = FakeServer::new(2);
    let mut owner = open(&tmp.path().join("owner"), &server, 1);
    assert!(matches!(owner.invite(), Err(ClientError::Refused(_))), "not enrolled yet");
    enrol_owner(&mut owner);
    assert_eq!((owner.role(), owner.household()), (Some(Role::Owner), Some(HouseholdId::from_u128(HOUSEHOLD))));
    assert!(matches!(owner.enrol_driver("mdinv1.x.y"), Err(ClientError::Refused(_))), "an enrolled device does not enrol again");

    let invite = owner.invite().expect("invite");
    assert_eq!(invite, format!("mdinv1.{}.code0001", household_hex()));
    let mut driver = open(&tmp.path().join("driver"), &server, 2);
    driver.enrol_driver(&invite).expect("driver enrols");
    assert_eq!((driver.role(), driver.household()), (Some(Role::Driver), Some(HouseholdId::from_u128(HOUSEHOLD))));
    // An invite is single use, and the driver cannot do the owner's work.
    let mut second = open(&tmp.path().join("second"), &server, 3);
    assert_eq!(second.enrol_driver(&invite), Err(ClientError::Status(403)));
    assert_eq!(second.role(), None);
    assert!(matches!(driver.invite(), Err(ClientError::Refused(_))));
    assert!(matches!(driver.pull(), Err(ClientError::Refused(_))));

    // The driver writes three records and uploads them; the owner pulls them in two pages.
    let me = driver.device_id().expect("id");
    let wire = bytes_of(&chain(me, 4));
    for w in &wire[..3] {
        driver.append_record(w).expect("append");
    }
    assert_eq!(driver.upload().expect("upload"), 3);
    assert_eq!(driver.upload().expect("again"), 0, "nothing new to send");
    assert_eq!(owner.pull().expect("pull"), 3);
    assert_eq!(owner.records_of(me).expect("records"), wire[..3].to_vec());

    // Every access token has expired: the driver's next upload refreshes with the device key and sends the fourth record once,
    // and the owner's next pull refreshes too and brings that record.
    server.revoke_access_tokens();
    driver.append_record(&wire[3]).expect("append");
    assert_eq!(driver.upload().expect("upload after refresh"), 1);
    assert_eq!(lock(&server.state).refreshes, 1);
    assert_eq!(driver.keys().calls().len(), 1);
    assert_eq!(owner.pull().expect("pull after refresh"), 1);
    assert_eq!(lock(&server.state).refreshes, 2);
    assert_eq!(owner.records_of(me).expect("records"), wire);
}

/// Part of int_client_005: notices come with their sequence as id and are acknowledged, so they come once.
#[test]
fn int_client_005_outbox_notices_come_once() {
    let tmp = Tmp::new("005b");
    let server = FakeServer::new(2);
    let mut owner = open(&tmp.path().join("owner"), &server, 1);
    enrol_owner(&mut owner);
    server.push_notice(4, "daily", r#"{"text":"hello"}"#);
    server.push_notice(9, "urgent", "plain words");
    let got = owner.outbox().expect("outbox");
    assert_eq!(
        got,
        vec![
            Notice { id: "4".to_owned(), kind: "daily".to_owned(), body: json!({"text": "hello"}) },
            Notice { id: "9".to_owned(), kind: "urgent".to_owned(), body: Value::String("plain words".to_owned()) },
        ]
    );
    assert_eq!(owner.outbox().expect("again"), Vec::new());
    assert_eq!(lock(&server.state).acked, 9);
    // The generic calls carry the same login.
    assert_eq!(owner.post_json("/v1/households/zz/anything", &json!({})), Err(ClientError::Status(404)));
}
