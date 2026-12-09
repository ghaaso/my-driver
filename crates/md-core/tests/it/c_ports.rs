//! Owner unit: md-c-ports. Invariant tests ports_inv_001..007 (MODULE-MAP section 5).
//! The fakes are compiled straight from `src/testkit.rs`, so these tests need no feature flag.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

mod ports {
    pub use md_core::ports::*;
}
#[allow(dead_code)]
#[path = "../../src/testkit.rs"]
pub(crate) mod testkit;

use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::time::{Minutes, Timestamp};
use ports::*;
use testkit::*;

/// Every port: (crate directory, trait name). Mirrors in domain crates share the name of the shell trait.
const PORTS: &[(&str, &str)] = &[
    ("md-core", "LocationSource"),
    ("md-core", "MotionSensorSource"),
    ("md-core", "Clock"),
    ("md-core", "SecureKeyStore"),
    ("md-core", "Notifier"),
    ("md-core", "NetTransport"),
    ("md-core", "MediaCapture"),
    ("md-core", "Telephony"),
    ("md-core", "GeofenceSource"),
    ("md-core", "ActivitySource"),
    ("md-core", "WifiSource"),
    ("md-core", "CameraFrames"),
    ("md-records", "Store"),
    ("md-records", "MediaStore"),
    ("md-records", "ServerSigner"),
    ("md-ledger", "PaymentRail"),
    ("md-identity", "SignInChannel"),
    ("md-identity", "SecureKeyStore"),
    ("md-face", "FaceMatcher"),
    ("md-face", "CameraFrames"),
    ("md-notify", "WakeChannel"),
    ("md-notify", "Notifier"),
    ("md-sync", "NetTransport"),
    ("md-attendance", "GeofenceSource"),
    ("md-attendance", "Clock"),
    ("md-location", "LocationSource"),
    ("md-sensing", "MotionSensorSource"),
    ("md-sensing", "ActivitySource"),
];

/// The 18 crates that have a `ports.rs` and a `testkit.rs`.
const PORT_CRATES: &[&str] = &[
    "md-attendance", "md-consent", "md-core", "md-face", "md-flags", "md-fuel", "md-identity", "md-integrity", "md-ledger",
    "md-location", "md-maps", "md-notify", "md-records", "md-rewards", "md-sensing", "md-sync", "md-traffic", "md-workflow",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    let path = root().join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

fn fix(ms: i64) -> LocationFix {
    let position = LatLon::new(Latitude::from_e7(1).unwrap(), Longitude::from_e7(2).unwrap());
    LocationFix { at: Timestamp::from_unix_millis(ms), position, accuracy: Metres::new(5) }
}

/// Every port trait named in P9-7 exists in its owning crate's `ports.rs`: the twelve shell traits in `md-core::ports` plus `Store`, `MediaStore`, `PaymentRail`, `SignInChannel`, `FaceMatcher`, `ServerSigner`, `WakeChannel`, `Clock`.
#[test]
fn ports_inv_001() {
    for (krate, name) in PORTS {
        let text = read(&format!("crates/{krate}/src/ports.rs"));
        assert!(text.contains(&format!("pub trait {name} ")), "{krate}::ports lacks `pub trait {name}`");
    }
    let core = read("crates/md-core/src/ports.rs");
    let shell: BTreeSet<_> = PORTS.iter().filter(|(c, _)| *c == "md-core").map(|(_, n)| *n).collect();
    assert_eq!(shell.len(), 12);
    assert_eq!(core.matches("pub trait ").count(), 12, "md-core::ports must hold exactly the twelve shell traits");
}

/// Every port has an in-memory fake in its crate's `testkit` module (feature `testkit`).
#[test]
fn ports_inv_002() {
    for (krate, name) in PORTS {
        let text = read(&format!("crates/{krate}/src/testkit.rs"));
        let by_macro = text.lines().any(|l| l.starts_with("scripted_fake!(Fake") && l.contains(&format!(", {name}, ")));
        assert!(by_macro || text.contains(&format!("impl {name} for Fake")), "{krate}::testkit has no fake of {name}");
    }
}

/// Every fake passes the port's contract-test suite (the suite is written once per port and also runs against each real adapter later).
#[test]
fn ports_inv_003() {
    // md-core fakes run here; each other crate's testkit runs its own contract test in its own unit tests.
    let loc = FakeLocationSource::default();
    contract_location_source(&loc, |f| loc.0.push(f), fix(1), fix(2));
    let at = Timestamp::from_unix_millis(5);
    let motion = FakeMotionSensorSource::default();
    contract_motion_sensor_source(&motion, |s| motion.0.push(s), MotionSample { at, x_mg: 1, y_mg: 2, z_mg: 3 });
    let act = FakeActivitySource::default();
    contract_activity_source(&act, |r| act.0.push(r), ActivityReading { at, activity: Activity::Still });
    let cam = FakeCameraFrames::default();
    contract_camera_frames(&cam, |f| cam.0.push(f), Frame { width: 1, height: 1, pixels: vec![0] });
    let clock = FakeClock::new(Timestamp::from_unix_millis(1_000));
    contract_clock(&clock, |m| clock.advance(m));
    contract_secure_key_store(&FakeSecureKeyStore { user_auth_passes: true }, &FakeSecureKeyStore::default());
    let n = FakeNotifier::default();
    contract_notifier(&n, || n.sent());
    let net = FakeNetTransport::default();
    contract_net_transport(&net, |r| net.replies.push(r), || net.requests());
    let media = FakeMediaCapture::default();
    contract_media_capture(&media, |m| media.0.push(m));
    let phone = FakeTelephony::default();
    contract_telephony(&phone, || phone.dialled());
    let fence = Fence { id: 1, centre: fix(0).position, radius: Metres::new(50) };
    let geo = FakeGeofenceSource::default();
    contract_geofence_source(&geo, |e| geo.events.push(e), || geo.fences(), fence, GeofenceEvent { at, fence_id: 1, entered: true });
    let wifi = FakeWifiSource::default();
    contract_wifi_source(&wifi, |s| wifi.0.push(s), vec![WifiObservation { bssid: [1; 6], signal_dbm: -40 }]);

    // Tripwire for the other crates: a contract function per port and a unit test that calls it.
    let mut contracts: BTreeMap<&str, String> = BTreeMap::new();
    for (krate, name) in PORTS.iter().filter(|(c, _)| *c != "md-core") {
        let text = contracts.entry(krate).or_insert_with(|| read(&format!("crates/{krate}/src/testkit.rs")));
        let f = format!("contract_{}", snake(name));
        assert!(text.matches(&f).count() >= 2, "{krate}::testkit: `{f}` must be defined and called by a test");
    }
}

/// Every port method returns `Result` with the port's own error enum; no `From` impl from a foreign error type.
#[test]
fn ports_inv_004() {
    for krate in PORT_CRATES {
        let text = read(&format!("crates/{krate}/src/ports.rs"));
        for banned in ["impl From<", "#[from]", "#[source]", "anyhow", "Box<dyn"] {
            assert!(!text.contains(banned), "{krate}::ports contains `{banned}`");
        }
        // Walk each trait body: every `fn` signature (up to its `;`) returns `Result<_, <Trait>Error>`.
        let mut rest = text.as_str();
        while let Some(pos) = rest.find("pub trait ") {
            rest = &rest[pos + "pub trait ".len()..];
            let name: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
            let body_end = rest.find("\n}").expect("trait body ends");
            let body = &rest[..body_end];
            let mut sigs = body;
            let mut n = 0;
            while let Some(p) = sigs.find("fn ") {
                sigs = &sigs[p..];
                let end = sigs.find(';').expect("method signature ends");
                let sig = &sigs[..end];
                assert!(sig.contains("-> Result<"), "{krate}::{name}: `{sig}` does not return Result");
                let err = format!("{name}Error>");
                assert!(sig.contains(&err), "{krate}::{name}: `{sig}` lacks error type {err}");
                sigs = &sigs[end..];
                n += 1;
            }
            assert!(n > 0, "{krate}::{name} has no methods");
        }
    }
    // The enum exists for every port, in the same file.
    for (krate, name) in PORTS {
        let text = read(&format!("crates/{krate}/src/ports.rs"));
        assert!(text.contains(&format!("{name}Error")), "{krate}::ports lacks {name}Error");
    }
}

/// The `Clock` fake advances only when told, so time-passing criteria are deterministic.
#[test]
fn ports_inv_005() {
    let clock = FakeClock::new(Timestamp::from_unix_millis(10_000));
    let t0 = clock.now().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert_eq!(clock.now(), Ok(t0), "real time must not move the fake");
    clock.advance(Minutes::new(1));
    assert_eq!(clock.now().unwrap().unix_millis(), 70_000);
    clock.advance_millis(5);
    assert_eq!(clock.now().unwrap().unix_millis(), 70_005);
}

/// Crates reachable from md-core in a `Cargo.lock` text.
// shortcut: does not descend into the wasm-only crates (Cargo.lock lists every target, but these are never built for our host or Android targets); upgrade if a build target ever needs them.
pub(crate) fn reachable_from_md_core(lock: &str) -> BTreeSet<String> {
    const WASM_ONLY: [&str; 4] = ["js-sys", "wasm-bindgen", "wasm-bindgen-futures", "web-sys"];
    let mut deps: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for block in lock.split("[[package]]").skip(1) {
        let mut name = String::new();
        let mut list = Vec::new();
        let mut in_deps = false;
        for line in block.lines() {
            let line = line.trim();
            if let Some(n) = line.strip_prefix("name = \"") {
                name = n.trim_end_matches('"').to_owned();
            } else if line.starts_with("dependencies = [") {
                in_deps = true;
            } else if in_deps && line == "]" {
                in_deps = false;
            } else if in_deps {
                let dep = line.trim_matches(|c| c == '"' || c == ',');
                list.push(dep.split(' ').next().unwrap_or_default().to_owned());
            }
        }
        deps.entry(name).or_default().extend(list);
    }
    let mut seen = BTreeSet::new();
    let mut todo = vec!["md-core".to_owned()];
    while let Some(n) = todo.pop() {
        if seen.insert(n.clone()) && !WASM_ONLY.contains(&n.as_str()) {
            todo.extend(deps.get(&n).cloned().unwrap_or_default());
        }
    }
    seen
}

/// `md-core::ports` is synchronous: no `async fn`, no Tokio in the crate's dependency tree.
#[test]
fn ports_inv_006() {
    let ports = read("crates/md-core/src/ports.rs");
    assert!(!ports.contains("async "), "async in md-core::ports");
    assert!(!ports.contains("Future"), "Future in md-core::ports");
    let manifest = read("crates/md-core/Cargo.toml");
    assert!(!manifest.contains("tokio"), "tokio in md-core's manifest");

    let seen = reachable_from_md_core(&read("Cargo.lock"));
    assert!(seen.contains("md-types"), "the walk found no dependencies; parser fault");
    for banned in ["tokio", "async-std", "futures", "futures-util", "futures-core", "mio", "hyper", "reqwest", "rustls"] {
        assert!(!seen.contains(banned), "{banned} is in md-core's dependency tree");
    }
}

/// Feature `testkit` is additive: the non-test API is identical with and without it.
#[test]
fn ports_inv_007() {
    for krate in PORT_CRATES {
        let manifest = read(&format!("crates/{krate}/Cargo.toml"));
        assert!(manifest.lines().any(|l| l.trim() == "testkit = []"), "{krate}: feature testkit must be empty (enables no dependency)");
        let lib = read(&format!("crates/{krate}/src/lib.rs"));
        assert!(lib.contains("#[cfg(feature = \"testkit\")]\npub mod testkit;"), "{krate}: testkit must be one gated module");
        assert_eq!(lib.matches("testkit").count(), 2, "{krate}: lib.rs must name testkit only in its one gate");
        // The shipped API (ports) never depends on the feature; only the test-only include differs.
        let ports = read(&format!("crates/{krate}/src/ports.rs"));
        assert!(!ports.contains("cfg(feature = \"testkit\")"), "{krate}: ports.rs is gated on testkit");
    }
}
