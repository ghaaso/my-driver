//! Owner unit: md-archive
//! The household archive: sealed objects behind a storage backend, keyed by household and the phone's content hash.
//! No delete is exposed; the only removal is `retention::sweep`.

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::{Mutex, PoisonError};

use md_types::ids::HouseholdId;
use md_types::time::Timestamp;

use crate::encryption::{self, ArchiveKey, CryptoError};
use crate::retention::{retention, Retention};

/// The SHA-256 of the object's bytes, computed by the phone; the archive treats it as the object's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(pub [u8; 32]);

/// What leaves a phone for the archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ObjectKind {
    TrailDay,
    FuelRecord,
    FuelTrace,
    FuelPhoto,
    PayRecord,
    RewardRecord,
    Selfie,
    Document,
    FaceCheckPhoto,
}

impl ObjectKind {
    const fn code(self) -> u8 {
        self as u8
    }
}

/// A stored object as the backend sees it: opaque ciphertext plus the plain metadata the deletion job needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredObject {
    pub kind: ObjectKind,
    pub created: Timestamp,
    pub delete_after: Option<Timestamp>,
    pub sealed: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BackendError {
    #[error("the storage host is unavailable")]
    Unavailable,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ArchiveError {
    #[error("storage: {0}")]
    Backend(#[from] BackendError),
    #[error("encryption: {0}")]
    Crypto(#[from] CryptoError),
    #[error("no archive key for this household")]
    NoKey,
    #[error("the archive does not hold the object after writing it")]
    Unconfirmed,
    #[error("a different object is already stored under this id")]
    Conflict,
    #[error("this kind of object is kept for ever and takes no deletion deadline")]
    DeadlineNotAllowed,
}

/// Storage host seam (ADR-004 D4). Futures are `Send` so the server can drive them from any task.
pub trait ObjectBackend: Send + Sync {
    fn put(&self, household: HouseholdId, id: ObjectId, object: StoredObject) -> impl Future<Output = Result<(), BackendError>> + Send;
    fn get(&self, household: HouseholdId, id: ObjectId) -> impl Future<Output = Result<Option<StoredObject>, BackendError>> + Send;
    /// Objects whose deletion deadline is at or before `now`.
    fn expired(&self, now: Timestamp) -> impl Future<Output = Result<Vec<(HouseholdId, ObjectId, ObjectKind)>, BackendError>> + Send;
    fn delete(&self, household: HouseholdId, id: ObjectId) -> impl Future<Output = Result<(), BackendError>> + Send;
}

/// Where the per-household keys live (the server's key store; never the storage host).
pub trait KeyProvider: Send + Sync {
    fn key(&self, household: HouseholdId) -> Option<ArchiveKey>;
}

/// The archive's proof that it holds the object: the phone may drop it only against this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ack {
    pub household: HouseholdId,
    pub id: ObjectId,
    pub kind: ObjectKind,
    pub len: u64,
}

pub struct Archive<B, K> {
    pub(crate) backend: B,
    keys: K,
}

/// Binds household, name, kind and dates to the ciphertext: a copy moved to another household or name fails to open.
fn aad(household: HouseholdId, id: ObjectId, kind: ObjectKind, created: Timestamp, delete_after: Option<Timestamp>) -> Vec<u8> {
    let mut a = Vec::with_capacity(16 + 32 + 1 + 8 + 9);
    a.extend_from_slice(&household.as_u128().to_be_bytes());
    a.extend_from_slice(&id.0);
    a.push(kind.code());
    a.extend_from_slice(&created.unix_millis().to_be_bytes());
    match delete_after {
        Some(t) => {
            a.push(1);
            a.extend_from_slice(&t.unix_millis().to_be_bytes());
        }
        None => a.push(0),
    }
    a
}

fn open_object(key: &ArchiveKey, household: HouseholdId, id: ObjectId, o: &StoredObject) -> Result<Vec<u8>, CryptoError> {
    encryption::open(key, &aad(household, id, o.kind, o.created, o.delete_after), &o.sealed)
}

impl<B: ObjectBackend, K: KeyProvider> Archive<B, K> {
    pub fn new(backend: B, keys: K) -> Self {
        Self { backend, keys }
    }

    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// Stores `bytes` sealed under the household's key and returns the acknowledgement only after reading the object back.
    /// Storing the same bytes again is a no-op acknowledgement.
    pub async fn put(
        &self,
        household: HouseholdId,
        id: ObjectId,
        kind: ObjectKind,
        created: Timestamp,
        delete_after: Option<Timestamp>,
        bytes: &[u8],
    ) -> Result<Ack, ArchiveError> {
        if delete_after.is_some() && retention(kind) == Retention::Forever {
            return Err(ArchiveError::DeadlineNotAllowed);
        }
        let key = self.keys.key(household).ok_or(ArchiveError::NoKey)?;
        let ack = Ack { household, id, kind, len: bytes.len() as u64 };
        if let Some(existing) = self.backend.get(household, id).await? {
            return if open_object(&key, household, id, &existing).is_ok_and(|p| p == bytes) { Ok(ack) } else { Err(ArchiveError::Conflict) };
        }
        let sealed = encryption::seal(&key, &aad(household, id, kind, created, delete_after), bytes)?;
        let object = StoredObject { kind, created, delete_after, sealed };
        self.backend.put(household, id, object.clone()).await?;
        match self.backend.get(household, id).await? {
            Some(back) if back == object => Ok(ack),
            _ => Err(ArchiveError::Unconfirmed),
        }
    }

    /// The object's bytes as stored, or `None` when this household has no such object.
    pub async fn get(&self, household: HouseholdId, id: ObjectId) -> Result<Option<Vec<u8>>, ArchiveError> {
        let key = self.keys.key(household).ok_or(ArchiveError::NoKey)?;
        match self.backend.get(household, id).await? {
            Some(o) => Ok(Some(open_object(&key, household, id, &o)?)),
            None => Ok(None),
        }
    }
}

/// In-process storage host for tests and local runs.
#[derive(Default)]
pub struct MemoryBackend(Mutex<BTreeMap<(u128, ObjectId), StoredObject>>);

impl MemoryBackend {
    fn map(&self) -> std::sync::MutexGuard<'_, BTreeMap<(u128, ObjectId), StoredObject>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ObjectBackend for MemoryBackend {
    async fn put(&self, household: HouseholdId, id: ObjectId, object: StoredObject) -> Result<(), BackendError> {
        self.map().insert((household.as_u128(), id), object);
        Ok(())
    }

    async fn get(&self, household: HouseholdId, id: ObjectId) -> Result<Option<StoredObject>, BackendError> {
        Ok(self.map().get(&(household.as_u128(), id)).cloned())
    }

    async fn expired(&self, now: Timestamp) -> Result<Vec<(HouseholdId, ObjectId, ObjectKind)>, BackendError> {
        Ok(self
            .map()
            .iter()
            .filter(|(_, o)| o.delete_after.is_some_and(|t| t <= now))
            .map(|((h, id), o)| (HouseholdId::from_u128(*h), *id, o.kind))
            .collect())
    }

    async fn delete(&self, household: HouseholdId, id: ObjectId) -> Result<(), BackendError> {
        self.map().remove(&(household.as_u128(), id));
        Ok(())
    }
}

/// Fixed keys per household; the server's real key store implements `KeyProvider` itself.
#[derive(Default)]
pub struct StaticKeys(pub BTreeMap<u128, [u8; 32]>);

impl KeyProvider for StaticKeys {
    fn key(&self, household: HouseholdId) -> Option<ArchiveKey> {
        self.0.get(&household.as_u128()).map(|k| ArchiveKey::from_bytes(*k))
    }
}
