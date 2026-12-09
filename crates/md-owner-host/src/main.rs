//! md-owner-host: the test vehicle's host binary. The owner pages reach the core through the phone shell's `MDNative` interface (K9),
//! not through a server of this crate, so there is nothing to run here: it prints what the test vehicle holds and exits 2.

const USAGE: &str = "md-owner-host is the test vehicle of the integration checks and has no server of its own.\n\
Run one of its two tools instead:\n\
  md-driver-sim enrol --server <url> --data <dir> --invite <code>\n\
  md-driver-sim play  --data <dir> [--server <url>] <scenario.json>\n\
  md-driver-sim show  --data <dir> [--server <url>] pay-book|workflow|fuel-stations\n\
  md-loadsim --server <url> [--households N] [--minutes M] [--restart-at MIN] [--report FILE] [--check pairing|day|flag]";

fn main() {
    eprintln!("{USAGE}");
    std::process::exit(2);
}
