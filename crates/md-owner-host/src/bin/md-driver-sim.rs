//! Owner unit: md-x-int-host
//! md-driver-sim (K4, K5): a simulated driver's phone on the command line.
//!
//! ```text
//! md-driver-sim enrol --server <url> --data <dir> --invite <code>
//! md-driver-sim play  --data <dir> [--server <url>] [--start-ms <unix ms>] [--max-wait-ms <ms>] <scenario.json>
//! md-driver-sim show  --data <dir> [--server <url>] pay-book|workflow|fuel-stations
//! ```
//!
//! The data folder holds the device key (`device.key`), the device state and `records.db`; `enrol` also writes the server address
//! to `server.txt` there, so `play` and `show` need no `--server`. Exit status: 0 done, 1 refused or failed, 2 usage (including a
//! scenario that does not parse: an unknown writer or a malformed time).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use md_client::Scenario;
use md_owner_host::cli::Args;
use md_owner_host::sim::{SimError, now_ms};
use md_owner_host::{DriverSim, FileKeyStore, PlayOptions, ReqwestTransport};
use serde_json::json;

const USAGE: &str = "usage: md-driver-sim enrol --server <url> --data <dir> --invite <code>\n       md-driver-sim play --data <dir> [--server <url>] [--start-ms <unix ms>] [--max-wait-ms <ms>] <scenario.json>\n       md-driver-sim show --data <dir> [--server <url>] pay-book|workflow|fuel-stations";
const MAX_SCENARIO_BYTES: u64 = 4 * 1024 * 1024;

fn io_err(path: &Path, e: &std::io::Error) -> SimError {
    SimError::Io(format!("{}: {e}", path.display()))
}

/// The server address: `--server`, else the one `enrol` saved in the data folder.
fn server_of(args: &Args, data: &Path) -> Result<String, SimError> {
    if let Some(s) = args.get("server") {
        return Ok(s.to_owned());
    }
    let file = data.join("server.txt");
    std::fs::read_to_string(&file).map(|t| t.trim().to_owned()).map_err(|e| SimError::Usage(format!("no --server given and {} cannot be read ({e})", file.display())))
}

fn open(data: &Path, server: &str) -> Result<DriverSim<ReqwestTransport, FileKeyStore>, SimError> {
    DriverSim::open(data, ReqwestTransport::new(server), FileKeyStore::new(data.join("device.key")))
}

fn run(argv: &[String]) -> Result<(), SimError> {
    let (command, rest) = argv.split_first().ok_or_else(|| SimError::Usage("a command is needed".to_owned()))?;
    let args = Args::parse(rest, &["server", "data", "invite", "start-ms", "max-wait-ms"], &[])?;
    let data = PathBuf::from(args.require("data")?);
    match command.as_str() {
        "enrol" => {
            let server = args.require("server")?;
            let invite = args.require("invite")?;
            let mut sim = open(&data, server)?;
            sim.enrol(invite)?;
            std::fs::write(data.join("server.txt"), format!("{server}\n")).map_err(|e| io_err(&data, &e))?;
            let household = sim.household().map(|h| format!("{:032x}", h.as_u128()));
            println!("{}", json!({ "enrolled": true, "household": household }));
            Ok(())
        }
        "play" => {
            let [file] = args.positional.as_slice() else { return Err(SimError::Usage("play needs one scenario file".to_owned())) };
            let path = Path::new(file);
            let meta = std::fs::metadata(path).map_err(|e| io_err(path, &e))?;
            if meta.len() > MAX_SCENARIO_BYTES {
                return Err(SimError::Usage(format!("{file} is larger than {MAX_SCENARIO_BYTES} bytes")));
            }
            let text = std::fs::read_to_string(path).map_err(|e| io_err(path, &e))?;
            // A scenario that does not parse is a usage error: nothing is written for it.
            let scenario = Scenario::parse(&text).map_err(|e| SimError::Usage(e.to_string()))?;
            let server = server_of(&args, &data)?;
            let options = PlayOptions { start_ms: args.number::<i64>("start-ms")?.unwrap_or_else(now_ms), max_wait_ms: args.number::<u64>("max-wait-ms")?.unwrap_or(1_000) };
            let mut sim = open(&data, &server)?;
            let report = sim.play(&scenario, &options)?;
            println!("{}", json!({ "steps": report.steps, "written": report.written, "uploaded": report.uploaded }));
            Ok(())
        }
        "show" => {
            let [what] = args.positional.as_slice() else { return Err(SimError::Usage("show needs pay-book, workflow or fuel-stations".to_owned())) };
            let server = server_of(&args, &data)?;
            let mut sim = open(&data, &server)?;
            let answer = sim.show(what)?;
            println!("{answer}");
            Ok(())
        }
        other => Err(SimError::Usage(format!("unknown command {other:?}"))),
    }
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match run(&argv) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("md-driver-sim: {e}");
            if matches!(e, SimError::Usage(_)) {
                eprintln!("{USAGE}");
            }
            ExitCode::from(u8::try_from(e.exit_code()).unwrap_or(1))
        }
    }
}
