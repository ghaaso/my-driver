//! Owner unit: md-p58-sim
//! md-faultproxy: the lost-response and partition proxy between a phone and md-server (PLAN D11, section 5). The logic is
//! `md_owner_host::modelsim::proxy`.
//!
//! ```text
//! md-faultproxy [--listen 127.0.0.1:18090] [--forward 127.0.0.1:18080] [--control 127.0.0.1:18091] [--seed N]
//! ```
//!
//! Control (one line per connection, or `curl http://127.0.0.1:18091/mode?m=lost-response&p=0.5&count=1`):
//! `pass` | `lost-response` | `delay <ms>` | `reset` | `blackhole`, each with optional `p=<0..1>` and `count=<n>`; `status` prints the counters.
//! It runs until it is stopped; the listen and control addresses are loopback unless a flag says otherwise (a phone over `adb reverse` reaches loopback).

use std::process::ExitCode;

use md_owner_host::cli::Args;
use md_owner_host::modelsim::proxy;
use md_owner_host::sim::SimError;

const USAGE: &str = "usage: md-faultproxy [--listen 127.0.0.1:18090] [--forward 127.0.0.1:18080] [--control 127.0.0.1:18091] [--seed N]";

fn main_inner(argv: &[String]) -> Result<(), SimError> {
    let args = Args::parse(argv, &["listen", "forward", "control", "seed"], &[])?;
    if !args.positional.is_empty() {
        return Err(SimError::Usage(format!("unexpected word {:?}", args.positional.first().cloned().unwrap_or_default())));
    }
    let listen = args.get("listen").unwrap_or("127.0.0.1:18090");
    let forward = args.get("forward").unwrap_or("127.0.0.1:18080");
    let control = args.get("control").unwrap_or("127.0.0.1:18091");
    let seed = args.number::<u64>("seed")?.unwrap_or(1);
    let (_proxy, data, ctl) = proxy::start(listen, control, forward, seed).map_err(|e| SimError::Io(format!("cannot listen: {e}")))?;
    println!("md-faultproxy: {data} -> {forward}, control {ctl}; mode pass");
    loop {
        std::thread::park();
    }
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match main_inner(&argv) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("md-faultproxy: {e}");
            if matches!(e, SimError::Usage(_)) {
                eprintln!("{USAGE}");
            }
            ExitCode::from(u8::try_from(e.exit_code()).unwrap_or(1))
        }
    }
}
