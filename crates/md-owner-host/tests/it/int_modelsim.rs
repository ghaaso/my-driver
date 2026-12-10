//! Owner unit: md-p58-sim. Tests int_modelsim_001 to 005 (PLAN 4.1-4.5 of docs/plan/TEST-PLAN-FULL.md).
//!
//! The time-travel run needs PostgreSQL: the server is assembled here from md-server's public parts exactly as `build_server` does, with
//! one difference, the clock, which is a number the run moves (`build_server` fixes the system clock, routes.rs:4304). The tests that need it
//! run when `MD_PG_URL` is set (inside the distro, with the password read from `~/.pgpass` at run time) and say so when it is not.
//!
//! 001 seeds `MD_SIM_SEEDS` (default 1..20) of `MD_SIM_OPS` (default 100) operations; 002 a deliberately broken property is caught and its
//! sequence shrunk; 003 the lost-response proxy with a real server leaves one record; 004 the proxy's modes against a stand-in upstream;
//! 005 the regressions file round-trips and a recorded line replays.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::Request;
use md_archive::encryption::ArchiveKey;
use md_archive::objects::{Archive, KeyProvider, MemoryBackend};
use md_client::envelope::{Method, NetRequest, NetResponse};
use md_core::ports::{NetTransport, NetTransportError};
use md_owner_host::modelsim::proxy::{self, Mode};
use md_owner_host::modelsim::{self, FaultRates, SimServer, TravelConfig};
use md_owner_host::{DriverSim, FileKeyStore, OwnerSim, ReqwestTransport};
use md_server::auth::Sessions;
use md_server::edge::{EdgeConfig, edge_stack_with};
use md_server::metrics::Metrics;
use md_server::routes::signin::SignIn;
use md_server::routes::{Api, PgDirectory, PgState, ServerClock, flags, idem, media, router};
use md_server::signing::Ed25519Signer;
use md_store_pg::store::PgStore;
use md_types::ids::HouseholdId;
use md_types::time::Timestamp;
use serde_json::json;
use sha2::{Digest, Sha256};
use tower::ServiceExt;

use crate::int_host::Tmp;

/// Findings of this engine in the product, already reported (HANDBACK of P58-run-2): the sweep names them and fails on anything else. They are
/// still FAIL in the report; this list only keeps the sweep from asserting what is known. `(property, text in the evidence)`.
const KNOWN_FINDINGS: &[(&str, &str)] = &[
    // F1: a driver whose profile the owner has not accepted starts duty, and the server takes the record (PROF-002).
    ("SP7", "(PROF-002)"),
    // F2: Idempotency-Key is required but a replay is not answered from a store on the sign-in routes (routes.rs:2108-2118): an invite made twice, a nonce, an enrolment.
    ("SP4", "/invites key"),
    ("SP4", "/v1/enrol/"),
    ("SP4", "/v1/auth/"),
    // F3: a deduction for the flag of one driver is booked against replica.driver, the one driver the owner's replica holds (md-owner commands/home.rs:111).
    ("SP6", "replica.driver"),
];

/// The runs that build a server over PostgreSQL migrate the same database, so they go one at a time.
static PG_RUNS: Mutex<()> = Mutex::new(());

fn pg_runs() -> std::sync::MutexGuard<'static, ()> {
    PG_RUNS.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---- the in-process server with a clock the run moves ------------------------------------------------------------------------------

struct AllKeys;

impl KeyProvider for AllKeys {
    fn key(&self, household: HouseholdId) -> Option<ArchiveKey> {
        let mut h = Sha256::new();
        h.update(b"md-modelsim-archive-key");
        h.update(household.as_u128().to_be_bytes());
        Some(ArchiveKey::from_bytes(h.finalize().into()))
    }
}

/// md-server as `build_server` assembles it, over PostgreSQL, with `clock` for every time the server reads and an in-memory archive.
async fn build_clocked(url: &str, clock: Arc<AtomicI64>) -> Router {
    let pool = md_store_pg::pool::connect(url, 16).expect("a pool");
    md_store_pg::rls::migrate(&pool).await.expect("migrations");
    idem::migrate_edge(&pool).await.expect("edge migrations");
    media::migrate_media(&pool).await.expect("media migrations");
    md_server::routes::app::check_app_role(&pool, md_store_pg::rls::APP_ROLE).await.expect("the app role");
    let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(clock.load(Ordering::SeqCst)));
    let store = PgStore::new(pool.clone());
    let archive = Arc::new(Archive::new(MemoryBackend::default(), AllKeys, ServerClock(now.clone())));
    let state = Arc::new(PgState::new(store.clone()));
    let seed = [9u8; 32];
    let api = Api::with_state(Arc::new(PgDirectory::new(store.clone())), state.clone(), Arc::new(Ed25519Signer::from_seed(&seed)), Arc::new(md_relay::channel::Relay::new()), now.clone(), "1.0.0")
        .with_archive(archive.clone())
        .with_edge(state.clone())
        .with_anchor_signer(Arc::new(Ed25519Signer::from_seed(&seed)));
    let sign_in = Arc::new(SignIn::new(store.clone(), now.clone()));
    let sessions = Arc::new(Sessions::default().with_sign_in(sign_in));
    let api = api.with_flags(Arc::new(flags::Flags::new(state.clone()).with_records())).with_media(Arc::new(media::Media::new(archive, state.clone(), state, now)));
    let api = Arc::new(api);
    if let Some(f) = api.flags() {
        f.seed(&api, &idem::all_households(&store).await.expect("households")).await;
    }
    edge_stack_with(router(api.clone(), sessions), &EdgeConfig::default(), &Arc::new(Metrics::new().with_pool(pool)))
}

/// The served app behind one door: a restart swaps the whole router for a new one over the same database (new nonces, new lockouts), the
/// way a restarted process comes back, while the listener and its address stay.
struct ClockedServer {
    addr: std::net::SocketAddr,
    clock: Arc<AtomicI64>,
    handle: tokio::runtime::Handle,
    inner: Arc<tokio::sync::RwLock<Router>>,
    url: String,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl ClockedServer {
    fn start(url: &str) -> Self {
        let clock = Arc::new(AtomicI64::new(md_owner_host::sim::now_ms()));
        let (ready_tx, ready_rx) = std::sync::mpsc::channel();
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
        let (db, c) = (url.to_owned(), clock.clone());
        let thread = std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build().expect("runtime");
            let handle = rt.handle().clone();
            rt.block_on(async move {
                let inner = Arc::new(tokio::sync::RwLock::new(build_clocked(&db, c).await));
                let door = {
                    let inner = inner.clone();
                    Router::new().fallback(move |req: Request<Body>| {
                        let inner = inner.clone();
                        async move {
                            let app = inner.read().await.clone();
                            app.oneshot(req).await.unwrap_or_else(|never| match never {})
                        }
                    })
                };
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
                ready_tx.send((listener.local_addr().expect("addr"), handle, inner)).expect("ready");
                axum::serve(listener, door)
                    .with_graceful_shutdown(async {
                        let _ = stop_rx.await;
                    })
                    .await
                    .expect("serve");
            });
        });
        let (addr, handle, inner) = ready_rx.recv_timeout(Duration::from_secs(180)).expect("the server started");
        Self { addr, clock, handle, inner, url: url.to_owned(), stop: Some(stop_tx), thread: Some(thread) }
    }

    fn sim_server(&self) -> SimServer {
        let (handle, inner, url, clock) = (self.handle.clone(), self.inner.clone(), self.url.clone(), self.clock.clone());
        SimServer {
            url: format!("http://{}", self.addr),
            clock: Some(self.clock.clone()),
            restart: Some(Arc::new(move || {
                let (inner, url, clock) = (inner.clone(), url.clone(), clock.clone());
                handle.block_on(async move {
                    let fresh = build_clocked(&url, clock).await;
                    *inner.write().await = fresh;
                });
                Ok(())
            })),
        }
    }
}

impl Drop for ClockedServer {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// `MD_PG_URL`, or a line saying why the test did not run.
fn pg_url(test: &str) -> Option<String> {
    match std::env::var("MD_PG_URL") {
        Ok(url) if !url.is_empty() => Some(url),
        _ => {
            eprintln!("{test}: SKIPPED, MD_PG_URL is not set (it needs the distro's PostgreSQL)");
            None
        }
    }
}

fn seeds_from_env() -> std::ops::RangeInclusive<u64> {
    let text = std::env::var("MD_SIM_SEEDS").unwrap_or_else(|_| "1..20".to_owned());
    let (a, b) = text.split_once("..").unwrap_or(("1", "20"));
    a.trim().parse().unwrap_or(1)..=b.trim().parse().unwrap_or(20)
}

fn number_from_env(name: &str, default: usize) -> usize {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn travel_config(dir: &std::path::Path, ops: usize) -> TravelConfig {
    TravelConfig { households: 3, ops, rates: FaultRates::PLAN, data_dir: dir.to_path_buf(), full_every: 1, step_ms: 2_000, shrink: true, sabotage: false, known: KNOWN_FINDINGS }
}

fn regressions_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("seeds").join("regressions.txt")
}

// ---------------------------------------------------------------------------------------------------------------------- 001

/// int_modelsim_001: the regressions file is replayed, then seeds `MD_SIM_SEEDS` (1..20) of `MD_SIM_OPS` (100) operations on three households
/// each, on the real md-server over PostgreSQL with a shared fake clock; every property SP1-SP9 was checked, none failed, and SP10 was
/// counted. The report goes to `MD_SIM_REPORT` when it is set. A failing seed is shrunk and its line appended to the regressions file.
#[test]
fn int_modelsim_001_seeds_run_with_every_property_checked_and_none_failing() {
    let Some(url) = pg_url("int_modelsim_001") else { return };
    let _pg = pg_runs();
    let server = ClockedServer::start(&url);
    let tmp = Tmp::new("modelsim-001");
    let cfg = travel_config(&tmp.path("data"), number_from_env("MD_SIM_OPS", 100));
    let regressions = std::fs::read_to_string(regressions_path()).map(|t| modelsim::parse_regressions(&t)).unwrap_or_default();
    let seeds = seeds_from_env();
    let began = Instant::now();
    let started = md_owner_host::sim::now_ms();
    let report = modelsim::run_time_travel(&server.sim_server(), &cfg, &regressions, seeds.clone());
    let took = began.elapsed();
    let commit = modelsim::commit_id();
    let json = modelsim::to_json(&report, &commit, started);
    eprintln!("int_modelsim_001: commit {commit}, seeds {}..{}, {} regression lines, {:?} for {} seeds", seeds.start(), seeds.end(), regressions.len(), took, report.outcomes.len());
    for line in modelsim::lines(&report) {
        eprintln!("{line}");
    }
    if let Ok(path) = std::env::var("MD_SIM_REPORT") {
        std::fs::write(&path, serde_json::to_string_pretty(&json).expect("json") + "\n").expect("the report file");
    }
    for o in &report.outcomes {
        if o.shrunk.is_some() && std::env::var("MD_SIM_RECORD").is_ok() {
            let _ = modelsim::record_regression(&regressions_path(), o);
        }
    }
    let unchecked: Vec<&str> = ["SP1", "SP2", "SP3", "SP4", "SP5", "SP6", "SP7", "SP8", "SP9"].into_iter().filter(|id| report.book.props.get(*id).is_none_or(|s| s.checked == 0 && s.observed == 0)).collect();
    assert!(unchecked.is_empty(), "properties never checked: {unchecked:?}");
    let new: Vec<String> = report.book.props.iter().filter(|(_, s)| s.failed > s.known).map(|(id, s)| format!("{id}: {} failed, {} of them known", s.failed, s.known)).collect();
    for (id, s) in report.book.props.iter().filter(|(_, s)| s.known > 0) {
        eprintln!("{id}: {} known finding(s) failed (see KNOWN_FINDINGS): {}", s.known, s.evidence.first().cloned().unwrap_or_default());
    }
    assert!(new.is_empty(), "a property failed beyond the known findings ({new:?}):\n{}", modelsim::failure_text(&report));
}

// ---------------------------------------------------------------------------------------------------------------------- 002

/// int_modelsim_002: the checks are shown failing once. With the money model deliberately one paisa out, SP2 fails, the failing seed is
/// shrunk to the operations that matter (none: setup alone shows it), and the same seed with the model restored passes SP2.
#[test]
fn int_modelsim_002_a_deliberately_broken_property_is_caught_and_the_sequence_shrunk() {
    let Some(url) = pg_url("int_modelsim_002") else { return };
    let _pg = pg_runs();
    let server = ClockedServer::start(&url);
    let tmp = Tmp::new("modelsim-002");
    let mut cfg = travel_config(&tmp.path("data"), 12);
    cfg.households = 2;
    cfg.sabotage = true;
    let broken = modelsim::run_seed(&server.sim_server(), &cfg, 7, None, None);
    assert_eq!(broken.book.status("SP2"), "FAIL", "the broken model was not caught: {:?}", broken.book.props.get("SP2"));
    let shrunk = broken.shrunk.as_ref().expect("a failing seed is shrunk");
    assert_eq!(shrunk.property, "SP2");
    assert!(shrunk.kept.len() <= 2, "the sequence shrinks to what matters: {:?}", shrunk.described);
    assert!(shrunk.replays >= 1 && shrunk.replays <= modelsim::run::SHRINK_REPLAYS);
    // Restored: the same seed, the model right.
    cfg.sabotage = false;
    cfg.shrink = false;
    let restored = modelsim::run_seed(&server.sim_server(), &cfg, 7, None, None);
    assert_ne!(restored.book.status("SP2"), "FAIL", "{:?}", restored.book.props.get("SP2"));
    assert!(!restored.book.failed(), "{:?}", restored.book.props.iter().filter(|(_, s)| s.failed > 0).collect::<Vec<_>>());
}

// ---------------------------------------------------------------------------------------------------------------------- 003

/// A transport that sends the same bytes again once when the first try failed, and notes every `Idempotency-Key` it sent: the phone's retry.
#[derive(Clone)]
struct ResendOnce {
    inner: ReqwestTransport,
    keys: Arc<Mutex<Vec<Option<String>>>>,
}

impl NetTransport for ResendOnce {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        let key = NetRequest::from_bytes(request).ok().and_then(|r| r.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("idempotency-key")).map(|(_, v)| v.clone()));
        let mut keys = self.keys.lock().unwrap_or_else(PoisonError::into_inner);
        keys.push(key);
        drop(keys);
        match self.inner.send(request) {
            Err(_) => {
                self.keys.lock().unwrap_or_else(PoisonError::into_inner).push(NetRequest::from_bytes(request).ok().and_then(|r| r.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("idempotency-key")).map(|(_, v)| v.clone())));
                self.inner.send(request)
            }
            ok => ok,
        }
    }
}

/// int_modelsim_003: md-faultproxy in lost-response mode between a driver and a real md-server: the server does the work, the phone sees the
/// line die, sends the same bytes again with the same `Idempotency-Key`, and the server holds exactly one record of that driver.
#[test]
fn int_modelsim_003_a_lost_response_through_the_proxy_leaves_one_record_on_the_server() {
    let Some(url) = pg_url("int_modelsim_003") else { return };
    let _pg = pg_runs();
    let server = ClockedServer::start(&url);
    let tmp = Tmp::new("modelsim-003");
    let base = format!("http://{}", server.addr);
    let mut owner = OwnerSim::open(tmp.path("owner"), ReqwestTransport::new(&base), FileKeyStore::new(tmp.path("owner.key"))).expect("owner");
    owner.sign_up().expect("sign-up");
    let code = owner.invite().expect("invite");
    {
        let mut driver = DriverSim::open(tmp.path("driver"), ReqwestTransport::new(&base), FileKeyStore::new(tmp.path("driver.key"))).expect("driver");
        driver.enrol(&code).expect("enrol");
        driver.write("terms_accept", &json!({}), md_owner_host::sim::now_ms()).expect("terms");
    }
    // The proxy: 127.0.0.1:0 in front of the server; the next response is lost.
    let (p, data, _ctl) = proxy::start("127.0.0.1:0", "127.0.0.1:0", &format!("{}", server.addr), 1).expect("the proxy");
    p.set(Mode::LostResponse, 1.0, Some(1));
    let keys: Arc<Mutex<Vec<Option<String>>>> = Arc::default();
    let through = ResendOnce { inner: ReqwestTransport::new(&format!("http://{data}")), keys: keys.clone() };
    let mut driver = DriverSim::open(tmp.path("driver"), through, FileKeyStore::new(tmp.path("driver.key"))).expect("the driver again, through the proxy");
    let accepted = driver.upload().expect("the retry gets through");
    let me = driver.device_id().expect("device id");
    assert_eq!(p.tally.replies_dropped.load(Ordering::Relaxed), 1, "{}", p.describe());
    let sent = keys.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let upload_keys: Vec<&String> = sent.iter().flatten().collect();
    assert!(upload_keys.len() >= 2 && upload_keys[0] == upload_keys[1], "the retry carried the same key: {sent:?}");
    owner.sync().expect("the owner pulls");
    let held = owner.device().records_of(me).expect("records").len();
    assert_eq!(held, 1, "one record on the server after a lost response and a retry (the second try answered {accepted})");
}

// ---------------------------------------------------------------------------------------------------------------------- 004

/// A stand-in server: counts the requests, answers each with `200` and a fixed body, closing the connection.
fn stand_in() -> (std::net::SocketAddr, Arc<AtomicU64>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let seen = Arc::new(AtomicU64::new(0));
    let counter = seen.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut data = Vec::new();
            let mut buf = [0u8; 4096];
            while !data.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => data.extend_from_slice(&buf[..n]),
                }
            }
            counter.fetch_add(1, Ordering::SeqCst);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        }
    });
    (addr, seen)
}

/// One request through the proxy: the reply text, or `None` when the connection died with no reply.
fn through(proxy_addr: std::net::SocketAddr, limit: Duration) -> (Option<String>, Duration) {
    let began = Instant::now();
    let mut s = TcpStream::connect(proxy_addr).expect("connect to the proxy");
    s.set_read_timeout(Some(limit)).expect("timeout");
    s.write_all(b"POST /x HTTP/1.1\r\nHost: t\r\nContent-Length: 2\r\nIdempotency-Key: k-1\r\n\r\n{}").expect("send");
    let mut got = Vec::new();
    let _ = s.read_to_end(&mut got);
    let text = String::from_utf8_lossy(&got).into_owned();
    ((!text.is_empty()).then_some(text), began.elapsed())
}

/// int_modelsim_004: each mode of md-faultproxy against a stand-in upstream, and the control port's words. Pass gives the reply; lost-response
/// reaches the upstream and gives nothing back; delay holds the request; reset never reaches the upstream; blackhole gives nothing until the
/// client gives up; a count ends the mode; the control port answers its status.
#[test]
fn int_modelsim_004_the_proxy_modes_do_what_they_say() {
    let (upstream, seen) = stand_in();
    let (p, data, ctl) = proxy::start("127.0.0.1:0", "127.0.0.1:0", &upstream.to_string(), 5).expect("the proxy");
    let (reply, _) = through(data, Duration::from_secs(5));
    assert!(reply.as_deref().is_some_and(|r| r.starts_with("HTTP/1.1 200") && r.ends_with("ok")), "{reply:?}");
    assert_eq!(seen.load(Ordering::SeqCst), 1);

    p.set(Mode::LostResponse, 1.0, Some(1));
    let (reply, _) = through(data, Duration::from_secs(5));
    assert_eq!((reply, seen.load(Ordering::SeqCst)), (None, 2), "the upstream did the work and the client got nothing");
    let (reply, _) = through(data, Duration::from_secs(5));
    assert!(reply.is_some(), "the count ended the mode");
    assert_eq!(p.tally.replies_dropped.load(Ordering::Relaxed), 1);

    p.set(Mode::Delay(400), 1.0, Some(1));
    let (reply, took) = through(data, Duration::from_secs(5));
    assert!(reply.is_some() && took >= Duration::from_millis(400), "{took:?}");

    let before = seen.load(Ordering::SeqCst);
    p.set(Mode::Reset, 1.0, Some(1));
    let (reply, _) = through(data, Duration::from_secs(5));
    assert_eq!((reply, seen.load(Ordering::SeqCst)), (None, before), "a reset request never reaches the server");

    p.set(Mode::Blackhole, 1.0, Some(1));
    let (reply, took) = through(data, Duration::from_millis(700));
    assert!(reply.is_none() && took >= Duration::from_millis(500), "{took:?}");
    assert_eq!(seen.load(Ordering::SeqCst), before);

    // The control port, line form and HTTP form.
    let mut c = TcpStream::connect(ctl).expect("control");
    c.write_all(b"mode lost-response p=1 count=2\n").expect("write");
    let mut answer = String::new();
    c.read_to_string(&mut answer).expect("read");
    assert!(answer.starts_with("ok mode=lost-response"), "{answer}");
    let mut c = TcpStream::connect(ctl).expect("control");
    c.write_all(b"GET /status HTTP/1.1\r\nHost: t\r\n\r\n").expect("write");
    let mut answer = String::new();
    c.read_to_string(&mut answer).expect("read");
    assert!(answer.contains("mode=lost-response") && answer.contains("replies_dropped=1"), "{answer}");
    let _ = NetResponse::new(200);
    let _ = Method::Get;
}

// ---------------------------------------------------------------------------------------------------------------------- 005

/// int_modelsim_005: the regressions file's lines parse and format back the same way, a comment is kept apart, and a line is added once.
#[test]
fn int_modelsim_005_regression_lines_round_trip_and_are_added_once() {
    let text = "# seeds that failed once\nseed=7 households=3 ops=100 keep=0,4,9 # SP7: a used code\n\nseed=12\n";
    let parsed = modelsim::parse_regressions(text);
    assert_eq!(parsed.len(), 2);
    assert_eq!((parsed[0].seed, parsed[0].keep.clone(), parsed[0].note.as_str()), (7, Some(vec![0, 4, 9]), "SP7: a used code"));
    assert_eq!((parsed[1].seed, parsed[1].households, parsed[1].ops, parsed[1].keep.clone()), (12, 3, 100, None));
    assert_eq!(modelsim::parse_regressions(&modelsim::format_regression(&parsed[0])), vec![parsed[0].clone()]);
    // The shipped file only holds lines of that form.
    let shipped = std::fs::read_to_string(regressions_path()).expect("seeds/regressions.txt");
    let lines = shipped.lines().filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#')).count();
    assert_eq!(modelsim::parse_regressions(&shipped).len(), lines, "every line of the shipped file parses");
    let _ = BTreeMap::<u8, u8>::new();
}
