//! Owner unit: md-p58-sim
//! modelsim: the seeded, model-based simulation of whole households against the real md-server (PLAN 4.1-4.4 of
//! `docs/plan/TEST-PLAN-FULL.md`). It extends the test vehicle (`OwnerSim`, `DriverSim`, `FileKeyStore`, the loadsim probes) with:
//!
//! - a seed (SplitMix64, `rng`) from which every choice is drawn, so a seed names a run;
//! - operations with preconditions (`ops`, `exec`), each reaching DEFINITION ids, and a NOT-IMPLEMENTED list for those that have no route or writer;
//! - a fault transport (`faults`): lost requests, lost responses, duplicate and late delivery, delay, an offline switch per device;
//! - per-device clock offsets, and a fake server clock the run moves in time-travel mode (the server is the caller's: `world::SimServer`);
//! - a light reference model and ten properties SP1-SP10 (`world`, `props`, `book`);
//! - the runs (`run`): time-travel (sequential, shrinking a failure and appending it to `seeds/regressions.txt`) and wall (threads, minute checks).
//!
//! Entry points: the test target `tests/it/int_modelsim.rs` (time-travel, an in-process server on PostgreSQL with a shared fake clock) and the
//! binary `md-modelsim` (wall mode against a running server). `md-faultproxy` is the separate proxy for the emulator and phone runs.

pub mod book;
pub mod exec;
pub mod faults;
pub mod ops;
pub mod props;
pub mod proxy;
pub mod rng;
pub mod run;
pub mod world;

pub use book::{PropBook, PROPERTIES};
pub use faults::{Fault, FaultRates, FaultTransport, Link, Shared};
pub use ops::{Op, OpKind, Spec, generate, spec_for};
pub use rng::SplitMix64;
pub use run::{
    NEEDED_ELSEWHERE, Regression, RunReport, SeedOutcome, TravelConfig, WallConfig, failure_text, format_regression, lines, parse_regressions, record_regression, run_seed, run_time_travel, run_wall,
    to_json,
};
pub use world::{RestartHook, SimServer};

/// The commit of the working folder, for the report (`unknown` when git cannot say).
pub fn commit_id() -> String {
    if let Ok(v) = std::env::var("MD_COMMIT")
        && !v.is_empty()
    {
        return v;
    }
    std::process::Command::new("git")
        .args(["rev-parse", "--short=12", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}
