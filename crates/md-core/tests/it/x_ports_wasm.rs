//! Owner unit: md-x-ports-wasm. The ports_inv_006 lock walk on synthetic lock text.

use super::c_ports::reachable_from_md_core;

fn lock(pkgs: &[(&str, &[&str])]) -> String {
    pkgs.iter()
        .map(|(n, d)| {
            let deps: String = d.iter().map(|x| format!(" \"{x}\",\n")).collect();
            format!("[[package]]\nname = \"{n}\"\nversion = \"1.0.0\"\ndependencies = [\n{deps}]\n\n")
        })
        .collect()
}

/// On a synthetic lock, futures-util reached only through js-sys is not reported.
#[test]
fn ports_wasm_inv_001() {
    let l = lock(&[
        ("md-core", &["md-types", "getrandom"]),
        ("md-types", &[]),
        ("getrandom", &["js-sys"]),
        ("js-sys", &["wasm-bindgen", "futures-util"]),
        ("wasm-bindgen", &["futures-util"]),
        ("futures-util", &[]),
    ]);
    let seen = reachable_from_md_core(&l);
    assert!(seen.contains("md-types") && seen.contains("js-sys"));
    assert!(!seen.contains("futures-util"), "wasm-only path reported");
}

/// On a synthetic lock, futures-util or tokio reached through a non-wasm crate is still reported.
#[test]
fn ports_wasm_inv_002() {
    let l = lock(&[
        ("md-core", &["getrandom", "other"]),
        ("getrandom", &["js-sys"]),
        ("js-sys", &[]),
        ("other", &["futures-util", "tokio"]),
        ("futures-util", &[]),
        ("tokio", &[]),
    ]);
    let seen = reachable_from_md_core(&l);
    assert!(seen.contains("futures-util") && seen.contains("tokio"));
}
