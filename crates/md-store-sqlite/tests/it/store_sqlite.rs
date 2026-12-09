//! Owner unit: md-store-sqlite
//! Tests of the SQLite adapter, on real files in a per-test temp folder.

use std::path::PathBuf;

use md_records::ports::{Appended, Store};
use md_records::testkit::contract_store;
use md_store_sqlite::records_db::open_records;
use md_store_sqlite::schema::{SCHEMA_VERSION, SqliteError};
use md_store_sqlite::store::SqliteStore;
use md_store_sqlite::telemetry_db::open_telemetry;
use md_types::ids::{DeviceId, RecordId, Seq};

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("md-store-sqlite-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn pragma(c: &rusqlite::Connection, name: &str) -> String {
    c.query_row(&format!("PRAGMA {name}"), [], |r| r.get::<_, rusqlite::types::Value>(0))
        .map(|v| match v {
            rusqlite::types::Value::Text(s) => s,
            rusqlite::types::Value::Integer(i) => i.to_string(),
            other => format!("{other:?}"),
        })
        .expect("pragma")
}

/// The bundled SQLite version is 3.51.3 or later.
#[test]
fn sqlite_inv_001() {
    assert!(rusqlite::version_number() >= 3_051_003, "bundled SQLite is {}", rusqlite::version());
}

/// `records.db` opens in WAL mode with synchronous FULL.
#[test]
fn sqlite_inv_002() {
    let c = open_records(&temp("inv002").join("records.db")).expect("open");
    assert_eq!(pragma(&c, "journal_mode"), "wal");
    assert_eq!(pragma(&c, "synchronous"), "2"); // FULL
}

/// `telemetry.db` opens in WAL mode with synchronous NORMAL.
#[test]
fn sqlite_inv_003() {
    let c = open_telemetry(&temp("inv003").join("telemetry.db")).expect("open");
    assert_eq!(pragma(&c, "journal_mode"), "wal");
    assert_eq!(pragma(&c, "synchronous"), "1"); // NORMAL
}

/// The crate states its `unsafe` use in one crate-level statement.
#[test]
fn sqlite_inv_004() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut statements = 0;
    for entry in std::fs::read_dir(src).expect("src") {
        let text = std::fs::read_to_string(entry.expect("entry").path()).expect("read");
        statements += text.matches("Unsafe statement:").count();
        // Code (not comments) must not use `unsafe`; the statement says the crate has none.
        assert!(!text.lines().filter(|l| !l.trim_start().starts_with("//")).any(|l| l.contains("unsafe ")), "unsafe code found");
    }
    assert_eq!(statements, 1);
}

/// The schema version stored in each file equals the latest entry of `md-wire`'s SQLite version table; a file with a newer version is refused.
#[test]
fn sqlite_inv_005() {
    assert_eq!(SCHEMA_VERSION, md_wire::sqlite_schema::LATEST);
    let dir = temp("inv005");
    let (rec, tel) = (dir.join("records.db"), dir.join("telemetry.db"));
    for c in [open_records(&rec).expect("records"), open_telemetry(&tel).expect("telemetry")] {
        assert_eq!(pragma(&c, "user_version"), SCHEMA_VERSION.to_string());
    }
    for (path, open) in [(&rec, open_records as fn(&std::path::Path) -> _), (&tel, open_telemetry)] {
        rusqlite::Connection::open(path).expect("raw").pragma_update(None, "user_version", SCHEMA_VERSION + 1).expect("bump");
        assert!(matches!(open(path), Err(SqliteError::NewerSchema { .. })));
    }
}

/// The `Store` contract-test suite passes against real SQLite, the same suite the fake passes.
#[test]
fn sqlite_inv_006() {
    contract_store(&SqliteStore::open(&temp("inv006").join("records.db")).expect("open"));
}

/// Applying the same `(device_id, seq)` twice stores one row.
#[test]
fn sqlite_inv_007() {
    let path = temp("inv007").join("records.db");
    let store = SqliteStore::open(&path).expect("open");
    let id = RecordId::new(DeviceId::from_u128(7), Seq::FIRST);
    assert_eq!(store.append(id, b"x"), Ok(Appended::New));
    assert_eq!(store.append(id, b"x"), Ok(Appended::Duplicate));
    let n: i64 = rusqlite::Connection::open(&path).expect("raw").query_row("SELECT COUNT(*) FROM records", [], |r| r.get(0)).expect("count");
    assert_eq!(n, 1);
}
