//! Owner unit: md-store-sqlite
//! Module `schema` of md-store-sqlite: opening a database file, its pragmas, and the schema version stored in it.

use rusqlite::Connection;

/// Schema version this build writes. Must equal the latest entry of `md-wire`'s SQLite version table (test `sqlite_inv_005`).
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum SqliteError {
    #[error("sqlite: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("the file has schema version {found}, newer than this build's {supported}")]
    NewerSchema { found: u32, supported: u32 },
}

/// Opens `path` in WAL mode with the given `synchronous` setting (`FULL` or `NORMAL`), then creates `ddl` in a new file
/// or refuses a file whose stored version is newer than ours.
pub(crate) fn open(path: &std::path::Path, synchronous: &str, ddl: &str) -> Result<Connection, SqliteError> {
    // TODO(ADR-007 encryption at rest)
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", synchronous)?;
    let found: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if found > SCHEMA_VERSION {
        return Err(SqliteError::NewerSchema { found, supported: SCHEMA_VERSION });
    }
    if found == 0 {
        // shortcut: only version 1 exists, so a fresh file is just created; add stepwise migrations with version 2.
        conn.execute_batch(ddl)?;
        conn.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    }
    Ok(conn)
}
