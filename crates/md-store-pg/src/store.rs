//! Owner unit: md-store-pg
//! Module `store` of md-store-pg: the household-scoped record store, and the per-household single writer (G-16).

use deadpool_postgres::{Pool, Transaction};
use tokio::runtime::Handle;
use md_records::ports::{Store, StoreError};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};

use crate::pool::PgError;
use crate::rls::{TxFuture, begin, begin_unscoped, uuid_text};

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

    /// The stored hash, device and role of a token hash in the household, if its device is not revoked and the token has not
    /// expired at `now_ms` (a token with no stored expiry never expires; pass `i64::MAX` to refuse every expiring token).
    /// The caller compares the returned hash with the one it computed, in constant time.
    pub async fn token_owner(&self, household: HouseholdId, hash: &[u8; 32], now_ms: i64) -> Result<Option<(Vec<u8>, DeviceId, String)>, PgError> {
        let hash = hash.to_vec();
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let row = tx
                    .query_opt(
                        "SELECT t.token_hash, t.device_id::text, d.role FROM md_tokens t
                         JOIN md_devices d ON d.household_id = t.household_id AND d.device_id = t.device_id
                         WHERE t.token_hash = $1 AND NOT d.revoked AND (t.expires_ms IS NULL OR t.expires_ms > $2)",
                        &[&hash, &now_ms],
                    )
                    .await?;
                row.map(|r| Ok((r.get(0), DeviceId::from_u128(id_from_db(r.get(1))?), r.get(2)))).transpose()
            })
        })
        .await
    }
}

/// The live invite of a household (md-x-server-signin): only the hash of its code is stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InviteRow {
    pub code_hash: Vec<u8>,
    pub created_ms: i64,
    pub wrong_tries: u8,
    pub used: bool,
}

/// Enrols a device inside an open household transaction. A device id belongs to one household: the unique index on the
/// device id refuses a second enrolment of it in any household, even two at the same moment. `Ok(false)` = refused.
pub async fn tx_enrol_device(tx: &Transaction<'_>, household: HouseholdId, device: DeviceId, role: &str, public_key: &[u8]) -> Result<bool, PgError> {
    let (hh, dev) = (uuid_text(household.as_u128()), uuid_text(device.as_u128()));
    let inserted = tx
        .execute(
            "INSERT INTO md_devices (household_id, device_id, role, public_key) VALUES ($1::text::uuid, $2::text::uuid, $3, $4) ON CONFLICT DO NOTHING",
            &[&hh, &dev, &role, &public_key],
        )
        .await?;
    Ok(inserted == 1)
}

/// Stores the SHA-256 of an access token (only the hash) and when it stops working (Unix ms), inside an open household transaction.
pub async fn tx_add_token_hash(tx: &Transaction<'_>, household: HouseholdId, device: DeviceId, hash: &[u8; 32], expires_ms: i64) -> Result<(), PgError> {
    let (hh, dev, hash) = (uuid_text(household.as_u128()), uuid_text(device.as_u128()), hash.to_vec());
    tx.execute(
        "INSERT INTO md_tokens (household_id, token_hash, device_id, expires_ms) VALUES ($1::text::uuid, $2, $3::text::uuid, $4)",
        &[&hh, &hash, &dev, &expires_ms],
    )
    .await?;
    Ok(())
}

/// Stores the SHA-256 of a refresh token (only the hash) and when it stops being valid.
pub async fn tx_add_refresh(tx: &Transaction<'_>, household: HouseholdId, device: DeviceId, hash: &[u8; 32], expires_ms: i64) -> Result<(), PgError> {
    let (hh, dev, hash) = (uuid_text(household.as_u128()), uuid_text(device.as_u128()), hash.to_vec());
    tx.execute(
        "INSERT INTO md_refresh_tokens (household_id, token_hash, device_id, expires_ms) VALUES ($1::text::uuid, $2, $3::text::uuid, $4)",
        &[&hh, &hash, &dev, &expires_ms],
    )
    .await?;
    Ok(())
}

/// Spends a refresh token: the stored hash and its device if the token exists, is unused, unexpired at `now_ms` and its
/// device is active; `None` otherwise. The caller compares the returned hash with its own in constant time. A second
/// call for the same token finds it used.
pub async fn tx_take_refresh(tx: &Transaction<'_>, hash: &[u8; 32], now_ms: i64) -> Result<Option<(Vec<u8>, DeviceId)>, PgError> {
    let hash = hash.to_vec();
    let row = tx
        .query_opt(
            "UPDATE md_refresh_tokens t SET used = true
             WHERE t.token_hash = $1 AND NOT t.used AND t.expires_ms > $2
               AND EXISTS (SELECT 1 FROM md_devices d WHERE d.household_id = t.household_id AND d.device_id = t.device_id AND NOT d.revoked)
             RETURNING t.token_hash, t.device_id::text",
            &[&hash, &now_ms],
        )
        .await?;
    row.map(|r| Ok((r.get(0), DeviceId::from_u128(id_from_db(r.get(1))?)))).transpose()
}

/// Makes `code_hash` the household's one live invite (an older one stops working). `lookup_hash` is the keyed hash of the bare
/// code that lets a typed code find this household (`PgStore::invite_household`); the database keeps it unique among unused invites.
pub async fn tx_put_invite(tx: &Transaction<'_>, household: HouseholdId, code_hash: &[u8; 32], lookup_hash: &[u8; 32], created_ms: i64) -> Result<(), PgError> {
    let (hh, hash, lookup) = (uuid_text(household.as_u128()), code_hash.to_vec(), lookup_hash.to_vec());
    tx.execute(
        "INSERT INTO md_invites (household_id, code_hash, lookup_hash, created_ms) VALUES ($1::text::uuid, $2, $3, $4)
         ON CONFLICT (household_id) DO UPDATE SET code_hash = EXCLUDED.code_hash, lookup_hash = EXCLUDED.lookup_hash,
           created_ms = EXCLUDED.created_ms, wrong_tries = 0, used = false",
        &[&hh, &hash, &lookup, &created_ms],
    )
    .await?;
    Ok(())
}

/// True if another household holds an unused invite with this lookup hash (`md_invite_code_taken`): the new code must be drawn again.
pub async fn tx_invite_code_taken(tx: &Transaction<'_>, household: HouseholdId, lookup_hash: &[u8; 32]) -> Result<bool, PgError> {
    let (hh, lookup) = (uuid_text(household.as_u128()), lookup_hash.to_vec());
    let row = tx.query_one("SELECT md_invite_code_taken($1, $2::text::uuid)", &[&lookup, &hh]).await?;
    Ok(row.get(0))
}

/// The household's invite, if it ever made one.
pub async fn tx_invite(tx: &Transaction<'_>, household: HouseholdId) -> Result<Option<InviteRow>, PgError> {
    let hh = uuid_text(household.as_u128());
    let row = tx.query_opt("SELECT code_hash, created_ms, wrong_tries, used FROM md_invites WHERE household_id = $1::text::uuid", &[&hh]).await?;
    row.map(|r| {
        let tries: i32 = r.get(2);
        Ok(InviteRow { code_hash: r.get(0), created_ms: r.get(1), wrong_tries: u8::try_from(tries).unwrap_or(u8::MAX), used: r.get(3) })
    })
    .transpose()
}

/// Counts one wrong try against the household's invite.
pub async fn tx_invite_wrong(tx: &Transaction<'_>, household: HouseholdId) -> Result<(), PgError> {
    let hh = uuid_text(household.as_u128());
    tx.execute("UPDATE md_invites SET wrong_tries = wrong_tries + 1 WHERE household_id = $1::text::uuid", &[&hh]).await?;
    Ok(())
}

/// Marks the household's invite used.
pub async fn tx_invite_spend(tx: &Transaction<'_>, household: HouseholdId) -> Result<(), PgError> {
    let hh = uuid_text(household.as_u128());
    tx.execute("UPDATE md_invites SET used = true WHERE household_id = $1::text::uuid", &[&hh]).await?;
    Ok(())
}

/// Stores the owner's passkey (credential id and public key).
pub async fn tx_owner_passkey(tx: &Transaction<'_>, household: HouseholdId, credential_id: &[u8], public_key: &[u8]) -> Result<(), PgError> {
    let hh = uuid_text(household.as_u128());
    tx.execute("INSERT INTO md_owner_passkeys (household_id, credential_id, public_key) VALUES ($1::text::uuid, $2, $3)", &[&hh, &credential_id, &public_key]).await?;
    Ok(())
}

/// Stores the result of an attestation check as evidence (one per device, the latest wins). Never a gate.
pub async fn tx_attestation(tx: &Transaction<'_>, household: HouseholdId, device: DeviceId, outcome: &str, level: &str, detail: &str, at_ms: i64) -> Result<(), PgError> {
    let (hh, dev) = (uuid_text(household.as_u128()), uuid_text(device.as_u128()));
    tx.execute(
        "INSERT INTO md_attestations (household_id, device_id, outcome, level, detail, at_ms) VALUES ($1::text::uuid, $2::text::uuid, $3, $4, $5, $6)
         ON CONFLICT (household_id, device_id) DO UPDATE SET outcome = EXCLUDED.outcome, level = EXCLUDED.level, detail = EXCLUDED.detail, at_ms = EXCLUDED.at_ms",
        &[&hh, &dev, &outcome, &level, &detail, &at_ms],
    )
    .await?;
    Ok(())
}

impl PgStore {
    /// The household an active device belongs to, found from the device id alone through `md_device_household` (a SECURITY
    /// DEFINER function that returns the household id and nothing else). `None` for an unknown or revoked device.
    pub async fn device_household(&self, device: DeviceId) -> Result<Option<HouseholdId>, PgError> {
        let mut client = self.pool.get().await?;
        let tx = begin_unscoped(&mut client).await?;
        let row = tx.query_one("SELECT md_device_household($1::text::uuid)::text", &[&uuid_text(device.as_u128())]).await?;
        tx.commit().await?;
        let found: Option<String> = row.get(0);
        found.map(|h| Ok(HouseholdId::from_u128(id_from_db(&h)?))).transpose()
    }

    /// The household of the live invite (unused, made at most `ttl_ms` before `now_ms`) whose keyed code hash is `lookup_hash`:
    /// how a typed code, which names no household, finds its household. `md_invite_household` returns the household id and nothing else.
    pub async fn invite_household(&self, lookup_hash: &[u8; 32], now_ms: i64, ttl_ms: i64) -> Result<Option<HouseholdId>, PgError> {
        let mut client = self.pool.get().await?;
        let tx = begin_unscoped(&mut client).await?;
        let row = tx.query_one("SELECT md_invite_household($1, $2, $3)::text", &[&lookup_hash.as_slice(), &now_ms, &ttl_ms]).await?;
        tx.commit().await?;
        let found: Option<String> = row.get(0);
        found.map(|h| Ok(HouseholdId::from_u128(id_from_db(&h)?))).transpose()
    }

    /// The household of an unexpired access token (by its hash) whose device is active: how a restarted server finds the
    /// session of a token it no longer holds in memory. `md_token_household` returns the household id and nothing else.
    pub async fn token_household(&self, hash: &[u8; 32], now_ms: i64) -> Result<Option<HouseholdId>, PgError> {
        let mut client = self.pool.get().await?;
        let tx = begin_unscoped(&mut client).await?;
        let row = tx.query_one("SELECT md_token_household($1, $2)::text", &[&hash.as_slice(), &now_ms]).await?;
        tx.commit().await?;
        let found: Option<String> = row.get(0);
        found.map(|h| Ok(HouseholdId::from_u128(id_from_db(&h)?))).transpose()
    }

    /// Deletes access tokens expired at `now_ms` and refresh tokens that are used or expired, in every household
    /// (`md_purge_expired_tokens`). Returns `(access tokens, refresh tokens)` deleted.
    pub async fn purge_expired_tokens(&self, now_ms: i64) -> Result<(u64, u64), PgError> {
        let mut client = self.pool.get().await?;
        let tx = begin_unscoped(&mut client).await?;
        let row = tx.query_one("SELECT access_deleted, refresh_deleted FROM md_purge_expired_tokens($1)", &[&now_ms]).await?;
        tx.commit().await?;
        Ok((u64_from_db(row.get(0))?, u64_from_db(row.get(1))?))
    }

    /// The active owner devices of a household (the order is the database's).
    pub async fn owner_devices(&self, household: HouseholdId) -> Result<Vec<DeviceId>, PgError> {
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let rows = tx.query("SELECT device_id::text FROM md_devices WHERE role = 'owner' AND NOT revoked", &[]).await?;
                rows.iter().map(|r| Ok(DeviceId::from_u128(id_from_db(r.get(0))?))).collect()
            })
        })
        .await
    }

    /// The attestation evidence of a device as `(outcome, level, detail)`.
    pub async fn attestation(&self, household: HouseholdId, device: DeviceId) -> Result<Option<(String, String, String)>, PgError> {
        let dev = uuid_text(device.as_u128());
        self.scoped(household, move |tx| {
            Box::pin(async move {
                let row = tx.query_opt("SELECT outcome, level, detail FROM md_attestations WHERE device_id = $1::text::uuid", &[&dev]).await?;
                Ok(row.map(|r| (r.get(0), r.get(1), r.get(2))))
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
