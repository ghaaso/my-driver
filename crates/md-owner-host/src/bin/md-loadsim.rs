//! Owner unit: md-x-int-host
//! md-loadsim: the multi-user simulation over the real socket (INTEGRATION-PLAN section 11).
//!
//! ```text
//! md-loadsim --server <url> [--households N] [--minutes M] [--restart-at <minute>] [--report <file.json>]
//!            [--check pairing|day|flag] [--restart-cmd "<command line>"] [--scenarios <dir>] [--data-dir <dir>] [--strict-404]
//! ```
//!
//! Prints one `<id> PASS|FAIL <evidence>` line per property (isolation, money, convergence, liveness, restart) and for `--check`, writes
//! the same lines as JSON to `--report`, and exits 0 when every line is PASS, 1 when one is FAIL, 2 for a usage error.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use md_owner_host::cli::Args;
use md_owner_host::loadsim::{Check, Config, Restart, run};
use md_owner_host::sim::SimError;

const USAGE: &str = "usage: md-loadsim --server <url> [--households N] [--minutes M] [--restart-at <minute>] [--report <file.json>]\n                  [--check pairing|day|flag] [--restart-cmd \"<command line>\"] [--scenarios <dir>] [--data-dir <dir>] [--strict-404]\n                  [--owner-tick-ms N] [--driver-tick-ms N]";
const MAX_SCENARIO_BYTES: u64 = 4 * 1024 * 1024;

fn read_scenario(dir: &std::path::Path, name: &str) -> Result<String, SimError> {
    let path = dir.join(name);
    let io = |e: std::io::Error| SimError::Io(format!("{}: {e}", path.display()));
    if std::fs::metadata(&path).map_err(io)?.len() > MAX_SCENARIO_BYTES {
        return Err(SimError::Usage(format!("{} is larger than {MAX_SCENARIO_BYTES} bytes", path.display())));
    }
    std::fs::read_to_string(&path).map_err(io)
}

fn main_inner(argv: &[String]) -> Result<i32, SimError> {
    let args = Args::parse(argv, &["server", "households", "minutes", "restart-at", "report", "check", "restart-cmd", "scenarios", "data-dir", "owner-tick-ms", "driver-tick-ms"], &["strict-404"])?;
    if !args.positional.is_empty() {
        return Err(SimError::Usage(format!("unexpected word {:?}", args.positional.first().cloned().unwrap_or_default())));
    }
    let server = args.require("server")?;
    let own_dir = args.get("data-dir").is_none();
    let data_dir = args.get("data-dir").map_or_else(|| std::env::temp_dir().join(format!("md-loadsim-{}", std::process::id())), PathBuf::from);
    let mut config = Config::new(server, data_dir.clone());
    if let Some(n) = args.number::<usize>("households")? {
        config.households = n;
    }
    if let Some(m) = args.number::<f64>("minutes")? {
        config.minutes = m;
    }
    config.restart_at = args.number::<f64>("restart-at")?;
    config.report = args.get("report").map(PathBuf::from);
    config.strict_404 = args.has("strict-404");
    if let Some(name) = args.get("check") {
        config.check = Some(Check::parse(name).ok_or_else(|| SimError::Usage(format!("--check {name:?} is not pairing, day or flag")))?);
    }
    if let Some(cmd) = args.get("restart-cmd") {
        config.restart = Restart::Command(cmd.split_whitespace().map(str::to_owned).collect());
    }
    if let Some(ms) = args.number::<u64>("owner-tick-ms")? {
        config.owner_tick = Duration::from_millis(ms.max(50));
    }
    if let Some(ms) = args.number::<u64>("driver-tick-ms")? {
        config.driver_tick = Duration::from_millis(ms.max(50));
    }
    if let Some(dir) = args.get("scenarios") {
        let dir = PathBuf::from(dir);
        config.ordinary_day = read_scenario(&dir, "ordinary-day.json")?;
        config.flag_day = read_scenario(&dir, "flag-day.json")?;
    }
    let report_path = config.report.clone();
    let outcome = run(config);
    if own_dir {
        // The folder was made for this run (keys and databases of simulated devices); nothing in it is wanted afterwards.
        let _ = std::fs::remove_dir_all(&data_dir);
    }
    let report = outcome?;
    for line in report.text_lines() {
        println!("{line}");
    }
    if let Some(path) = report_path {
        let text = serde_json::to_string_pretty(&report.to_json()).map_err(|e| SimError::Io(format!("the report: {e}")))?;
        std::fs::write(&path, text + "\n").map_err(|e| SimError::Io(format!("{}: {e}", path.display())))?;
    }
    Ok(report.exit_code())
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match main_inner(&argv) {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(e) => {
            eprintln!("md-loadsim: {e}");
            if matches!(e, SimError::Usage(_)) {
                eprintln!("{USAGE}");
            }
            ExitCode::from(u8::try_from(e.exit_code()).unwrap_or(1))
        }
    }
}
