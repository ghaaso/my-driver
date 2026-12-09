//! Owner unit: md-skeleton
//! The layers of the workspace (ARCHITECTURE section 3) and how to read it.

use anyhow::{Context, Result};
use cargo_metadata::{Metadata, MetadataCommand};
use std::path::{Path, PathBuf};

/// Layer 1: the pure, sans-IO domain crates.
pub const DOMAIN: [&str; 17] = [
    "md-records",
    "md-identity",
    "md-integrity",
    "md-attendance",
    "md-location",
    "md-maps",
    "md-fuel",
    "md-face",
    "md-flags",
    "md-ledger",
    "md-rewards",
    "md-notify",
    "md-sync",
    "md-sensing",
    "md-workflow",
    "md-consent",
    "md-traffic",
];

/// Layer 3: the only crates that touch SQLite, PostgreSQL, the network, UniFFI, axum or the OS.
pub const ADAPTERS: [&str; 15] = [
    "md-wire",
    "md-store-sqlite",
    "md-store-pg",
    "md-ffi",
    "md-server",
    "md-relay",
    "md-push",
    "md-archive",
    "md-mapbuild",
    "md-face-litert",
    "md-client",
    "md-owner",
    "md-owner-host",
    "md-storage",
    "md-driver",
];

/// The crates that may hold `unsafe` (each states its use once).
pub const UNSAFE_ALLOWED: [&str; 3] = ["md-ffi", "md-store-sqlite", "md-face-litert"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    Types,
    Domain,
    Core,
    Adapter,
}

/// The layer of a workspace crate; `None` for `xtask` (tooling) and for names outside the workspace.
pub fn layer(name: &str) -> Option<Layer> {
    if name == "md-types" {
        Some(Layer::Types)
    } else if DOMAIN.contains(&name) {
        Some(Layer::Domain)
    } else if name == "md-core" {
        Some(Layer::Core)
    } else if ADAPTERS.contains(&name) {
        Some(Layer::Adapter)
    } else {
        None
    }
}

/// The workspace root (this crate lives in `crates/xtask`).
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").components().collect::<PathBuf>()
}

/// Every folder name under `crates/`, sorted.
pub fn crate_names(root: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(root.join("crates")).context("reading crates/")? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// `cargo metadata` of the whole graph, offline and locked (no network, no lockfile change).
pub fn metadata(root: &Path) -> Result<Metadata> {
    MetadataCommand::new()
        .manifest_path(root.join("Cargo.toml"))
        .other_options(vec!["--offline".to_owned(), "--locked".to_owned()])
        .exec()
        .context("cargo metadata --offline --locked")
}

/// The names of every crate a workspace crate reaches through normal and build dependencies, as `cargo tree` resolves its
/// features (`cargo metadata`'s resolve also lists weak optional dependencies that are not built, so it is not used here).
pub fn normal_closure(root: &Path, crate_name: &str) -> Result<std::collections::BTreeSet<String>> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = std::process::Command::new(cargo)
        .current_dir(root)
        .args(["tree", "-p", crate_name, "-e", "normal,build", "--prefix", "none", "--target", "all", "--offline", "--locked"])
        .output()
        .context("running cargo tree")?;
    anyhow::ensure!(out.status.success(), "cargo tree -p {crate_name} failed: {}", String::from_utf8_lossy(&out.stderr));
    Ok(String::from_utf8_lossy(&out.stdout).lines().filter_map(|l| l.split_whitespace().next()).map(str::to_owned).collect())
}
