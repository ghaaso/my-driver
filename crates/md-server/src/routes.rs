//! Owner unit: md-server-api
//! Module `routes` of md-server: the handlers of the md-wire `/v1` routes. Deny by default: every household route checks the
//! caller's household against the path, and every route that changes or reveals another person's data checks the caller's
//! role (md-identity `Role`) first. The four sign-in routes answer 501 until a passkey verifier and token issuer exist.
// The acceptance order, upload times, push tokens and notices live behind `ServerState`: `PgState` (md-store-pg) in the
// server, `MemState` for tests. Chunks go through md-archive's `Archive` (md-x-server-archive). The `Idempotency-Key` header is required
// but replays are not cached: uploads are idempotent per (device, seq) by themselves.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use deadpool_postgres::Transaction;
use futures_util::future::BoxFuture;
use sha2::{Digest, Sha256};

use axum::{
    Extension, Json, Router,
    body::Bytes,
    extract::{Path, Query, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{Next, from_fn, from_fn_with_state},
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
};
use md_identity::roles::Role;
use md_records::{
    envelope::Envelope,
    kind::RecordKind,
    log::{Correction, EventLog, LogError, tree_head},
    ports::{Appended, ServerSigner, Store, StoreError},
};
use md_archive::objects::{Archive, ArchiveError, KeyProvider, MemoryBackend, ObjectBackend, ObjectId, ObjectKind};
use md_core::ports::{Clock, ClockError};
use md_push::fcm::{HttpResponse, Notice, PushError};
use md_relay::channel::Relay;
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId},
    time::Timestamp,
};
use md_wire::{
    codec::{self, WireError},
    dto::{
        AckRequest, ChunkUploadRequest, ChunkUploadResponse, DeviceSyncDto, MinVersionResponse, NoticeDto, OutboxResponse,
        PullResponse, PushTokenRequest, RevokeDeviceRequest, SyncStatusResponse, TreeHeadDto, UploadRequest, UploadResponse,
    },
    routes::IDEMPOTENCY_KEY_HEADER,
};
use md_store_pg::{
    pool::PgError,
    store::{PgStore, tx_accept, tx_get, tx_last_seq, tx_touch_upload},
};
use md_workflow::waivers::{Target, WaiverError, Waivers};
use p256::ecdsa::VerifyingKey;
use serde::Deserialize;

use crate::{
    auth::{Session, Sessions, ct_eq, require_bearer},
    edge::problem,
};

/// Records per pull page.
pub const PULL_PAGE: usize = 200;
/// Largest sealed chunk, decoded.
pub const MAX_CHUNK_BYTES: usize = 1024 * 1024;
const MAX_PUSH_TOKEN: usize = 4096;
const MAX_IDEMPOTENCY_KEY: usize = 128;

/// Who a bearer token belongs to. Built only by [`Directory::caller`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caller {
    pub household: HouseholdId,
    pub device: DeviceId,
    pub role: Role,
}

/// The server's view of enrolled devices (the enrolment unit and md-store-pg back it).
pub trait Directory: Send + Sync {
    /// The caller of a bearer token inside the household its session names (compare token hashes with `auth::ct_eq`);
    /// `None` for an unknown or revoked one.
    fn caller<'a>(&'a self, household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>>;
    /// The active public key of `device` inside `household`; `None` if it is not an active device of that household.
    fn device_key(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>>;
    fn owns_car(&self, household: HouseholdId, car: u128) -> BoxFuture<'_, bool>;
    /// Marks the device revoked; false if it was not an active device of the household.
    fn revoke(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, bool>;
}

/// What a stored upload reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Uploaded {
    pub accepted: u32,
    pub next_seq: u64,
}

/// One page of a household's records in acceptance order; `last` is the position to pass as the next `after`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub records: Vec<Vec<u8>>,
    pub last: u64,
    pub more: bool,
}

/// Everything the handlers keep between requests, except chunks.
pub trait ServerState: Send + Sync {
    /// Validates and stores `records` of `device` (all or none), then notes the upload time.
    fn upload(&self, household: HouseholdId, device: DeviceId, key: VerifyingKey, records: Vec<Envelope>, now_ms: i64) -> BoxFuture<'_, ApiResult<Uploaded>>;
    /// The whole household log in acceptance order.
    fn records(&self, household: HouseholdId) -> BoxFuture<'_, ApiResult<Vec<Envelope>>>;
    /// Up to [`PULL_PAGE`] records after position `after`.
    fn page(&self, household: HouseholdId, after: u64) -> BoxFuture<'_, ApiResult<Page>>;
    fn upload_times(&self, household: HouseholdId) -> BoxFuture<'_, ApiResult<Vec<(DeviceId, i64)>>>;
    fn set_push(&self, household: HouseholdId, device: DeviceId, channel: String, token: String) -> BoxFuture<'_, ApiResult<()>>;
    fn clear_push(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, ApiResult<()>>;
    fn enqueue_notice(&self, household: HouseholdId, recipient: DeviceId, tier: String, body: String) -> BoxFuture<'_, ApiResult<()>>;
    fn outbox(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, ApiResult<Vec<NoticeDto>>>;
    fn ack(&self, household: HouseholdId, device: DeviceId, up_to: u64) -> BoxFuture<'_, ApiResult<()>>;
    /// The stored push `(channel, token)` of a device, if it registered one.
    fn push_target(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, ApiResult<Option<(String, String)>>>;
}

/// Where sealed chunks go. `Archive` implements it for any backend, key provider and clock.
pub trait ChunkStore: Send + Sync {
    /// Stores `sealed` under the household's key; `Ok(true)` if it was new, `Ok(false)` if the same bytes were already there.
    fn store<'a>(&'a self, household: HouseholdId, sealed: &'a [u8]) -> BoxFuture<'a, ApiResult<bool>>;
}

impl<B, K, C> ChunkStore for Archive<B, K, C>
where
    B: ObjectBackend,
    K: KeyProvider,
    C: Clock + Send + Sync,
{
    fn store<'a>(&'a self, household: HouseholdId, sealed: &'a [u8]) -> BoxFuture<'a, ApiResult<bool>> {
        Box::pin(async move {
            // Content-addressed: the name is the hash of the bytes. Retention is the archive's: trail chunks are kept for ever.
            let id = ObjectId::of(sealed);
            let existed = matches!(self.get(household, id).await, Ok(Some(_)));
            match self.put(household, id, ObjectKind::TrailDay, None, sealed).await {
                Ok(_) => Ok(!existed),
                Err(ArchiveError::Conflict) => Err(ApiError(StatusCode::CONFLICT, "chunk-conflict", "Chunk already holds other bytes")),
                Err(e) => {
                    tracing::warn!("archive refused a chunk: {e}");
                    Err(UNAVAILABLE)
                }
            }
        })
    }
}

/// Test double for the archive's key store: a random key per household, made on first use and lost with the process.
#[derive(Default)]
pub struct MemKeys(Mutex<HashMap<u128, [u8; 32]>>);

impl KeyProvider for MemKeys {
    fn key(&self, household: HouseholdId) -> Option<md_archive::encryption::ArchiveKey> {
        let mut keys = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(k) = keys.get(&household.as_u128()) {
            return Some(md_archive::encryption::ArchiveKey::from_bytes(*k));
        }
        let mut k = [0u8; 32];
        getrandom::fill(&mut k).ok()?;
        keys.insert(household.as_u128(), k);
        Some(md_archive::encryption::ArchiveKey::from_bytes(k))
    }
}

/// The server clock as the archive's `Clock`.
pub struct ServerClock(pub Arc<dyn Fn() -> Timestamp + Send + Sync>);

impl Clock for ServerClock {
    fn now(&self) -> Result<Timestamp, ClockError> {
        Ok((self.0)())
    }
}

/// One push service: its endpoint (scheme and host, e.g. `https://fcm.googleapis.com`) and the current bearer token for it.
/// Both come from configuration when the server is built, never from source.
pub struct PushEndpoint {
    pub base_url: String,
    pub bearer: Arc<dyn Fn() -> String + Send + Sync>,
}

/// Push configuration. A channel left `None` sends nothing: its notices stay in the outbox.
#[derive(Default)]
pub struct PushSettings {
    pub fcm_project: String,
    pub fcm: Option<PushEndpoint>,
    pub apns_topic: String,
    pub apns: Option<PushEndpoint>,
}

type ReadAnswer = fn(&HttpResponse) -> Result<(), PushError>;

struct Pusher {
    client: reqwest::Client,
    settings: PushSettings,
}

/// `url` with its scheme and host replaced by the configured endpoint.
fn rebase(base: &str, url: &str) -> Option<String> {
    let (_, rest) = url.split_once("://")?;
    let (_, path) = rest.split_once('/')?;
    Some(format!("{}/{path}", base.trim_end_matches('/')))
}

impl Pusher {
    /// One push through md-push's request builders; the answer is read by md-push too.
    async fn send(&self, channel: &str, token: &str, notice: &Notice, now: Timestamp) -> Result<(), PushError> {
        let (request, endpoint, read): (_, _, ReadAnswer) = match channel {
            "fcm" => {
                let e = self.settings.fcm.as_ref().ok_or(PushError::NoToken)?;
                (md_push::fcm::build_request(&self.settings.fcm_project, token, &(e.bearer)(), notice, now)?, e, md_push::fcm::read_response)
            }
            "apns" => {
                let e = self.settings.apns.as_ref().ok_or(PushError::NoToken)?;
                (md_push::apns::build_request(token, &self.settings.apns_topic, false, &(e.bearer)(), notice)?, e, md_push::apns::read_response)
            }
            _ => return Err(PushError::NoToken),
        };
        let url = rebase(&endpoint.base_url, &request.url).ok_or(PushError::Invalid("push endpoint"))?;
        let mut req = self.client.post(url).body(request.body);
        for (k, v) in &request.headers {
            req = req.header(k.as_str(), v.as_str());
        }
        let resp = req.send().await.map_err(|e| PushError::Transport(e.without_url().to_string()))?;
        let status = resp.status().as_u16();
        let body = resp.bytes().await.map_err(|e| PushError::Transport(e.without_url().to_string()))?.to_vec();
        read(&HttpResponse { status, body })
    }
}

#[derive(Default)]
struct MemInner {
    order: HashMap<HouseholdId, Vec<RecordId>>,
    last_upload_ms: HashMap<(HouseholdId, DeviceId), i64>,
    push: HashMap<DeviceId, (String, String)>,
    acked: HashMap<(HouseholdId, DeviceId), u64>,
    notices: HashMap<(HouseholdId, DeviceId), Vec<NoticeDto>>,
}

/// In-memory [`ServerState`] over a sync `Store`: the test double (state is lost with the process).
pub struct MemState {
    store: Arc<dyn Store + Send + Sync>,
    inner: Arc<Mutex<MemInner>>,
}

impl MemState {
    pub fn new(store: Arc<dyn Store + Send + Sync>) -> Self {
        Self { store, inner: Arc::default() }
    }
}

fn mem(inner: &Mutex<MemInner>) -> MutexGuard<'_, MemInner> {
    inner.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ServerState for MemState {
    fn upload(&self, household: HouseholdId, device: DeviceId, key: VerifyingKey, records: Vec<Envelope>, now_ms: i64) -> BoxFuture<'_, ApiResult<Uploaded>> {
        let (store, inner) = (self.store.clone(), self.inner.clone());
        Box::pin(blocking(move || {
            let log = EventLog::new(Shared(store.clone()), household);
            let mut st = mem(&inner); // one writer at a time; released before any await
            let mut accepted = 0u32;
            for env in &records {
                let bytes = env.encode().map_err(|_| BAD_RECORD)?;
                if log.append(&bytes, &key)? == Appended::New {
                    st.order.entry(household).or_default().push(env.id);
                }
                accepted += 1;
            }
            st.last_upload_ms.insert((household, device), now_ms);
            let next_seq = store.last_seq(device).map_err(|_| UNAVAILABLE)?.map_or(1, |s| s.get() + 1);
            Ok(Uploaded { accepted, next_seq })
        }))
    }

    fn records(&self, household: HouseholdId) -> BoxFuture<'_, ApiResult<Vec<Envelope>>> {
        let (store, inner) = (self.store.clone(), self.inner.clone());
        Box::pin(blocking(move || {
            let order = mem(&inner).order.get(&household).cloned().unwrap_or_default();
            load_all(&*store, &order)
        }))
    }

    fn page(&self, household: HouseholdId, after: u64) -> BoxFuture<'_, ApiResult<Page>> {
        Box::pin(async move {
            let order = mem(&self.inner).order.get(&household).cloned().unwrap_or_default();
            let start = usize::try_from(after).unwrap_or(usize::MAX);
            let end = start.saturating_add(PULL_PAGE).min(order.len());
            let records = order
                .get(start.min(end)..end)
                .unwrap_or_default()
                .iter()
                .map(|id| self.store.get(*id).map_err(|_| UNAVAILABLE)?.ok_or(INTERNAL))
                .collect::<ApiResult<Vec<_>>>()?;
            Ok(Page { records, last: end as u64, more: end < order.len() })
        })
    }

    fn upload_times(&self, household: HouseholdId) -> BoxFuture<'_, ApiResult<Vec<(DeviceId, i64)>>> {
        Box::pin(async move { Ok(mem(&self.inner).last_upload_ms.iter().filter(|((h, _), _)| *h == household).map(|((_, d), ms)| (*d, *ms)).collect()) })
    }

    fn set_push(&self, _household: HouseholdId, device: DeviceId, channel: String, token: String) -> BoxFuture<'_, ApiResult<()>> {
        Box::pin(async move {
            mem(&self.inner).push.insert(device, (channel, token));
            Ok(())
        })
    }

    fn clear_push(&self, _household: HouseholdId, device: DeviceId) -> BoxFuture<'_, ApiResult<()>> {
        Box::pin(async move {
            mem(&self.inner).push.remove(&device);
            Ok(())
        })
    }

    fn enqueue_notice(&self, household: HouseholdId, recipient: DeviceId, tier: String, body: String) -> BoxFuture<'_, ApiResult<()>> {
        Box::pin(async move {
            let mut st = mem(&self.inner);
            let q = st.notices.entry((household, recipient)).or_default();
            let seq = q.last().map_or(1, |n| n.seq + 1);
            q.push(NoticeDto { seq, tier, body });
            Ok(())
        })
    }

    fn outbox(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, ApiResult<Vec<NoticeDto>>> {
        Box::pin(async move {
            let st = mem(&self.inner);
            let after = st.acked.get(&(household, device)).copied().unwrap_or(0);
            Ok(st.notices.get(&(household, device)).map(|q| q.iter().filter(|n| n.seq > after).cloned().collect()).unwrap_or_default())
        })
    }

    fn ack(&self, household: HouseholdId, device: DeviceId, up_to: u64) -> BoxFuture<'_, ApiResult<()>> {
        Box::pin(async move {
            let mut st = mem(&self.inner);
            let acked = st.acked.entry((household, device)).or_insert(0);
            *acked = (*acked).max(up_to);
            Ok(())
        })
    }

    fn push_target(&self, _household: HouseholdId, device: DeviceId) -> BoxFuture<'_, ApiResult<Option<(String, String)>>> {
        Box::pin(async move { Ok(mem(&self.inner).push.get(&device).cloned()) })
    }
}

/// Records the log may read while it validates one upload, loaded from the database before each check: the log is sync, the
/// database is not, so nothing here blocks on the runtime.
#[derive(Default)]
struct Overlay(Mutex<HashMap<RecordId, Vec<u8>>>);

impl Overlay {
    fn map(&self) -> MutexGuard<'_, HashMap<RecordId, Vec<u8>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    fn has(&self, id: RecordId) -> bool {
        self.map().contains_key(&id)
    }
    fn put(&self, id: RecordId, bytes: Vec<u8>) {
        self.map().insert(id, bytes);
    }
}

struct OverlayRef<'a>(&'a Overlay);

impl Store for OverlayRef<'_> {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut m = self.0.map();
        match m.get(&id) {
            Some(old) if old == bytes => Ok(Appended::Duplicate),
            Some(_) => Err(StoreError::Conflict(id)),
            None => {
                m.insert(id, bytes.to_vec());
                Ok(Appended::New)
            }
        }
    }
    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.0.map().get(&id).cloned())
    }
    fn last_seq(&self, device: DeviceId) -> Result<Option<md_types::ids::Seq>, StoreError> {
        Ok(self.0.map().keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

/// Validates `records` against the log with the database state, and stores the new ones, inside the household's one
/// serialized transaction. The outer `Result` is the database; the inner one is the refusal of the upload: nothing is
/// written before every record has passed, so a refusal commits nothing.
async fn pg_accept(
    tx: &Transaction<'_>,
    household: HouseholdId,
    device: DeviceId,
    key: &VerifyingKey,
    records: &[Envelope],
    now_ms: i64,
) -> Result<ApiResult<Uploaded>, PgError> {
    let overlay = Overlay::default();
    if let Some(last) = tx_last_seq(tx, device).await? {
        let id = RecordId::new(device, last);
        if let Some(bytes) = tx_get(tx, id).await? {
            overlay.put(id, bytes);
        }
    }
    let log = EventLog::new(OverlayRef(&overlay), household);
    let mut fresh = Vec::new();
    for env in records {
        let Ok(bytes) = env.encode() else { return Ok(Err(BAD_RECORD)) };
        let mut wanted = vec![env.id];
        if env.tag == Correction::TAG {
            wanted.extend(env.payload_as::<Correction>().ok().map(|c| c.superseded()));
        }
        for id in wanted {
            if !overlay.has(id)
                && let Some(old) = tx_get(tx, id).await?
            {
                overlay.put(id, old);
            }
        }
        match log.append(&bytes, key) {
            Ok(Appended::New) => fresh.push((env.id, bytes)),
            Ok(Appended::Duplicate) => {}
            Err(e) => return Ok(Err(e.into())),
        }
    }
    for (id, bytes) in &fresh {
        tx_accept(tx, household, *id, bytes).await?;
    }
    tx_touch_upload(tx, household, device, now_ms).await?;
    let next_seq = tx_last_seq(tx, device).await?.map_or(1, |s| s.get() + 1);
    Ok(Ok(Uploaded { accepted: u32::try_from(records.len()).unwrap_or(u32::MAX), next_seq }))
}

/// [`ServerState`] in PostgreSQL through md-store-pg: every call runs as the non-owner role inside one household.
#[derive(Clone)]
pub struct PgState {
    store: PgStore,
}

impl PgState {
    pub fn new(store: PgStore) -> Self {
        Self { store }
    }
}

fn unavailable(_: PgError) -> ApiError {
    UNAVAILABLE
}

impl ServerState for PgState {
    fn upload(&self, household: HouseholdId, device: DeviceId, key: VerifyingKey, records: Vec<Envelope>, now_ms: i64) -> BoxFuture<'_, ApiResult<Uploaded>> {
        Box::pin(async move {
            self.store
                .serialized(household, move |tx| Box::pin(async move { pg_accept(tx, household, device, &key, &records, now_ms).await }))
                .await
                .map_err(unavailable)?
        })
    }

    fn records(&self, household: HouseholdId) -> BoxFuture<'_, ApiResult<Vec<Envelope>>> {
        Box::pin(async move {
            let (mut all, mut after) = (Vec::new(), 0);
            loop {
                let page = self.store.list_after(household, after, 1000).await.map_err(unavailable)?;
                let Some((last, _)) = page.last() else { return Ok(all) };
                after = *last;
                for (_, bytes) in &page {
                    all.push(Envelope::decode(bytes).map_err(|_| INTERNAL)?);
                }
            }
        })
    }

    fn page(&self, household: HouseholdId, after: u64) -> BoxFuture<'_, ApiResult<Page>> {
        Box::pin(async move {
            let limit = u32::try_from(PULL_PAGE + 1).unwrap_or(u32::MAX);
            let mut rows = self.store.list_after(household, after, limit).await.map_err(unavailable)?;
            let more = rows.len() > PULL_PAGE;
            rows.truncate(PULL_PAGE);
            let last = rows.last().map_or(after, |(p, _)| *p);
            Ok(Page { records: rows.into_iter().map(|(_, b)| b).collect(), last, more })
        })
    }

    fn upload_times(&self, household: HouseholdId) -> BoxFuture<'_, ApiResult<Vec<(DeviceId, i64)>>> {
        Box::pin(async move { self.store.upload_times(household).await.map_err(unavailable) })
    }

    fn set_push(&self, household: HouseholdId, device: DeviceId, channel: String, token: String) -> BoxFuture<'_, ApiResult<()>> {
        Box::pin(async move { self.store.set_push_token(household, device, &channel, &token).await.map_err(unavailable) })
    }

    fn clear_push(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, ApiResult<()>> {
        Box::pin(async move { self.store.clear_push_token(household, device).await.map_err(unavailable) })
    }

    fn enqueue_notice(&self, household: HouseholdId, recipient: DeviceId, tier: String, body: String) -> BoxFuture<'_, ApiResult<()>> {
        Box::pin(async move { self.store.enqueue_notice(household, recipient, &tier, &body).await.map_err(unavailable) })
    }

    fn outbox(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, ApiResult<Vec<NoticeDto>>> {
        Box::pin(async move {
            let rows = self.store.outbox(household, device).await.map_err(unavailable)?;
            Ok(rows.into_iter().map(|n| NoticeDto { seq: n.seq, tier: n.tier, body: n.body }).collect())
        })
    }

    fn ack(&self, household: HouseholdId, device: DeviceId, up_to: u64) -> BoxFuture<'_, ApiResult<()>> {
        Box::pin(async move { self.store.ack(household, device, up_to).await.map_err(unavailable) })
    }

    fn push_target(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, ApiResult<Option<(String, String)>>> {
        Box::pin(async move { self.store.push_token(household, device).await.map_err(unavailable) })
    }
}

/// The SHA-256 of a bearer token: the only form in which the database sees it.
fn token_hash(token: &[u8]) -> [u8; 32] {
    Sha256::digest(token).into()
}

/// [`Directory`] in PostgreSQL: devices, car ownership and token hashes, each read inside the caller's household.
#[derive(Clone)]
pub struct PgDirectory {
    store: PgStore,
}

impl PgDirectory {
    pub fn new(store: PgStore) -> Self {
        Self { store }
    }

    /// Records a bearer token for an enrolled device: its SHA-256 is stored, the token itself never.
    pub async fn issue_token(&self, household: HouseholdId, device: DeviceId, token: &[u8]) -> Result<(), PgError> {
        self.store.add_token_hash(household, device, &token_hash(token)).await
    }
}

fn role_from_db(role: &str) -> Option<Role> {
    match role {
        "owner" => Some(Role::Owner),
        "delegate" => Some(Role::Delegate),
        "driver" => Some(Role::Driver),
        _ => None,
    }
}

impl Directory for PgDirectory {
    fn caller<'a>(&'a self, household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move {
            let hash = token_hash(token);
            match self.store.token_owner(household, &hash).await {
                Ok(Some((stored, device, role))) if ct_eq(&stored, &hash) => Some(Caller { household, device, role: role_from_db(&role)? }),
                Ok(_) => None,
                Err(e) => {
                    tracing::warn!("token lookup failed: {e}");
                    None
                }
            }
        })
    }

    fn device_key(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async move {
            let row = self.store.active_device(household, device).await.ok()??;
            VerifyingKey::from_sec1_bytes(&row.public_key).ok()
        })
    }

    fn owns_car(&self, household: HouseholdId, car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async move { self.store.owns_car(household, car).await.unwrap_or(false) })
    }

    fn revoke(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async move { self.store.revoke_device(household, device).await.unwrap_or(false) })
    }
}

pub struct Api {
    pub directory: Arc<dyn Directory>,
    pub state: Arc<dyn ServerState>,
    pub signer: Arc<dyn ServerSigner + Send + Sync>,
    pub relay: Arc<Relay>,
    pub clock: Arc<dyn Fn() -> Timestamp + Send + Sync>,
    pub min_app_version: String,
    archive: Arc<dyn ChunkStore>,
    pusher: Option<Pusher>,
}

impl Api {
    /// With the in-memory state over a sync `Store` (tests).
    pub fn new(
        directory: Arc<dyn Directory>,
        store: Arc<dyn Store + Send + Sync>,
        signer: Arc<dyn ServerSigner + Send + Sync>,
        relay: Arc<Relay>,
        clock: Arc<dyn Fn() -> Timestamp + Send + Sync>,
        min_app_version: &str,
    ) -> Self {
        Self::with_state(directory, Arc::new(MemState::new(store)), signer, relay, clock, min_app_version)
    }

    pub fn with_state(
        directory: Arc<dyn Directory>,
        state: Arc<dyn ServerState>,
        signer: Arc<dyn ServerSigner + Send + Sync>,
        relay: Arc<Relay>,
        clock: Arc<dyn Fn() -> Timestamp + Send + Sync>,
        min_app_version: &str,
    ) -> Self {
        // Default archive: in memory with random per-household keys (tests); the server passes its own with `with_archive`.
        let archive = Archive::new(MemoryBackend::default(), MemKeys::default(), ServerClock(clock.clone()));
        Self { directory, state, signer, relay, clock, min_app_version: min_app_version.to_owned(), archive: Arc::new(archive), pusher: None }
    }

    /// Stores chunks in `archive` (an `Archive` over `HttpBackend` and the server's key store in deployment).
    #[must_use]
    pub fn with_archive(mut self, archive: Arc<dyn ChunkStore>) -> Self {
        self.archive = archive;
        self
    }

    /// Sends queued notices as pushes with `settings`. Fails only if the HTTP client cannot be built.
    pub fn with_push(mut self, settings: PushSettings) -> Result<Self, ApiError> {
        // Idempotent: an Err only means a provider is already installed (the workspace builds rustls with `ring` only).
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| INTERNAL)?;
        self.pusher = Some(Pusher { client, settings });
        Ok(self)
    }

    /// Queues a notice for one device (the producer is the notify unit); numbered per recipient. The notice is stored first;
    /// a configured push then follows to the device's stored token. A push that fails or is not configured never loses the
    /// notice: it stays in the outbox and the device reads it on its next sync.
    pub async fn enqueue_notice(&self, household: HouseholdId, recipient: DeviceId, tier: &str, body: &str) -> Result<(), ApiError> {
        self.state.enqueue_notice(household, recipient, tier.to_owned(), body.to_owned()).await?;
        if let Some(pusher) = &self.pusher {
            self.push_notice(pusher, household, recipient, tier, body).await;
        }
        Ok(())
    }

    async fn push_notice(&self, pusher: &Pusher, household: HouseholdId, recipient: DeviceId, tier: &str, body: &str) {
        let Ok(Some((channel, token))) = self.state.push_target(household, recipient).await else { return };
        let Ok(outbox) = self.state.outbox(household, recipient).await else { return };
        let Some(last) = outbox.last() else { return };
        let now = (self.clock)();
        let Ok(expires_at) = now.checked_add(md_types::time::Minutes::new(24 * 60)) else { return };
        let notice = Notice {
            display_line: body.to_owned(),
            seq: md_types::ids::Seq::new(last.seq),
            urgent: tier.eq_ignore_ascii_case("urgent"),
            collapse_key: "notice".to_owned(),
            expires_at,
        };
        match pusher.send(&channel, &token, &notice, now).await {
            Ok(()) => {}
            Err(PushError::TokenGone) => {
                // The service says the token is dead: drop it; the notice stays for the sync.
                if self.state.clear_push(household, recipient).await.is_err() {
                    tracing::warn!("could not drop a dead push token");
                }
            }
            Err(e) => tracing::warn!("push failed, the notice stays in the outbox: {e}"),
        }
    }
}

/// A refusal with its stable problem type.
#[derive(Debug)]
pub struct ApiError(StatusCode, &'static str, &'static str);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        problem(self.0, self.1, self.2)
    }
}

type ApiResult<T> = Result<T, ApiError>;

const FORBIDDEN: ApiError = ApiError(StatusCode::FORBIDDEN, "forbidden", "Not allowed for this caller");
const NOT_FOUND: ApiError = ApiError(StatusCode::NOT_FOUND, "not-found", "No such resource");
const UNAVAILABLE: ApiError = ApiError(StatusCode::SERVICE_UNAVAILABLE, "unavailable", "Storage is unavailable, retry later");
const BAD_RECORD: ApiError = ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-record", "Record refused");
const INTERNAL: ApiError = ApiError(StatusCode::INTERNAL_SERVER_ERROR, "internal", "Internal error");

impl From<WireError> for ApiError {
    fn from(e: WireError) -> Self {
        match e {
            WireError::TooLarge { .. } => ApiError(StatusCode::PAYLOAD_TOO_LARGE, "too-large", "Body too large"),
            _ => ApiError(StatusCode::BAD_REQUEST, "bad-request", "Malformed request"),
        }
    }
}

impl From<LogError> for ApiError {
    fn from(e: LogError) -> Self {
        match e {
            LogError::WrongHousehold => FORBIDDEN,
            LogError::Immutable | LogError::OutOfOrder { .. } | LogError::BrokenLink => {
                ApiError(StatusCode::CONFLICT, "log-conflict", "Record does not continue the device chain")
            }
            LogError::Store(StoreError::Unavailable) => UNAVAILABLE,
            LogError::Envelope(_) | LogError::NonCanonical | LogError::Cbor(_) => {
                ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-record", "Record refused")
            }
            _ => INTERNAL,
        }
    }
}

/// The household of the path, only if it is the caller's own.
fn own_household(caller: &Caller, hex: &str) -> ApiResult<HouseholdId> {
    let household = codec::household_id_from_hex(hex)?;
    if household == caller.household { Ok(household) } else { Err(FORBIDDEN) }
}

/// Like [`own_household`], and the caller must be the household owner.
fn owner_household(caller: &Caller, hex: &str) -> ApiResult<HouseholdId> {
    let household = own_household(caller, hex)?;
    if caller.role == Role::Owner { Ok(household) } else { Err(FORBIDDEN) }
}

/// Employer waivers (WF-38): `Waivers::waive` has no role check, so this is the one place that makes it.
pub fn waive(
    caller: &Caller,
    household: HouseholdId,
    waivers: &mut Waivers,
    target: Target,
    reason: &str,
    at: Timestamp,
) -> ApiResult<()> {
    if caller.household != household || caller.role != Role::Owner {
        return Err(FORBIDDEN);
    }
    waivers
        .waive(target, reason, at)
        .map_err(|WaiverError::EmptyReason| ApiError(StatusCode::UNPROCESSABLE_ENTITY, "empty-reason", "A waiver needs a reason"))
}

struct Shared(Arc<dyn Store + Send + Sync>);

impl Store for Shared {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        self.0.append(id, bytes)
    }
    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        self.0.get(id)
    }
    fn last_seq(&self, device: DeviceId) -> Result<Option<md_types::ids::Seq>, StoreError> {
        self.0.last_seq(device)
    }
}

fn load_all(store: &dyn Store, order: &[RecordId]) -> ApiResult<Vec<Envelope>> {
    order
        .iter()
        .map(|id| {
            let bytes = store.get(*id).map_err(|_| UNAVAILABLE)?.ok_or(INTERNAL)?;
            Envelope::decode(&bytes).map_err(|_| INTERNAL)
        })
        .collect()
}

fn signed_head(signer: &dyn ServerSigner, envs: &[Envelope]) -> ApiResult<TreeHeadDto> {
    let head = tree_head(envs)?;
    let sig = signer.sign_tree_head(&head).map_err(|_| UNAVAILABLE)?;
    Ok(codec::tree_head_to_wire(&head, &sig))
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> ApiResult<T> + Send + 'static) -> ApiResult<T> {
    tokio::task::spawn_blocking(f).await.map_err(|_| INTERNAL)?
}

async fn upload(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>, body: Bytes) -> ApiResult<Response> {
    let household = own_household(&caller, &h)?;
    let up = codec::upload_from_wire(&codec::parse_json::<UploadRequest>(&body)?)?;
    // A device uploads only its own chain.
    if up.device != caller.device {
        return Err(FORBIDDEN);
    }
    let key = api.directory.device_key(household, up.device).await.ok_or(FORBIDDEN)?;
    let now = (api.clock)().unix_millis();
    let stored = api.state.upload(household, up.device, key, up.records, now).await?;
    let envs = api.state.records(household).await?;
    let signer = api.signer.clone();
    let tree_head = blocking(move || signed_head(&*signer, &envs)).await?;
    let out = UploadResponse { accepted: stored.accepted, next_seq: stored.next_seq, tree_head };
    Ok(Json(out).into_response())
}

#[derive(Deserialize)]
struct PullQuery {
    cursor: Option<String>,
}

async fn pull(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>, Query(q): Query<PullQuery>) -> ApiResult<Response> {
    // Only the employer reads the whole household log (PRV-002); delegates and drivers read through scoped projections.
    let household = owner_household(&caller, &h)?;
    let after: u64 = match q.cursor.as_deref() {
        None | Some("") => 0,
        Some(c) => c.parse().map_err(|_| ApiError(StatusCode::BAD_REQUEST, "bad-request", "Malformed cursor"))?,
    };
    let page = api.state.page(household, after).await?;
    let records = page.records.iter().map(|bytes| codec::b64_encode(bytes)).collect();
    Ok(Json(PullResponse { records, next_cursor: page.last.to_string(), more: page.more }).into_response())
}

async fn tree_head_route(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> ApiResult<Response> {
    let household = owner_household(&caller, &h)?;
    let envs = api.state.records(household).await?;
    let signer = api.signer.clone();
    Ok(Json(blocking(move || signed_head(&*signer, &envs)).await?).into_response())
}

async fn sync_status(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> ApiResult<Response> {
    let household = owner_household(&caller, &h)?;
    let mut devices: Vec<_> = api
        .state
        .upload_times(household)
        .await?
        .into_iter()
        .map(|(d, ms)| DeviceSyncDto { device_id: codec::id_to_hex(d.as_u128()), last_upload_ms: Some(ms) })
        .collect();
    devices.sort_by(|a, b| a.device_id.cmp(&b.device_id));
    Ok(Json(SyncStatusResponse { devices }).into_response())
}

async fn chunks(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>, body: Bytes) -> ApiResult<Response> {
    let household = own_household(&caller, &h)?;
    if caller.role != Role::Driver {
        return Err(FORBIDDEN);
    }
    let req: ChunkUploadRequest = codec::parse_json(&body)?;
    if codec::device_id_from_hex(&req.device_id)? != caller.device {
        return Err(FORBIDDEN);
    }
    codec::id_from_hex(&req.chunk_id)?; // a well-formed label; the archive names the object by its hash
    let sealed = codec::b64_decode(&req.sealed, "sealed", MAX_CHUNK_BYTES)?;
    let stored = api.archive.store(household, &sealed).await?;
    Ok(Json(ChunkUploadResponse { chunk_id: req.chunk_id, stored }).into_response())
}

async fn outbox(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> ApiResult<Response> {
    let household = own_household(&caller, &h)?;
    let notices = api.state.outbox(household, caller.device).await?; // a caller reads only its own outbox
    Ok(Json(OutboxResponse { notices }).into_response())
}

async fn outbox_ack(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>, body: Bytes) -> ApiResult<Response> {
    let household = own_household(&caller, &h)?;
    let req: AckRequest = codec::parse_json(&body)?;
    api.state.ack(household, caller.device, req.up_to_seq).await?;
    Ok(Json(serde_json::json!({})).into_response())
}

async fn push_token(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(d): Path<String>, body: Bytes) -> ApiResult<Response> {
    // A device registers only its own wake channel.
    if codec::device_id_from_hex(&d)? != caller.device {
        return Err(FORBIDDEN);
    }
    let req: PushTokenRequest = codec::parse_json(&body)?;
    let sane = !req.token.is_empty() && req.token.len() <= MAX_PUSH_TOKEN && req.token.bytes().all(|b| b.is_ascii_graphic());
    if !matches!(req.channel.as_str(), "fcm" | "apns") || !sane {
        return Err(ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-push-token", "Unknown channel or malformed token"));
    }
    api.state.set_push(caller.household, caller.device, req.channel, req.token).await?;
    Ok(Json(serde_json::json!({})).into_response())
}

async fn revoke_device(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(d): Path<String>, body: Bytes) -> ApiResult<Response> {
    if caller.role != Role::Owner {
        return Err(FORBIDDEN);
    }
    let target = codec::device_id_from_hex(&d)?;
    // The target must be an active device of the caller's own household; another household's device looks absent.
    api.directory.device_key(caller.household, target).await.ok_or(NOT_FOUND)?;
    if target == caller.device {
        return Err(ApiError(StatusCode::CONFLICT, "self-revoke", "An owner device cannot revoke itself"));
    }
    // The approval is a record signed by the calling owner device, in this household.
    let req: RevokeDeviceRequest = codec::parse_json(&body)?;
    let bytes = codec::b64_decode(&req.approval_record, "approval_record", codec::MAX_RECORD_BYTES)?;
    let env = Envelope::decode(&bytes).map_err(|_| ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-approval", "Approval record refused"))?;
    let key = api.directory.device_key(caller.household, caller.device).await.ok_or(FORBIDDEN)?;
    if env.household != caller.household || env.id.device() != caller.device || env.verify(&key).is_err() {
        return Err(ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-approval", "Approval record refused"));
    }
    if !api.directory.revoke(caller.household, target).await {
        return Err(NOT_FOUND);
    }
    api.state.clear_push(caller.household, target).await?;
    Ok(Json(serde_json::json!({})).into_response())
}

async fn car_fix(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path((h, car)): Path<(String, String)>) -> ApiResult<Response> {
    let household = owner_household(&caller, &h)?;
    let car = codec::id_from_hex(&car)?;
    if !api.directory.owns_car(household, car).await {
        return Err(NOT_FOUND);
    }
    let fix = api.relay.latest(HouseholdId::from_u128(car), (api.clock)()).ok_or(NOT_FOUND)?;
    Ok(Json(md_wire::dto::FixDto { lat_microdeg: fix.lat_microdeg, lon_microdeg: fix.lon_microdeg, accuracy_m: fix.accuracy_m, at_ms: fix.at.unix_millis() }).into_response())
}

async fn min_version(State(api): State<Arc<Api>>) -> Json<MinVersionResponse> {
    Json(MinVersionResponse { min_app_version: api.min_app_version.clone() })
}

async fn not_implemented() -> ApiError {
    ApiError(StatusCode::NOT_IMPLEMENTED, "not-implemented", "Sign-in is not available on this server yet")
}

/// Every mutating request carries an `Idempotency-Key` (ADR-004 D9).
async fn require_idempotency_key(req: Request, next: Next) -> Response {
    if req.method() != axum::http::Method::GET {
        let ok = req
            .headers()
            .get(IDEMPOTENCY_KEY_HEADER)
            .is_some_and(|v| (1..=MAX_IDEMPOTENCY_KEY).contains(&v.len()) && v.as_bytes().iter().all(u8::is_ascii_graphic));
        if !ok {
            return ApiError(StatusCode::BAD_REQUEST, "idempotency-key", "Idempotency-Key header missing or malformed").into_response();
        }
    }
    next.run(req).await
}

/// Runs after `require_bearer`: resolves the token to a [`Caller`] and insists it is in the session's household.
async fn resolve_caller(State(api): State<Arc<Api>>, mut req: Request, next: Next) -> Response {
    let token = req.headers().get(header::AUTHORIZATION).and_then(|v: &HeaderValue| v.as_bytes().strip_prefix(b"Bearer ")).map(<[u8]>::to_vec);
    let session = req.extensions().get::<Session>().copied();
    let caller = match (&token, session) {
        (Some(t), Some(s)) => api.directory.caller(s.household, t).await,
        _ => None,
    };
    match (caller, session) {
        (Some(c), Some(s)) if c.household == s.household => {
            req.extensions_mut().insert(c);
            next.run(req).await
        }
        _ => problem(StatusCode::UNAUTHORIZED, "unauthorized", "Missing or invalid credentials"),
    }
}

/// The `/v1` router. Wrap it with `edge::edge_stack` for the edge limits.
pub fn router(api: Arc<Api>, sessions: Arc<Sessions>) -> Router {
    let authed = Router::new()
        .route("/v1/households/{household_id}/records", post(upload).get(pull))
        .route("/v1/households/{household_id}/tree-head", get(tree_head_route))
        .route("/v1/households/{household_id}/sync-status", get(sync_status))
        .route("/v1/households/{household_id}/chunks", post(chunks))
        .route("/v1/households/{household_id}/outbox", get(outbox))
        .route("/v1/households/{household_id}/outbox/ack", post(outbox_ack))
        .route("/v1/devices/{device_id}/push-token", put(push_token))
        .route("/v1/devices/{device_id}", delete(revoke_device))
        .route("/v1/households/{household_id}/cars/{car_id}/fix", get(car_fix))
        .layer(from_fn(require_idempotency_key))
        .layer(from_fn_with_state(api.clone(), resolve_caller))
        .layer(from_fn_with_state(sessions, require_bearer));
    Router::new()
        .route("/v1/min-version", get(min_version))
        .route("/v1/enrol/owner", post(not_implemented))
        .route("/v1/enrol/driver", post(not_implemented))
        .route("/v1/auth/nonce", post(not_implemented))
        .route("/v1/auth/refresh", post(not_implemented))
        .merge(authed)
        .with_state(api)
}
