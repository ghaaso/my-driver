//! Owner unit: md-x-int-host. Tests int_host_001 to 006 (INTEGRATION-PLAN sections 10, 11 and 16).
//!
//! 001 the key file signs and the signature verifies; 002 the reqwest transport against a local axum echo; 003 md-loadsim against
//! `build_server` with two households (PostgreSQL); 004 the isolation check shown failing on a planted cross-household read;
//! 005 the real-server version of `int_client_005` (PostgreSQL); 006 a media object through md-server into a running md-storage.
//!
//! `build_server` signs households in through PostgreSQL only (`SignIn` holds a `PgStore`; there is no in-memory sign-in), so the
//! tests that need it (003, 005 and `int_host_006b`) are `#[ignore]` with the reason and run with `MD_PG_URL` set and
//! `-- --include-ignored`, in the Linux environment. 006 itself runs everywhere: md-server's own router with the media routes over
//! md-archive's `HttpBackend` pointed at an md-storage on a real socket, which is what `MD_ARCHIVE_URL` makes `build_server` build.

use std::collections::BTreeMap;
use std::future::Future;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use axum::response::Response;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md_archive::objects::{Archive, HttpBackend, StaticKeys};
use md_client::envelope::{Method, NetRequest, NetResponse};
use md_client::Device;
use md_core::ports::{NetTransport, NetTransportError, SecureKeyStore};
use md_core::store::HouseholdStore;
use md_core::x_records::{Actor, DeviceRole, build_duty_started, duty_started_kind};
use md_identity::roles::Role;
use md_owner::cycle::MemLog;
use md_owner_host::checks::{ProbeOutcome, Report, isolation_line};
use md_owner_host::loadsim::{self, probe_foreign};
use md_owner_host::sim::{media_get, media_put};
use md_owner_host::{FileKeyStore, ReqwestTransport};
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::ports::{Appended, Store, StoreError};
use md_server::auth::{Session, Sessions, ct_eq};
use md_server::routes::flags::MemFlagStore;
use md_server::routes::media::{Media, MemMediaMeta};
use md_server::routes::{Api, Caller, Directory, ServerClock, router};
use md_server::signing::Ed25519Signer;
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use p256::ecdsa::signature::{Signer, Verifier};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use serde_json::{Value, json};

// ------------------------------------------------------------------------------------------------------------- shared helpers

/// A scratch folder that is removed at the end of the test.
pub(crate) struct Tmp(pub PathBuf);

impl Tmp {
    pub fn new(name: &str) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("md-owner-host-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch folder");
        Self(dir)
    }

    pub fn path(&self, sub: &str) -> PathBuf {
        self.0.join(sub)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

type Guard = Box<dyn std::any::Any + Send>;

/// A router served on `127.0.0.1:0` by a runtime of its own on its own thread, so the test body is a plain thread (md-client is
/// synchronous and the transport blocks). Dropping it stops the server and joins the thread.
pub(crate) struct Served {
    pub addr: SocketAddr,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Served {
    /// `make` runs on the server's runtime and returns the router and whatever must stay alive while it serves.
    pub fn start<F, Fut>(make: F) -> Self
    where
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = (Router, Guard)>,
    {
        let (addr_tx, addr_rx) = std::sync::mpsc::channel();
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
        let thread = std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("runtime");
            rt.block_on(async move {
                let (app, _guard) = make().await;
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
                addr_tx.send(listener.local_addr().expect("addr")).expect("address");
                axum::serve(listener, app)
                    .with_graceful_shutdown(async {
                        let _ = stop_rx.await;
                    })
                    .await
                    .expect("serve");
            });
        });
        let addr = addr_rx.recv_timeout(std::time::Duration::from_secs(120)).expect("the server started");
        Self { addr, stop: Some(stop_tx), thread: Some(thread) }
    }

    pub fn url(&self) -> String {
        format!("http://{}", self.addr)
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The tests that build a server over PostgreSQL take this first: they migrate the same database, one at a time.
static PG_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn pg_lock() -> std::sync::MutexGuard<'static, ()> {
    PG_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn pg_url() -> String {
    std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run")
}

fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    getrandom_fill(&mut buf);
    hex::encode(buf)
}

fn getrandom_fill(buf: &mut [u8]) {
    // p256's key generator is the OS random source.
    use p256::elliptic_curve::Generate;
    let mut at = 0;
    while at < buf.len() {
        let secret = p256::SecretKey::generate().to_bytes();
        for byte in secret.iter() {
            if let Some(slot) = buf.get_mut(at) {
                *slot = *byte;
                at += 1;
            }
        }
    }
}

/// An md-storage over a folder, on a real socket.
fn serve_storage(root: PathBuf) -> Served {
    Served::start(move || async move {
        let store = md_storage::Store::open(&root).await.expect("storage folder");
        (md_storage::router(Arc::new(store)), Box::new(()) as Guard)
    })
}

/// md-server's `build_server` over PostgreSQL with an md-storage as its archive (`MD_ARCHIVE_URL`), on a real socket.
fn serve_build_server(archive_url: String) -> Served {
    Served::start(move || async move {
        let dir = std::env::temp_dir();
        let key = |tag: &str| {
            let path = dir.join(format!("md-owner-host-{tag}-{}-{}", std::process::id(), random_hex(6)));
            std::fs::write(&path, random_hex(32)).expect("key file");
            path.to_string_lossy().into_owned()
        };
        let vars: BTreeMap<&str, String> = BTreeMap::from([
            ("MD_DATABASE_URL", pg_url()),
            ("MD_SIGNING_KEY_FILE", key("sign")),
            ("MD_ARCHIVE_URL", archive_url),
            ("MD_ARCHIVE_KEY_FILE", key("archive")),
            ("MD_LISTEN_ADDR", "127.0.0.1:0".to_owned()),
        ]);
        let config = md_server::routes::app::ServerConfig::from_lookup(&|k| vars.get(k).cloned()).expect("config");
        let server = md_server::routes::app::build_server(config).await.expect("the server builds over the test database");
        (server.app.clone(), Box::new(server) as Guard)
    })
}

/// A passkey and the owner's enrolment through md-client (the nonce first, then the credential: raw 64-byte `r || s`).
fn enrol_owner<T: NetTransport, K: SecureKeyStore>(device: &mut Device<T, K>) {
    let nonce = device.begin_owner_enrolment().expect("a nonce");
    let passkey = SigningKey::from_slice(&[0x99; 32]).expect("passkey");
    let signature: Signature = passkey.sign(&nonce);
    let credential = json!({
        "credential_id": STANDARD.encode(b"credential-1"),
        "public_key": STANDARD.encode(passkey.verifying_key().to_sec1_point(false).as_bytes()),
        "recovery_codes": ["ABCDEFGH2345", "JKLMNPQR6789"],
        "nonce": STANDARD.encode(&nonce),
        "assertion": STANDARD.encode(signature.to_bytes()),
    });
    device.enrol_owner(credential.to_string().as_bytes()).expect("the owner enrols");
}

/// The driver's duty-start record, signed with the driver's key and added to the driver's chain.
fn driver_writes_duty_start<T: NetTransport>(driver: &Device<T, FileKeyStore>, keys: &FileKeyStore) {
    let me = driver.device_id().expect("device id");
    let household = driver.household().expect("enrolled driver");
    let actor = Actor { role: DeviceRole::Driver, device: me, household, author: AuthorId(me.as_u128()), key: KeyId(1), rule_version: 1 };
    let lahore = LatLon::new(Latitude::from_e7(315_173_000).expect("lat"), Longitude::from_e7(743_490_000).expect("lon"));
    let at = Timestamp::from_unix_millis(1_796_699_100_000);
    let kind = duty_started_kind(at, lahore, Some(Metres::new(12)), false, None, None).expect("duty kind");
    let times = TimeFields { elapsed_realtime_ms: 1000, boot_id: 1, wall: at, gnss: None, last_anchor: None };
    let bytes = build_duty_started(&actor, &HouseholdStore::new(MemLog::default(), household), keys, times, &kind).expect("duty start");
    driver.append_record(&bytes).expect("the record joins the driver's chain");
}

// ---------------------------------------------------------------------------------------------------------------------- 001

/// int_host_001: `FileKeyStore` makes its key file on first use (in a folder it creates), signs, and the signature verifies with the
/// public key it reports; the key survives reopening, two threads that start together get one key, and a damaged file is refused
/// and left as it is.
#[test]
fn int_host_001_file_key_store_signs_and_the_signature_verifies() {
    let tmp = Tmp::new("001");
    let path = tmp.path("nested/folder/device.key");
    let keys = FileKeyStore::new(&path);
    assert!(!path.exists(), "nothing is made before the first use");

    let public = keys.public_key().expect("a public key");
    assert_eq!((public.len(), public.first().copied()), (65, Some(4)), "SEC1 uncompressed P-256");
    assert!(path.is_file());
    let message = b"the server's nonce";
    let signature = keys.sign(message, false).expect("a signature");
    assert_eq!(signature.len(), 64, "raw r || s, not DER");
    let verifying = VerifyingKey::from_sec1_bytes(&public).expect("the public key parses");
    let parsed = Signature::from_slice(&signature).expect("a raw signature");
    verifying.verify(message, &parsed).expect("the signature verifies with the public key");
    assert!(verifying.verify(b"another message", &parsed).is_err(), "and with nothing else");
    // A flag closure asks for user authentication; a software key signs all the same.
    let strong = keys.sign(message, true).expect("a signature with user authentication asked for");
    verifying.verify(message, &Signature::from_slice(&strong).expect("raw")).expect("verifies");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&path).expect("meta").permissions().mode() & 0o777, 0o600, "only the owner reads the key");
    }

    // The key survives reopening, and a clone is the same key.
    let again = FileKeyStore::new(&path);
    assert_eq!(again.public_key().expect("key"), public);
    assert_eq!(keys.clone().public_key().expect("key"), public);
    let from_again = again.sign(message, false).expect("sign");
    verifying.verify(message, &Signature::from_slice(&from_again).expect("raw")).expect("a reopened store signs with the same key");
    assert!(!format!("{keys:?}").contains(&std::fs::read_to_string(&path).expect("file").trim().to_owned()), "the secret is not in the debug text");

    // Eight threads start on a path that has no key: one key is made and every thread sees it.
    let shared = tmp.path("shared.key");
    let seen: Vec<Vec<u8>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..8).map(|_| scope.spawn(|| FileKeyStore::new(&shared).public_key().expect("key"))).collect();
        handles.into_iter().map(|h| h.join().expect("thread")).collect()
    });
    assert!(seen.windows(2).all(|w| w[0] == w[1]), "one key for every starter");
    assert_eq!(std::fs::read_dir(tmp.0.as_path()).expect("dir").filter_map(Result::ok).filter(|e| e.file_name().to_string_lossy().ends_with(".tmp")).count(), 0, "no scratch file is left");

    // A damaged key file is refused and never replaced.
    for (name, text) in [("junk.key", "not a key"), ("short.key", "abcd"), ("zero.key", &"0".repeat(64)), ("big.key", &"a".repeat(4096))] {
        let file = tmp.path(name);
        std::fs::write(&file, text).expect("write");
        let bad = FileKeyStore::new(&file);
        assert!(bad.public_key().is_err() && bad.sign(b"x", false).is_err(), "{name} is refused");
        assert_eq!(std::fs::read_to_string(&file).expect("read"), text, "{name} is left as it was");
    }
    let folder = tmp.path("a-folder.key");
    std::fs::create_dir_all(&folder).expect("dir");
    assert!(FileKeyStore::new(&folder).public_key().is_err(), "a folder is not a key file");
}

// ---------------------------------------------------------------------------------------------------------------------- 002

async fn echo(req: Request<Body>) -> Response {
    let (parts, body) = req.into_parts();
    let bytes = to_bytes(body, 1 << 20).await.unwrap_or_default();
    let header = |name: &str| parts.headers.get(name).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let answer = json!({
        "method": parts.method.as_str(),
        "uri": parts.uri.to_string(),
        "authorization": header("authorization"),
        "idempotency": header("idempotency-key"),
        "content_type": header("content-type"),
        "app_version": header("app-version"),
        "body": String::from_utf8_lossy(&bytes),
    });
    let status = if parts.uri.path().ends_with("/missing") { StatusCode::NOT_FOUND } else { StatusCode::CREATED };
    Response::builder().status(status).header("x-test", "yes").header("content-type", "application/json").body(Body::from(answer.to_string())).expect("response")
}

fn send(transport: &ReqwestTransport, request: &NetRequest) -> Result<NetResponse, NetTransportError> {
    let bytes = transport.send(&request.to_bytes().expect("request bytes"))?;
    Ok(NetResponse::from_bytes(&bytes).expect("the answer is a K8 response envelope"))
}

/// int_host_002: `ReqwestTransport` sends a K8 envelope to a local axum echo (method, path with query, headers, body) and decodes the
/// answer envelope (status, headers, body); a refusal status passes through as an answer; no connection is `Unavailable`; a base URL
/// or a path the transport must not use is `Refused` before anything is sent.
#[test]
fn int_host_002_reqwest_transport_sends_a_k8_envelope_to_an_echo() {
    let served = Served::start(|| async { (Router::new().fallback(echo), Box::new(()) as Guard) });
    let transport = ReqwestTransport::new(&served.url());

    let mut post = NetRequest::new(Method::Post, "/v1/echo/42?x=1").with_body(br#"{"a":1}"#);
    for (k, v) in [("Authorization", "Bearer abc"), ("Idempotency-Key", "dev-1"), ("Content-Type", "application/json"), ("App-Version", "0.0.0")] {
        post.headers.insert(k.to_owned(), v.to_owned());
    }
    let answer = send(&transport, &post).expect("the echo answers");
    assert_eq!(answer.status, 201);
    assert_eq!(answer.headers.get("x-test").map(String::as_str), Some("yes"));
    let seen: Value = serde_json::from_slice(&answer.body_bytes().expect("body")).expect("the echo's JSON");
    assert_eq!(seen["method"], "POST");
    assert_eq!(seen["uri"], "/v1/echo/42?x=1");
    assert_eq!(seen["authorization"], "Bearer abc");
    assert_eq!(seen["idempotency"], "dev-1");
    assert_eq!(seen["content_type"], "application/json");
    assert_eq!(seen["app_version"], "0.0.0");
    assert_eq!(seen["body"], r#"{"a":1}"#);

    // A GET has no body; a 404 is an answer, not an error; headers the HTTP stack owns are not taken from the envelope.
    let mut get = NetRequest::new(Method::Get, "/v1/echo/missing");
    get.headers.insert("Host".to_owned(), "evil.example".to_owned());
    let answer = send(&transport, &get).expect("an answer");
    assert_eq!(answer.status, 404);
    let seen: Value = serde_json::from_slice(&answer.body_bytes().expect("body")).expect("json");
    assert_eq!((seen["method"].as_str(), seen["body"].as_str()), (Some("GET"), Some("")));

    // Bytes that are not an envelope, and paths and addresses the transport refuses.
    assert!(matches!(transport.send(b"not json"), Err(NetTransportError::Refused(_))));
    for path in ["http://evil.example/v1/x", "//evil.example/v1/x", "/etc/passwd", "/v1/../admin", "/v1/a\\b"] {
        let request = NetRequest::new(Method::Get, path);
        assert!(matches!(transport.send(&request.to_bytes().expect("bytes")), Err(NetTransportError::Refused(_))), "{path}");
    }
    for base in ["http://example.com", "ftp://127.0.0.1", "http://user:pw@127.0.0.1:1", "not a url"] {
        let remote = ReqwestTransport::new(base);
        assert!(matches!(remote.transport_send(&NetRequest::new(Method::Get, "/v1/min-version")), Err(NetTransportError::Refused(_))), "{base}");
    }

    // Nobody listens: the network is unavailable (a transport failure the caller may try again).
    let dead = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.local_addr().expect("addr")
    };
    let offline = ReqwestTransport::new(&format!("http://{dead}"));
    assert_eq!(offline.transport_send(&NetRequest::new(Method::Get, "/v1/min-version")), Err(NetTransportError::Unavailable));

    // Many threads share the transport's runtime.
    let answers: Vec<u16> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..16).map(|_| scope.spawn(|| send(&transport, &NetRequest::new(Method::Get, "/v1/echo/n")).expect("answer").status)).collect();
        handles.into_iter().map(|h| h.join().expect("thread")).collect()
    });
    assert!(answers.iter().all(|s| *s == 201));
}

trait SendEnvelope {
    fn transport_send(&self, request: &NetRequest) -> Result<Vec<u8>, NetTransportError>;
}

impl SendEnvelope for ReqwestTransport {
    fn transport_send(&self, request: &NetRequest) -> Result<Vec<u8>, NetTransportError> {
        self.send(&request.to_bytes().expect("request bytes"))
    }
}

// ---------------------------------------------------------------------------------------------------------------------- 003

/// int_host_003: md-loadsim against `build_server` on `127.0.0.1:0` (PostgreSQL, an md-storage as its archive) with two households for
/// a few seconds writes a report with all five property lines, PASS for isolation and money, and the exit status is 0.
#[test]
#[ignore = "needs MD_PG_URL (PostgreSQL; build_server signs in through it): run with MD_PG_URL set and -- --include-ignored"]
fn int_host_003_loadsim_against_build_server_passes_isolation_and_money() {
    let _pg = pg_lock();
    let tmp = Tmp::new("003");
    let storage = serve_storage(tmp.path("objects"));
    let server = serve_build_server(storage.url());
    let mut config = loadsim::Config::new(&server.url(), tmp.path("sim"));
    config.households = 2;
    config.minutes = 0.25;
    config.owner_tick = std::time::Duration::from_millis(400);
    config.driver_tick = std::time::Duration::from_millis(600);
    let report = loadsim::run(config).expect("the run completes");
    let json = report.to_json();
    let ids: Vec<&str> = json["properties"].as_array().expect("properties").iter().filter_map(|p| p["id"].as_str()).collect();
    assert_eq!(ids, ["isolation", "money", "convergence", "liveness", "restart"], "{json}");
    for line in report.text_lines() {
        eprintln!("{line}");
    }
    for id in ["isolation", "money"] {
        let line = json["properties"].as_array().expect("properties").iter().find(|p| p["id"] == id).expect("the line");
        assert_eq!(line["result"], "PASS", "{line}");
    }
    assert_eq!(json["pass"], true, "{json}");
    assert_eq!(report.exit_code(), 0);
    assert!(json["stats"]["deductions_confirmed"].as_u64().unwrap_or(0) >= 2, "each household confirmed the deduction of its flag: {json}");
    assert!(json["stats"]["pay_transactions"].as_u64().unwrap_or(0) >= 4, "wages and deduction per household: {json}");
}

// ---------------------------------------------------------------------------------------------------------------------- 004

/// A server that answers every household path with the same body: the tight one refuses (403 or 404), the leaky one hands any
/// token another household's pay book, workflow, records and media.
fn mini_server(leak: bool, refuse_with: StatusCode, other_household: HouseholdId) -> Served {
    Served::start(move || async move {
        let foreign = format!("{:032x}", other_household.as_u128());
        let handler = move |_req: Request<Body>| {
            let foreign = foreign.clone();
            async move {
                if leak {
                    let body = json!({ "records": [], "household": foreign, "notes": "another household's data" });
                    Response::builder().status(200).header("content-type", "application/json").body(Body::from(body.to_string())).expect("response")
                } else {
                    Response::builder().status(refuse_with).body(Body::empty()).expect("response")
                }
            }
        };
        (Router::new().fallback(handler), Box::new(()) as Guard)
    })
}

fn probe_with(server: &Served, tmp: &Tmp, name: &str, foreign: HouseholdId) -> Vec<md_owner_host::checks::ProbeResult> {
    let mut device = Device::open(tmp.path(name), ReqwestTransport::new(&server.url()), FileKeyStore::new(tmp.path(&format!("{name}.key")))).expect("a device folder");
    probe_foreign(&mut device, 0, "owner", foreign)
}

/// int_host_004: the isolation check is shown failing once: a planted cross-household read (a server that answers another
/// household's routes) makes the isolation line FAIL, names the route, and the report's exit status is non-zero; the same probes
/// against a server that refuses (403, and 404) PASS, and 404 is demanded when `--strict-404` is asked for.
#[test]
fn int_host_004_a_planted_cross_household_read_makes_the_isolation_line_fail() {
    let tmp = Tmp::new("004");
    let foreign = HouseholdId::from_u128(0xb0b0_b0b0_b0b0_b0b0_b0b0_b0b0_b0b0_b0b0);
    let evidence = |probes| md_owner_host::checks::IsolationEvidence { probes, households: 1, ..Default::default() };
    let report_of = |line: md_owner_host::checks::Line| Report { properties: vec![line], checks: vec![], header: json!({}), stats: json!({}), errors: vec![] };

    // The planted leak: every route answers 200 with another household's data.
    let leaky = mini_server(true, StatusCode::OK, foreign);
    let probes = probe_with(&leaky, &tmp, "leaky", foreign);
    assert!(probes.len() >= 6 && probes.iter().all(|p| p.outcome == ProbeOutcome::Leaked(200)), "{probes:?}");
    let line = isolation_line(&evidence(probes));
    assert!(!line.pass && line.text().starts_with("isolation FAIL"), "{}", line.text());
    assert!(line.evidence.contains("pay-book") || line.evidence.contains("records"), "the line names a route: {}", line.evidence);
    assert_ne!(report_of(line).exit_code(), 0, "a FAIL line makes the run exit non-zero");

    // The same probes against a server that refuses with 403, then with 404: PASS, exit 0.
    for (code, strict_ok) in [(StatusCode::FORBIDDEN, false), (StatusCode::NOT_FOUND, true)] {
        let tight = mini_server(false, code, foreign);
        let probes = probe_with(&tight, &tmp, &format!("tight{}", code.as_u16()), foreign);
        assert!(probes.iter().all(|p| p.outcome == ProbeOutcome::Denied(code.as_u16())), "{probes:?}");
        let line = isolation_line(&evidence(probes.clone()));
        assert!(line.pass, "{}", line.text());
        assert_eq!(report_of(line).exit_code(), 0);
        let strict = isolation_line(&md_owner_host::checks::IsolationEvidence { strict_404: true, ..evidence(probes) });
        assert_eq!(strict.pass, strict_ok, "404 is demanded in strict mode: {}", strict.text());
    }

    // A server that cannot be reached proves nothing: no verdict is not a pass.
    let down = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        l.local_addr().expect("addr")
    };
    let mut device = Device::open(tmp.path("down"), ReqwestTransport::new(&format!("http://{down}")), FileKeyStore::new(tmp.path("down.key"))).expect("device");
    let probes = probe_foreign(&mut device, 0, "owner", foreign);
    assert!(probes.iter().all(|p| matches!(p.outcome, ProbeOutcome::Inconclusive(_))));
    assert!(!isolation_line(&evidence(probes)).pass);
}

// ---------------------------------------------------------------------------------------------------------------------- 005

/// int_host_005: the real-server version of `int_client_005`: md-client's `Device` with `ReqwestTransport` and `FileKeyStore` against
/// md-server's `build_server` on `127.0.0.1:0`: `begin_owner_enrolment`, `enrol_owner`, `invite`, `enrol_driver`, the driver's
/// upload and the owner's pull, over a real socket with real signatures.
#[test]
#[ignore = "needs MD_PG_URL (PostgreSQL; build_server signs in through it): run with MD_PG_URL set and -- --include-ignored"]
fn int_host_005_device_with_reqwest_and_file_key_store_against_build_server() {
    let _pg = pg_lock();
    let tmp = Tmp::new("005");
    let storage = serve_storage(tmp.path("objects"));
    let server = serve_build_server(storage.url());
    let url = server.url();
    let (owner_keys, driver_keys) = (FileKeyStore::new(tmp.path("owner.key")), FileKeyStore::new(tmp.path("driver.key")));
    let mut owner = Device::open(tmp.path("owner"), ReqwestTransport::new(&url), owner_keys).expect("owner folder");
    let mut driver = Device::open(tmp.path("driver"), ReqwestTransport::new(&url), driver_keys.clone()).expect("driver folder");

    // The owner enrols (nonce first), and invites.
    enrol_owner(&mut owner);
    let household = owner.household().expect("the owner has a household");
    assert!(owner.upload().expect("nothing to send yet") == 0);
    let code = owner.invite().expect("an invite code");
    assert!(code.starts_with("mdinv1."), "{code}");

    // The driver enrols with the code, writes a duty start, and uploads it; a driver cannot pull.
    assert!(driver.enrol_driver(&format!("mdinv1.{:032x}.WRONGCODE1", household.as_u128())).is_err(), "a wrong code is refused");
    driver.enrol_driver(&code).expect("the driver enrols");
    assert_eq!(driver.household(), Some(household));
    assert!(driver.enrol_driver(&code).is_err(), "a device enrols once");
    assert!(driver.pull().is_err(), "only the owner pulls");
    driver_writes_duty_start(&driver, &driver_keys);
    assert_eq!(driver.upload().expect("the upload"), 1);
    assert_eq!(driver.upload().expect("a second upload"), 0, "a record goes up once");
    assert_eq!(driver.uploaded_seq(), 1);

    // The owner pulls it: the same record, signed by the driver, in this household.
    assert_eq!(owner.pull().expect("the pull"), 1);
    assert_eq!(owner.pull().expect("a second pull"), 0);
    let driver_id = driver.device_id().expect("id");
    let held = owner.records_of(driver_id).expect("records");
    assert_eq!(held.len(), 1);
    let env = Envelope::decode(&held[0]).expect("the pulled record decodes");
    assert_eq!((env.household, env.id.device(), env.id.seq().get()), (household, driver_id, 1));
    assert_eq!(held[0], driver.records_of(driver_id).expect("own")[0], "byte for byte what the driver wrote");

    // The key file is the device's identity: a new Device on the same folders is still enrolled and still pulls.
    drop(owner);
    let reopened = Device::open(tmp.path("owner"), ReqwestTransport::new(&url), FileKeyStore::new(tmp.path("owner.key"))).expect("reopen");
    assert_eq!(reopened.household(), Some(household));
    // The outbox answers (the notices, if any, are acknowledged).
    let mut reopened = reopened;
    reopened.outbox().expect("the outbox");
}

// ---------------------------------------------------------------------------------------------------------------------- 006

struct Dir(Vec<(&'static [u8], Caller)>);

impl Directory for Dir {
    fn caller<'a>(&'a self, _: HouseholdId, token: &'a [u8]) -> Pin<Box<dyn Future<Output = Option<Caller>> + Send + 'a>> {
        Box::pin(async move { self.0.iter().find(|(t, _)| ct_eq(t, token)).map(|(_, c)| *c) })
    }

    fn device_key(&self, _: HouseholdId, _: DeviceId) -> Pin<Box<dyn Future<Output = Option<VerifyingKey>> + Send + '_>> {
        Box::pin(async { None })
    }

    fn owns_car(&self, _: HouseholdId, _: u128) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { false })
    }

    fn revoke(&self, _: HouseholdId, _: DeviceId) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async { false })
    }
}

struct NoStore;

impl Store for NoStore {
    fn append(&self, _: RecordId, _: &[u8]) -> Result<Appended, StoreError> {
        Err(StoreError::Unavailable)
    }

    fn get(&self, _: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(None)
    }

    fn last_seq(&self, _: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(None)
    }
}

const HOUSE_A: HouseholdId = HouseholdId::from_u128(0xa1a1_a1a1_a1a1_a1a1_a1a1_a1a1_a1a1_a1a1);
const HOUSE_B: HouseholdId = HouseholdId::from_u128(0xb2b2_b2b2_b2b2_b2b2_b2b2_b2b2_b2b2_b2b2);
const TOKEN_DRIVER_A: &[u8] = b"token-driver-a";
const TOKEN_OWNER_A: &[u8] = b"token-owner-a";
const TOKEN_OWNER_B: &[u8] = b"token-owner-b";

/// md-server's router with the media routes over md-archive's `HttpBackend` at `archive_url`: what `build_server` builds from
/// `MD_ARCHIVE_URL`, with fixed bearer tokens in place of PostgreSQL sign-in.
fn serve_media_server(archive_url: String) -> Served {
    Served::start(move || async move {
        let tokens = vec![
            (TOKEN_DRIVER_A, Caller { household: HOUSE_A, device: DeviceId::from_u128(0xd2), role: Role::Driver }),
            (TOKEN_OWNER_A, Caller { household: HOUSE_A, device: DeviceId::from_u128(0xd1), role: Role::Owner }),
            (TOKEN_OWNER_B, Caller { household: HOUSE_B, device: DeviceId::from_u128(0xe1), role: Role::Owner }),
        ];
        let mut sessions = Sessions::default();
        for (token, caller) in &tokens {
            sessions.insert(token, Session { household: caller.household });
        }
        let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(|| Timestamp::from_unix_millis(1_796_699_100_000));
        let backend = HttpBackend::new(archive_url).expect("the archive backend");
        let keys = StaticKeys([(HOUSE_A.as_u128(), [7u8; 32]), (HOUSE_B.as_u128(), [8u8; 32])].into_iter().collect());
        let archive = Arc::new(Archive::new(backend, keys, ServerClock(now.clone())));
        let media = Arc::new(Media::new(archive, Arc::new(MemMediaMeta::default()), Arc::new(MemFlagStore::default()), now.clone()));
        let api = Arc::new(
            Api::new(Arc::new(Dir(tokens)), Arc::new(NoStore), Arc::new(Ed25519Signer::from_seed(&[9; 32])), Arc::new(md_relay::channel::Relay::new()), now, "1.0.0").with_media(media),
        );
        (router(api, Arc::new(sessions)), Box::new(()) as Guard)
    })
}

fn media_request(method: Method, household: HouseholdId, tail: &str, token: &[u8], body: Option<&Value>) -> NetRequest {
    let mut request = NetRequest::new(method, &format!("/v1/households/{:032x}/{tail}", household.as_u128()));
    request.headers.insert("Authorization".to_owned(), format!("Bearer {}", String::from_utf8_lossy(token)));
    request.headers.insert("Idempotency-Key".to_owned(), "k-1".to_owned());
    if let Some(body) = body {
        request.headers.insert("Content-Type".to_owned(), "application/json".to_owned());
        request = request.with_body(body.to_string().as_bytes());
    }
    request
}

/// All the `.obj` files under `dir`.
fn objects_under(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                found.extend(objects_under(&path));
            } else if path.extension().is_some_and(|e| e == "obj") {
                found.push(path);
            }
        }
    }
    found
}

/// int_host_006: md-server configured with the address of a running md-storage (`MD_ARCHIVE_URL`) accepts a media upload and returns
/// the same bytes on `GET` (no 503); md-storage holds the object sealed (the plaintext is nowhere in its files), the same bytes
/// give the same content id, and another household's owner is refused.
#[test]
fn int_host_006_media_upload_through_md_server_into_md_storage_returns_the_same_bytes() {
    let tmp = Tmp::new("006");
    let storage = serve_storage(tmp.path("objects"));
    let server = serve_media_server(storage.url());
    let transport = ReqwestTransport::new(&server.url());
    let call = |request: NetRequest| {
        let answer = send(&transport, &request).expect("an answer");
        let body: Value = serde_json::from_slice(&answer.body_bytes().expect("body")).unwrap_or(Value::Null);
        (answer.status, body)
    };

    let photo: Vec<u8> = b"PLAINTEXT-PROFILE-PICTURE-the-storage-host-must-never-see-this".iter().copied().cycle().take(150_000).collect();
    let upload = json!({ "kind": "selfie", "bytes": STANDARD.encode(&photo) });
    let (status, body) = call(media_request(Method::Post, HOUSE_A, "media", TOKEN_DRIVER_A, Some(&upload)));
    assert_ne!(status, 503, "the archive host is reachable: {body}");
    assert_eq!(status, 200, "{body}");
    let id = body["content_id"].as_str().expect("a content id").to_owned();
    assert_eq!(id.len(), 64);

    let (status, body) = call(media_request(Method::Get, HOUSE_A, &format!("media/{id}"), TOKEN_OWNER_A, None));
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["kind"], "selfie");
    let back = STANDARD.decode(body["bytes"].as_str().expect("bytes")).expect("base64");
    assert_eq!(back, photo, "the same bytes come back");
    // The driver reads it too; the same bytes uploaded again are the same object.
    let (_, again) = call(media_request(Method::Post, HOUSE_A, "media", TOKEN_DRIVER_A, Some(&upload)));
    assert_eq!(again["content_id"], id.as_str());

    // What md-storage holds is sealed: one object file, the plaintext in none of it.
    let files = objects_under(&tmp.path("objects"));
    assert_eq!(files.len(), 1, "{files:?}");
    let stored = std::fs::read(&files[0]).expect("the object file");
    assert!(stored.len() > photo.len() / 2, "the object is there in full");
    assert!(!stored.windows(32).any(|w| w == &photo[..32]), "no plaintext run in what md-storage holds");

    // Another household's owner gets a 404 on household A's path (ADR-007 D6), and so does a missing object.
    let (status, _) = call(media_request(Method::Get, HOUSE_A, &format!("media/{id}"), TOKEN_OWNER_B, None));
    assert_eq!(status, 404);
    let (status, _) = call(media_request(Method::Get, HOUSE_A, &format!("media/{}", "0".repeat(64)), TOKEN_OWNER_A, None));
    assert_eq!(status, 404);

    // With the archive host gone the upload is a 503 (the answer 006 must not give while it is running).
    drop(storage);
    let (status, _) = call(media_request(Method::Post, HOUSE_A, "media", TOKEN_DRIVER_A, Some(&json!({ "kind": "selfie", "bytes": STANDARD.encode(b"other bytes") }))));
    assert_eq!(status, 503, "the archive host is down");
}

/// int_host_006b: the same through `build_server` (`MD_ARCHIVE_URL` set to a running md-storage, PostgreSQL sign-in): the driver stores
/// a profile picture with md-client and the owner reads the same bytes back.
#[test]
#[ignore = "needs MD_PG_URL (PostgreSQL; build_server signs in through it): run with MD_PG_URL set and -- --include-ignored"]
fn int_host_006b_media_through_build_server_with_a_running_md_storage() {
    let _pg = pg_lock();
    let tmp = Tmp::new("006b");
    let storage = serve_storage(tmp.path("objects"));
    let server = serve_build_server(storage.url());
    let url = server.url();
    let mut owner = Device::open(tmp.path("owner"), ReqwestTransport::new(&url), FileKeyStore::new(tmp.path("owner.key"))).expect("owner folder");
    let mut driver = Device::open(tmp.path("driver"), ReqwestTransport::new(&url), FileKeyStore::new(tmp.path("driver.key"))).expect("driver folder");
    enrol_owner(&mut owner);
    let code = owner.invite().expect("invite");
    driver.enrol_driver(&code).expect("driver enrols");
    let picture: Vec<u8> = (0..4096u32).map(|i| u8::try_from(i % 251).unwrap_or(0)).collect();
    let id = media_put(&mut driver, "selfie", &picture).expect("no 503: the archive host is up");
    let (kind, back) = media_get(&mut owner, &id).expect("the owner reads it");
    assert_eq!((kind.as_str(), back), ("selfie", picture));
    assert_eq!(objects_under(&tmp.path("objects")).len(), 1, "md-storage holds the sealed object");
}
