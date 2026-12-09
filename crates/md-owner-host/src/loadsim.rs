//! Owner unit: md-x-int-host
//! md-loadsim: the multi-user simulation over the real socket (INTEGRATION-PLAN section 11). H households, each one owner
//! (`OwnerSim`: md-client `Device` + md-owner `Replica` + the owner cycle) and two drivers (`DriverSim`: md-client `Device` playing
//! K5 scenarios), each on a thread of its own, every request over a real HTTP socket (`ReqwestTransport` behind an observing
//! wrapper) and every record signed by a real P-256 key file (`FileKeyStore`).
//!
//! A run: owners sign up, publish a checklist and invite; drivers enrol, store a profile picture, play `ordinary-day.json` (driver 0)
//! and `flag-day.json` (driver 1), then keep writing duty events until the deadline; owners sync every tick, post wages and confirm
//! the deduction of the flag the mock location raised. At the deadline the drivers send their last records, the owners sync until
//! nothing moves ("quiet final sync"), and the evidence is collected: cross-household probes, pay books, record counts, request
//! times and every device's chain. `checks` turns the evidence into the five PASS/FAIL lines.
//!
//! The restart (`--restart-at <minute>`) runs a command (default `wsl -d mydriver-test -- systemctl restart md-server`) from a thread
//! of its own and then waits for `GET /v1/min-version`. From the command's start to the server's return the observing transport
//! sends a failed request again with the same bytes, so with the same `Idempotency-Key`; failures inside that window are allowed.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use md_client::envelope::{Method, NetRequest, NetResponse};
use md_client::scenario::Scenario;
use md_client::{ClientError, Device};
use md_core::ports::{NetTransport, NetTransportError, SecureKeyStore};
use md_types::ids::HouseholdId;
use serde_json::{Value, json};

use crate::checks::{
    AnswerLeak, ConvergenceEvidence, IsolationEvidence, Line, LivenessEvidence, MoneyEvidence, ProbeOutcome, ProbeResult, Report, RestartEvidence,
    convergence_line, isolation_line, liveness_line, money_line, restart_line,
};
use crate::driver_sim::{DriverSim, PlayOptions};
use crate::file_key_store::FileKeyStore;
use crate::net_reqwest::ReqwestTransport;
use crate::owner_sim::OwnerSim;
use crate::sim::{SimError, envelopes_of, hex32_runs, hex_of, household_path, id_of_name, now_ms, pay_rows};

const ORDINARY_DAY: &str = include_str!("../../../ops/vm-test/scenarios/ordinary-day.json");
const FLAG_DAY: &str = include_str!("../../../ops/vm-test/scenarios/flag-day.json");
const TICK: &str = include_str!("../../../ops/vm-test/scenarios/loadsim-tick.json");

/// A request over this long is a liveness failure (section 11, property 4).
pub const SLOW_REQUEST_MS: u64 = 15_000;
/// Threads may finish this long after the deadline (the last upload, the quiet final sync).
const THREAD_GRACE: Duration = Duration::from_secs(90);
/// Requests that start this long before the restart command, or end this long after the server is back, count as inside its window.
const WINDOW_BEFORE_MS: i64 = 2_000;
const WINDOW_AFTER_MS: i64 = 3_000;
/// Resending in the restart window: attempts, the longest wait between two, and the whole budget for one request.
const MAX_ATTEMPTS: u32 = 60;
const MAX_BACKOFF: Duration = Duration::from_secs(2);
const RETRY_BUDGET: Duration = Duration::from_secs(120);
/// How long the restart waits for the server to answer again.
const RESTART_WAIT: Duration = Duration::from_secs(120);
const WAGES_MINOR: i64 = 5_000_000;
const DEDUCTION_RUPEES: i64 = 500;
/// The routes a token is tried on in another household (all `GET`).
const PROBE_ROUTES: [&str; 8] = ["records", "pay-book", "workflow", "outbox", "tree-head", "sync-status", "fuel-stations", "media/0000000000000000000000000000000000000000000000000000000000000000"];

/// What `--check` asks for: the scripted activity of one acceptance check (V2, V3, V4 of the plan) and its own line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    /// V2: owner enrols, invites, drivers enrol, a profile picture is stored and read back.
    Pairing,
    /// V3: a driver plays `ordinary-day.json`, the owner's day view has it.
    Day,
    /// V4: `flag-day.json`, the flag, `confirm_deduction`, the ledger row, the driver's pay book.
    Flag,
}

impl Check {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "pairing" => Some(Self::Pairing),
            "day" => Some(Self::Day),
            "flag" => Some(Self::Flag),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Pairing => "pairing",
            Self::Day => "day",
            Self::Flag => "flag",
        }
    }
}

/// How the server is restarted at `restart_at`.
#[derive(Clone)]
pub enum Restart {
    /// A command line, run without a shell.
    Command(Vec<String>),
    /// A function (tests): returns when the server is about to be, or is, back.
    Hook(Arc<dyn Fn() -> Result<(), String> + Send + Sync>),
}

impl std::fmt::Debug for Restart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Command(c) => write!(f, "Command({c:?})"),
            Self::Hook(_) => write!(f, "Hook"),
        }
    }
}

impl Restart {
    /// The command of section 11, as root: the distro's default user (`builder`) is no sudoer, and `systemctl restart md-server` as
    /// that user is refused ("Interactive authentication required"), which the plan's text without `-u root` runs into.
    pub fn default_command() -> Self {
        Self::Command(["wsl", "-d", "mydriver-test", "-u", "root", "--", "systemctl", "restart", "md-server"].map(str::to_owned).to_vec())
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub server: String,
    pub households: usize,
    pub minutes: f64,
    /// The minute (from the start of the run) at which the server is restarted.
    pub restart_at: Option<f64>,
    pub restart: Restart,
    pub report: Option<PathBuf>,
    pub check: Option<Check>,
    /// Where the devices' folders and key files go (made if absent, never deleted by the tool).
    pub data_dir: PathBuf,
    /// The text of `ordinary-day.json` and `flag-day.json`.
    pub ordinary_day: String,
    pub flag_day: String,
    /// What each driver plays once per tick after its day (`loadsim-tick.json`).
    pub tick: String,
    /// Require 404 on another household's paths (ADR-007 D6) instead of accepting the 403 the server answers today.
    pub strict_404: bool,
    /// The owner's sync period and the drivers' write period.
    pub owner_tick: Duration,
    pub driver_tick: Duration,
}

impl Config {
    pub fn new(server: &str, data_dir: PathBuf) -> Self {
        Self {
            server: server.to_owned(),
            households: 2,
            minutes: 1.0,
            restart_at: None,
            restart: Restart::default_command(),
            report: None,
            check: None,
            data_dir,
            ordinary_day: ORDINARY_DAY.to_owned(),
            flag_day: FLAG_DAY.to_owned(),
            tick: TICK.to_owned(),
            strict_404: false,
            owner_tick: Duration::from_millis(1000),
            driver_tick: Duration::from_millis(1500),
        }
    }

    fn run_duration(&self) -> Duration {
        Duration::from_secs_f64((self.minutes * 60.0).max(0.0))
    }

    fn flag_enabled(&self) -> bool {
        matches!(self.check, None | Some(Check::Flag))
    }

    fn day_enabled(&self) -> bool {
        matches!(self.check, None | Some(Check::Day))
    }
}

// ---- what the transport saw ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct RequestRecord {
    /// Milliseconds from the start of the run to the start of the attempt.
    pub at_ms: i64,
    pub took_ms: u64,
    pub who: Arc<str>,
    pub method: &'static str,
    pub path: String,
    pub status: Option<u16>,
    pub error: Option<String>,
    pub idem: Option<String>,
    /// 1 for the first try, more for a resend of the same bytes.
    pub attempt: u32,
}

/// The requests of the run and the restart window.
pub struct Metrics {
    t0: Instant,
    records: Mutex<Vec<RequestRecord>>,
    win_start: AtomicI64,
    win_end: AtomicI64,
}

impl Metrics {
    pub fn new() -> Arc<Self> {
        Arc::new(Self { t0: Instant::now(), records: Mutex::new(Vec::new()), win_start: AtomicI64::new(-1), win_end: AtomicI64::new(-1) })
    }

    pub fn elapsed_ms(&self) -> i64 {
        i64::try_from(self.t0.elapsed().as_millis()).unwrap_or(i64::MAX)
    }

    /// The restart begins: failed requests are sent again from now on.
    pub fn open_window(&self) {
        self.win_end.store(-1, Ordering::SeqCst);
        self.win_start.store(self.elapsed_ms(), Ordering::SeqCst);
    }

    /// The server answers again.
    pub fn close_window(&self) {
        self.win_end.store(self.elapsed_ms(), Ordering::SeqCst);
    }

    /// True while a failed request is sent again: from the window's start until a little after its end.
    pub fn in_retry_zone(&self) -> bool {
        let start = self.win_start.load(Ordering::SeqCst);
        if start < 0 {
            return false;
        }
        let end = self.win_end.load(Ordering::SeqCst);
        end < 0 || self.elapsed_ms() <= end.saturating_add(WINDOW_AFTER_MS)
    }

    /// Whether a request that started at `at_ms` and took `took_ms` falls inside the window (the open end is the end of the run).
    pub fn in_window(&self, at_ms: i64, took_ms: u64) -> bool {
        let start = self.win_start.load(Ordering::SeqCst);
        if start < 0 {
            return false;
        }
        let end = self.win_end.load(Ordering::SeqCst);
        let end = if end < 0 { i64::MAX } else { end.saturating_add(WINDOW_AFTER_MS) };
        let finished = at_ms.saturating_add(i64::try_from(took_ms).unwrap_or(i64::MAX));
        finished >= start.saturating_sub(WINDOW_BEFORE_MS) && at_ms <= end
    }

    fn push(&self, record: RequestRecord) {
        self.records.lock().unwrap_or_else(PoisonError::into_inner).push(record);
    }

    pub fn records(&self) -> Vec<RequestRecord> {
        self.records.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// `ReqwestTransport` that writes down every attempt and, inside the restart window, sends a failed request again with the same
/// bytes (so with the same `Idempotency-Key`), as a phone's sync would on its next try.
#[derive(Clone)]
pub struct ObservedTransport {
    inner: ReqwestTransport,
    metrics: Arc<Metrics>,
    who: Arc<str>,
}

impl ObservedTransport {
    pub fn new(inner: ReqwestTransport, metrics: Arc<Metrics>, who: &str) -> Self {
        Self { inner, metrics, who: Arc::from(who) }
    }
}

fn is_retryable(result: &Result<Vec<u8>, NetTransportError>, status: Option<u16>) -> bool {
    match result {
        Err(NetTransportError::Unavailable) => true,
        Err(NetTransportError::Refused(_)) => false,
        Ok(_) => matches!(status, Some(502..=504)),
    }
}

impl NetTransport for ObservedTransport {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        let parsed = NetRequest::from_bytes(request).ok();
        let (method, path, idem) = match &parsed {
            Some(r) => (
                match r.method {
                    Method::Get => "GET",
                    Method::Post => "POST",
                    Method::Put => "PUT",
                    Method::Delete => "DELETE",
                },
                r.path.clone(),
                r.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("idempotency-key")).map(|(_, v)| v.clone()),
            ),
            None => ("?", String::new(), None),
        };
        let began = Instant::now();
        let mut attempt = 0u32;
        loop {
            attempt += 1;
            let at_ms = self.metrics.elapsed_ms();
            let t0 = Instant::now();
            let result = self.inner.send(request);
            let status = result.as_ref().ok().and_then(|bytes| NetResponse::from_bytes(bytes).ok()).map(|r| r.status);
            self.metrics.push(RequestRecord {
                at_ms,
                took_ms: u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX),
                who: self.who.clone(),
                method,
                path: path.clone(),
                status,
                error: result.as_ref().err().map(ToString::to_string),
                idem: idem.clone(),
                attempt,
            });
            if is_retryable(&result, status) && attempt < MAX_ATTEMPTS && began.elapsed() < RETRY_BUDGET && self.metrics.in_retry_zone() {
                std::thread::sleep(Duration::from_millis(250u64.saturating_mul(u64::from(attempt))).min(MAX_BACKOFF));
                continue;
            }
            return result;
        }
    }
}

type Net = ObservedTransport;
type Owner = OwnerSim<Net, FileKeyStore>;
type Driver = DriverSim<Net, FileKeyStore>;

// ---- one household ---------------------------------------------------------------------------------------------------------

struct DriverEnd {
    sim: Option<Driver>,
    /// The profile picture the driver stored: (content id, bytes).
    media: Option<(String, Vec<u8>)>,
    played: Vec<&'static str>,
    errors: Vec<String>,
    finished: Option<Instant>,
}

struct HouseholdState {
    index: usize,
    owner: Option<Owner>,
    drivers: Vec<DriverEnd>,
    invites: usize,
    deductions: usize,
    wages_posted: bool,
    syncs: usize,
    flag_seen: bool,
    errors: Vec<String>,
    owner_finished: Option<Instant>,
}

impl HouseholdState {
    fn new(index: usize) -> Self {
        Self { index, owner: None, drivers: Vec::new(), invites: 0, deductions: 0, wages_posted: false, syncs: 0, flag_seen: false, errors: Vec::new(), owner_finished: None }
    }

    fn household(&self) -> Option<HouseholdId> {
        self.owner.as_ref().and_then(OwnerSim::household)
    }
}

struct RunCtx {
    config: Config,
    metrics: Arc<Metrics>,
    deadline: Instant,
    day: Scenario,
    flag: Scenario,
    tick: Scenario,
}

/// Tries `f` again after a short wait while the failure is the network's and the deadline has not passed.
fn retry<R>(deadline: Instant, mut f: impl FnMut() -> Result<R, SimError>) -> Result<R, SimError> {
    loop {
        match f() {
            Err(e) if e.is_unavailable() && Instant::now() < deadline => std::thread::sleep(Duration::from_millis(300)),
            other => return other,
        }
    }
}

fn net(ctx: &RunCtx, who: &str) -> Net {
    ObservedTransport::new(ReqwestTransport::new(&ctx.config.server), ctx.metrics.clone(), who)
}

fn picture(index: usize, which: usize) -> Vec<u8> {
    // A small deterministic byte string, different for every driver.
    (0..2048u32).map(|i| u8::try_from((i.wrapping_mul(31).wrapping_add(u32::try_from(index * 7 + which).unwrap_or(0))) % 251).unwrap_or(0)).collect()
}

/// The driver's part: waits for its invite, enrols (and says so on `enrolled`, so the owner issues the next invite: the server keeps
/// one open invite per household, a second one replaces the first), then plays its day and ticks until the deadline.
fn run_driver(ctx: &RunCtx, index: usize, which: usize, invites: Receiver<String>, enrolled: Sender<()>) -> DriverEnd {
    let mut end = DriverEnd { sim: None, media: None, played: Vec::new(), errors: Vec::new(), finished: None };
    let who = format!("h{index}-driver{which}");
    let base = ctx.config.data_dir.join(format!("h{index:03}")).join(format!("driver{which}"));
    let keys = FileKeyStore::new(base.with_extension("key"));
    let mut sim = match Driver::open(&base, net(ctx, &who), keys) {
        Ok(s) => s,
        Err(e) => {
            end.errors.push(format!("{who}: {e}"));
            end.finished = Some(Instant::now());
            return end;
        }
    };
    let wait = ctx.deadline.saturating_duration_since(Instant::now());
    let Ok(code) = invites.recv_timeout(wait) else {
        end.errors.push(format!("{who}: no invite arrived"));
        end.finished = Some(Instant::now());
        return end;
    };
    let enrolled_ok = retry(ctx.deadline, || sim.enrol(&code));
    let _ = enrolled.send(());
    if let Err(e) = enrolled_ok {
        end.errors.push(format!("{who}: enrol: {e}"));
        end.sim = Some(sim);
        end.finished = Some(Instant::now());
        return end;
    }
    let bytes = picture(index, which);
    match retry(ctx.deadline, || sim.media_put("selfie", &bytes)) {
        Ok(id) => end.media = Some((id, bytes)),
        Err(e) => end.errors.push(format!("{who}: profile picture: {e}")),
    }
    let (scenario, label, enabled) = if which == 0 { (&ctx.day, "ordinary-day", ctx.config.day_enabled()) } else { (&ctx.flag, "flag-day", ctx.config.flag_enabled()) };
    if enabled && Instant::now() < ctx.deadline {
        // The checklist steps need the owner's template: tried again for a while, it is published before the invite goes out.
        match retry(ctx.deadline, || sim.play(scenario, &PlayOptions { start_ms: now_ms(), max_wait_ms: 200 })) {
            Ok(_) => end.played.push(label),
            Err(e) => end.errors.push(format!("{who}: {label}: {e}")),
        }
    }
    // Until the deadline: one duty event and one upload per tick, so the server and the owner's sync have something to do all along.
    while Instant::now() < ctx.deadline {
        let step = match sim.play(&ctx.tick, &PlayOptions { start_ms: now_ms(), max_wait_ms: 0 }) {
            Ok(_) => Ok(()),
            // The record is written; only its upload failed, so the upload alone is tried again.
            Err(e) if e.is_unavailable() => retry(ctx.deadline, || sim.upload().map(drop)),
            Err(e) => Err(e),
        };
        if let Err(e) = step {
            end.errors.push(format!("{who}: duty event: {e}"));
            break;
        }
        std::thread::sleep(ctx.config.driver_tick);
    }
    // The last records go up (a failed attempt is tried for the whole grace, the restart may be in progress).
    let last = Instant::now() + Duration::from_secs(60);
    if let Err(e) = retry(last, || sim.upload().map(drop)) {
        end.errors.push(format!("{who}: final upload: {e}"));
    }
    end.sim = Some(sim);
    end.finished = Some(Instant::now());
    end
}

/// The owner's part of a household. Returns when the drivers are joined and the owner has made its quiet final sync.
fn run_owner(ctx: &RunCtx, state: &mut HouseholdState) {
    let index = state.index;
    let who = format!("h{index}-owner");
    let base = ctx.config.data_dir.join(format!("h{index:03}")).join("owner");
    let mut owner = match Owner::open(&base, net(ctx, &who), FileKeyStore::new(base.with_extension("key"))) {
        Ok(o) => o,
        Err(e) => {
            state.errors.push(format!("{who}: {e}"));
            return;
        }
    };
    let (senders, receivers): (Vec<Sender<String>>, Vec<Receiver<String>>) = (0..2).map(|_| mpsc::channel::<String>()).unzip();
    let (acks_tx, acks_rx): (Vec<Sender<()>>, Vec<Receiver<()>>) = (0..2).map(|_| mpsc::channel::<()>()).unzip();
    let ends: Vec<DriverEnd> = std::thread::scope(|scope| {
        let handles: Vec<_> = receivers.into_iter().zip(acks_tx).enumerate().map(|(which, (rx, ack))| scope.spawn(move || run_driver(ctx, index, which, rx, ack))).collect();
        owner_script(ctx, state, &mut owner, &senders, &acks_rx);
        // Dropping the senders ends the wait of a driver that never got a code.
        drop(senders);
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| DriverEnd { sim: None, media: None, played: Vec::new(), errors: vec![format!("h{index}: a driver thread panicked")], finished: None }))
            .collect()
    });
    state.drivers = ends;
    // Quiet final sync: until a round moves nothing.
    let last = Instant::now() + Duration::from_secs(60);
    for _ in 0..8 {
        match retry(last, || owner.sync()) {
            Ok(r) if r.uploaded == 0 && r.pulled == 0 => break,
            Ok(_) => {}
            Err(e) => {
                state.errors.push(format!("{who}: final sync: {e}"));
                break;
            }
        }
    }
    state.owner_finished = Some(Instant::now());
    state.owner = Some(owner);
}

fn owner_script(ctx: &RunCtx, state: &mut HouseholdState, owner: &mut Owner, invites: &[Sender<String>], enrolled: &[Receiver<()>]) {
    let who = format!("h{}-owner", state.index);
    if let Err(e) = retry(ctx.deadline, || owner.sign_up()) {
        state.errors.push(format!("{who}: sign-up: {e}"));
        return;
    }
    let template = id_of_name(&format!("sim-checklist-{}", state.index)).as_u128();
    if let Err(e) = retry(ctx.deadline, || owner.publish_template(template, "Morning check", &[(1, "Tyres are fine".to_owned()), (1, "Fuel is enough".to_owned())])) {
        state.errors.push(format!("{who}: checklist: {e}"));
    }
    for (tx, ack) in invites.iter().zip(enrolled) {
        match retry(ctx.deadline, || owner.invite()) {
            Ok(code) => {
                state.invites += 1;
                let _ = tx.send(code);
                // The next invite replaces this one on the server, so it waits until this driver has used it.
                let _ = ack.recv_timeout(ctx.deadline.saturating_duration_since(Instant::now()));
            }
            Err(e) => state.errors.push(format!("{who}: invite: {e}")),
        }
    }
    let mut confirmed = BTreeSet::new();
    let mut wages_failed = false;
    while Instant::now() < ctx.deadline {
        match owner.sync() {
            Ok(_) => state.syncs += 1,
            Err(e) if e.is_unavailable() => {}
            Err(e) => {
                state.errors.push(format!("{who}: sync: {e}"));
                break;
            }
        }
        let _ = owner.query("day", &json!({}));
        let _ = owner.query("home", &json!({}));
        if ctx.config.flag_enabled() {
            flag_step(state, owner, &mut confirmed, &mut wages_failed, &who);
        }
        std::thread::sleep(ctx.config.owner_tick);
    }
}

/// Posts the wages once the driver is known, then confirms the deduction of every open flag once.
fn flag_step(state: &mut HouseholdState, owner: &mut Owner, confirmed: &mut BTreeSet<u128>, wages_failed: &mut bool, who: &str) {
    let Some(driver) = owner.replica().driver else { return };
    let open: Vec<_> = owner.replica().flags.iter().filter(|f| f.status.is_open()).map(|f| f.id).collect();
    if !open.is_empty() {
        state.flag_seen = true;
    }
    if open.is_empty() || *wages_failed {
        return;
    }
    if !state.wages_posted {
        let id = id_of_name(&format!("wages-{who}")).as_u128();
        match owner.post_wages(driver, id, WAGES_MINOR, "wages") {
            Ok(()) => state.wages_posted = true,
            Err(e) if e.is_unavailable() => return,
            Err(e) => {
                state.errors.push(format!("{who}: wages: {e}"));
                *wages_failed = true;
                return;
            }
        }
    }
    for id in open {
        if confirmed.contains(&id.as_u128()) {
            continue;
        }
        let command = json!({ "cmd": "confirm_deduction", "flagId": md_owner::replica::flag_page_id(id), "amount": DEDUCTION_RUPEES });
        match owner.handle(&command) {
            Ok(answer) if answer.get("ok") == Some(&Value::Bool(true)) => {
                confirmed.insert(id.as_u128());
                state.deductions += 1;
            }
            Ok(answer) => {
                confirmed.insert(id.as_u128());
                state.errors.push(format!("{who}: confirm_deduction refused: {answer}"));
            }
            Err(e) if e.is_unavailable() => {}
            Err(e) => {
                confirmed.insert(id.as_u128());
                state.errors.push(format!("{who}: confirm_deduction: {e}"));
            }
        }
    }
}

// ---- the whole run ---------------------------------------------------------------------------------------------------------

/// The result of the restart thread.
struct RestartOutcome {
    command: Option<Result<i32, String>>,
    /// Milliseconds from the start of the run to the start of the restart command, to its end, and to the first answer after it.
    started_ms: i64,
    command_done_ms: i64,
    back_after_ms: Option<i64>,
}

fn restart_thread(ctx: &RunCtx, at: Duration, t0: Instant) -> RestartOutcome {
    let wait = (t0 + at).saturating_duration_since(Instant::now());
    std::thread::sleep(wait);
    if Instant::now() >= ctx.deadline {
        return RestartOutcome { command: None, started_ms: 0, command_done_ms: 0, back_after_ms: None };
    }
    ctx.metrics.open_window();
    let started_ms = ctx.metrics.elapsed_ms();
    let command = match &ctx.config.restart {
        Restart::Command(argv) => match argv.split_first() {
            Some((program, args)) => Command::new(program).args(args).output().map(|o| o.status.code().unwrap_or(-1)).map_err(|e| format!("{program}: {e}")),
            None => Err("the restart command is empty".to_owned()),
        },
        Restart::Hook(f) => f().map(|()| 0),
    };
    let command_done_ms = ctx.metrics.elapsed_ms();
    // Wait for the server: GET /v1/min-version until it answers 200.
    let probe = ReqwestTransport::new(&ctx.config.server);
    let request = NetRequest::new(Method::Get, "/v1/min-version").to_bytes().unwrap_or_default();
    let began = Instant::now();
    let mut back = None;
    while began.elapsed() < RESTART_WAIT {
        let status = probe.send(&request).ok().and_then(|b| NetResponse::from_bytes(&b).ok()).map(|r| r.status);
        if status == Some(200) {
            back = Some(ctx.metrics.elapsed_ms());
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    ctx.metrics.close_window();
    RestartOutcome { command: Some(command), started_ms, command_done_ms, back_after_ms: back }
}

/// Runs the simulation and returns the report (the caller writes it and picks the exit status).
pub fn run(config: Config) -> Result<Report, SimError> {
    if config.households == 0 || config.households > 10_000 {
        return Err(SimError::Usage("--households must be between 1 and 10000".to_owned()));
    }
    if !(config.minutes.is_finite() && config.minutes >= 0.0) {
        return Err(SimError::Usage("--minutes must be a number of minutes, 0 or more".to_owned()));
    }
    if config.restart_at.is_some_and(|m| !m.is_finite() || m < 0.0) {
        return Err(SimError::Usage("--restart-at must be a number of minutes, 0 or more".to_owned()));
    }
    let day = Scenario::parse(&config.ordinary_day).map_err(SimError::client)?;
    let flag = Scenario::parse(&config.flag_day).map_err(SimError::client)?;
    let tick = Scenario::parse(&config.tick).map_err(SimError::client)?;
    std::fs::create_dir_all(&config.data_dir).map_err(|e| SimError::Io(format!("{}: {e}", config.data_dir.display())))?;
    let metrics = Metrics::new();
    let started_unix_ms = now_ms();
    let t0 = Instant::now();
    let ctx = RunCtx { deadline: t0 + config.run_duration(), metrics: metrics.clone(), day, flag, tick, config: config.clone() };
    let restart_at = config.restart_at.map(|m| Duration::from_secs_f64(m * 60.0));

    let (mut states, restart) = std::thread::scope(|scope| {
        let ctx_ref = &ctx;
        let restart = restart_at.map(|at| scope.spawn(move || restart_thread(ctx_ref, at, t0)));
        let handles: Vec<_> = (0..config.households)
            .map(|index| {
                let ctx = &ctx;
                scope.spawn(move || {
                    let mut state = HouseholdState::new(index);
                    run_owner(ctx, &mut state);
                    state
                })
            })
            .collect();
        let states: Vec<HouseholdState> = handles
            .into_iter()
            .enumerate()
            .map(|(index, h)| {
                h.join().unwrap_or_else(|_| {
                    let mut s = HouseholdState::new(index);
                    s.errors.push(format!("h{index}: the household thread panicked"));
                    s
                })
            })
            .collect();
        (states, restart.map(|h| h.join().unwrap_or(RestartOutcome { command: Some(Err("the restart thread panicked".to_owned())), started_ms: 0, command_done_ms: 0, back_after_ms: None })))
    });

    let evidence = collect(&ctx, &mut states);
    let ended_unix_ms = now_ms();
    Ok(build_report(&ctx, &states, &evidence, restart.as_ref(), started_unix_ms, ended_unix_ms))
}

// ---- evidence ----------------------------------------------------------------------------------------------------------------

#[derive(Default)]
struct Evidence {
    isolation: IsolationEvidence,
    money: MoneyEvidence,
    convergence: ConvergenceEvidence,
    /// Every device's chain: (label, written locally, held by the server, contiguous).
    chains: Vec<(String, u64, u64, bool)>,
    media_ok: usize,
    media_bad: Vec<String>,
    deduction_rows: usize,
    deduction_missing: Vec<String>,
}

/// One household's evidence, collected on a thread of its own.
#[derive(Default)]
struct HouseholdEvidence {
    probes: Vec<ProbeResult>,
    leaks: Vec<AnswerLeak>,
    answers_checked: usize,
    transactions: usize,
    compared: bool,
    unbalanced: Vec<String>,
    mismatched: Vec<String>,
    records: u64,
    convergence: Option<String>,
    chains: Vec<(String, u64, u64, bool)>,
    media_ok: usize,
    media_bad: Vec<String>,
    deduction_rows: usize,
    deduction_missing: Vec<String>,
}

/// One cross-household request of a device (`GET`): what the server answered.
pub fn probe_route<T: NetTransport, K: SecureKeyStore>(device: &mut Device<T, K>, household: usize, who: &str, foreign: HouseholdId, route: &str) -> ProbeResult {
    let outcome = match device.get_json(&household_path(foreign, route)) {
        Ok(_) => ProbeOutcome::Leaked(200),
        Err(ClientError::Status(code @ (401 | 403 | 404))) => ProbeOutcome::Denied(code),
        Err(ClientError::Status(code)) => ProbeOutcome::Inconclusive(format!("status {code}")),
        Err(e) => ProbeOutcome::Inconclusive(e.to_string()),
    };
    ProbeResult { household, who: who.to_owned(), route: route.split('/').next().unwrap_or(route).to_owned(), outcome }
}

/// Tries every probe route on another household's path with one device's token.
pub fn probe_foreign<T: NetTransport, K: SecureKeyStore>(device: &mut Device<T, K>, household: usize, who: &str, foreign: HouseholdId) -> Vec<ProbeResult> {
    PROBE_ROUTES.iter().map(|route| probe_route(device, household, who, foreign, route)).collect()
}

/// A household's own answer, searched for the ids of other households and their devices.
fn search_answer(text: &str, own: usize, route: &str, ids: &HashMap<String, usize>, out: &mut HouseholdEvidence) {
    out.answers_checked += 1;
    for run in hex32_runs(text) {
        if ids.get(&run).is_some_and(|h| *h != own) {
            out.leaks.push(AnswerLeak { household: own, route: route.to_owned(), foreign_id: run });
        }
    }
}

/// The records an answer lists must all be this household's.
fn check_envelopes(answer: &Value, own: usize, household: HouseholdId, route: &str, out: &mut HouseholdEvidence) {
    if let Ok(envs) = envelopes_of(answer) {
        for env in envs.iter().filter(|e| e.household != household) {
            out.leaks.push(AnswerLeak { household: own, route: route.to_owned(), foreign_id: hex_of(env.household.as_u128()) });
        }
    }
}

fn collect_household(state: &mut HouseholdState, foreign: Option<HouseholdId>, ids: &HashMap<String, usize>) -> HouseholdEvidence {
    let mut out = HouseholdEvidence::default();
    let index = state.index;
    let Some(owner) = state.owner.as_mut() else { return out };
    let Some(household) = owner.household() else { return out };
    let foreign = foreign.unwrap_or_else(|| HouseholdId::from_u128(household.as_u128() ^ 0x5eed_0000_0000_0000_0000_0000_0000_0001));

    // Isolation: the owner's and both drivers' tokens on another household's paths; their own answers hold no foreign id.
    out.probes.extend(probe_foreign(owner.device_mut(), index, "owner", foreign));
    for route in ["pay-book", "workflow", "outbox"] {
        if let Ok(answer) = owner.device_mut().get_json(&household_path(household, route)) {
            search_answer(&answer.to_string(), index, route, ids, &mut out);
            check_envelopes(&answer, index, household, route, &mut out);
        }
    }
    // Pairing: the pictures the drivers stored come back from the server byte for byte.
    for (n, end) in state.drivers.iter().enumerate() {
        if let Some((id, bytes)) = &end.media {
            match owner.media_get(id) {
                Ok((kind, got)) if kind == "selfie" && got == *bytes => out.media_ok += 1,
                Ok(_) => out.media_bad.push(format!("h{index} driver-{n}: the picture {id} came back different")),
                Err(e) => out.media_bad.push(format!("h{index} driver-{n}: the picture {id} could not be read: {e}")),
            }
        }
    }
    let mut driver_pay: Option<BTreeSet<u128>> = None;
    for (n, end) in state.drivers.iter_mut().enumerate() {
        let Some(sim) = end.sim.as_mut() else { continue };
        if sim.household().is_none() {
            continue;
        }
        let who = format!("driver-{n}");
        out.probes.extend(probe_foreign(sim.device_mut(), index, &who, foreign));
        for route in ["pay-book", "workflow", "outbox"] {
            if let Ok(answer) = sim.device_mut().get_json(&household_path(household, route)) {
                search_answer(&answer.to_string(), index, route, ids, &mut out);
                check_envelopes(&answer, index, household, route, &mut out);
                // The driver's pay book, as the server lists it.
                if route == "pay-book" {
                    match envelopes_of(&answer) {
                        Ok(envs) => driver_pay.get_or_insert_with(BTreeSet::new).extend(pay_rows(&envs).iter().map(|r| r.id.as_u128())),
                        Err(e) => out.unbalanced.push(format!("h{index} driver-{n} pay book: {e}")),
                    }
                }
            }
        }
    }

    // Money: the pay book the owner reads from the server balances; the owner's own records list the same transaction ids.
    match owner.device_mut().get_json(&household_path(household, "pay-book")).map_err(SimError::client).and_then(|a| envelopes_of(&a)) {
        Ok(envs) => {
            let rows = pay_rows(&envs);
            out.transactions = rows.len();
            for row in &rows {
                if row.imbalance() != 0 {
                    out.unbalanced.push(format!("h{index} transaction {:032x} is out by {}", row.id.as_u128(), row.imbalance()));
                }
            }
            let server_ids: BTreeSet<u128> = rows.iter().map(|r| r.id.as_u128()).collect();
            let own_ids: BTreeSet<u128> = match owner.device_id().and_then(|me| owner.device().records_of(me).map_err(SimError::client)) {
                Ok(records) => records
                    .iter()
                    .filter_map(|bytes| md_records::envelope::Envelope::decode(bytes).ok())
                    .flat_map(|env| pay_rows(&[env]))
                    .map(|r| r.id.as_u128())
                    .collect(),
                Err(e) => {
                    out.mismatched.push(format!("h{index} owner records: {e}"));
                    BTreeSet::new()
                }
            };
            if own_ids != server_ids {
                out.mismatched.push(format!("h{index} the owner holds {} pay transactions, the server's pay book lists {}", own_ids.len(), server_ids.len()));
            }
            // A deduction posts to the "deductions recovered" account.
            let deductions: BTreeSet<u128> = rows
                .iter()
                .filter(|r| r.entries.iter().any(|(account, _, _)| *account == md_owner::replica::ACCT_DEDUCTIONS_RECOVERED))
                .map(|r| r.id.as_u128())
                .collect();
            out.deduction_rows = deductions.len();
            if let Some(driver_ids) = &driver_pay {
                out.compared = true;
                if *driver_ids != server_ids {
                    out.mismatched.push(format!("h{index} the driver's pay book lists {} transactions, the owner's {}", driver_ids.len(), server_ids.len()));
                }
                if !deductions.is_subset(driver_ids) {
                    out.deduction_missing.push(format!("h{index} a deduction is in the owner's pay book and not in the driver's"));
                }
            }
        }
        Err(e) => out.unbalanced.push(format!("h{index} the pay book does not read: {e}")),
    }

    // Convergence: what the owner holds against the server's tree size; and every chain, device by device.
    let mut held: u64 = 0;
    let mut chains = Vec::new();
    if let Ok(me) = owner.device_id()
        && let Ok(devices) = owner.device().known_devices()
    {
        for d in devices {
            let local = owner.device().records_of(d).map(|r| r.len() as u64).unwrap_or(0);
            held += local;
            if d == me {
                chains.push((format!("h{index} owner"), local, owner.device().uploaded_seq(), local == owner.device().uploaded_seq()));
            }
        }
    }
    out.records = held;
    match owner.device_mut().get_json(&household_path(household, "tree-head")) {
        Ok(head) => match head.get("size").and_then(Value::as_u64) {
            Some(size) if size == held => {}
            Some(size) => out.convergence = Some(format!("h{index} the owner holds {held} records, the server {size}")),
            None => out.convergence = Some(format!("h{index} the tree head has no size")),
        },
        Err(e) => out.convergence = Some(format!("h{index} the tree head: {e}")),
    }
    // Each driver: what it wrote, what the owner holds of it (contiguous from 1), what the server accepted.
    for (n, end) in state.drivers.iter().enumerate() {
        let Some(sim) = end.sim.as_ref() else { continue };
        let Ok(id) = sim.device_id() else { continue };
        let written = sim.device().records_of(id).map(|r| r.len() as u64).unwrap_or(0);
        let accepted = sim.device().uploaded_seq();
        let at_owner = owner.device().records_of(id).map(|r| r.len() as u64).unwrap_or(0);
        let last_at_owner = owner
            .device()
            .records_of(id)
            .ok()
            .and_then(|r| r.last().and_then(|b| md_records::envelope::Envelope::decode(b).ok()))
            .map_or(0, |e| e.id.seq().get());
        let contiguous = last_at_owner == at_owner && written == at_owner && accepted == written;
        chains.push((format!("h{index} driver-{n} (written {written}, accepted by the server {accepted}, held by the owner {at_owner})"), written, at_owner, contiguous));
    }
    out.chains = chains;
    out
}

fn collect(ctx: &RunCtx, states: &mut [HouseholdState]) -> Evidence {
    // Every id of every household and device, to search the answers for.
    let mut ids: HashMap<String, usize> = HashMap::new();
    let households: Vec<Option<HouseholdId>> = states.iter().map(HouseholdState::household).collect();
    for (i, state) in states.iter().enumerate() {
        if let Some(h) = state.household() {
            ids.insert(hex_of(h.as_u128()), i);
        }
        if let Some(Ok(d)) = state.owner.as_ref().map(OwnerSim::device_id) {
            ids.insert(hex_of(d.as_u128()), i);
        }
        for end in &state.drivers {
            if let Some(Ok(d)) = end.sim.as_ref().map(DriverSim::device_id) {
                ids.insert(hex_of(d.as_u128()), i);
            }
        }
    }
    let count = states.len();
    let parts: Vec<HouseholdEvidence> = {
        let workers = count.clamp(1, 16);
        let chunk = count.div_ceil(workers).max(1);
        let results: Mutex<Vec<(usize, HouseholdEvidence)>> = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for (n, part) in states.chunks_mut(chunk).enumerate() {
                let (ids, households, results) = (&ids, &households, &results);
                scope.spawn(move || {
                    for (offset, state) in part.iter_mut().enumerate() {
                        let at = n * chunk + offset;
                        let foreign = if count > 1 { households.get((at + 1) % count).copied().flatten() } else { None };
                        let ev = collect_household(state, foreign, ids);
                        results.lock().unwrap_or_else(PoisonError::into_inner).push((at, ev));
                    }
                });
            }
        });
        let mut all = results.into_inner().unwrap_or_else(PoisonError::into_inner);
        all.sort_by_key(|(at, _)| *at);
        all.into_iter().map(|(_, ev)| ev).collect()
    };

    let mut ev = Evidence::default();
    ev.isolation.strict_404 = ctx.config.strict_404;
    ev.isolation.households = parts.len();
    ev.money.households = parts.len();
    ev.convergence.households = parts.len();
    for p in parts {
        ev.isolation.probes.extend(p.probes);
        ev.isolation.leaks.extend(p.leaks);
        ev.isolation.answers_checked += p.answers_checked;
        ev.money.transactions += p.transactions;
        ev.money.compared += usize::from(p.compared);
        ev.money.unbalanced.extend(p.unbalanced);
        ev.money.mismatched.extend(p.mismatched);
        ev.convergence.records += p.records;
        ev.convergence.mismatches.extend(p.convergence);
        ev.chains.extend(p.chains);
        ev.media_ok += p.media_ok;
        ev.media_bad.extend(p.media_bad);
        ev.deduction_rows += p.deduction_rows;
        ev.deduction_missing.extend(p.deduction_missing);
    }
    ev
}

// ---- the report ----------------------------------------------------------------------------------------------------------------

fn percentile(sorted: &[u64], p: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let at = (sorted.len().saturating_mul(p)).div_ceil(100).saturating_sub(1).min(sorted.len() - 1);
    sorted.get(at).copied().unwrap_or(0)
}

fn check_line(states: &[HouseholdState], ev: &Evidence, check: Check) -> Line {
    let id = format!("check-{}", check.name());
    let n = states.len();
    let mut bad: Vec<String> = Vec::new();
    let summary = match check {
        Check::Pairing => {
            for s in states {
                let enrolled = s.drivers.iter().filter(|d| d.sim.as_ref().is_some_and(|sim| sim.household().is_some())).count();
                if s.household().is_none() || s.invites != 2 || enrolled != 2 {
                    bad.push(format!("h{}: owner enrolled {}, invites {}, drivers enrolled {enrolled}", s.index, s.household().is_some(), s.invites));
                }
            }
            bad.extend(ev.media_bad.iter().cloned());
            if ev.media_ok != n * 2 {
                bad.push(format!("{} of {} profile pictures were stored and read back", ev.media_ok, n * 2));
            }
            format!("{n} households: owner enrolled, 2 invites, 2 drivers enrolled, {} profile pictures stored and read back byte for byte", ev.media_ok)
        }
        Check::Day => {
            let mut events = 0usize;
            for s in states {
                let played = s.drivers.first().is_some_and(|d| d.played.contains(&"ordinary-day"));
                if !played {
                    bad.push(format!("h{}: driver 0 did not play ordinary-day.json ({})", s.index, s.drivers.first().map_or(String::new(), |d| d.errors.join(", "))));
                    continue;
                }
                match s.owner.as_ref().and_then(|o| o.query("day", &json!({}))) {
                    Some(day) => match day.get("events").and_then(Value::as_array) {
                        Some(list) if !list.is_empty() => events += list.len(),
                        _ => bad.push(format!("h{}: the owner's day is empty", s.index)),
                    },
                    None => bad.push(format!("h{}: the owner's day view does not answer", s.index)),
                }
            }
            format!("{n} households: the ordinary day was played and the owners' day views hold {events} events")
        }
        Check::Flag => {
            let mut confirmed = 0usize;
            for s in states {
                if s.deductions == 0 {
                    bad.push(format!("h{}: no deduction was confirmed (flag seen: {}, wages posted: {}; {})", s.index, s.flag_seen, s.wages_posted, s.errors.join(", ")));
                } else {
                    confirmed += s.deductions;
                }
            }
            bad.extend(ev.deduction_missing.iter().cloned());
            format!("{n} households: {confirmed} deductions confirmed after the wages were posted, {} deduction rows in the pay books, the drivers list the same ids", ev.deduction_rows)
        }
    };
    if bad.is_empty() {
        Line::new(&id, true, summary)
    } else {
        Line::new(&id, false, format!("{summary}; {}", bad.iter().take(5).cloned().collect::<Vec<_>>().join("; ")))
    }
}

fn build_report(ctx: &RunCtx, states: &[HouseholdState], ev: &Evidence, restart: Option<&RestartOutcome>, started_unix_ms: i64, ended_unix_ms: i64) -> Report {
    let records = ctx.metrics.records();
    let mut took: Vec<u64> = records.iter().map(|r| r.took_ms).collect();
    took.sort_unstable();
    let mut live = LivenessEvidence { requests: records.len(), max_ms: took.last().copied().unwrap_or(0), p95_ms: percentile(&took, 95), ..Default::default() };
    for r in &records {
        let failed = r.error.is_some() || r.status.is_some_and(|s| s >= 500);
        let inside = ctx.metrics.in_window(r.at_ms, r.took_ms);
        if failed && inside {
            live.in_window += 1;
        } else if failed && r.status.is_some_and(|s| s >= 500) {
            live.violations.push(format!("{} {} {} answered {} at {} ms", r.who, r.method, r.path, r.status.unwrap_or(0), r.at_ms));
        }
        if r.took_ms > SLOW_REQUEST_MS {
            live.violations.push(format!("{} {} {} took {} ms", r.who, r.method, r.path, r.took_ms));
        }
    }
    let limit = ctx.deadline + THREAD_GRACE;
    for s in states {
        for (label, at) in std::iter::once((format!("h{}-owner", s.index), s.owner_finished)).chain(s.drivers.iter().enumerate().map(|(n, d)| (format!("h{}-driver{n}", s.index), d.finished))) {
            if at.is_some_and(|t| t > limit) {
                live.late_threads.push(label);
            }
        }
        live.thread_errors.extend(s.errors.iter().cloned());
        live.thread_errors.extend(s.drivers.iter().flat_map(|d| d.errors.iter().cloned()));
    }
    let retried = records.iter().filter(|r| r.attempt > 1 && r.idem.is_some()).count();
    let restart_ev = RestartEvidence {
        requested: ctx.config.restart_at.is_some(),
        command: restart.and_then(|r| r.command.clone()),
        retried,
        devices: ev.chains.len(),
        bad_devices: ev.chains.iter().filter(|(_, _, _, ok)| !ok).map(|(label, _, _, _)| format!("{label} is not contiguous or not complete")).collect(),
    };
    let properties = vec![
        isolation_line(&ev.isolation),
        money_line(&ev.money),
        convergence_line(&ev.convergence),
        liveness_line(&live),
        restart_line(&restart_ev),
    ];
    let checks = ctx.config.check.map(|c| check_line(states, ev, c)).into_iter().collect();
    let deductions: usize = states.iter().map(|s| s.deductions).sum();
    let errors: Vec<String> = live.thread_errors.iter().take(20).cloned().collect();
    Report {
        properties,
        checks,
        header: json!({
            "server": ctx.config.server,
            "households": ctx.config.households,
            "minutes": ctx.config.minutes,
            "restart_at_minute": ctx.config.restart_at,
            "check": ctx.config.check.map(Check::name),
            "strict_404": ctx.config.strict_404,
            "started_unix_ms": started_unix_ms,
            "ended_unix_ms": ended_unix_ms,
        }),
        stats: json!({
            "requests": records.len(),
            "resent_with_the_same_key": retried,
            "slowest_ms": live.max_ms,
            "p95_ms": live.p95_ms,
            "failures_inside_the_restart_window": live.in_window,
            "syncs": states.iter().map(|s| s.syncs).sum::<usize>(),
            "deductions_confirmed": deductions,
            "records_held_by_owners": ev.convergence.records,
            "pay_transactions": ev.money.transactions,
            "restart": restart.map(|r| json!({
                "command_exit": r.command.as_ref().map(|c| match c { Ok(code) => json!(code), Err(why) => json!(why) }),
                "started_ms": r.started_ms,
                "command_done_ms": r.command_done_ms,
                "server_back_after_ms": r.back_after_ms,
            })),
        }),
        errors,
    }
}
