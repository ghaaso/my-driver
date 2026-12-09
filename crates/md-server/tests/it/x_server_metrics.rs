//! Tests of `md-x-server-metrics` (ADR-004 SRV-20): golden-signal metrics, the separate metrics listener, JSON request logs, the
//! black-box probe, and the two `ops/` fixes (no password on a command line; the dump's row counts in the dump's snapshot).
//! The PostgreSQL tests (`MD_PG_URL`, run with `-- --include-ignored`) work only in throwaway databases of the D2 container
//! `md-driver-pg`, created and dropped through the `Pg` helper of `x_ops_scripts`.

use std::{
    collections::HashMap,
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::Path,
    sync::{Arc, Mutex, OnceLock, PoisonError},
    time::Duration,
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
    routing::{get, post},
};
use md_server::{
    edge::{EdgeConfig, edge_stack_with},
    metrics::{Metrics, metrics_router},
    routes::app::ServerConfig,
};
use tower::ServiceExt;

use crate::{
    server_api::server,
    x_ops_scripts::{Dir, Pg, drill_lock, ops, run, seed, text},
};

const HH1: &str = "00000000-0000-0000-0000-0000000000a1";
const HH2: &str = "00000000-0000-0000-0000-0000000000a2";

/// The real `/v1` router inside the edge stack, recording into `metrics`.
fn app(metrics: &Arc<Metrics>) -> Router {
    edge_stack_with(server().0, &EdgeConfig::default(), metrics)
}

async fn send(app: &Router, method: Method, uri: &str, headers: &[(&str, &str)], body: &str) -> (StatusCode, String) {
    let mut req = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let res = app.clone().oneshot(req.body(Body::from(body.to_owned())).expect("request")).await.expect("response");
    let status = res.status();
    (status, String::from_utf8_lossy(&to_bytes(res.into_body(), usize::MAX).await.expect("body")).into_owned())
}

/// server_metrics_inv_001: after a few requests `/metrics` shows the count per route template and status class and the latency histogram.
#[tokio::test]
async fn server_metrics_inv_001() {
    // a pool that never connects: only its saturation figures are read
    let pool = md_store_pg::pool::connect("postgres://md@127.0.0.1:1/md", 4).expect("lazy pool");
    let metrics = Arc::new(Metrics::new().with_pool(pool));
    let app = app(&metrics);
    for _ in 0..3 {
        assert_eq!(send(&app, Method::GET, "/v1/min-version", &[], "").await.0, StatusCode::OK);
    }
    for hh in [HH1, HH2] {
        let uri = format!("/v1/households/{hh}/records");
        assert_eq!(send(&app, Method::GET, &uri, &[], "").await.0, StatusCode::UNAUTHORIZED);
    }
    assert!(send(&app, Method::GET, "/nothing/here", &[], "").await.0.is_client_error());

    let (status, body) = send(&metrics_router(metrics.clone()), Method::GET, "/metrics", &[], "").await;
    assert_eq!(status, StatusCode::OK);
    for want in [
        r#"md_http_requests_total{route="/v1/min-version",class="2xx"} 3"#,
        r#"md_http_requests_total{route="/v1/households/{household_id}/records",class="4xx"} 2"#,
        r#"md_http_requests_total{route="unmatched",class="4xx"} 1"#,
        r#"md_http_request_duration_seconds_bucket{route="/v1/min-version",le="+Inf"} 3"#,
        r#"md_http_request_duration_seconds_count{route="/v1/min-version"} 3"#,
        "md_http_request_duration_seconds_sum{route=\"/v1/min-version\"} ",
        "md_http_requests_in_flight 0",
        "md_http_requests_shed_total 0",
        "md_db_pool_max_size 4",
        "md_db_pool_waiting 0",
    ] {
        assert!(body.contains(want), "missing `{want}` in:\n{body}");
    }
    // route templates only: no household id and no raw path in any label
    assert!(!body.contains(HH1) && !body.contains(HH2) && !body.contains("nothing"), "raw path in labels:\n{body}");
    // the buckets are cumulative and end at the count
    let le: Vec<u64> = body
        .lines()
        .filter(|l| l.starts_with("md_http_request_duration_seconds_bucket{route=\"/v1/min-version\""))
        .map(|l| l.rsplit(' ').next().and_then(|n| n.parse().ok()).expect("bucket count"))
        .collect();
    assert_eq!(le.len(), 12);
    assert!(le.windows(2).all(|w| w[0] <= w[1]) && le.last() == Some(&3));
    // every md_ metric the alert rules use is one the server exposes
    let rules = fs::read_to_string(ops("monitoring/alerts.yml")).expect("alerts.yml");
    for name in rules.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|t| t.starts_with("md_") && *t != "md_drill") {
        let base = name.trim_end_matches("_bucket");
        assert!(body.contains(&format!("\n{base}")) || body.contains(&format!("# TYPE {base} ")), "alert rule uses unknown metric {name}");
    }
}

fn key_file(dir: &Dir, name: &str, byte: &str) -> String {
    let p = dir.0.join(name);
    fs::write(&p, byte.repeat(32)).expect("key file");
    p.to_str().expect("utf-8 path").to_owned()
}

/// server_metrics_inv_002: `/metrics` is not served on the public listener.
#[tokio::test]
async fn server_metrics_inv_002() {
    let metrics = Arc::new(Metrics::new());
    let public = app(&metrics);
    let (status, body) = send(&public, Method::GET, "/metrics", &[], "").await;
    assert!(status.is_client_error() && !body.contains("md_http_requests_total"), "the public router answered {status}");
    let separate = metrics_router(metrics.clone());
    assert_eq!(send(&separate, Method::GET, "/metrics", &[], "").await.0, StatusCode::OK);
    // the metrics listener serves nothing else
    assert_eq!(send(&separate, Method::GET, "/v1/min-version", &[], "").await.0, StatusCode::NOT_FOUND);

    // configuration: loopback by default, settable, and never the public address
    let dir = Dir::new("metrics-cfg");
    let mut vars: HashMap<&str, String> = HashMap::from([
        ("MD_DATABASE_URL", "postgres://md@localhost/md".to_owned()),
        ("MD_SIGNING_KEY_FILE", key_file(&dir, "sign", "11")),
        ("MD_ARCHIVE_URL", "http://127.0.0.1:9".to_owned()),
        ("MD_ARCHIVE_KEY_FILE", key_file(&dir, "arch", "22")),
        ("MD_LISTEN_ADDR", "0.0.0.0:8080".to_owned()),
    ]);
    let load = |v: &HashMap<&str, String>| ServerConfig::from_lookup(&|k| v.get(k).cloned());
    let cfg = load(&vars).expect("config");
    assert!(cfg.metrics_listen.ip().is_loopback() && cfg.metrics_listen.port() == 9464, "default {}", cfg.metrics_listen);
    vars.insert("MD_METRICS_ADDR", "127.0.0.1:9999".to_owned());
    assert_eq!(load(&vars).expect("config").metrics_listen.port(), 9999);
    vars.insert("MD_METRICS_ADDR", "0.0.0.0:8080".to_owned());
    assert!(load(&vars).expect_err("same as the public address").to_string().contains("MD_METRICS_ADDR"));
    vars.insert("MD_METRICS_ADDR", "not an address".to_owned());
    assert!(load(&vars).expect_err("invalid").to_string().contains("MD_METRICS_ADDR"));
}

#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Vec<u8>>>);

impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// server_metrics_inv_003: request log lines are JSON with route template, status and latency, and contain no Authorization value and no request body.
#[tokio::test]
async fn server_metrics_inv_003() {
    // One global subscriber for the test binary: a per-thread one misses call sites that another test thread hit first.
    static SINK: OnceLock<Sink> = OnceLock::new();
    let sink = SINK.get_or_init(|| {
        let sink = Sink::default();
        let writer = sink.clone();
        tracing_subscriber::fmt().json().with_writer(move || writer.clone()).init();
        sink
    });
    let metrics = Arc::new(Metrics::new());
    // A route of its own, so lines of tests running at the same time do not mix with these.
    let probe_app = edge_stack_with(Router::new().route("/v1/log-probe/{item}", post(|| async { "ok" })), &EdgeConfig::default(), &metrics);
    let hdrs = [("authorization", "Bearer SECRET-TOKEN-123"), ("content-type", "application/json")];
    let (status, _) = send(&probe_app, Method::POST, &format!("/v1/log-probe/{HH1}"), &hdrs, r#"{"k":"SECRET-BODY-456"}"#).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(&probe_app, Method::GET, &format!("/v1/log-probe/{HH2}"), &hdrs, "").await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);

    let logged = String::from_utf8(sink.0.lock().unwrap_or_else(PoisonError::into_inner).clone()).expect("utf-8 log");
    let lines: Vec<serde_json::Value> = logged.lines().map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("not JSON ({e}): {l}"))).collect();
    let mine: Vec<&serde_json::Value> = lines.iter().filter(|l| l["target"] == "md_server::request" && l["fields"]["route"] == "/v1/log-probe/{item}").collect();
    assert_eq!(mine.len(), 2, "one line per request:\n{logged}");
    let first = &mine[0]["fields"];
    assert_eq!((first["status"].as_u64(), first["method"].as_str()), (Some(200), Some("POST")));
    assert!(first["latency_us"].is_u64());
    assert_eq!(mine[1]["fields"]["status"], 405);
    for secret in ["SECRET-TOKEN-123", "SECRET-BODY-456", "Bearer", HH1, HH2] {
        assert!(!logged.contains(secret), "log holds `{secret}`:\n{logged}");
    }
}

fn probe(vars: &[(&str, &str)]) -> std::process::Output {
    run("monitoring/probe.sh", vars)
}

async fn serve_on_loopback(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move { axum::serve(listener, app).await });
    format!("http://{addr}")
}

/// server_metrics_inv_004: the probe script exits 0 against a running server and non-zero when the server is down (or slow, or not answering 200).
#[tokio::test]
async fn server_metrics_inv_004() {
    let metrics = Arc::new(Metrics::new());
    let up = serve_on_loopback(app(&metrics)).await;
    let o = tokio::task::spawn_blocking(move || probe(&[("MD_PROBE_BASE_URL", &up)])).await.expect("join");
    assert!(o.status.success(), "probe against a running server: {}", text(&o.stderr));

    // down: a port nothing listens on
    let closed = {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
        format!("http://{}", l.local_addr().expect("addr"))
    };
    let o = tokio::task::spawn_blocking(move || probe(&[("MD_PROBE_BASE_URL", &closed)])).await.expect("join");
    assert_eq!(o.status.code(), Some(2), "{}", text(&o.stderr));

    // slow: answers 200 after 1.5 s against a limit of 1 s
    let slow = serve_on_loopback(Router::new().route(
        "/v1/min-version",
        get(|| async {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            "{}"
        }),
    ))
    .await;
    let o = tokio::task::spawn_blocking(move || probe(&[("MD_PROBE_BASE_URL", &slow), ("MD_PROBE_MAX_SECONDS", "1")])).await.expect("join");
    assert_eq!(o.status.code(), Some(4), "{}", text(&o.stderr));

    // not 200
    let not_found = serve_on_loopback(Router::new()).await;
    let o = tokio::task::spawn_blocking(move || probe(&[("MD_PROBE_BASE_URL", &not_found)])).await.expect("join");
    assert_eq!(o.status.code(), Some(3), "{}", text(&o.stderr));

    // configuration: the missing variable is named
    let o = probe(&[]);
    assert_eq!(o.status.code(), Some(64));
    assert!(text(&o.stderr).contains("MD_PROBE_BASE_URL"));
}

/// Every script that takes a database URL refuses a URL that carries a password, naming the rule, and never echoes the password.
fn refuses_password_urls() {
    type Row = (&'static str, &'static str, Vec<(&'static str, &'static str)>);
    let url_vars: [Row; 5] = [
        ("backup/nightly-dump.sh", "MD_DUMP_URL", vec![("MD_BACKUP_DIR", "x")]),
        ("backup/base-backup.sh", "MD_BASEBACKUP_URL", vec![("MD_BACKUP_DIR", "x")]),
        ("restore/restore.sh", "MD_RESTORE_ADMIN_URL", vec![("MD_RESTORE_DB", "x"), ("MD_DUMP_FILE", "x")]),
        ("restore/weekly-drill.sh", "MD_RESTORE_ADMIN_URL", vec![("MD_BACKUP_DIR", "x"), ("MD_HEARTBEAT_FILE", "x")]),
        (
            "host/rebuild.sh",
            "MD_HOST_ADMIN_URL",
            vec![("MD_DB_NAME", "x"), ("MD_OWNER_ROLE", "x"), ("MD_OWNER_PASSWORD_FILE", "x"), ("MD_SERVER_BINARY", "x"), ("MD_ENV_FILE", "x"), ("MD_STORAGE_TARGET", "x")],
        ),
    ];
    for (script, var, others) in url_vars {
        for bad in ["postgres://u:s3cretpw@db.internal/md", "postgresql://u:s3cretpw@[::1]:5432/md", "postgres://u@db.internal/md?sslmode=require&password=s3cretpw"] {
            let mut vars = others.clone();
            vars.push((var, bad));
            let o = run(script, &vars);
            let err = text(&o.stderr);
            assert_eq!(o.status.code(), Some(64), "{script} with {bad}: {err}");
            assert!(err.contains(var) && err.contains("PGPASSFILE"), "{script} must name the rule: {err}");
            assert!(!err.contains("s3cretpw") && !text(&o.stdout).contains("s3cretpw"), "{script} echoed the password");
        }
    }
}

/// Without a database: the refusal half of server_metrics_inv_005.
#[test]
fn server_metrics_inv_005_refusal() {
    refuses_password_urls();
}

fn wrapper(dir: &Dir, name: &str, body: &str) -> String {
    let p = dir.0.join(name);
    fs::write(&p, format!("#!/bin/sh\n{body}\n")).expect("wrapper");
    fs::set_permissions(&p, fs::Permissions::from_mode(0o700)).expect("chmod");
    p.to_str().expect("utf-8 path").to_owned()
}

/// server_metrics_inv_005: a backup script given a URL that contains a password refuses and names the rule, and with a PGPASSFILE it runs and no process argument list holds the password.
#[test]
#[ignore = "needs MD_PG_URL (the D2 container md-driver-pg)"]
fn server_metrics_inv_005() {
    refuses_password_urls();
    let mut pg = Pg::new();
    let (src, url) = seed(&mut pg, "nopw");
    assert!(!url.contains("@") || !url.contains("://postgres:"), "the URL under test carries no password");
    let password = fs::read_to_string(&pg.passfile).expect("passfile").trim().rsplit(':').next().expect("password").to_owned();
    assert!(password.len() >= 4);
    let tools = Dir::new("inv005-tools");
    let log = tools.0.join("argv.log");
    let log_s = log.to_str().expect("path");
    // each tool the scripts call records its argument list (what `ps` would show), then runs the real one
    let psql = wrapper(&tools, "psql", &format!("printf '%s\\n' \"$@\" >> '{log_s}'\nexec '{}' \"$@\"", pg.tool("MD_PSQL")));
    let pg_dump = wrapper(&tools, "pg_dump", &format!("printf '%s\\n' \"$@\" >> '{log_s}'\nexec '{}' \"$@\"", pg.tool("MD_PG_DUMP")));
    let out = Dir::new("inv005-out");
    let o = run("backup/nightly-dump.sh", &pg.vars(&[("MD_DUMP_URL", &url), ("MD_BACKUP_DIR", out.s()), ("MD_PSQL", &psql), ("MD_PG_DUMP", &pg_dump)]));
    assert!(o.status.success(), "dump with a password file failed: {}", text(&o.stderr));
    let argv = fs::read_to_string(&log).expect("argv log");
    assert!(argv.contains("--snapshot=") && argv.contains(&url), "the wrappers were not used:\n{argv}");
    assert!(!argv.contains(&password), "a process argument holds the password");
    // restore into a new database, again through the password file only
    let dump = text(&o.stdout).trim().to_owned();
    let db = format!("{src}_back");
    pg.made.push(db.clone());
    let o = run("restore/restore.sh", &pg.vars(&[("MD_RESTORE_ADMIN_URL", &pg.admin.clone()), ("MD_RESTORE_DB", &db), ("MD_DUMP_FILE", &dump), ("MD_PSQL", &psql)]));
    assert!(o.status.success(), "restore with a password file failed: {}", text(&o.stderr));
    assert!(!fs::read_to_string(&log).expect("argv log").contains(&password));
    assert!(Path::new(&dump).is_file());
}

/// server_metrics_inv_006: rows written after the dump's snapshot do not change its row-count sidecar, and the weekly drill passes on that dump.
#[test]
#[ignore = "needs MD_PG_URL (the D2 container md-driver-pg)"]
fn server_metrics_inv_006() {
    let mut pg = Pg::new();
    let (src, url) = seed(&mut pg, "snap");
    let tools = Dir::new("inv006-tools");
    // the dump tool first writes a row to the source, which happens after the snapshot was exported
    let pg_dump = wrapper(
        &tools,
        "pg_dump",
        &format!("'{}' -X -c \"INSERT INTO ops_a VALUES (100000, 'written during the dump')\" '{url}' >/dev/null || exit 99\nexec '{}' \"$@\"", pg.tool("MD_PSQL"), pg.tool("MD_PG_DUMP")),
    );
    let out = Dir::new("inv006-out");
    let o = run("backup/nightly-dump.sh", &pg.vars(&[("MD_DUMP_URL", &url), ("MD_BACKUP_DIR", out.s()), ("MD_PG_DUMP", &pg_dump)]));
    assert!(o.status.success(), "dump failed: {}", text(&o.stderr));
    let dump = text(&o.stdout).trim().to_owned();
    assert_eq!(pg.sql(&url, "SELECT count(*) FROM ops_a"), "38", "the write must have happened");
    let sidecar = fs::read_to_string(format!("{dump}.counts")).expect("sidecar");
    assert!(sidecar.contains("public.ops_a|37\n") && sidecar.contains("public.ops_b|5\n"), "sidecar:\n{sidecar}");
    // the drill restores that dump and agrees with the sidecar
    let hb = out.0.join("heartbeat");
    let _drills = drill_lock(); // another test's drill must not create or drop an md_drill_ database between the two counts
    let before = pg.sql(&pg.admin.clone(), "SELECT count(*) FROM pg_database WHERE datname LIKE 'md\\_drill\\_%'");
    let o = run("restore/weekly-drill.sh", &pg.vars(&[("MD_BACKUP_DIR", out.s()), ("MD_RESTORE_ADMIN_URL", &pg.admin.clone()), ("MD_HEARTBEAT_FILE", hb.to_str().expect("path"))]));
    assert!(o.status.success(), "drill failed: {}", text(&o.stderr));
    assert!(hb.is_file());
    assert_eq!(pg.sql(&pg.admin.clone(), "SELECT count(*) FROM pg_database WHERE datname LIKE 'md\\_drill\\_%'"), before);
    assert_eq!(pg.counts(&src), "ops_a=38,ops_b=5");
}
