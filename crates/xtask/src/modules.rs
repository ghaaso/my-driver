//! Owner unit: md-skeleton
//! Module files: one file per module, a header comment naming exactly one owning unit (P9-7).

use anyhow::{Context, Result};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The header line that names an owner: `//! Owner unit: <unit>`.
const OWNER_PREFIX: &str = "//! Owner unit: ";

pub struct ModuleFile {
    pub crate_name: String,
    pub path: PathBuf,
    /// File stem, for example `envelope`.
    pub name: String,
    /// Every `Owner unit:` line in the file's leading `//!` block.
    pub owners: Vec<String>,
}

/// The owner names in the leading `//!` block of a file.
pub fn header_owners(text: &str) -> Vec<String> {
    text.lines()
        .take_while(|l| l.starts_with("//!"))
        .filter_map(|l| l.strip_prefix(OWNER_PREFIX))
        .map(|o| o.trim().to_owned())
        .collect()
}

/// The module names a `lib.rs` declares (`pub mod x;` or `mod x;`, one per line; `#[cfg]` lines are separate).
pub fn declared_modules(lib_text: &str) -> BTreeSet<String> {
    lib_text
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            let rest = l.strip_prefix("pub mod ").or_else(|| l.strip_prefix("mod "))?;
            rest.strip_suffix(';').map(str::to_owned)
        })
        .collect()
}

/// Every unit with a row in `.harness/build-plan/<unit>.json`.
pub fn unit_names(root: &Path) -> Result<BTreeSet<String>> {
    let dir = root.join(".harness/build-plan");
    let mut units = BTreeSet::new();
    for entry in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if let Some(unit) = name.strip_suffix(".json") {
            units.insert(unit.to_owned());
        }
    }
    Ok(units)
}

/// Every `.rs` file under each crate's `src/`, except `lib.rs` and `main.rs`.
pub fn module_files(root: &Path) -> Result<Vec<ModuleFile>> {
    let mut out = Vec::new();
    for crate_name in crate::workspace::crate_names(root)? {
        for path in crate::source::rust_files(&root.join("crates").join(&crate_name).join("src"))? {
            let file = path.file_name().and_then(|f| f.to_str()).unwrap_or_default();
            if file == "lib.rs" || file == "main.rs" {
                continue;
            }
            let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            out.push(ModuleFile {
                crate_name: crate_name.clone(),
                name: file.trim_end_matches(".rs").to_owned(),
                owners: header_owners(&text),
                path,
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owners_come_only_from_the_leading_comment_block() {
        let text = "//! Owner unit: md-a\n//! more\nfn x() {}\n//! Owner unit: md-b\n";
        assert_eq!(header_owners(text), ["md-a"]);
        assert!(header_owners("fn x() {}\n").is_empty());
        assert_eq!(header_owners("//! Owner unit: a\n//! Owner unit: b\n"), ["a", "b"]);
    }

    #[test]
    fn declarations_are_read_one_per_line() {
        let set = declared_modules("//! doc\npub mod a;\n#[cfg(feature = \"testkit\")]\npub mod testkit;\nmod b;\nfn mod_like() {}\n");
        assert_eq!(set.into_iter().collect::<Vec<_>>(), ["a", "b", "testkit"]);
    }
}
