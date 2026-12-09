//! Owner unit: md-x-int-host. The md-loadsim and md-driver-sim tests (INTEGRATION-PLAN section 11).
//!
//! The runs against a real md-server are `int_host_003` and `int_host_005` (PostgreSQL). These tests need no database: the observing
//! transport and the restart window, the refusals of an unenrolled phone, the run against a server that is not there (every line a
//! FAIL, exit non-zero), the scenario files, and the exit statuses of the three binaries.

use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::Request;
use axum::response::Response;
use md_client::Scenario;
use md_client::envelope::{Method, NetRequest, NetResponse};
use md_core::ports::NetTransport;
use md_owner_host::loadsim::{self, Config, Metrics, ObservedTransport};
use md_owner_host::sim::SimError;
use md_owner_host::{DriverSim, FileKeyStore, OwnerSim, PlayOptions, ReqwestTransport};
use serde_json::{Value, json};

use crate::int_host::{Served, Tmp};

fn status_of(bytes: &[u8]) -> u16 {
    NetResponse::from_bytes(bytes).expect("a K8 response").status
}

/// A server that answers 503 to the first `failures` requests and 200 afterwards, and notes each request's `Idempotency-Key`.
fn flaky(failures: usize) -> (Served, Arc<Mutex<Vec<Option<String>>>>) {
    let seen: Arc<Mutex<Vec<Option<String>>>> = Arc::default();
    let log = seen.clone();
    let served = Served::start(move || async move {
        let handler = move |req: Request<Body>| {
            let log = log.clone();
            async move {
                let key = req.headers().get("idempotency-key").and_then(|v| v.to_str().ok()).map(str::to_owned);
                let n = {
                    let mut l = log.lock().unwrap_or_else(PoisonError::into_inner);
                    l.push(key);
                    l.len()
                };
                let status = if n <= failures { 503 } else { 200 };
                Response::builder().status(status).body(Body::from("{}")).expect("response")
            }
        };
        (Router::new().fallback(handler), Box::new(()) as Box<dyn std::any::Any + Send>)
    });
    (served, seen)
}

fn post(path: &str, key: &str) -> Vec<u8> {
    let mut request = NetRequest::new(Method::Post, path).with_body(b"{}");
    request.headers.insert("Idempotency-Key".to_owned(), key.to_owned());
    request.to_bytes().expect("request bytes")
}

/// int_loadsim_001: inside the restart window a request that failed (503, or no answer) is sent again with the same bytes, so with
/// the same `Idempotency-Key`, until it is answered; outside the window a failure is returned as it is (one attempt), and the
/// window's arithmetic holds.
#[test]
fn int_loadsim_001_a_failed_request_is_sent_again_with_the_same_key_inside_the_restart_window() {
    // Inside the window: two 503 and then 200, three attempts, one key.
    let (server, seen) = flaky(2);
    let metrics = Metrics::new();
    metrics.open_window();
    let transport = ObservedTransport::new(ReqwestTransport::new(&server.url()), metrics.clone(), "t");
    let answer = transport.send(&post("/v1/x", "dev-9-1")).expect("an answer in the end");
    assert_eq!(status_of(&answer), 200);
    assert_eq!(*seen.lock().unwrap_or_else(PoisonError::into_inner), vec![Some("dev-9-1".to_owned()); 3], "the same key every time");
    let records = metrics.records();
    assert_eq!(records.iter().map(|r| (r.attempt, r.status)).collect::<Vec<_>>(), [(1, Some(503)), (2, Some(503)), (3, Some(200))]);
    assert!(records.iter().all(|r| r.idem.as_deref() == Some("dev-9-1") && r.method == "POST" && r.path == "/v1/x"));
    drop(server);

    // The window is over for a request that starts well after the server is back; a failure is then final.
    let (server, seen) = flaky(1);
    let metrics = Metrics::new();
    let transport = ObservedTransport::new(ReqwestTransport::new(&server.url()), metrics.clone(), "t");
    assert_eq!(status_of(&transport.send(&post("/v1/x", "dev-9-2")).expect("answer")), 503, "no window, no resend");
    assert_eq!(seen.lock().unwrap_or_else(PoisonError::into_inner).len(), 1);
    assert_eq!(metrics.records().len(), 1);
    drop(server);

    // A GET has no key and is resent the same way; no server at all in the window ends after the retry budget is spent or the
    // window closes: close it at once and the first failure is final.
    let dead = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        l.local_addr().expect("addr")
    };
    let metrics = Metrics::new();
    metrics.open_window();
    let transport = ObservedTransport::new(ReqwestTransport::new(&format!("http://{dead}")), metrics.clone(), "t");
    let closer = {
        let m = metrics.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(600));
            m.close_window();
        })
    };
    let began = Instant::now();
    let get = NetRequest::new(Method::Get, "/v1/min-version").to_bytes().expect("bytes");
    assert!(transport.send(&get).is_err(), "nobody answers");
    closer.join().expect("closer");
    assert!(metrics.records().len() > 1, "it was tried more than once while the window was open");
    assert!(began.elapsed() < Duration::from_secs(30), "and it stopped soon after the window closed");

    // The window arithmetic.
    let m = Metrics::new();
    assert!(!m.in_window(0, 10), "no window yet");
    assert!(!m.in_retry_zone());
    m.open_window();
    assert!(m.in_retry_zone());
    let opened = m.elapsed_ms();
    m.close_window();
    assert!(m.in_window(opened, 5), "a request in the window");
    assert!(m.in_window(opened.saturating_sub(1_500), 5), "a request that began just before it");
    assert!(!m.in_window(opened + 60_000, 5), "a request long after it");
    assert!(!m.in_window(opened.saturating_sub(60_000), 5), "a request long before it");
}

fn dead_server() -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    format!("http://{}", l.local_addr().expect("addr"))
}

/// int_loadsim_002: a run against a server that is not there does not hang, panic or pass: it returns a report with the five property
/// lines, FAIL where there is nothing to show, errors that say what was refused, and an exit status that is not 0.
#[test]
fn int_loadsim_002_a_run_against_a_dead_server_fails_every_line_that_has_nothing_to_show() {
    let tmp = Tmp::new("loadsim-002");
    let mut config = Config::new(&dead_server(), tmp.path("sim"));
    config.households = 2;
    config.minutes = 0.03;
    let began = Instant::now();
    let report = loadsim::run(config).expect("a report, not an error");
    assert!(began.elapsed() < Duration::from_secs(60), "{:?}", began.elapsed());
    let json = report.to_json();
    let ids: Vec<&str> = json["properties"].as_array().expect("properties").iter().filter_map(|p| p["id"].as_str()).collect();
    assert_eq!(ids, ["isolation", "money", "convergence", "liveness", "restart"]);
    assert_eq!(json["pass"], false);
    assert_ne!(report.exit_code(), 0);
    let isolation = &json["properties"][0];
    assert_eq!(isolation["result"], "FAIL", "no household enrolled, so nothing was probed and that is not a pass: {isolation}");
    assert!(!json["errors"].as_array().expect("errors").is_empty(), "{json}");
    assert!(report.text_lines().iter().all(|l| l.contains(" PASS ") || l.contains(" FAIL ")), "every line is `<id> PASS|FAIL <evidence>`");
}

/// int_loadsim_003: arguments that make no sense are usage errors before anything starts, in the library and in the binaries (exit 2);
/// a FAIL makes `md-loadsim` exit 1 with the five lines on its output and a JSON report written.
#[test]
fn int_loadsim_003_usage_errors_exit_2_and_a_failing_run_exits_1_with_a_report() {
    let tmp = Tmp::new("loadsim-003");
    for (households, minutes, restart_at) in [(0usize, 1.0f64, None), (1, f64::NAN, None), (1, -1.0, None), (1, 1.0, Some(-2.0))] {
        let mut config = Config::new("http://127.0.0.1:1", tmp.path("sim"));
        (config.households, config.minutes, config.restart_at) = (households, minutes, restart_at);
        assert!(matches!(loadsim::run(config), Err(SimError::Usage(_))), "{households} {minutes} {restart_at:?}");
    }
    let mut config = Config::new("http://127.0.0.1:1", tmp.path("sim"));
    config.ordinary_day = r#"{"steps":[{"write":"no_such_writer"}]}"#.to_owned();
    assert!(loadsim::run(config).is_err(), "a scenario with an unknown writer is refused before the run");

    let loadsim_bin = env!("CARGO_BIN_EXE_md-loadsim");
    let code = |args: &[&str]| Command::new(loadsim_bin).args(args).output().expect("md-loadsim runs").status.code();
    assert_eq!(code(&[]), Some(2));
    assert_eq!(code(&["--server"]), Some(2));
    assert_eq!(code(&["--server", "http://127.0.0.1:1", "--nope"]), Some(2));
    assert_eq!(code(&["--server", "http://127.0.0.1:1", "--households", "0"]), Some(2));
    assert_eq!(code(&["--server", "http://127.0.0.1:1", "--minutes", "soon"]), Some(2));
    assert_eq!(code(&["--server", "http://127.0.0.1:1", "--check", "everything"]), Some(2));
    assert_eq!(code(&["--server", "http://127.0.0.1:1", "extra"]), Some(2));

    // A run that fails: exit 1, the five lines on stdout, the report on disk.
    let report_path = tmp.path("report.json");
    let output = Command::new(loadsim_bin)
        .args(["--server", &dead_server(), "--households", "1", "--minutes", "0.02", "--report"])
        .arg(&report_path)
        .arg("--data-dir")
        .arg(tmp.path("bin-sim"))
        .output()
        .expect("md-loadsim runs");
    assert_eq!(output.status.code(), Some(1), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for id in ["isolation", "money", "convergence", "liveness", "restart"] {
        assert!(stdout.lines().any(|l| l.starts_with(&format!("{id} PASS")) || l.starts_with(&format!("{id} FAIL"))), "{id} in {stdout}");
    }
    let report: Value = serde_json::from_slice(&std::fs::read(&report_path).expect("the report was written")).expect("JSON");
    assert_eq!(report["pass"], false);
    assert_eq!(report["properties"].as_array().map(Vec::len), Some(5));
}

/// int_loadsim_004: the three binaries' exit statuses (K4): 2 for usage (also an unknown writer or a malformed time in a scenario),
/// 1 for a refusal (a phone that is not enrolled), `md-owner-host` prints its usage and exits 2; and the scenario files of the
/// repository parse (the day and the flag day of the other units, and the tick of this one).
#[test]
fn int_loadsim_004_binaries_exit_codes_and_the_scenario_files() {
    let tmp = Tmp::new("loadsim-004");
    assert_eq!(Command::new(env!("CARGO_BIN_EXE_md-owner-host")).output().expect("runs").status.code(), Some(2));
    let sim = env!("CARGO_BIN_EXE_md-driver-sim");
    let code = |args: &[&str]| Command::new(sim).args(args).output().expect("md-driver-sim runs").status.code();
    let data = tmp.path("driver");
    let data_arg = data.to_string_lossy().into_owned();
    assert_eq!(code(&[]), Some(2));
    assert_eq!(code(&["nonsense", "--data", &data_arg]), Some(2));
    assert_eq!(code(&["enrol", "--data", &data_arg, "--server", "http://127.0.0.1:1"]), Some(2), "no --invite");
    assert_eq!(code(&["show", "--data", &data_arg, "--server", "http://127.0.0.1:1", "everything"]), Some(2));
    let write = |name: &str, text: &str| {
        let path = tmp.path(name);
        std::fs::write(&path, text).expect("write");
        path.to_string_lossy().into_owned()
    };
    let unknown = write("unknown.json", r#"{"steps":[{"write":"no_such_writer"}]}"#);
    let bad_time = write("time.json", r#"{"steps":[{"write":"terms_accept","at":"5 minutes"}]}"#);
    let fine = write("fine.json", r#"{"steps":[{"write":"terms_accept","at":"+1s"},{"upload":true}]}"#);
    for file in [&unknown, &bad_time] {
        assert_eq!(code(&["play", "--data", &data_arg, "--server", "http://127.0.0.1:1", file]), Some(2), "{file}");
    }
    assert_eq!(code(&["play", "--data", &data_arg, "--server", "http://127.0.0.1:1", "--max-wait-ms", "soon", &fine]), Some(2));
    assert_eq!(code(&["play", "--data", &data_arg, "--server", "http://127.0.0.1:1", &write("missing-dir.json", "{}")]), Some(2), "no steps key");
    assert_eq!(code(&["play", "--data", &data_arg, "--server", "http://127.0.0.1:1", &fine]), Some(1), "a good scenario on a phone that is not enrolled is refused");
    assert_eq!(code(&["enrol", "--data", &data_arg, "--server", "http://127.0.0.1:1", "--invite", "not-a-code"]), Some(1));
    assert_eq!(code(&["show", "--data", &data_arg, "--server", "http://127.0.0.1:1", "pay-book"]), Some(1), "not enrolled");

    // The scenario files in the repository.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ops/vm-test/scenarios");
    for name in ["ordinary-day.json", "flag-day.json", "loadsim-tick.json"] {
        let text = std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let scenario = Scenario::parse(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(!scenario.steps.is_empty(), "{name}");
    }
    let config = Config::new("http://127.0.0.1:1", tmp.path("sim"));
    for text in [&config.ordinary_day, &config.flag_day, &config.tick] {
        assert!(Scenario::parse(text).is_ok(), "the scenarios built into md-loadsim parse");
    }
}

/// int_loadsim_005: phones that are not enrolled refuse and never panic: the owner's sync, its commands and its views, the driver's
/// writers and uploads; the views answer nothing until the replica is built.
#[test]
fn int_loadsim_005_phones_that_are_not_enrolled_refuse_instead_of_panicking() {
    let tmp = Tmp::new("loadsim-005");
    let server = dead_server();
    let mut owner = OwnerSim::open(tmp.path("owner"), ReqwestTransport::new(&server), FileKeyStore::new(tmp.path("owner.key"))).expect("owner");
    assert!(owner.household().is_none());
    assert!(matches!(owner.sync(), Err(SimError::Refused(_))));
    assert!(owner.query("home", &json!({})).is_none(), "home answers nothing until the replica is built");
    assert!(owner.query("day", &json!({})).is_none());
    assert_eq!(owner.handle(&json!({"cmd": "confirm_deduction", "flagId": "f-0", "amount": 5})).expect("an answer")["error"], "not_built");
    assert!(matches!(owner.handle(&json!({"nothing": 1})), Err(SimError::Usage(_))));
    // The server is not there: sign-up is the network's failure, which the caller may try again.
    assert!(owner.sign_up().is_err_and(|e| e.is_unavailable()));
    assert!(owner.invite().is_err());

    let mut driver = DriverSim::open(tmp.path("driver"), ReqwestTransport::new(&server), FileKeyStore::new(tmp.path("driver.key"))).expect("driver");
    assert!(driver.household().is_none());
    assert!(matches!(driver.upload(), Err(SimError::Client(_))));
    let scenario = Scenario::parse(r#"{"steps":[{"write":"terms_accept"}]}"#).expect("parses");
    assert!(matches!(driver.play(&scenario, &PlayOptions::now()), Err(SimError::Refused(_))));
    assert!(driver.enrol("mdinv1.nothing").is_err());
    assert!(matches!(driver.show("everything"), Err(SimError::Usage(_))));
}
