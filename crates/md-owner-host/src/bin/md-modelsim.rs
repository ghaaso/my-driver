//! Owner unit: md-p58-sim
//! md-modelsim: the wall-clock run of the seeded simulation (PLAN 4.1, 4.5) against a running md-server.
//!
//! ```text
//! md-modelsim --server <url> [--seed N] [--households N] [--minutes M] [--report <file.json>] [--data-dir <dir>]
//!             [--think-ms LO,HI] [--no-faults] [--restart-every-min M] [--restart-cmd "<command line>"]
//!             [--db-restart-at M --db-restart-cmd "<command line>"] [--check-every-s N]
//! ```
//!
//! Every household is its own thread (an owner and one to three drivers on real sockets, real key files); each draws its operations from the
//! seed and takes a pause between them. The server restart command (when `--restart-every-min` is given) runs from a thread of its own, and
//! failures inside its window are allowed. At the end, and every `--check-every-s` seconds (60), each household is brought to rest and the
//! properties SP1-SP9 are checked; SP10 is counted. Prints one line per property and writes the JSON report. Exit status: 0 when no property failed,
//! 1 when one did, 2 for a usage error.

use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::Arc;
use std::time::Duration;

use md_owner_host::cli::Args;
use md_owner_host::modelsim::{self, FaultRates, SimServer, WallConfig};
use md_owner_host::sim::{SimError, now_ms};

const USAGE: &str = "usage: md-modelsim --server <url> [--seed N] [--households N] [--minutes M] [--report <file.json>] [--data-dir <dir>]\n                   [--think-ms LO,HI] [--no-faults] [--restart-every-min M] [--restart-cmd \"<command line>\"]\n                   [--db-restart-at M --db-restart-cmd \"<command line>\"] [--check-every-s N]";

/// A hook that runs a command line (no shell), then waits for `GET /v1/min-version` to answer on `server`.
fn command_hook(words: Vec<String>, server: String, wait_for_server: bool) -> modelsim::RestartHook {
    Arc::new(move || {
        let (program, rest) = words.split_first().ok_or_else(|| "the restart command is empty".to_owned())?;
        let status = Command::new(program).args(rest).status().map_err(|e| format!("{program}: {e}"))?;
        if !status.success() {
            return Err(format!("{program} exited with {status}"));
        }
        if wait_for_server {
            let transport = md_owner_host::ReqwestTransport::new(&server);
            let probe = md_client::envelope::NetRequest::new(md_client::envelope::Method::Get, "/v1/min-version").to_bytes().map_err(|e| e.to_string())?;
            let until = std::time::Instant::now() + Duration::from_secs(120);
            loop {
                if md_core::ports::NetTransport::send(&transport, &probe).is_ok() {
                    return Ok(());
                }
                if std::time::Instant::now() > until {
                    return Err("the server did not answer for 120 s after the restart".to_owned());
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        }
        Ok(())
    })
}

fn default_restart() -> Vec<String> {
    ["wsl", "-d", "mydriver-test", "-u", "root", "--", "systemctl", "restart", "md-server"].map(str::to_owned).to_vec()
}

fn main_inner(argv: &[String]) -> Result<i32, SimError> {
    let args = Args::parse(
        argv,
        &["server", "seed", "households", "minutes", "report", "data-dir", "think-ms", "restart-every-min", "restart-cmd", "db-restart-at", "db-restart-cmd", "check-every-s"],
        &["no-faults"],
    )?;
    if !args.positional.is_empty() {
        return Err(SimError::Usage(format!("unexpected word {:?}", args.positional.first().cloned().unwrap_or_default())));
    }
    let url = args.require("server")?.to_owned();
    let seed = args.number::<u64>("seed")?.unwrap_or(1);
    let households = args.number::<usize>("households")?.unwrap_or(5);
    let minutes = args.number::<f64>("minutes")?.unwrap_or(2.0);
    if households == 0 || households > 5_000 || !(0.05..=600.0).contains(&minutes) {
        return Err(SimError::Usage("--households is 1..5000 and --minutes is 0.05..600".to_owned()));
    }
    let own_dir = args.get("data-dir").is_none();
    let data_dir = args.get("data-dir").map_or_else(|| std::env::temp_dir().join(format!("md-modelsim-{}", std::process::id())), PathBuf::from);
    let think = match args.get("think-ms") {
        None => (800, 2_500),
        Some(text) => {
            let (lo, hi) = text.split_once(',').ok_or_else(|| SimError::Usage("--think-ms is LO,HI".to_owned()))?;
            (lo.parse().map_err(|_| SimError::Usage("--think-ms LO is not a number".to_owned()))?, hi.parse().map_err(|_| SimError::Usage("--think-ms HI is not a number".to_owned()))?)
        }
    };
    let restart_words = |name: &str| args.get(name).map(|c| c.split_whitespace().map(str::to_owned).collect::<Vec<_>>());
    let restart_every = args.number::<f64>("restart-every-min")?;
    let hook = restart_every.map(|_| command_hook(restart_words("restart-cmd").unwrap_or_else(default_restart), url.clone(), true));
    let db_restart = match (args.number::<f64>("db-restart-at")?, restart_words("db-restart-cmd")) {
        (Some(at), Some(words)) => Some((at, command_hook(words, url.clone(), true))),
        (None, None) => None,
        _ => return Err(SimError::Usage("--db-restart-at and --db-restart-cmd go together".to_owned())),
    };
    let server = SimServer { url, clock: None, restart: hook };
    let cfg = WallConfig {
        seed,
        households,
        minutes,
        rates: if args.has("no-faults") { FaultRates::NONE } else { FaultRates::PLAN },
        data_dir: data_dir.clone(),
        think_ms: think,
        restart_every_min: restart_every,
        db_restart,
        check_every: Duration::from_secs(args.number::<u64>("check-every-s")?.unwrap_or(60)),
    };
    let commit = modelsim::commit_id();
    println!("md-modelsim seed {seed} commit {commit} households {households} minutes {minutes}");
    let started = now_ms();
    let report = modelsim::run_wall(&server, &cfg);
    if own_dir {
        let _ = std::fs::remove_dir_all(&data_dir);
    }
    for line in modelsim::lines(&report) {
        println!("{line}");
    }
    if let Some(path) = args.get("report") {
        let text = serde_json::to_string_pretty(&modelsim::to_json(&report, &commit, started)).map_err(|e| SimError::Io(format!("the report: {e}")))?;
        std::fs::write(path, text + "\n").map_err(|e| SimError::Io(format!("{path}: {e}")))?;
    }
    Ok(i32::from(report.book.failed()))
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match main_inner(&argv) {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(e) => {
            eprintln!("md-modelsim: {e}");
            if matches!(e, SimError::Usage(_)) {
                eprintln!("{USAGE}");
            }
            ExitCode::from(u8::try_from(e.exit_code()).unwrap_or(1))
        }
    }
}
