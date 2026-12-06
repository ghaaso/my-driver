//! Owner unit: md-skeleton
//! Reading Rust sources. Every detector here is a tripwire (a text scan), not a proof; each lists the forms it misses.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Every `.rs` file under `dir`, recursively, sorted. A missing folder is an error (a scan of nothing must not pass).
pub fn rust_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).with_context(|| format!("reading {}", d.display()))? {
            let path = entry?.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// The text with whole-line `//` comments (doc comments included) removed. Misses: block comments, trailing comments.
pub fn code_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.trim_start().starts_with("//"))
}

fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty())
}

/// True when code names the weekly score of `md-sensing`: the path `md_sensing::score`, or a file that uses
/// `md_sensing` and mentions the word `score` anywhere in code (covers `use md_sensing::{score, ..}`).
/// Misses: a rename (`use md_sensing as m; m::score`), a macro, a path built in a string.
pub fn references_sensing_score(text: &str) -> bool {
    let code: Vec<&str> = code_lines(text).collect();
    code.iter().any(|l| l.contains("md_sensing::score"))
        || (code.iter().any(|l| words(l).any(|w| w == "md_sensing")) && code.iter().any(|l| words(l).any(|w| w == "score")))
}

/// True when code holds the keyword `unsafe` as a word. Misses: block comments, and a string holding the word is a false hit.
pub fn contains_unsafe_keyword(text: &str) -> bool {
    code_lines(text).any(|l| words(l).any(|w| w == "unsafe"))
}

/// True when the text names a Google Maps cloud host (tiles, geocoding, directions, Roads, Places; UR-1, MOV-046).
/// Misses: a host assembled at run time.
pub fn mentions_google_maps_host(text: &str) -> bool {
    const HOSTS: [&str; 7] = [
        "maps.googleapis.com",
        "maps.google.com",
        "places.googleapis.com",
        "routes.googleapis.com",
        "roads.googleapis.com",
        "googleapis.com/maps",
        "mt.google.com",
    ];
    HOSTS.iter().any(|h| text.contains(h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_score_detector_fires_on_real_references_only() {
        assert!(references_sensing_score("use md_sensing::score::weekly;\n"));
        assert!(references_sensing_score("use md_sensing::{summary, score};\n"));
        assert!(references_sensing_score("use md_sensing::{\n    summary,\n    score,\n};\n"));
        assert!(!references_sensing_score("// md_sensing::score is employer-only\nfn x() {}\n"));
        assert!(!references_sensing_score("//! md_sensing::score\nuse md_sensing::summary;\n"));
        assert!(!references_sensing_score("fn score() {}\n"));
    }

    #[test]
    fn the_unsafe_detector_ignores_comments_and_longer_words() {
        assert!(contains_unsafe_keyword("fn f() { unsafe { g() } }\n"));
        assert!(!contains_unsafe_keyword("// unsafe is not used\n#![forbid(unsafe_code)]\n"));
    }

    #[test]
    fn the_host_detector_fires() {
        assert!(mentions_google_maps_host("let u = \"https://maps.googleapis.com/maps/api/geocode\";"));
        assert!(!mentions_google_maps_host("let u = \"https://tiles.example.org/\";"));
    }
}
