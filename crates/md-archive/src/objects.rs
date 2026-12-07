//! Owner unit: md-archive
//! The household archive: sealed objects behind a storage backend, keyed by household and the phone's content hash.
//! No delete is exposed; the only removal is `retention::sweep`.

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::{Mutex, PoisonError};

use md_core::ports::{Clock, ClockError};
use md_types::ids::HouseholdId;
use md_types::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::encryption::{self, ArchiveKey, CryptoError};
use crate::retention::{retention, Retention};

/// The SHA-256 of the object's bytes: the object's name. The phone claims it; `Archive::put` recomputes it and never trusts the claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(pub [u8; 32]);

impl ObjectId {
    /// The name the bytes must carry.
    pub fn of(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }
}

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

    const fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => Self::TrailDay,
            1 => Self::FuelRecord,
            2 => Self::FuelTrace,
            3 => Self::FuelPhoto,
            4 => Self::PayRecord,
            5 => Self::RewardRecord,
            6 => Self::Selfie,
            7 => Self::Document,
            8 => Self::FaceCheckPhoto,
            _ => return None,
        })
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
    #[error("the storage host sent a reply this archive cannot read")]
    BadResponse,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ArchiveError {
    #[error("the bytes do not hash to the object id claimed for them")]
    IdMismatch,
    #[error("clock: {0}")]
    Clock(#[from] ClockError),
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

pub struct Archive<B, K, C> {
    pub(crate) backend: B,
    keys: K,
    pub(crate) clock: C,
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

impl<B: ObjectBackend, K: KeyProvider, C: Clock> Archive<B, K, C> {
    pub fn new(backend: B, keys: K, clock: C) -> Self {
        Self { backend, keys, clock }
    }

    pub fn clock(&self) -> &C {
        &self.clock
    }

    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// Stores `bytes` sealed under the household's key and returns the acknowledgement only after reading the object back.
    /// The bytes must hash to `id` (checked first, nothing is stored otherwise); the creation time is the clock's.
    /// Storing the same bytes again is a no-op acknowledgement.
    pub async fn put(
        &self,
        household: HouseholdId,
        id: ObjectId,
        kind: ObjectKind,
        delete_after: Option<Timestamp>,
        bytes: &[u8],
    ) -> Result<Ack, ArchiveError> {
        if ObjectId::of(bytes) != id {
            return Err(ArchiveError::IdMismatch);
        }
        if delete_after.is_some() && retention(kind) == Retention::Forever {
            return Err(ArchiveError::DeadlineNotAllowed);
        }
        let key = self.keys.key(household).ok_or(ArchiveError::NoKey)?;
        let ack = Ack { household, id, kind, len: bytes.len() as u64 };
        if let Some(existing) = self.backend.get(household, id).await? {
            return if open_object(&key, household, id, &existing).is_ok_and(|p| p == bytes) { Ok(ack) } else { Err(ArchiveError::Conflict) };
        }
        let created = self.clock.now()?;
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

/// The storage host over HTTP/1.1 (`base_url` is the host's address, `https://` in production).
/// Wire form: `PUT|GET|DELETE {base}/objects/{household hex}/{id hex}` with the sealed bytes as the body and the plain
/// metadata in `x-kind`, `x-created` and `x-delete-after` (milliseconds, absent when none); `GET {base}/expired?now=<ms>`
/// answers one `{household hex} {id hex} {kind}` line per object; an unknown object is a 404.
pub struct HttpBackend {
    client: reqwest::Client,
    base: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex_id(s: &str) -> Option<ObjectId> {
    let mut id = [0u8; 32];
    if s.len() != 64 || !s.is_ascii() {
        return None;
    }
    for (slot, pair) in id.iter_mut().zip(s.as_bytes().chunks(2)) {
        *slot = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(ObjectId(id))
}

impl HttpBackend {
    pub fn new(base_url: impl Into<String>) -> Result<Self, BackendError> {
        // Idempotent: an Err only means a provider is already installed. Deprecated for lack of post-quantum groups; the workspace builds rustls with `ring` only.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::Client::builder().build().map_err(|_| BackendError::Unavailable)?;
        Ok(Self { client, base: base_url.into().trim_end_matches('/').to_owned() })
    }

    fn url(&self, household: HouseholdId, id: ObjectId) -> String {
        format!("{}/objects/{:032x}/{}", self.base, household.as_u128(), hex(&id.0))
    }
}

impl ObjectBackend for HttpBackend {
    async fn put(&self, household: HouseholdId, id: ObjectId, object: StoredObject) -> Result<(), BackendError> {
        let mut req = self
            .client
            .put(self.url(household, id))
            .header("x-kind", u32::from(object.kind.code()))
            .header("x-created", object.created.unix_millis());
        if let Some(t) = object.delete_after {
            req = req.header("x-delete-after", t.unix_millis());
        }
        let resp = req.body(object.sealed).send().await.map_err(|_| BackendError::Unavailable)?;
        if resp.status().is_success() { Ok(()) } else { Err(BackendError::Unavailable) }
    }

    async fn get(&self, household: HouseholdId, id: ObjectId) -> Result<Option<StoredObject>, BackendError> {
        let resp = self.client.get(self.url(household, id)).send().await.map_err(|_| BackendError::Unavailable)?;
        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !resp.status().is_success() {
            return Err(BackendError::Unavailable);
        }
        let num = |name: &str| resp.headers().get(name).and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<i64>().ok());
        let kind = num("x-kind").and_then(|c| u8::try_from(c).ok()).and_then(ObjectKind::from_code).ok_or(BackendError::BadResponse)?;
        let created = Timestamp::from_unix_millis(num("x-created").ok_or(BackendError::BadResponse)?);
        let delete_after = num("x-delete-after").map(Timestamp::from_unix_millis);
        let sealed = resp.bytes().await.map_err(|_| BackendError::Unavailable)?.to_vec();
        Ok(Some(StoredObject { kind, created, delete_after, sealed }))
    }

    async fn expired(&self, now: Timestamp) -> Result<Vec<(HouseholdId, ObjectId, ObjectKind)>, BackendError> {
        let url = format!("{}/expired?now={}", self.base, now.unix_millis());
        let resp = self.client.get(url).send().await.map_err(|_| BackendError::Unavailable)?;
        if !resp.status().is_success() {
            return Err(BackendError::Unavailable);
        }
        let text = resp.text().await.map_err(|_| BackendError::Unavailable)?;
        text.lines()
            .filter(|l| !l.is_empty())
            .map(|line| {
                let mut f = line.split(' ');
                let household = u128::from_str_radix(f.next()?, 16).ok()?;
                let id = unhex_id(f.next()?)?;
                let kind = ObjectKind::from_code(f.next()?.parse().ok()?)?;
                Some((HouseholdId::from_u128(household), id, kind))
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(BackendError::BadResponse)
    }

    async fn delete(&self, household: HouseholdId, id: ObjectId) -> Result<(), BackendError> {
        let resp = self.client.delete(self.url(household, id)).send().await.map_err(|_| BackendError::Unavailable)?;
        // Deleting what is already gone is done.
        if resp.status().is_success() || resp.status() == reqwest::StatusCode::NOT_FOUND { Ok(()) } else { Err(BackendError::Unavailable) }
    }
}
