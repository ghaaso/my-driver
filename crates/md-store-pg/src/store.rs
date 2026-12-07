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

/// A record by id, inside an open household transaction.
pub async fn tx_get(tx: &Transaction<'_>, id: RecordId) -> Result<Option<Vec<u8>>, PgError> {
    let (device, seq) = (uuid_text(id.device().as_u128()), seq_to_db(id.seq())?);
    let row = tx.query_opt("SELECT bytes FROM md_records WHERE device_id = $1::text::uuid AND seq = $2", &[&device, &seq]).await?;
    Ok(row.map(|r| r.get(0)))
}

/// The newest sequence number of `device`, inside an open household transaction.
pub async fn tx_last_seq(tx: &Transaction<'_>, device: DeviceId) -> Result<Option<Seq>, PgError> {
    let device = uuid_text(device.as_u128());
    let max: Option<i64> = tx.query_one("SELECT max(seq) FROM md_records WHERE device_id = $1::text::uuid", &[&device]).await?.get(0);
    max.map(|v| u64::try_from(v).map(Seq::new).map_err(|_| PgError::Refused("negative sequence number".into()))).transpose()
}

/// Stores a new record and gives it the household's next acceptance position. Call it under `serialized` (one writer per
/// household), after the log has validated the record; the caller must not call it twice for one id.
pub async fn tx_accept(tx: &Transaction<'_>, household: HouseholdId, id: RecordId, bytes: &[u8]) -> Result<(), PgError> {
    let (hh, device, seq) = (uuid_text(household.as_u128()), uuid_text(id.device().as_u128()), seq_to_db(id.seq())?);
    tx.execute(
        "INSERT INTO md_records (household_id, device_id, seq, bytes) VALUES ($1::text::uuid, $2::text::uuid, $3, $4)",
        &[&hh, &device, &seq, &bytes],
    )
    .await?;
    tx.execute(
        "INSERT INTO md_acceptance (household_id, position, device_id, seq)
         SELECT $1::text::uuid, coalesce(max(position), 0) + 1, $2::text::uuid, $3 FROM md_acceptance",
        &[&hh, &device, &seq],
    )
    .await?;
    Ok(())
}

/// Records the household's last upload time of `device`.
pub async fn tx_touch_upload(tx: &Transaction<'_>, household: HouseholdId, device: DeviceId, at_ms: i64) -> Result<(), PgError> {
    let (hh, device) = (uuid_text(household.as_u128()), uuid_text(device.as_u128()));
    tx.execute(
        "INSERT INTO md_upload_times (household_id, device_id, last_upload_ms) VALUES ($1::text::uuid, $2::text::uuid, $3)
         ON CONFLICT (household_id, device_id) DO UPDATE SET last_upload_ms = EXCLUDED.last_upload_ms",
        &[&hh, &device, &at_ms],
    )
    .await?;
    Ok(())
}

fn id_from_db(text: &str) -> Result<u128, PgError> {
    u128::from_str_radix(&text.replace('-', ""), 16).map_err(|_| PgError::Refused("malformed id in the database".into()))
}

fn u64_from_db(v: i64) -> Result<u64, PgError> {
    u64::try_from(v).map_err(|_| PgError::Refused("negative number in the database".into()))
}

/// A device of a household as the directory needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRow {
    pub device: DeviceId,
    /// `owner`, `delegate` or `driver`.
    pub role: String,
    pub public_key: Vec<u8>,
}

/// A stored notice of one recipient.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeRow {
    pub seq: u64,
    pub tier: String,
    pub body: String,
}

impl PgStore {
    /// The household's records in acceptance order with position greater than `after` (0 = from the start), at most
    /// `limit`, as `(position, bytes)`. Positions start at 1 and have no gaps.
    pub async fn list_after(&self, household: HouseholdId, after: u64, limit: u32) -> Result<Vec<(u64, Vec<u8>)>, PgError> {
        let (after, limit) = (i64::try_from(after).map_err(|_| PgError::Refused("position beyond i64".into()))?, i64::from(limit));
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let rows = tx
                    .query(
                        "SELECT a.position, r.bytes FROM md_acceptance a
                         JOIN md_records r ON r.household_id = a.household_id AND r.device_id = a.device_id AND r.seq = a.seq
                         WHERE a.position > $1 ORDER BY a.position LIMIT $2",
                        &[&after, &limit],
                    )
                    .await?;
                rows.iter().map(|r| Ok((u64_from_db(r.get(0))?, r.get(1)))).collect()
            })
        })
        .await
    }

    /// The last upload time of every device of the household that has uploaded, as `(device, unix ms)`.
    pub async fn upload_times(&self, household: HouseholdId) -> Result<Vec<(DeviceId, i64)>, PgError> {
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let rows = tx.query("SELECT device_id::text, last_upload_ms FROM md_upload_times", &[]).await?;
                rows.iter().map(|r| Ok((DeviceId::from_u128(id_from_db(r.get(0))?), r.get(1)))).collect()
            })
        })
        .await
    }

    /// Replaces the push token of `device` (one per device).
    pub async fn set_push_token(&self, household: HouseholdId, device: DeviceId, channel: &str, token: &str) -> Result<(), PgError> {
        let (hh, device, channel, token) = (uuid_text(household.as_u128()), uuid_text(device.as_u128()), channel.to_owned(), token.to_owned());
        self.scoped(household, move |tx| {
            Box::pin(async move {
                tx.execute(
                    "INSERT INTO md_push_tokens (household_id, device_id, channel, token) VALUES ($1::text::uuid, $2::text::uuid, $3, $4)
                     ON CONFLICT (household_id, device_id) DO UPDATE SET channel = EXCLUDED.channel, token = EXCLUDED.token",
                    &[&hh, &device, &channel, &token],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    pub async fn push_token(&self, household: HouseholdId, device: DeviceId) -> Result<Option<(String, String)>, PgError> {
        let device = uuid_text(device.as_u128());
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let row = tx.query_opt("SELECT channel, token FROM md_push_tokens WHERE device_id = $1::text::uuid", &[&device]).await?;
                Ok(row.map(|r| (r.get(0), r.get(1))))
            })
        })
        .await
    }

    pub async fn clear_push_token(&self, household: HouseholdId, device: DeviceId) -> Result<(), PgError> {
        let device = uuid_text(device.as_u128());
        self.scoped(household, move |tx| {
            Box::pin(async move {
                tx.execute("DELETE FROM md_push_tokens WHERE device_id = $1::text::uuid", &[&device]).await?;
                Ok(())
            })
        })
        .await
    }

    /// Queues a notice for `recipient`, numbered per recipient from 1 (one writer per household).
    pub async fn enqueue_notice(&self, household: HouseholdId, recipient: DeviceId, tier: &str, body: &str) -> Result<(), PgError> {
        let (hh, to, tier, body) = (uuid_text(household.as_u128()), uuid_text(recipient.as_u128()), tier.to_owned(), body.to_owned());
        self.serialized(household, move |tx| {
            Box::pin(async move {
                tx.execute(
                    "INSERT INTO md_notices (household_id, recipient, seq, tier, body)
                     SELECT $1::text::uuid, $2::text::uuid, coalesce(max(seq), 0) + 1, $3, $4 FROM md_notices WHERE recipient = $2::text::uuid",
                    &[&hh, &to, &tier, &body],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    /// The notices of `device` it has not acknowledged, oldest first.
    pub async fn outbox(&self, household: HouseholdId, device: DeviceId) -> Result<Vec<NoticeRow>, PgError> {
        let device = uuid_text(device.as_u128());
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let rows = tx
                    .query(
                        "SELECT n.seq, n.tier, n.body FROM md_notices n
                         WHERE n.recipient = $1::text::uuid
                           AND n.seq > coalesce((SELECT up_to FROM md_acks WHERE device_id = $1::text::uuid), 0)
                         ORDER BY n.seq",
                        &[&device],
                    )
                    .await?;
                rows.iter().map(|r| Ok(NoticeRow { seq: u64_from_db(r.get(0))?, tier: r.get(1), body: r.get(2) })).collect()
            })
        })
        .await
    }

    /// Acknowledges notices up to `up_to` (never moves backwards).
    pub async fn ack(&self, household: HouseholdId, device: DeviceId, up_to: u64) -> Result<(), PgError> {
        let up_to = i64::try_from(up_to).map_err(|_| PgError::Refused("ack beyond i64".into()))?;
        let (hh, device) = (uuid_text(household.as_u128()), uuid_text(device.as_u128()));
        self.scoped(household, move |tx| {
            Box::pin(async move {
                tx.execute(
                    "INSERT INTO md_acks (household_id, device_id, up_to) VALUES ($1::text::uuid, $2::text::uuid, $3)
                     ON CONFLICT (household_id, device_id) DO UPDATE SET up_to = greatest(md_acks.up_to, EXCLUDED.up_to)",
                    &[&hh, &device, &up_to],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    /// Enrols a device (or refuses a second enrolment of the same id).
    pub async fn enrol_device(&self, household: HouseholdId, device: DeviceId, role: &str, public_key: &[u8]) -> Result<(), PgError> {
        let (hh, device, role, key) = (uuid_text(household.as_u128()), uuid_text(device.as_u128()), role.to_owned(), public_key.to_vec());
        self.scoped(household, move |tx| {
            Box::pin(async move {
                tx.execute(
                    "INSERT INTO md_devices (household_id, device_id, role, public_key) VALUES ($1::text::uuid, $2::text::uuid, $3, $4)",
                    &[&hh, &device, &role, &key],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    /// The device if it is enrolled in the household and not revoked.
    pub async fn active_device(&self, household: HouseholdId, device: DeviceId) -> Result<Option<DeviceRow>, PgError> {
        let dev = uuid_text(device.as_u128());
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let row = tx
                    .query_opt("SELECT role, public_key FROM md_devices WHERE device_id = $1::text::uuid AND NOT revoked", &[&dev])
                    .await?;
                Ok(row.map(|r| DeviceRow { device, role: r.get(0), public_key: r.get(1) }))
            })
        })
        .await
    }

    /// Marks the device revoked and drops its push token; false if it was not an active device of the household.
    pub async fn revoke_device(&self, household: HouseholdId, device: DeviceId) -> Result<bool, PgError> {
        let dev = uuid_text(device.as_u128());
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let n = tx.execute("UPDATE md_devices SET revoked = true WHERE device_id = $1::text::uuid AND NOT revoked", &[&dev]).await?;
                tx.execute("DELETE FROM md_push_tokens WHERE device_id = $1::text::uuid", &[&dev]).await?;
                Ok(n == 1)
            })
        })
        .await
    }

    pub async fn add_car(&self, household: HouseholdId, car: u128) -> Result<(), PgError> {
        let (hh, car) = (uuid_text(household.as_u128()), uuid_text(car));
        self.scoped(household, move |tx| {
            Box::pin(async move {
                tx.execute("INSERT INTO md_cars (household_id, car_id) VALUES ($1::text::uuid, $2::text::uuid) ON CONFLICT DO NOTHING", &[&hh, &car]).await?;
                Ok(())
            })
        })
        .await
    }

    pub async fn owns_car(&self, household: HouseholdId, car: u128) -> Result<bool, PgError> {
        let car = uuid_text(car);
        self.scoped(household, move |tx| {
            Box::pin(async move { Ok(tx.query_opt("SELECT 1 FROM md_cars WHERE car_id = $1::text::uuid", &[&car]).await?.is_some()) })
        })
        .await
    }

    /// Stores the SHA-256 of a bearer token for `device`. Only the hash is ever stored.
    pub async fn add_token_hash(&self, household: HouseholdId, device: DeviceId, hash: &[u8; 32]) -> Result<(), PgError> {
        let (hh, device, hash) = (uuid_text(household.as_u128()), uuid_text(device.as_u128()), hash.to_vec());
        self.scoped(household, move |tx| {
            Box::pin(async move {
                tx.execute(
                    "INSERT INTO md_tokens (household_id, token_hash, device_id) VALUES ($1::text::uuid, $2, $3::text::uuid)",
                    &[&hh, &hash, &device],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    /// The stored hash, device and role of a token hash in the household, if its device is not revoked. The caller compares
    /// the returned hash with the one it computed, in constant time.
    pub async fn token_owner(&self, household: HouseholdId, hash: &[u8; 32]) -> Result<Option<(Vec<u8>, DeviceId, String)>, PgError> {
        let hash = hash.to_vec();
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let row = tx
                    .query_opt(
                        "SELECT t.token_hash, t.device_id::text, d.role FROM md_tokens t
                         JOIN md_devices d ON d.household_id = t.household_id AND d.device_id = t.device_id
                         WHERE t.token_hash = $1 AND NOT d.revoked",
                        &[&hash],
                    )
                    .await?;
                row.map(|r| Ok((r.get(0), DeviceId::from_u128(id_from_db(r.get(1))?), r.get(2)))).transpose()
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
