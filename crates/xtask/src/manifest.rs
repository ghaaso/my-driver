//! Owner unit: md-skeleton
//! A line-based reader of the `Cargo.toml` files (the workspace has no TOML parser in its lock, and these files are plain).

/// The tables of a manifest: `(table header without brackets, its non-blank non-comment lines)`.
/// Lines before the first header belong to the table named "".
pub fn tables(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = vec![(String::new(), Vec::new())];
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            out.push((line.trim_matches(|c| c == '[' || c == ']').to_owned(), Vec::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push(line.to_owned());
        }
    }
    out
}

/// The lines of one table, or an empty list.
pub fn table<'a>(tables: &'a [(String, Vec<String>)], name: &str) -> &'a [String] {
    tables.iter().find(|(n, _)| n == name).map_or(&[], |(_, lines)| lines.as_slice())
}

/// True when the manifest has `[lints]` with `workspace = true`.
pub fn inherits_workspace_lints(text: &str) -> bool {
    table(&tables(text), "lints").iter().any(|l| l == "workspace = true")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_split_on_headers_and_skip_comments() {
        let t = tables("# c\n[a]\nx = 1\n\n[a.b]\ny = 2\n");
        assert_eq!(table(&t, "a"), ["x = 1"]);
        assert_eq!(table(&t, "a.b"), ["y = 2"]);
        assert!(table(&t, "missing").is_empty());
    }

    #[test]
    fn workspace_lints_are_found_only_under_lints() {
        assert!(inherits_workspace_lints("[lints]\nworkspace = true\n"));
        assert!(!inherits_workspace_lints("[package]\nworkspace = true\n"));
        assert!(!inherits_workspace_lints("[lints.rust]\nunsafe_code = \"deny\"\n"));
    }
}
