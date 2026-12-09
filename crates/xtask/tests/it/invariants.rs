//! The workspace invariants of ARCHITECTURE section 8 (items marked [test]), dependency direction,
//! the score rule and module ownership. Each check reads the repository as it is on disk.

use anyhow::{Result, ensure};
use std::collections::BTreeSet;
use xtask::manifest::{inherits_workspace_lints, table, tables};
use xtask::workspace::{self, ADAPTERS, DOMAIN, UNSAFE_ALLOWED, layer};
use xtask::{lock, modules, source};

fn manifest_text(crate_name: &str) -> Result<String> {
    Ok(std::fs::read_to_string(workspace::root().join("crates").join(crate_name).join("Cargo.toml"))?)
}

/// The workspace has 35 crates, the lists in `workspace` cover all of them, and `xtask` is the only tooling crate.
#[test]
fn the_layer_lists_cover_every_crate() -> Result<()> {
    let names = workspace::crate_names(&workspace::root())?;
    ensure!(names.len() == 35, "expected 35 crates, found {}", names.len());
    let unlayered: Vec<_> = names.iter().filter(|n| layer(n).is_none()).collect();
    ensure!(unlayered == ["xtask"], "crates with no layer: {unlayered:?}");
    ensure!(DOMAIN.len() == 17 && ADAPTERS.len() == 15, "layer lists changed size");
    Ok(())
}

/// ARCHITECTURE section 8 item 1: the workspace is flat and virtual, with inherited dependencies and lints.
#[test]
fn arch_8_1_flat_virtual_workspace_with_inheritance() -> Result<()> {
    let root_text = std::fs::read_to_string(workspace::root().join("Cargo.toml"))?;
    let root = tables(&root_text);
    ensure!(root.iter().all(|(n, _)| n != "package"), "the root manifest has a [package]: the workspace must be virtual");
    ensure!(table(&root, "workspace").iter().any(|l| l == "resolver = \"3\""), "resolver 3 missing");
    ensure!(table(&root, "workspace").iter().any(|l| l == "members = [\"crates/*\"]"), "members must be crates/*");
    for needed in ["workspace.dependencies", "workspace.package", "workspace.lints.rust", "workspace.lints.clippy"] {
        ensure!(!table(&root, needed).is_empty(), "[{needed}] missing or empty");
    }
    for name in workspace::crate_names(&workspace::root())? {
        let text = manifest_text(&name)?;
        let t = tables(&text);
        for key in ["version.workspace = true", "edition.workspace = true", "rust-version.workspace = true"] {
            ensure!(table(&t, "package").iter().any(|l| l == key), "{name}: [package] lacks `{key}`");
        }
        for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
            for line in table(&t, section) {
                ensure!(line.contains("workspace = true"), "{name}: [{section}] line `{line}` does not inherit from the workspace");
            }
        }
    }
    Ok(())
}

/// ARCHITECTURE section 8 item 5: `unsafe` appears only in the FFI crate and the SQLite adapter (and the LiteRT adapter of
/// MODULE-MAP section 2), which state their use. Every other crate inherits `unsafe_code = "forbid"`.
#[test]
fn arch_8_5_unsafe_only_where_allowed() -> Result<()> {
    let root_text = std::fs::read_to_string(workspace::root().join("Cargo.toml"))?;
    ensure!(
        table(&tables(&root_text), "workspace.lints.rust").iter().any(|l| l == "unsafe_code = \"forbid\""),
        "the workspace must forbid unsafe_code"
    );
    for name in workspace::crate_names(&workspace::root())? {
        let text = manifest_text(&name)?;
        if UNSAFE_ALLOWED.contains(&name.as_str()) {
            ensure!(!inherits_workspace_lints(&text), "{name}: an unsafe crate must carry its own [lints]");
            ensure!(
                table(&tables(&text), "lints.rust").iter().any(|l| l == "unsafe_code = \"deny\""),
                "{name}: expected unsafe_code = \"deny\" in [lints.rust]"
            );
        } else {
            ensure!(inherits_workspace_lints(&text), "{name}: must inherit the workspace lints (unsafe_code = forbid)");
            if name != "xtask" {
                // Tripwire: the compiler's forbid is the proof; xtask is skipped because its sources spell the word.
                for file in source::rust_files(&workspace::root().join("crates").join(&name).join("src"))? {
                    ensure!(!source::contains_unsafe_keyword(&std::fs::read_to_string(&file)?), "{}: unsafe keyword", file.display());
                }
            }
        }
    }
    Ok(())
}

/// ARCHITECTURE section 8 item 2 and the layers of section 3: a crate depends only on lower layers, nothing depends on
/// `xtask`, and `md-types` depends on no workspace crate.
#[test]
fn arch_8_2_dependency_direction() -> Result<()> {
    let meta = workspace::metadata(&workspace::root())?;
    let mut seen_edges = 0;
    for pkg in &meta.packages {
        if !meta.workspace_members.contains(&pkg.id) {
            continue;
        }
        let own = layer(&pkg.name);
        for dep in &pkg.dependencies {
            let Some(dep_layer) = layer(&dep.name) else {
                ensure!(dep.name != "xtask", "{} depends on xtask", pkg.name);
                continue;
            };
            seen_edges += 1;
            let own = own.ok_or_else(|| anyhow::anyhow!("{} (tooling) depends on workspace crate {}", pkg.name, dep.name))?;
            ensure!(dep_layer <= own, "{} (layer {own:?}) depends on {} (layer {dep_layer:?})", pkg.name, dep.name);
            ensure!(pkg.name != "md-types", "md-types must depend on no workspace crate (found {})", dep.name);
        }
    }
    ensure!(seen_edges >= 28, "only {seen_edges} workspace edges seen: the scan looks empty");
    Ok(())
}

/// ARCHITECTURE section 8 item 2 and AD-2, AD-5: no domain crate (`md-types`, the 17 domain crates, `md-core`) uses serde,
/// anyhow, UniFFI, axum, SQL, Tokio or an HTTP client: not directly (any kind) and not through normal or build dependencies.
#[test]
fn domain_crates_have_no_serde_anyhow_or_adapter_crates() -> Result<()> {
    const BANNED: [&str; 11] =
        ["serde", "serde_json", "anyhow", "uniffi", "axum", "tokio", "rusqlite", "tokio-postgres", "postgres-types", "reqwest", "hyper"];
    let root = workspace::root();
    let meta = workspace::metadata(&root)?;
    let mut checked = 0;
    for pkg in meta.packages.iter().filter(|p| meta.workspace_members.contains(&p.id)) {
        if !matches!(layer(&pkg.name), Some(workspace::Layer::Types | workspace::Layer::Domain | workspace::Layer::Core)) {
            continue;
        }
        checked += 1;
        for dep in &pkg.dependencies {
            ensure!(!BANNED.contains(&dep.name.as_str()), "{} declares {}", pkg.name, dep.name);
        }
        let closure = workspace::normal_closure(&root, &pkg.name)?;
        ensure!(closure.contains("thiserror"), "{}: the dependency tree looks empty ({closure:?})", pkg.name);
        for banned in BANNED {
            ensure!(!closure.contains(banned), "{} reaches {banned} through its normal dependencies", pkg.name);
        }
    }
    ensure!(checked == 19, "expected 19 domain-side crates, checked {checked}");
    Ok(())
}

/// No `aws-lc-sys` or `openssl-sys` (nor the crates that bring them) in `Cargo.lock`: TLS is `rustls` with `ring`.
#[test]
fn lockfile_has_no_aws_lc_or_openssl() -> Result<()> {
    let names = lock::package_names(&workspace::root())?;
    ensure!(names.len() > 300, "the lockfile looks empty ({} packages)", names.len());
    ensure!(names.iter().any(|n| n == "ring"), "ring (the rustls provider) is not locked");
    for banned in ["aws-lc-sys", "aws-lc-rs", "openssl-sys", "openssl", "native-tls"] {
        ensure!(!names.iter().any(|n| n == banned), "Cargo.lock contains {banned}");
    }
    Ok(())
}

/// BUILD-PLAN section 1: no driver-role use case in `md-core` references `md_sensing::score` (OR-1; only the employer role and
/// the server call the weekly score).
#[test]
fn no_driver_use_case_references_the_weekly_score() -> Result<()> {
    let core_src = workspace::root().join("crates/md-core/src");
    let driver_files: Vec<_> = source::rust_files(&core_src)?
        .into_iter()
        .filter(|p| {
            let rel = p.strip_prefix(&core_src).unwrap_or(p);
            rel.starts_with("driver") || rel.starts_with("driver.rs")
        })
        .collect();
    ensure!(!driver_files.is_empty(), "no driver-role file found under md-core/src: the scan would pass on nothing");
    for file in driver_files {
        let text = std::fs::read_to_string(&file)?;
        ensure!(!source::references_sensing_score(&text), "{} references md_sensing::score", file.display());
    }
    Ok(())
}

/// MODULE-MAP section 1: every module file has exactly one owning unit, named in its header comment, and the unit has a row.
#[test]
fn every_module_file_has_exactly_one_known_owner() -> Result<()> {
    let root = workspace::root();
    let units = modules::unit_names(&root)?;
    let files = modules::module_files(&root)?;
    ensure!(files.len() > 150, "only {} module files found: the scan looks empty", files.len());
    for f in &files {
        ensure!(f.owners.len() == 1, "{}: expected one `Owner unit:` line in the header, found {}", f.path.display(), f.owners.len());
        ensure!(units.contains(&f.owners[0]), "{}: owner `{}` has no row in .harness/build-plan", f.path.display(), f.owners[0]);
        ensure!(f.owners[0] != "md-suite", "{}: md-suite owns no files", f.path.display());
    }
    Ok(())
}

/// Every `ports.rs` and `testkit.rs` belongs to `md-c-ports`; `md-types` and `xtask` files belong to `md-skeleton`.
#[test]
fn ports_testkit_and_skeleton_files_have_their_fixed_owners() -> Result<()> {
    let files = modules::module_files(&workspace::root())?;
    ensure!(files.iter().filter(|f| f.name == "ports").count() == 18, "expected 18 ports.rs files");
    ensure!(files.iter().filter(|f| f.name == "testkit").count() == 18, "expected 18 testkit.rs files");
    for f in &files {
        let expected = match (f.name.as_str(), f.crate_name.as_str()) {
            ("ports" | "testkit", _) => Some("md-c-ports"),
            (_, "md-types" | "xtask") => Some("md-skeleton"),
            _ => None,
        };
        if let Some(expected) = expected {
            ensure!(f.owners == [expected], "{}: owner must be {expected}", f.path.display());
        }
    }
    Ok(())
}

/// `lib.rs` declares every module file of its crate and nothing else (so a unit never edits `lib.rs`).
#[test]
fn lib_rs_declares_exactly_the_module_files() -> Result<()> {
    let root = workspace::root();
    let files = modules::module_files(&root)?;
    for name in workspace::crate_names(&root)? {
        if name == "xtask" {
            continue; // lib.rs and main.rs are hand-written; its modules are checked by the tests above
        }
        let lib = std::fs::read_to_string(root.join("crates").join(&name).join("src/lib.rs"))?;
        let declared = modules::declared_modules(&lib);
        // src/bin/*.rs are binary crate roots, not modules of lib.rs
        let src = root.join("crates").join(&name).join("src");
        let on_disk: BTreeSet<String> = files
            .iter()
            .filter(|f| f.crate_name == name && !f.path.strip_prefix(&src).is_ok_and(|rel| rel.starts_with("bin")))
            .map(|f| f.name.clone())
            .collect();
        ensure!(declared == on_disk, "{name}: lib.rs declares {declared:?} but the files are {on_disk:?}");
    }
    Ok(())
}
