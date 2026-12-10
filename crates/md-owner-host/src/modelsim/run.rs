//! Owner unit: md-p58-sim
//! The runs. `run_seed` plays one seed in time-travel mode (sequential, the server clock a number the run moves), checks the properties
//! after every operation, shrinks a failing sequence and returns it; `run_wall` plays many households on threads against a server in real
//! time, checking every minute and at the end. Both return a `RunReport` that `to_json` turns into the report of PLAN 4.1.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use md_types::ids::HouseholdId;
use serde_json::{Value, json};

use super::book::{ID_MAP, OpStat, PROPERTIES, PropBook, id_status, not_implemented_reason, op_json};
use super::exec::{Run, id_index};
use super::faults::{FaultRates, Shared};
use super::ops::{Op, OpKind, Spec, generate, spec_for};
use super::rng::SplitMix64;
use super::world::{Env, Hh, SimServer};
use crate::sim::now_ms;

/// The most replays a shrink makes (each is a whole new household set).
pub const SHRINK_REPLAYS: usize = 60;

/// One failing sequence: the operations kept after the shrink, by their place in the drawn list.
#[derive(Clone, Debug)]
pub struct Shrunk {
    pub property: &'static str,
    pub evidence: String,
    pub kept: Vec<usize>,
    pub replays: usize,
    pub described: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct SeedOutcome {
    pub seed: u64,
    pub households: usize,
    pub ops_drawn: usize,
    pub ops_played: usize,
    pub specs: Vec<Spec>,
    pub book: PropBook,
    pub stats: BTreeMap<&'static str, OpStat>,
    pub shrunk: Option<Shrunk>,
    /// The failure is the same kind as the one an earlier seed of the run already shrunk (its signature), so it is not shrunk again.
    pub same_as: Option<String>,
    pub latencies: Vec<u32>,
    pub counts: Value,
    pub millis: u64,
    pub replay_of: Option<String>,
}

#[derive(Default)]
pub struct RunReport {
    pub mode: &'static str,
    pub outcomes: Vec<SeedOutcome>,
    pub book: PropBook,
    pub stats: BTreeMap<&'static str, OpStat>,
    pub counts: Value,
    pub latency: (u64, u64, u64, usize),
    pub latencies: Vec<u32>,
    pub rates: Option<FaultRates>,
    pub extra: Value,
    pub specs: Vec<Spec>,
}

fn merge_stats(into: &mut BTreeMap<&'static str, OpStat>, from: &BTreeMap<&'static str, OpStat>) {
    for (name, s) in from {
        let t = into.entry(name).or_default();
        t.run += s.run;
        t.refused_as_expected += s.refused_as_expected;
        t.skipped += s.skipped;
        t.deferred += s.deferred;
        t.not_implemented += s.not_implemented;
        t.not_run += s.not_run;
        t.broke_rule += s.broke_rule;
    }
}

fn describe(op: &Op, index: usize) -> String {
    format!("#{index} household {} {:?}{}", op.household, op.kind, op.fault.map_or(String::new(), |f| format!(" with fault {}", f.name())))
}

/// Takes what the transports kept (SP4, SP9) into the book once a run is over.
fn fold_shared(book: &mut PropBook, shared: &Shared) {
    let counts = &shared.counts;
    let replays = counts.replays_compared.load(Ordering::Relaxed);
    let requests = counts.requests.load(Ordering::Relaxed);
    let (n, list) = shared.idempotency_violations();
    book.props.entry("SP4").or_default().checked += replays;
    if n > 0 {
        let known = list.iter().filter(|t| book.known.iter().any(|(p, m)| *p == "SP4" && t.contains(m))).count() as u64;
        let stat = book.props.entry("SP4").or_default();
        stat.failed += n;
        stat.known += known;
        stat.evidence.extend(list.into_iter().take(8usize.saturating_sub(stat.evidence.len())));
    }
    let (n, list) = shared.liveness_violations();
    book.props.entry("SP9").or_default().checked += requests;
    if n > 0 {
        let stat = book.props.entry("SP9").or_default();
        stat.failed += n;
        stat.evidence.extend(list.into_iter().take(8usize.saturating_sub(stat.evidence.len())));
    }
}

/// The knobs of one play of a sequence.
struct Knobs {
    full_every: usize,
    step_ms: i64,
    sabotage: bool,
    known: &'static [(&'static str, &'static str)],
}

impl TravelConfig {
    fn knobs(&self) -> Knobs {
        Knobs { full_every: self.full_every, step_ms: self.step_ms, sabotage: self.sabotage, known: self.known }
    }
}

type Played = (PropBook, BTreeMap<&'static str, OpStat>, Vec<Spec>, Arc<Shared>, usize);

/// Plays `ops` (each with its place in the drawn list) on `households` fresh households of `seed`.
fn play(server: &SimServer, seed: u64, households: usize, ops: &[(usize, Op)], data_dir: &Path, knobs: &Knobs) -> Played {
    let (full_every, step_ms) = (knobs.full_every, knobs.step_ms);
    let shared = Shared::new(200);
    let env = Env { server: server.clone(), shared: shared.clone(), data_dir: data_dir.to_path_buf(), step_ms, seed, sabotage: knobs.sabotage };
    let mut book = PropBook { known: knobs.known.to_vec(), ..PropBook::default() };
    let mut stats: BTreeMap<&'static str, OpStat> = BTreeMap::new();
    let mut hhs: Vec<Hh> = (0..households).map(|i| Hh::new(i, spec_for(seed, i))).collect();
    for h in &mut hhs {
        h.setup(&env, &mut book);
        h.check_cheap(&mut book);
    }
    let specs: Vec<Spec> = hhs.iter().map(|h| h.spec).collect();
    let mut played = 0usize;
    for (n, (index, op)) in ops.iter().enumerate() {
        let at = op.household as usize % hhs.len().max(1);
        let others = id_index(&hhs);
        let foreign: Option<HouseholdId> = if hhs.len() > 1 { hhs.get((at + 1) % hhs.len()).and_then(|h| h.id) } else { None };
        let mut rng = SplitMix64::derive(seed, 0x0e1 ^ (*index as u64).wrapping_mul(0x9E37_79B9));
        if let Some(h) = hhs.get_mut(at) {
            let mut run = Run { env: &env, book: &mut book, stats: &mut stats, foreign, others: &others, op_index: *index };
            let touched = h.apply(&mut run, op, &mut rng);
            played += 1;
            let wanted = touched && full_every > 0 && (n + 1) % full_every == 0;
            if wanted && h.setup_error.is_none() {
                book.at_op = *index;
                h.quiesce(&env);
                h.check_server(&env, &mut book);
            }
        }
        if env.server.can_travel() {
            env.server.advance(step_ms);
        }
    }
    // The end: every household brought to rest and checked in full, isolation included.
    let others = id_index(&hhs);
    book.at_op = ops.last().map_or(0, |(i, _)| *i + 1);
    for at in 0..hhs.len() {
        let foreign: Option<HouseholdId> = if hhs.len() > 1 { hhs.get((at + 1) % hhs.len()).and_then(|h| h.id) } else { None };
        if let Some(h) = hhs.get_mut(at)
            && h.setup_error.is_none()
        {
            for slot in &mut h.drivers {
                slot.link.set_offline(false);
            }
            h.quiesce(&env);
            h.check_server(&env, &mut book);
            let foreign = foreign.unwrap_or_else(|| HouseholdId::from_u128(h.id.map_or(1, |x| x.as_u128()) ^ 0x5eed_0000_0000_0000_0000_0000_0000_0001));
            h.check_isolation(&env, &mut book, foreign, &others);
            h.check_cheap(&mut book);
        }
    }
    fold_shared(&mut book, &shared);
    (book, stats, specs, shared, played)
}

fn fresh_dir(base: &Path, name: &str) -> PathBuf {
    let dir = base.join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// The seed's operations, restricted to `keep` when a regression names a shrunk list.
fn drawn(seed: u64, count: usize, households: usize, clock: bool, rates: &FaultRates, keep: Option<&[usize]>) -> Vec<(usize, Op)> {
    let all = generate(seed, count, households, clock, rates);
    all.into_iter().enumerate().filter(|(i, _)| keep.is_none_or(|k| k.contains(i))).collect()
}

/// Everything a time-travel run needs besides the server.
#[derive(Clone)]
pub struct TravelConfig {
    pub households: usize,
    pub ops: usize,
    pub rates: FaultRates,
    pub data_dir: PathBuf,
    /// A full check (quiet, server reads) after every this-many operations; 1 is after every one.
    pub full_every: usize,
    pub step_ms: i64,
    /// Shrinks a failing seed (at most `SHRINK_REPLAYS` replays).
    pub shrink: bool,
    /// A deliberately broken property, to show the checks fail (a test sets it).
    pub sabotage: bool,
    /// Findings already reported, so a run can tell them from anything new: `(property, text in the evidence)`.
    pub known: &'static [(&'static str, &'static str)],
}

/// Plays one seed without shrinking; returns the outcome and the operations it played.
fn play_seed(server: &SimServer, cfg: &TravelConfig, seed: u64, keep: Option<&[usize]>, replay_of: Option<String>) -> (SeedOutcome, Vec<(usize, Op)>) {
    let began = Instant::now();
    let ops = drawn(seed, cfg.ops, cfg.households, server.can_travel(), &cfg.rates, keep);
    let dir = fresh_dir(&cfg.data_dir, &format!("seed{seed}"));
    let (book, stats, specs, shared, played) = play(server, seed, cfg.households, &ops, &dir, &cfg.knobs());
    let _ = std::fs::remove_dir_all(&dir);
    let outcome = SeedOutcome {
        latencies: shared.latencies(),
        counts: shared.counts.to_json(),
        seed,
        households: cfg.households,
        ops_drawn: cfg.ops,
        ops_played: played,
        specs,
        book,
        stats,
        shrunk: None,
        same_as: None,
        millis: u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX),
        replay_of,
    };
    (outcome, ops)
}

/// What a failure is called when deciding whether it was seen before: the property and the kind of the operation it failed at.
fn signature(book: &PropBook, ops: &[(usize, Op)]) -> String {
    let (prop, _, at) = first_failed_prop(book);
    let kind = at.and_then(|i| ops.iter().find(|(n, _)| *n == i)).map_or("setup", |(_, op)| op.kind.name());
    format!("{prop}:{kind}")
}

/// Plays one seed; when it fails and `cfg.shrink`, shrinks the failing sequence.
pub fn run_seed(server: &SimServer, cfg: &TravelConfig, seed: u64, keep: Option<&[usize]>, replay_of: Option<String>) -> SeedOutcome {
    let (mut outcome, ops) = play_seed(server, cfg, seed, keep, replay_of);
    if outcome.book.failed() && cfg.shrink {
        outcome.shrunk = Some(shrink(server, cfg, seed, &ops, &outcome.book));
    }
    outcome
}

fn first_failed_prop(book: &PropBook) -> (&'static str, String, Option<usize>) {
    if let Some(f) = &book.first_failure {
        return (f.property, f.detail.clone(), Some(f.op_index));
    }
    let id = book.props.iter().find(|(_, s)| s.failed > 0).map(|(id, s)| (*id, s.evidence.first().cloned().unwrap_or_default()));
    id.map_or(("SP9", String::new(), None), |(id, e)| (id, e, None))
}

/// The shrink of LR 2.4: cut everything after the failing operation, then delete operations from the end, then chunks of the rest down to one
/// at a time, replaying each candidate on fresh households and keeping the deletion only when the same property still fails.
fn shrink(server: &SimServer, cfg: &TravelConfig, seed: u64, ops: &[(usize, Op)], failed: &PropBook) -> Shrunk {
    let (property, evidence, at) = first_failed_prop(failed);
    let mut kept: Vec<(usize, Op)> = match at {
        Some(index) => ops.iter().filter(|(i, _)| *i <= index).copied().collect(),
        None => ops.to_vec(),
    };
    let mut replays = 0usize;
    let still_fails = |candidate: &[(usize, Op)], replays: &mut usize| -> bool {
        if *replays >= SHRINK_REPLAYS {
            return false;
        }
        *replays += 1;
        let dir = fresh_dir(&cfg.data_dir, &format!("shrink{seed}-{replays}"));
        let (book, ..) = play(server, seed, cfg.households, candidate, &dir, &cfg.knobs());
        let _ = std::fs::remove_dir_all(&dir);
        book.props.get(property).is_some_and(|s| s.failed > 0)
    };
    // From the end: while the last operation can go, it goes.
    while !kept.is_empty() {
        let candidate = &kept[..kept.len() - 1];
        if still_fails(candidate, &mut replays) {
            kept.pop();
        } else {
            break;
        }
    }
    // Then chunks, halving down to one at a time (delta debugging): a chunk that can go, goes.
    let mut chunk = (kept.len() / 2).max(1);
    loop {
        let mut i = 0usize;
        while i < kept.len() {
            let end = (i + chunk).min(kept.len());
            let mut candidate = kept.clone();
            candidate.drain(i..end);
            if still_fails(&candidate, &mut replays) {
                kept = candidate;
            } else {
                i += chunk;
            }
        }
        if chunk == 1 || replays >= SHRINK_REPLAYS {
            break;
        }
        chunk = (chunk / 2).max(1);
    }
    Shrunk { property, evidence, kept: kept.iter().map(|(i, _)| *i).collect(), replays, described: kept.iter().map(|(i, op)| describe(op, *i)).collect() }
}

// ---- the regressions file ------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Regression {
    pub seed: u64,
    pub households: usize,
    pub ops: usize,
    pub keep: Option<Vec<usize>>,
    pub note: String,
}

/// One line is `seed=<n> households=<h> ops=<n> [keep=<i,j,...>] [# note]`; blank lines and lines starting with `#` are comments.
pub fn parse_regressions(text: &str) -> Vec<Regression> {
    text.lines()
        .filter_map(|line| {
            let (body, note) = line.split_once('#').map_or((line, ""), |(b, n)| (b, n.trim()));
            let body = body.trim();
            if body.is_empty() {
                return None;
            }
            let mut fields: HashMap<&str, &str> = HashMap::new();
            for part in body.split_whitespace() {
                if let Some((k, v)) = part.split_once('=') {
                    fields.insert(k, v);
                }
            }
            let seed = fields.get("seed")?.parse().ok()?;
            let households = fields.get("households").and_then(|v| v.parse().ok()).unwrap_or(3);
            let ops = fields.get("ops").and_then(|v| v.parse().ok()).unwrap_or(100);
            let keep = fields.get("keep").map(|v| v.split(',').filter_map(|n| n.parse().ok()).collect());
            Some(Regression { seed, households, ops, keep, note: note.to_owned() })
        })
        .collect()
}

pub fn format_regression(r: &Regression) -> String {
    let keep = r.keep.as_ref().map_or(String::new(), |k| format!(" keep={}", k.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")));
    format!("seed={} households={} ops={}{keep}{}", r.seed, r.households, r.ops, if r.note.is_empty() { String::new() } else { format!(" # {}", r.note) })
}

/// Appends the shrunk failure of `outcome` to the regressions file (once: a line already there is not added again).
pub fn record_regression(path: &Path, outcome: &SeedOutcome) -> std::io::Result<bool> {
    let Some(s) = &outcome.shrunk else { return Ok(false) };
    let line = format_regression(&Regression { seed: outcome.seed, households: outcome.households, ops: outcome.ops_drawn, keep: Some(s.kept.clone()), note: format!("{}: {}", s.property, s.evidence.chars().take(100).collect::<String>().replace('\n', " ")) });
    let have = std::fs::read_to_string(path).unwrap_or_default();
    let key = line.split(" # ").next().unwrap_or("").to_owned();
    if have.lines().any(|l| l.split(" # ").next().unwrap_or("") == key) {
        return Ok(false);
    }
    let mut text = have;
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&line);
    text.push('\n');
    std::fs::write(path, text)?;
    Ok(true)
}

/// Replays every line of the regressions file, then plays `seeds`.
pub fn run_time_travel(server: &SimServer, cfg: &TravelConfig, regressions: &[Regression], seeds: std::ops::RangeInclusive<u64>) -> RunReport {
    let mut report = RunReport { mode: "time-travel", rates: Some(cfg.rates), ..RunReport::default() };
    let mut seen: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    let mut one_seed = |report: &mut RunReport, cfg: &TravelConfig, seed: u64, keep: Option<&[usize]>, replay_of: Option<String>| {
        let (mut outcome, ops) = play_seed(server, cfg, seed, keep, replay_of);
        if outcome.book.failed() && cfg.shrink {
            let sig = signature(&outcome.book, &ops);
            if let Some(first) = seen.get(&sig) {
                outcome.same_as = Some(format!("{sig}, shrunk at seed {first}"));
            } else {
                seen.insert(sig, seed);
                outcome.shrunk = Some(shrink(server, cfg, seed, &ops, &outcome.book));
            }
        }
        absorb(report, outcome);
    };
    for r in regressions {
        let one = TravelConfig { households: r.households, ops: r.ops, ..cfg.clone() };
        one_seed(&mut report, &one, r.seed, r.keep.as_deref(), Some(format_regression(r)));
    }
    for seed in seeds {
        one_seed(&mut report, cfg, seed, None, None);
    }
    report
}

fn absorb(report: &mut RunReport, mut outcome: SeedOutcome) {
    report.latencies.append(&mut std::mem::take(&mut outcome.latencies));
    if let (Some(total), Some(add)) = (report.counts.as_object_mut(), outcome.counts.as_object()) {
        for (k, v) in add {
            let sum = total.get(k).and_then(Value::as_u64).unwrap_or(0) + v.as_u64().unwrap_or(0);
            total.insert(k.clone(), json!(sum));
        }
    } else {
        report.counts = outcome.counts.clone();
    }
    report.latency = super::faults::summarize(&report.latencies);
    report.book.merge(&outcome.book);
    merge_stats(&mut report.stats, &outcome.stats);
    report.specs.extend(outcome.specs.iter().copied());
    report.outcomes.push(outcome);
}

// ---- wall mode ---------------------------------------------------------------------------------------------------------------

#[derive(Clone)]
pub struct WallConfig {
    pub seed: u64,
    pub households: usize,
    pub minutes: f64,
    pub rates: FaultRates,
    pub data_dir: PathBuf,
    /// The pause between a household's operations: drawn from this range, in ms.
    pub think_ms: (u64, u64),
    /// The server is restarted by the hook every this many minutes.
    pub restart_every_min: Option<f64>,
    /// A second hook, run once at this minute (the PostgreSQL restart of PLAN 6.2).
    pub db_restart: Option<(f64, super::world::RestartHook)>,
    /// A full check of each household this often (PLAN: every minute).
    pub check_every: Duration,
}

struct Wall {
    book: PropBook,
    stats: BTreeMap<&'static str, OpStat>,
    ops_played: usize,
    specs: Vec<Spec>,
}

fn household_thread(env: &Env, cfg: &WallConfig, index: usize, deadline: Instant, others: &HashMap<String, usize>, foreign: Option<HouseholdId>) -> Wall {
    let mut book = PropBook::default();
    let mut stats: BTreeMap<&'static str, OpStat> = BTreeMap::new();
    let spec = spec_for(cfg.seed, index);
    let mut hh = Hh::new(index, spec);
    hh.setup(env, &mut book);
    hh.check_cheap(&mut book);
    let mut rng = SplitMix64::derive(cfg.seed, 0x7a11 ^ (index as u64).wrapping_mul(0x9E37_79B9));
    let batch = generate(cfg.seed ^ ((index as u64) << 20), 2_000, 1, false, &cfg.rates);
    let mut played = 0usize;
    let mut next_check = Instant::now() + cfg.check_every;
    let mut n = 0usize;
    while Instant::now() < deadline && hh.setup_error.is_none() {
        let Some(op) = batch.get(n % batch.len().max(1)) else { break };
        let op = Op { household: 0, ..*op };
        let mut run = Run { env, book: &mut book, stats: &mut stats, foreign, others, op_index: n };
        let _ = hh.apply(&mut run, &op, &mut rng);
        played += 1;
        n += 1;
        if Instant::now() >= next_check {
            next_check = Instant::now() + cfg.check_every;
            book.at_op = n;
            hh.quiesce(env);
            hh.check_server(env, &mut book);
        }
        let think = rng.range(cfg.think_ms.0, cfg.think_ms.1.max(cfg.think_ms.0));
        std::thread::sleep(Duration::from_millis(think));
    }
    // The end: quiet, then everything.
    if hh.setup_error.is_none() {
        book.at_op = n;
        for slot in &mut hh.drivers {
            slot.link.set_offline(false);
        }
        hh.quiesce(env);
        hh.check_server(env, &mut book);
        let foreign = foreign.unwrap_or_else(|| HouseholdId::from_u128(hh.id.map_or(1, |x| x.as_u128()) ^ 0x5eed_0000_0000_0000_0000_0000_0000_0001));
        hh.check_isolation(env, &mut book, foreign, others);
        hh.check_cheap(&mut book);
    }
    Wall { book, stats, ops_played: played, specs: vec![spec] }
}

/// Plays `cfg.households` households on threads for `cfg.minutes` against `server`.
pub fn run_wall(server: &SimServer, cfg: &WallConfig) -> RunReport {
    let shared = Shared::new(1);
    let env = Env { server: server.clone(), shared: shared.clone(), data_dir: cfg.data_dir.clone(), step_ms: 0, seed: cfg.seed, sabotage: false };
    let began = Instant::now();
    let run_for = Duration::from_secs_f64(cfg.minutes * 60.0);
    let deadline = began + run_for;
    let done = Arc::new(AtomicBool::new(false));
    let finished = Arc::new(AtomicUsize::new(0));
    let mut report = RunReport { mode: "wall", rates: Some(cfg.rates), ..RunReport::default() };
    let _ = std::fs::create_dir_all(&cfg.data_dir);
    let mut restarts = 0usize;
    let mut restart_errors: Vec<String> = Vec::new();
    // Ids are not known until sign-up; the leak search is given the households' foreign ids it can know in advance (none), the probes use a derived id.
    let others: HashMap<String, usize> = HashMap::new();
    let walls: Vec<Wall> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..cfg.households)
            .map(|i| {
                let (env, others, finished) = (&env, &others, finished.clone());
                scope.spawn(move || {
                    let wall = household_thread(env, cfg, i, deadline, others, None);
                    finished.fetch_add(1, Ordering::SeqCst);
                    wall
                })
            })
            .collect();
        // The restarts of the server (and the one of the database) run from this thread while the households work.
        let mut next_restart = cfg.restart_every_min.map(|m| began + Duration::from_secs_f64(m * 60.0));
        let mut db_hook = cfg.db_restart.clone().map(|(m, hook)| (began + Duration::from_secs_f64(m * 60.0), hook));
        while finished.load(Ordering::SeqCst) < cfg.households && !done.load(Ordering::SeqCst) {
            let now = Instant::now();
            if let (Some(at), Some(hook)) = (next_restart, server.restart.as_ref())
                && now >= at
                && now < deadline
            {
                env.shared.windows.open();
                restarts += 1;
                if let Err(e) = hook() {
                    restart_errors.push(format!("server restart {restarts}: {e}"));
                }
                env.shared.windows.close();
                next_restart = cfg.restart_every_min.map(|m| Instant::now() + Duration::from_secs_f64(m * 60.0));
            }
            if let Some((at, hook)) = db_hook.take() {
                if now >= at && now < deadline {
                    env.shared.windows.open();
                    if let Err(e) = hook() {
                        restart_errors.push(format!("database restart: {e}"));
                    }
                    env.shared.windows.close();
                } else {
                    db_hook = Some((at, hook));
                }
            }
            // A thread still running 90 s after the deadline is stuck (SP9).
            if now > deadline + Duration::from_secs(90) {
                restart_errors.push(format!("SP9: {} household threads still running 90 s after the deadline", cfg.households - finished.load(Ordering::SeqCst)));
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        handles.into_iter().map(|h| h.join().unwrap_or_else(|_| Wall { book: PropBook::default(), stats: BTreeMap::new(), ops_played: 0, specs: Vec::new() })).collect()
    });
    done.store(true, Ordering::SeqCst);
    let mut played = 0usize;
    for w in walls {
        report.book.merge(&w.book);
        merge_stats(&mut report.stats, &w.stats);
        report.specs.extend(w.specs);
        played += w.ops_played;
    }
    for e in &restart_errors {
        report.book.fail("SP9", e.clone());
    }
    fold_shared(&mut report.book, &shared);
    report.counts = shared.counts.to_json();
    report.latency = shared.latency_summary();
    report.extra = json!({
        "households": cfg.households, "minutes": cfg.minutes, "ops_played": played, "server_restarts": restarts, "windows": shared.windows.count(),
        "elapsed_s": began.elapsed().as_secs_f64(), "think_ms": [cfg.think_ms.0, cfg.think_ms.1],
    });
    report
}

// ---- the report --------------------------------------------------------------------------------------------------------------

/// What the engine needs from elsewhere and does not have: changes it did not make (PLAN: listed with file:line, never made here).
pub const NEEDED_ELSEWHERE: &[(&str, &str)] = &[
    ("crates/md-server/src/routes.rs:4304", "build_server() fixes the clock with system_clock(); an in-process server with a fake clock is assembled by the test from the same public parts (int_modelsim.rs), and any change to build_server is not mirrored there"),
    ("crates/md-owner-host/src/owner_sim.rs:261", "OwnerSim::handle / write_all / sync stamp records with now_ms() (the machine clock); in time-travel mode owner records carry real time while the server clock is the fake one"),
    ("crates/md-client/src/device.rs:581", "Device offers get_json and post_json only: no DELETE (revoke a driver's key, route routes.rs:1121) and no second-phone enrolment, so those operations are NOT-IMPLEMENTED"),
    ("crates/md-client/src/scenario.rs:15", "no K5 writer for the end of duty, an emergency, a leave request, a payout answer (Received / Not received) or a geofence crossing"),
    ("crates/md-owner/src/replica.rs:128", "Replica::driver holds one driver (the first other device that wrote); confirm_deduction and the pay book use it, so a household of several drivers books to one"),
    ("crates/md-ledger/src/x_record_kinds_2.rs:22", "the pay-book wire form carries account codes only (one set of driver accounts per household); per-driver books cannot be told apart on the server"),
    ("crates/md-owner/src/replica.rs:357", "one profile_accepted record accepts every pending profile older than it; the owner's accept_profile names no driver"),
];

pub fn to_json(report: &RunReport, commit: &str, started_unix_ms: i64) -> Value {
    let book = &report.book;
    let mut props = serde_json::Map::new();
    for (id, text) in PROPERTIES {
        let stat = book.props.get(id).cloned().unwrap_or_default();
        props.insert(
            id.to_owned(),
            json!({ "status": book.status(id), "statement": text, "checked": stat.checked, "failed": stat.failed, "failed_known": stat.known, "observed": stat.observed, "evidence": stat.evidence, "observations": stat.observations }),
        );
    }
    for extra in ["OPX", "SETUP"] {
        if let Some(stat) = book.props.get(extra) {
            props.insert(extra.to_owned(), json!({ "status": book.status(extra), "statement": if extra == "OPX" { "operation expectations that are no SP: forbidden moves refused, a pay run once, find sessions" } else { "household setup (sign-up, joins, acceptance, wages)" }, "checked": stat.checked, "failed": stat.failed, "observed": stat.observed, "evidence": stat.evidence, "observations": stat.observations }));
        }
    }
    let ids: Vec<Value> = ID_MAP
        .iter()
        .map(|(id, p, o)| {
            let (status, why) = id_status(book, &report.stats, p, o);
            json!({ "id": id, "status": status, "why": why, "properties": p, "operations": o })
        })
        .collect();
    let mut stats = report.stats.clone();
    for name in OpKind::ALL_NAMES {
        stats.entry(name).or_default();
    }
    let not_implemented: Vec<Value> = OpKind::ALL_NAMES.iter().filter_map(|n| not_implemented_reason(n).map(|why| json!({ "operation": n, "reason": why }))).collect();
    let shape = |f: fn(&Spec) -> u8, v: u8| report.specs.iter().filter(|s| f(s) == v).count();
    let seeds: Vec<Value> = report
        .outcomes
        .iter()
        .map(|o| {
            json!({
                "seed": o.seed, "households": o.households, "ops_drawn": o.ops_drawn, "ops_played": o.ops_played, "millis": o.millis,
                "replay_of": o.replay_of, "failed": o.book.failed(), "same_failure_as": o.same_as,
                "shrunk": o.shrunk.as_ref().map(|s| json!({ "property": s.property, "evidence": s.evidence, "kept": s.kept, "replays": s.replays, "sequence": s.described })),
            })
        })
        .collect();
    let (p50, p95, max, n) = report.latency;
    json!({
        "tool": "md-modelsim", "mode": report.mode, "commit": commit, "started_unix_ms": started_unix_ms, "finished_unix_ms": now_ms(),
        "seeds": seeds,
        "sizes": { "households_played": report.specs.len(), "drivers_1": shape(|s| s.drivers, 1), "drivers_2": shape(|s| s.drivers, 2), "drivers_3": shape(|s| s.drivers, 3),
                   "owners_2": shape(|s| s.owners, 2), "vehicles_2": shape(|s| s.vehicles, 2), "run": report.extra },
        "properties": props, "definition_ids": ids, "operations": op_json(&stats), "not_implemented": not_implemented,
        "latency_ms": { "p50": p50, "p95": p95, "max": max, "requests_timed": n },
        "faults": { "rates": report.rates.map(|r| r.to_json()), "counts": report.counts },
        "needed_elsewhere": NEEDED_ELSEWHERE.iter().map(|(at, why)| json!({ "at": at, "why": why })).collect::<Vec<_>>(),
        "pass": !book.failed(),
    })
}

/// A line per property for the console: `<id> PASS|FAIL|OBSERVED|NOT-RUN <checked> checks, <failed> failed`.
pub fn lines(report: &RunReport) -> Vec<String> {
    PROPERTIES
        .iter()
        .map(|(id, _)| {
            let s = report.book.props.get(id).cloned().unwrap_or_default();
            format!("{id} {} {} checks, {} failed, {} observed", report.book.status(id), s.checked, s.failed, s.observed)
        })
        .collect()
}

/// The seed's counts of the first line a failure printed, for the test's panic message.
pub fn failure_text(report: &RunReport) -> String {
    let mut out = Vec::new();
    for o in &report.outcomes {
        if !o.book.failed() {
            continue;
        }
        let first = first_failed_prop(&o.book);
        out.push(format!("seed {}: {} {}{}", o.seed, first.0, first.1, o.shrunk.as_ref().map_or(String::new(), |s| format!(" (shrunk to {} operations in {} replays: {})", s.kept.len(), s.replays, s.described.join(" | ")))));
    }
    out.join("\n")
}
