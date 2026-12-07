//! Owner unit: md-store-pg
//! Module `store` of md-store-pg: the household-scoped record store, and the per-household single writer (G-16).

use deadpool_postgres::{Pool, Transaction};
use tokio::runtime::Handle;
use md_records::ports::{Store, StoreError};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};

use crate::pool::PgError;
use crate::rls::{TxFuture, begin, uuid_text};

pub use md_records::ports::Appended;

/// The PostgreSQL record store. Every call names its household; the database, not this code, keeps households apart.
#[derive(Clone)]
pub struct PgStore {
    pool: Pool,
}

fn seq_to_db(seq: Seq) -> Result<i64, PgError> {
    i64::try_from(seq.get()).map_err(|_| PgError::Refused("sequence number beyond i64".into()))
}

/// Folds the 128-bit household id into the 64-bit advisory-lock key; a collision only serialises two households.
fn lock_key(household: HouseholdId) -> i64 {
    let h = household.as_u128();
    // Bit reinterpretation of the folded halves is the point.
    (((h >> 64) as u64) ^ (h as u64)) as i64
}

impl PgStore {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    /// Runs `body` in one transaction scoped to `household` (RLS only): commits on `Ok`, rolls back on `Err`.
    pub async fn scoped<T, F>(&self, household: HouseholdId, body: F) -> Result<T, PgError>
    where
        F: Send + for<'a, 'b> FnOnce(&'a Transaction<'b>) -> TxFuture<'a, T>,
    {
        let mut client = self.pool.get().await?;
        let tx = begin(&mut client, household).await?;
        let out = body(&tx).await?;
        tx.commit().await?;
        Ok(out)
    }

    /// Like `scoped`, and takes the household's writer lock first (`pg_advisory_xact_lock`, released at commit or
    /// rollback). Two money decisions on one household therefore run one after the other, never interleaved (G-16).
    pub async fn serialized<T, F>(&self, household: HouseholdId, body: F) -> Result<T, PgError>
    where
        F: 'static + Send + for<'a, 'b> FnOnce(&'a Transaction<'b>) -> TxFuture<'a, T>,
    {
        let key = lock_key(household);
        self.scoped(household, move |tx| {
            Box::pin(async move {
                tx.execute("SELECT pg_advisory_xact_lock($1)", &[&key]).await?;
                body(tx).await
            })
        })
        .await
    }

    /// Appends once; the same bytes again is `Duplicate`, other bytes under the same id is `PgError::Conflict`.
    pub async fn append(&self, household: HouseholdId, id: RecordId, bytes: &[u8]) -> Result<Appended, PgError> {
        let (device, seq) = (uuid_text(id.device().as_u128()), seq_to_db(id.seq())?);
        let (hh, bytes) = (uuid_text(household.as_u128()), bytes.to_vec()); // owned: the boxed future must not borrow from the caller
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let inserted = tx
                    .execute(
                        "INSERT INTO md_records (household_id, device_id, seq, bytes) VALUES ($1::text::uuid, $2::text::uuid, $3, $4) ON CONFLICT DO NOTHING",
                        &[&hh, &device, &seq, &bytes],
                    )
                    .await?;
                if inserted == 1 {
                    return Ok(Appended::New);
                }
                let old: Vec<u8> = tx
                    .query_one("SELECT bytes FROM md_records WHERE device_id = $1::text::uuid AND seq = $2", &[&device, &seq])
                    .await?
                    .get(0);
                if old == bytes { Ok(Appended::Duplicate) } else { Err(PgError::Conflict(id)) }
            })
        })
        .await
    }

    pub async fn get(&self, household: HouseholdId, id: RecordId) -> Result<Option<Vec<u8>>, PgError> {
        let (device, seq) = (uuid_text(id.device().as_u128()), seq_to_db(id.seq())?);
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let row = tx
                    .query_opt("SELECT bytes FROM md_records WHERE device_id = $1::text::uuid AND seq = $2", &[&device, &seq])
                    .await?;
                Ok(row.map(|r| r.get(0)))
            })
        })
        .await
    }

    pub async fn last_seq(&self, household: HouseholdId, device: DeviceId) -> Result<Option<Seq>, PgError> {
        let device = uuid_text(device.as_u128());
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let max: Option<i64> = tx.query_one("SELECT max(seq) FROM md_records WHERE device_id = $1::text::uuid", &[&device]).await?.get(0);
                max.map(|v| u64::try_from(v).map(Seq::new).map_err(|_| PgError::Refused("negative sequence number".into()))).transpose()
            })
        })
        .await
    }
}

/// `PgStore` bound to one household, as the sync `Store` port needs: each call blocks on the runtime `Handle`.
/// Call it only from a thread that is not a runtime worker (`spawn_blocking` or a plain thread); `Handle::block_on` panics inside one.
#[derive(Clone)]
pub struct HouseholdStore {
    store: PgStore,
    household: HouseholdId,
    handle: Handle,
}

impl HouseholdStore {
    pub fn new(store: PgStore, household: HouseholdId, handle: Handle) -> Self {
        Self { store, household, handle }
    }
}

fn port_error(e: PgError) -> StoreError {
    match e {
        PgError::Conflict(id) => StoreError::Conflict(id),
        PgError::Refused(why) => StoreError::Refused(why),
        PgError::Create(_) | PgError::Pool(_) | PgError::Db(_) => StoreError::Unavailable,
    }
}

impl Store for HouseholdStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        self.handle.block_on(self.store.append(self.household, id, bytes)).map_err(port_error)
    }

    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        self.handle.block_on(self.store.get(self.household, id)).map_err(port_error)
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        self.handle.block_on(self.store.last_seq(self.household, device)).map_err(port_error)
    }
}
