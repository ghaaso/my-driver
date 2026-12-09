//! Owner unit: md-store-sqlite
//! Module `store` of md-store-sqlite: the `Store` port over `records.db`.
//!
//! Unsafe statement: this crate contains no `unsafe` code (`unsafe_code = "deny"` in its manifest); the only unsafe
//! involved is inside the bundled SQLite and `rusqlite`.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use md_records::ports::{Appended, Store, StoreError};
use md_types::ids::{DeviceId, RecordId, Seq};
use rusqlite::{Connection, OptionalExtension, params};

use crate::records_db::open_records;
use crate::schema::SqliteError;

pub struct SqliteStore {
    conn: Mutex<Connection>,
}

fn unavailable(_: rusqlite::Error) -> StoreError {
    StoreError::Unavailable
}

fn seq_to_db(seq: Seq) -> Result<i64, StoreError> {
    i64::try_from(seq.get()).map_err(|_| StoreError::Refused("sequence number beyond i64".into()))
}

fn device_key(d: DeviceId) -> [u8; 16] {
    d.as_u128().to_be_bytes()
}

impl SqliteStore {
    pub fn open(path: &Path) -> Result<Self, SqliteError> {
        Ok(Self { conn: Mutex::new(open_records(path)?) })
    }
}

impl Store for SqliteStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let (dev, seq) = (device_key(id.device()), seq_to_db(id.seq())?);
        let conn = self.conn.lock().unwrap_or_else(PoisonError::into_inner);
        let inserted = conn
            .execute("INSERT INTO records (device, seq, bytes) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING", params![dev, seq, bytes])
            .map_err(unavailable)?;
        if inserted == 1 {
            return Ok(Appended::New);
        }
        let old: Vec<u8> = conn
            .query_row("SELECT bytes FROM records WHERE device = ?1 AND seq = ?2", params![dev, seq], |r| r.get(0))
            .map_err(unavailable)?;
        if old == bytes { Ok(Appended::Duplicate) } else { Err(StoreError::Conflict(id)) }
    }

    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        let (dev, seq) = (device_key(id.device()), seq_to_db(id.seq())?);
        let conn = self.conn.lock().unwrap_or_else(PoisonError::into_inner);
        conn.query_row("SELECT bytes FROM records WHERE device = ?1 AND seq = ?2", params![dev, seq], |r| r.get(0))
            .optional()
            .map_err(unavailable)
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        let conn = self.conn.lock().unwrap_or_else(PoisonError::into_inner);
        let max: Option<i64> =
            conn.query_row("SELECT MAX(seq) FROM records WHERE device = ?1", params![device_key(device)], |r| r.get(0)).map_err(unavailable)?;
        // A stored seq is always positive (written from a u64 that fit i64).
        Ok(max.and_then(|m| u64::try_from(m).ok()).map(Seq::new))
    }
}
