//! Owner unit: md-skeleton
//! Reading `Cargo.lock`.

use anyhow::{Context, Result};
use std::path::Path;

/// Every package name in the lockfile (workspace members included), in file order.
pub fn package_names(root: &Path) -> Result<Vec<String>> {
    let text = std::fs::read_to_string(root.join("Cargo.lock")).context("reading Cargo.lock")?;
    Ok(names_in(&text))
}

pub fn names_in(lock_text: &str) -> Vec<String> {
    lock_text
        .lines()
        .filter_map(|line| line.strip_prefix("name = \"")?.strip_suffix('"'))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::names_in;

    #[test]
    fn names_are_read_from_package_tables() {
        let text = "[[package]]\nname = \"a\"\nversion = \"1\"\n\n[[package]]\nname = \"b-c\"\n";
        assert_eq!(names_in(text), ["a", "b-c"]);
    }
}
