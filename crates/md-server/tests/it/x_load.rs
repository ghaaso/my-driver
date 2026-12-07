//! Tests of `md-x-load`: the server load test (operations). Runs only with `MD_SLOW=1` and `MD_PG_URL` set (`-- --include-ignored`).
//! The server is built through `build_server` over the PostgreSQL test database, driven in process (no socket) by closed-loop
//! workers, each uploading one signed record per request along its own device chain. Goodput counts HTTP 200 uploads per second.

use std::{
    collections::HashMap,
    sync::OnceLock,
    time::{Duration, Instant},
};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode},
};
use md_records::{
    chain::{GENESIS, Hash},
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    tags::{Tag, TagOwner},
};
use md_server::routes::{
    PgDirectory,
    app::{ServerConfig, build_server},
};
use md_store_pg::{pool::connect, store::PgStore};
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::{codec, dto::UploadRequest};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use tower::ServiceExt;

/// Closed-loop workers at the planning load (1x); the steps run at these multiples of it.
const PLANNING_WORKERS: usize = 8;
const MULTIPLES: [usize; 9] = [1, 2, 3, 4, 5, 6, 8, 10, 12];
const STEP: Duration = Duration::from_secs(8);
/// Capacity model (ADR-004 D14): 20,000 active drivers give 333-667 requests per second at one upload per 30-60 s.
const UPLOAD_PERIOD_S: f64 = 45.0;
const UPLOADS_PER_DRIVER_MONTH: f64 = 8.0 * 3600.0 / UPLOAD_PERIOD_S * 30.0;
/// Labelled assumptions of the cost line, overridable from the environment; not measured here.
const HOST_CORES: f64 = 8.0;
const HOST_DISK_GB: f64 = 500.0;
const HOST_USD_MONTH: f64 = 80.0;

fn env_f64(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Why the load test may not run, from a lookup of the environment; `None` when both gates are open.
fn gate(lookup: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let mut missing = Vec::new();
    if lookup("MD_SLOW").as_deref() != Some("1") {
        missing.push("MD_SLOW=1");
    }
    if lookup("MD_PG_URL").is_none_or(|v| v.is_empty()) {
        missing.push("MD_PG_URL");
    }
    (!missing.is_empty()).then(|| format!("the load test needs {}", missing.join(" and ")))
}

fn random_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("os random");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn fresh() -> u128 {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("os random");
    u128::from_be_bytes(b) | (1 << 127)
}

fn key_file(tag: &str) -> String {
    let path = std::env::temp_dir().join(format!("md-load-{tag}-{}", random_hex(8)));
    std::fs::write(&path, random_hex(32)).expect("write key");
    path.to_string_lossy().into_owned()
}

/// Test-only signing key, random per worker (never stored).
fn random_key() -> SigningKey {
    loop {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).expect("os random");
        if let Ok(k) = SigningKey::from_slice(&seed) {
            return k;
        }
    }
}

struct Worker {
    household: HouseholdId,
    device: DeviceId,
    token: Vec<u8>,
    key: SigningKey,
    seq: u64,
    prev: Hash,
}

impl Worker {
    fn next_request(&mut self, n: u64) -> Request<Body> {
        self.seq += 1;
        let mut e = Envelope {
            id: RecordId::new(self.device, Seq::new(self.seq)),
            lamport: self.seq,
            prev_hash: self.prev,
            schema_version: 1,
            tag: Tag::new(TagOwner::Records, 0),
            household: self.household,
            author: AuthorId(1),
            key: KeyId(1),
            rule_version: 1,
            times: TimeFields {
                elapsed_realtime_ms: self.seq,
                boot_id: 1,
                wall: Timestamp::from_unix_millis(1_700_000_000_000 + i64::try_from(self.seq).expect("seq")),
                gnss: None,
                last_anchor: None,
            },
            place: None,
            tree_head_seen: None,
            payload: vec![0x81, 0x01],
            signature: Vec::new(),
        };
        let sig: Signature = self.key.sign(&e.signing_bytes().expect("bytes"));
        e.signature = sig.to_bytes().to_vec();
        self.prev = e.hash().expect("hash");
        let body = serde_json::to_string(&UploadRequest {
            device_id: codec::id_to_hex(self.device.as_u128()),
            first_seq: self.seq,
            records: vec![codec::record_to_wire(&e).expect("wire")],
            seen_head: None,
        })
        .expect("json");
        Request::builder()
            .method(Method::POST)
            .uri(format!("/v1/households/{}/records", codec::id_to_hex(self.household.as_u128())))
            .header("authorization", [b"Bearer ".as_slice(), &self.token].concat())
            .header("Idempotency-Key", format!("k-{}-{n}", self.seq))
            .body(Body::from(body))
            .expect("request")
    }
}

#[derive(Debug, Clone)]
struct Step {
    workers: usize,
    multiple: usize,
    ok: u64,
    shed: u64,
    other: u64,
    secs: f64,
    cpu_s: f64,
}

impl Step {
    fn goodput(&self) -> f64 {
        self.ok as f64 / self.secs
    }
}

struct Report {
    steps: Vec<Step>,
    bytes_per_upload: f64,
    text: String,
}

/// Process CPU seconds (user + system) from `ps`, in `[[dd-]hh:]mm:ss.ff`; `None` where `ps` does not give it.
fn cpu_seconds() -> Option<f64> {
    let out = std::process::Command::new("ps").args(["-o", "cputime=", "-p", &std::process::id().to_string()]).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let t = text.trim();
    let (days, rest) = t.split_once('-').map_or((0.0, t), |(d, r)| (d.parse().unwrap_or(0.0), r));
    Some(rest.split(':').try_fold(0.0, |acc, p| p.parse::<f64>().ok().map(|v| acc * 60.0 + v))? + days * 86_400.0)
}

async fn db_bytes(pool: &deadpool_postgres::Pool) -> f64 {
    let c = pool.get().await.expect("client");
    let size: i64 = c.query_one("SELECT pg_database_size(current_database())", &[]).await.expect("size").get(0);
    size as f64
}

async fn run_step(app: &Router, workers: Vec<Worker>, multiple: usize) -> (Step, Vec<Worker>) {
    let (n, start) = (workers.len(), Instant::now());
    let cpu0 = cpu_seconds();
    let deadline = start + STEP;
    let tasks: Vec<_> = workers
        .into_iter()
        .map(|mut w| {
            let app = app.clone();
            tokio::spawn(async move {
                let (mut ok, mut shed, mut other, mut i) = (0u64, 0u64, 0u64, 0u64);
                while Instant::now() < deadline {
                    i += 1;
                    let seq_before = (w.seq, w.prev);
                    let res = app.clone().oneshot(w.next_request(i)).await.expect("infallible router");
                    match res.status() {
                        StatusCode::OK => ok += 1,
                        StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE | StatusCode::REQUEST_TIMEOUT => {
                            shed += 1;
                            (w.seq, w.prev) = seq_before; // not stored: send the same seq again
                        }
                        _ => {
                            other += 1;
                            (w.seq, w.prev) = seq_before;
                        }
                    }
                }
                (w, ok, shed, other)
            })
        })
        .collect();
    let (mut back, mut step) = (Vec::new(), Step { workers: n, multiple, ok: 0, shed: 0, other: 0, secs: 0.0, cpu_s: 0.0 });
    for t in tasks {
        let (w, ok, shed, other) = t.await.expect("worker");
        (step.ok, step.shed, step.other) = (step.ok + ok, step.shed + shed, step.other + other);
        back.push(w);
    }
    step.secs = start.elapsed().as_secs_f64();
    step.cpu_s = cpu0.zip(cpu_seconds()).map_or(f64::NAN, |(a, b)| b - a);
    (step, back)
}

async fn run_load() -> Report {
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL");
    let vars: HashMap<&str, String> = HashMap::from([
        ("MD_DATABASE_URL", url.clone()),
        ("MD_SIGNING_KEY_FILE", key_file("sign")),
        ("MD_ARCHIVE_URL", "http://127.0.0.1:9".to_owned()),
        ("MD_ARCHIVE_KEY_FILE", key_file("arch")),
        ("MD_LISTEN_ADDR", "127.0.0.1:0".to_owned()),
    ]);
    let server = build_server(ServerConfig::from_lookup(&|k| vars.get(k).cloned()).expect("config")).await.expect("server");
    let store = PgStore::new(connect(&url, 4).expect("pool"));
    let dir = PgDirectory::new(store.clone());
    let max = PLANNING_WORKERS * MULTIPLES[MULTIPLES.len() - 1];
    let mut all = Vec::with_capacity(max);
    for _ in 0..max {
        let (household, device, key, token) = (HouseholdId::from_u128(fresh()), DeviceId::from_u128(fresh()), random_key(), random_hex(32).into_bytes());
        store.enrol_device(household, device, "owner", &key.verifying_key().to_sec1_bytes()).await.expect("enrol");
        dir.issue_token(household, device, &token).await.expect("token");
        all.push(Worker { household, device, token, key, seq: 0, prev: GENESIS });
    }
    let bytes0 = db_bytes(&server.pool).await;
    let mut steps = Vec::new();
    for m in MULTIPLES {
        let n = PLANNING_WORKERS * m;
        let rest = all.split_off(n);
        let (step, back) = run_step(&server.app, all, m).await;
        all = back;
        all.extend(rest);
        steps.push(step);
    }
    let uploads: u64 = steps.iter().map(|s| s.ok).sum();
    let bytes_per_upload = (db_bytes(&server.pool).await - bytes0) / uploads.max(1) as f64;
    server.stop_jobs();
    let text = render(&steps, bytes_per_upload);
    Report { steps, bytes_per_upload, text }
}

/// Planning-load multiples 2 to 10 as steps of the run.
fn band(steps: &[Step]) -> Vec<&Step> {
    steps.iter().filter(|s| (2..=10).contains(&s.multiple)).collect()
}

fn render(steps: &[Step], bytes_per_upload: f64) -> String {
    let mut s = String::from("LOAD REPORT (goodput = successful uploads per second, in-process, PostgreSQL behind)\n");
    s += "step  workers  load  goodput/s  shed  other  cpu_cores\n";
    for (i, st) in steps.iter().enumerate() {
        s += &format!("{:>4}  {:>7}  {:>3}x  {:>9.1}  {:>4}  {:>5}  {:>9.2}\n", i + 1, st.workers, st.multiple, st.goodput(), st.shed, st.other, st.cpu_s / st.secs);
    }
    let peak = steps.iter().max_by(|a, b| a.goodput().total_cmp(&b.goodput())).expect("steps");
    let cores_per_krps = peak.cpu_s / peak.secs / peak.goodput() * 1000.0;
    let rps_10k = 10_000.0 / UPLOAD_PERIOD_S;
    let cpu_10k = cores_per_krps * rps_10k / 1000.0;
    let disk_gb_10k = bytes_per_upload * UPLOADS_PER_DRIVER_MONTH * 10_000.0 / 1e9;
    let (cores, disk, usd) = (env_f64("MD_LOAD_HOST_CORES", HOST_CORES), env_f64("MD_LOAD_HOST_DISK_GB", HOST_DISK_GB), env_f64("MD_LOAD_HOST_USD_MONTH", HOST_USD_MONTH));
    let host_share = (cpu_10k / cores).max(disk_gb_10k / disk);
    s += &format!("Capacity: peak step {}x; CPU on the one host {cores_per_krps:.2} cores per 1,000 uploads/s (app process, PostgreSQL excluded); disk {bytes_per_upload:.0} bytes per upload.\n", peak.multiple);
    s += &format!("Per 10,000 users (one upload per {UPLOAD_PERIOD_S} s, 8 h a day): CPU {cpu_10k:.2} cores, disk {disk_gb_10k:.1} GB per month.\n");
    s += &format!("Cost per 10,000 users: {:.2} USD per month ({:.1}% of one {cores}-core, {disk} GB host at an assumed {usd} USD per month; assumption, not measured).\n", host_share * usd, host_share * 100.0);
    s
}

fn report() -> &'static Report {
    static REPORT: OnceLock<Report> = OnceLock::new();
    REPORT.get_or_init(|| {
        if let Some(why) = gate(&|k| std::env::var(k).ok()) {
            panic!("{why}");
        }
        let r = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("runtime").block_on(run_load());
        println!("{}", r.text);
        r
    })
}

const REASON: &str = "slow load test: needs MD_SLOW=1 and MD_PG_URL";

/// The load test raises load step by step until the server stops keeping up and records goodput at each step.
#[test]
#[ignore = "slow load test: needs MD_SLOW=1 and MD_PG_URL"]
fn load_inv_001() {
    let r = report();
    assert_eq!(r.steps.len(), MULTIPLES.len());
    assert!(r.steps.windows(2).all(|w| w[0].workers < w[1].workers), "load rises at each step");
    assert!(r.steps.iter().all(|s| s.goodput() > 0.0 && s.secs >= STEP.as_secs_f64()), "goodput recorded at every step");
    assert!(r.steps.iter().all(|s| s.other == 0), "no unexpected answers: {:?}", r.steps);
}

/// Goodput stays flat from 2 to 10 times the planning load (edge shedding holds).
#[test]
#[ignore = "slow load test: needs MD_SLOW=1 and MD_PG_URL"]
fn load_inv_002() {
    let steps = &report().steps;
    let b = band(steps);
    assert!(b.len() >= 5);
    let (lo, hi) = b.iter().fold((f64::MAX, 0.0f64), |(lo, hi), s| (lo.min(s.goodput()), hi.max(s.goodput())));
    assert!(lo >= 0.7 * hi, "goodput between 2x and 10x spans {lo:.1} to {hi:.1} per second");
    let at2 = steps.iter().find(|s| s.multiple == 2).expect("2x").goodput();
    let at10 = steps.iter().find(|s| s.multiple == 10).expect("10x").goodput();
    assert!(at10 >= 0.7 * at2, "goodput at 10x ({at10:.1}) holds against 2x ({at2:.1})");
}

/// The report states capacity as CPU and disk on the one host and the cost per 10,000 users, not queries per second.
#[test]
#[ignore = "slow load test: needs MD_SLOW=1 and MD_PG_URL"]
fn load_inv_003() {
    let r = report();
    assert!(r.bytes_per_upload > 0.0);
    for want in ["CPU on the one host", "disk", "Cost per 10,000 users"] {
        assert!(r.text.contains(want), "report lacks {want:?}");
    }
    let lower = r.text.to_lowercase();
    assert!(!lower.contains("qps") && !lower.contains("queries per second"));
    assert!(!r.text.contains("NaN"), "CPU time was measured");
}

/// The test runs only with `MD_SLOW=1` and `MD_PG_URL` set; otherwise it is `#[ignore]` with its reason and is counted.
#[test]
fn load_inv_004() {
    let env = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| (*v).to_owned());
    assert!(gate(&env(&[])).expect("closed").contains("MD_SLOW=1 and MD_PG_URL"));
    assert!(gate(&env(&[("MD_SLOW", "1")])).expect("closed").contains("MD_PG_URL"));
    assert!(gate(&env(&[("MD_PG_URL", "x")])).expect("closed").contains("MD_SLOW=1"));
    assert!(gate(&env(&[("MD_SLOW", "0"), ("MD_PG_URL", "x")])).is_some());
    assert!(gate(&env(&[("MD_SLOW", "1"), ("MD_PG_URL", "x")])).is_none());
    // The three load tests carry the same reason; the file is the proof.
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/it/x_load.rs")).expect("source");
    assert_eq!(src.matches(&format!("#[ignore = \"{REASON}\"]")).count(), 3);
}
