use anyhow::{Result, ensure};
use xtask::{lock, source, workspace};

/// MOV-046: No Google Maps cloud API (map tiles, geocoding, directions, Roads, Places) is called by the driver app or the employer app.
/// Criterion: A network capture of both apps shows no call to a Google Maps cloud host. This is the host part: no Google Maps
/// client crate is locked and no workspace source or manifest names a Google Maps cloud host (a capture on a device is an evidence row).
#[test]
fn mov_046() -> Result<()> {
    let root = workspace::root();
    for name in lock::package_names(&root)? {
        let lower = name.to_lowercase();
        ensure!(
            !(lower.contains("google-maps") || lower.contains("googlemaps") || lower.contains("google_maps")),
            "Cargo.lock holds a Google Maps client crate: {name}"
        );
    }
    let mut scanned = 0;
    for crate_name in workspace::crate_names(&root)? {
        if crate_name == "xtask" {
            continue; // the detector's own sources spell the hosts
        }
        let dir = root.join("crates").join(&crate_name);
        let manifest = std::fs::read_to_string(dir.join("Cargo.toml"))?;
        ensure!(!source::mentions_google_maps_host(&manifest), "{crate_name}/Cargo.toml names a Google Maps host");
        for file in source::rust_files(&dir.join("src"))? {
            scanned += 1;
            ensure!(!source::mentions_google_maps_host(&std::fs::read_to_string(&file)?), "{} names a Google Maps host", file.display());
        }
    }
    ensure!(scanned > 150, "only {scanned} source files scanned: the scan looks empty");
    Ok(())
}

/// PRV-010: The app has no third-party analytics or advertising SDK and never shares or sells data.
/// Criterion: The dependency list has no analytics or advertising SDK; a network capture shows no third-party analytics host.
/// This is the dependency-list part: no locked crate is a known analytics, crash-reporting or advertising SDK
/// (a capture on a device is an evidence row).
#[test]
fn prv_010() -> Result<()> {
    const PREFIXES: [&str; 20] = [
        "firebase",
        "sentry",
        "mixpanel",
        "amplitude",
        "posthog",
        "appsflyer",
        "bugsnag",
        "crashlytics",
        "datadog",
        "newrelic",
        "rudderstack",
        "google-analytics",
        "googleanalytics",
        "admob",
        "applovin",
        "segment-analytics",
        "countly",
        "matomo",
        "flurry",
        "adjust-sdk",
    ];
    let names = lock::package_names(&workspace::root())?;
    ensure!(names.len() > 300, "the lockfile looks empty ({} packages)", names.len());
    for name in &names {
        let lower = name.to_lowercase();
        ensure!(!PREFIXES.iter().any(|p| lower.starts_with(p)), "Cargo.lock holds an analytics or advertising SDK: {name}");
    }
    Ok(())
}
