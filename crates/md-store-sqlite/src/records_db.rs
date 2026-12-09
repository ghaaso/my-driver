//! Owner unit: md-store-sqlite
//! Module `records_db` of md-store-sqlite: `records.db`, the append-only envelope log (synchronous FULL).

use std::path::Path;

use rusqlite::Connection;

use crate::schema::{SqliteError, open};

const DDL: &str = "CREATE TABLE records (device BLOB NOT NULL, seq INTEGER NOT NULL, bytes BLOB NOT NULL, PRIMARY KEY (device, seq)) WITHOUT ROWID;
CREATE TABLE chain_heads (device BLOB PRIMARY KEY, seq INTEGER NOT NULL, hash BLOB NOT NULL) WITHOUT ROWID;";

pub fn open_records(path: &Path) -> Result<Connection, SqliteError> {
    open(path, "FULL", DDL)
}
