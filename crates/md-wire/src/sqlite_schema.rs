//! Owner unit: md-c-wire
//! Module `sqlite_schema` of md-wire: the SQLite schema version table shared by `records.db` and
//! `telemetry.db`. Versions start at 1 and rise by one; a file stores the version it was built at.

/// One schema version and what it introduced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaVersion {
    pub version: u32,
    pub description: &'static str,
}

/// Every schema version, oldest first. Append only.
pub const VERSIONS: &[SchemaVersion] = &[SchemaVersion {
    version: 1,
    description: "initial schema: records.db envelope log, chain heads, projections; telemetry.db trips and samples",
}];

/// The latest schema version.
pub const LATEST: u32 = match VERSIONS.last() {
    Some(v) => v.version,
    None => 0,
};
