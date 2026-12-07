//! Owner unit: md-store-sqlite
//! Module `telemetry_db` of md-store-sqlite: `telemetry.db`, trips and samples (synchronous NORMAL: losing the last samples is acceptable).

use std::path::Path;

use rusqlite::Connection;

use crate::schema::{SqliteError, open};

const DDL: &str = "CREATE TABLE trips (id INTEGER PRIMARY KEY, started_at INTEGER NOT NULL, ended_at INTEGER);
CREATE TABLE samples (trip_id INTEGER NOT NULL REFERENCES trips(id), at INTEGER NOT NULL, lat REAL NOT NULL, lon REAL NOT NULL, PRIMARY KEY (trip_id, at)) WITHOUT ROWID;";

pub fn open_telemetry(path: &Path) -> Result<Connection, SqliteError> {
    open(path, "NORMAL", DDL)
}
