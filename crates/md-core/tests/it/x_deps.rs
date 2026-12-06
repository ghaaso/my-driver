//! Tests of unit md-x-deps: dependency additions and generic port contract functions.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// Every port contract function is generic over its port trait (so a real adapter can reuse it) and passes on its in-memory fake.
#[test]
fn deps_inv_001() {
    let mut seen = 0;
    for entry in std::fs::read_dir(root().join("crates")).expect("crates dir") {
        let path = entry.expect("entry").path().join("src/testkit.rs");
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        for line in text.lines().filter(|l| l.starts_with("pub fn contract_")) {
            // Multi-line signatures end the first line at `(`; the generic list sits before it.
            let head = line.split('(').next().expect("fn head");
            assert!(head.contains('<') && head.contains(": "), "{}: `{line}` is not generic over its trait", path.display());
            seen += 1;
        }
        let body = &text[text.find("pub fn contract_").unwrap_or(0)..];
        assert!(!body.lines().any(|l| l.starts_with("pub fn contract_") && l.contains("&Fake")), "{}: contract takes a fake", path.display());
    }
    assert!(seen >= 20, "found only {seen} contract functions");

    // The md-core fakes pass the generic functions here; each other crate's testkit runs its own unit test.
    use crate::c_ports::testkit::*;
    use md_types::time::Timestamp;
    let clock = FakeClock::new(Timestamp::from_unix_millis(1_000));
    contract_clock(&clock, |m| clock.advance(m));
    let n = FakeNotifier::default();
    contract_notifier(&n, || n.sent());
    let net = FakeNetTransport::default();
    contract_net_transport(&net, |r| net.replies.push(r), || net.requests());
}

/// The added crates (jiff in three domain crates; x509-cert, p384, rsa in md-integrity) resolve offline with --locked, and no OpenSSL or aws-lc crate is in the graph.
#[test]
fn deps_inv_002() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = Command::new(cargo)
        .args(["metadata", "--offline", "--locked", "--format-version", "1"])
        .current_dir(root())
        .output()
        .expect("run cargo metadata");
    assert!(out.status.success(), "cargo metadata failed: {}", String::from_utf8_lossy(&out.stderr));
    for (krate, deps) in [
        ("md-attendance", &["jiff"][..]),
        ("md-workflow", &["jiff"]),
        ("md-rewards", &["jiff"]),
        ("md-integrity", &["x509-cert", "p384", "rsa"]),
    ] {
        let manifest = read(&format!("crates/{krate}/Cargo.toml"));
        for d in deps {
            assert!(manifest.contains(&format!("{d}.workspace = true")), "{krate} lacks {d}");
        }
    }
    let meta = String::from_utf8(out.stdout).expect("utf8");
    for pkg in ["x509-cert", "p384", "rsa", "jiff"] {
        assert!(meta.contains(&format!("\"name\":\"{pkg}\"")), "{pkg} missing from the resolved graph");
    }
    let lock = read("Cargo.lock");
    for banned in ["openssl-sys", "aws-lc-sys"] {
        assert!(!lock.contains(&format!("name = \"{banned}\"")), "Cargo.lock contains {banned}");
    }
    // md-records no longer depends on ed25519-dalek; hex is a dev-dependency only.
    let rec = read("crates/md-records/Cargo.toml");
    assert!(!rec.contains("ed25519-dalek"));
    let (deps, dev) = rec.split_once("[dev-dependencies]").expect("dev section");
    assert!(!deps.contains("hex") && dev.contains("hex"));
}
