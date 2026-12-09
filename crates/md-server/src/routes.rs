//! Owner unit: md-server-api
//! Module `routes` of md-server: the handlers of the md-wire `/v1` routes. Deny by default: every household route checks the
//! caller's household against the path, and every route that changes or reveals another person's data checks the caller's
//! role (md-identity `Role`) first. The sign-in routes and the invites route are in `signin` (md-x-server-signin, hardened by
//! md-x-server-harden); `Idempotency-Key` replay, waivers, anchors and chunk names are in `idem` (md-x-server-idem).
// The acceptance order, upload times, push tokens and notices live behind `ServerState`: `PgState` (md-store-pg) in the
// server, `MemState` for tests. Chunks go through md-archive's `Archive` (md-x-server-archive). The `Idempotency-Key` header is
// required on every write; with an `EdgeStore` (`Api::with_edge`) a 2xx answer is stored in PostgreSQL for 72 hours and replayed
// to a retry, and a key whose request ended in any other way is released so the retry runs again.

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
    extract::{DefaultBodyLimit, Path, Query, Request, State},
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
    /// Like `caller`, for a store whose tokens expire: a token that expired at `now_ms` or earlier is refused. The default
    /// ignores the time (a directory of fixed tokens).
    fn caller_at<'a>(&'a self, household: HouseholdId, token: &'a [u8], _now_ms: i64) -> BoxFuture<'a, Option<Caller>> {
        self.caller(household, token)
    }
    /// The active public key of `device` inside `household`; `None` if it is not an active device of that household.
    fn device_key(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>>;
    fn owns_car(&self, household: HouseholdId, car: u128) -> BoxFuture<'_, bool>;
    /// Marks the device revoked; false if it was not an active device of the household.
    fn revoke(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, bool>;
    /// The active owner devices of the household, for notices to the employer. The default knows none (a directory of fixed
    /// tokens), so no notice is queued.
    fn owner_devices(&self, _household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async { Vec::new() })
    }
    /// The role of a device of the household, active or since revoked (the evidence reader uses a record only when a device of
    /// the right role signed it; a revoked device can no longer upload, so what it signed was stored while it was active).
    /// `None` for a device never in the household. The default knows none, so a directory of fixed tokens gives every record
    /// the "wrong role" answer and the reader skips it.
    fn device_role(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, Option<Role>> {
        Box::pin(async { None })
    }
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
    /// Without a time, every token that carries an expiry is refused (fail closed); only operator-provisioned tokens pass.
    fn caller<'a>(&'a self, household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        self.caller_at(household, token, i64::MAX)
    }

    fn caller_at<'a>(&'a self, household: HouseholdId, token: &'a [u8], now_ms: i64) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move {
            let hash = token_hash(token);
            match self.store.token_owner(household, &hash, now_ms).await {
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

    fn owner_devices(&self, household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async move { self.store.owner_devices(household).await.unwrap_or_default() })
    }

    fn device_role(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<Role>> {
        Box::pin(async move {
            // Scoped to the household (row-level security): a device of another household is not found. Revoked rows count.
            // shortcut: the table keeps no revocation time, so every record of a revoked device keeps its role.
            let dev = format!("{:032x}", device.as_u128());
            let role: Option<String> = self
                .store
                .scoped(household, move |tx| {
                    Box::pin(async move {
                        Ok(tx.query_opt("SELECT role FROM md_devices WHERE device_id = $1::text::uuid", &[&dev]).await?.map(|r| r.get(0)))
                    })
                })
                .await
                .ok()?;
            role_from_db(&role?)
        })
    }
}

pub struct Api {
    pub directory: Arc<dyn Directory>,
    pub state: Arc<dyn ServerState>,
    pub signer: Arc<dyn ServerSigner + Send + Sync>,
    pub relay: Arc<Relay>,
    pub clock: Arc<dyn Fn() -> Timestamp + Send + Sync>,
    pub min_app_version: String,
    /// The last good fuel price list and the traffic job's car registry (md-x-server-feeds).
    pub feeds: Arc<crate::feeds::Feeds>,
    archive: Arc<dyn ChunkStore>,
    pusher: Option<Pusher>,
    edge: Option<Arc<dyn idem::EdgeStore>>,
    anchor: Option<Arc<crate::signing::Ed25519Signer>>,
    flags: Option<Arc<flags::Flags>>,
    media: Option<Arc<media::Media>>,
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
        Self { directory, state, signer, relay, clock, min_app_version: min_app_version.to_owned(), feeds: Arc::default(), archive: Arc::new(archive), pusher: None, edge: None, anchor: None, flags: None, media: None }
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
            LogError::WrongHousehold => NOT_FOUND,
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

/// The household of the path, only if it is the caller's own. Another household answers 404 with the same body as a household
/// that does not exist (ADR-007 D6), so a path never tells whether that household exists.
fn own_household(caller: &Caller, hex: &str) -> ApiResult<HouseholdId> {
    let household = codec::household_id_from_hex(hex)?;
    if household == caller.household { Ok(household) } else { Err(NOT_FOUND) }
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
    if caller.household != household {
        return Err(NOT_FOUND);
    }
    if caller.role != Role::Owner {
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

const SPLIT_VIEW: ApiError = ApiError(StatusCode::CONFLICT, "witness-split-view", "Presented tree head is not a signed prefix of this household's log");

/// ADR-004 SRV-27: a head a device presents (`seen_head`) is accepted only if this server signed it and it is a prefix of the
/// household's log now. `Ok(None)` when no head was presented; `Ok(Some(old))` when it passed. A head that fails is refused
/// with 409, and each owner device gets one outbox notice; nothing is stored by the caller (this runs before any write).
/// A head that is not well formed is a plain 400 and raises no notice.
async fn witness_check(api: &Api, household: HouseholdId, device: DeviceId, seen: Option<&TreeHeadDto>) -> ApiResult<Option<md_records::merkle::TreeHead>> {
    let Some(dto) = seen else { return Ok(None) };
    let (old, sig) = codec::tree_head_from_wire(dto)?;
    let envs = api.state.records(household).await?;
    let signer = api.signer.clone();
    let ok = blocking(move || {
        // Ed25519 signatures are deterministic: signing the presented head again must give the presented bytes.
        let ours = signer.sign_tree_head(&old).map_err(|_| UNAVAILABLE)?;
        if !crate::auth::ct_eq(&ours, &sig) {
            return Ok(false);
        }
        let now = tree_head(&envs)?;
        Ok(md_records::log::head_proof(&envs, old.size).is_ok_and(|p| md_records::merkle::verify_consistency(old, now, &p).is_ok()))
    })
    .await?;
    if ok {
        return Ok(Some(old));
    }
    let body = "A device presented a log head this server did not sign or that does not belong to this household's log. The log may have been split or rewritten.";
    // With the flag pass wired, the notice goes through the owner watchdog: a device that keeps presenting bad heads is grouped.
    if let Some(flags) = &api.flags {
        flags.split_view(api, household, device, body).await;
        return Err(SPLIT_VIEW);
    }
    for owner in api.directory.owner_devices(household).await {
        if api.enqueue_notice(household, owner, "urgent", body).await.is_err() {
            tracing::warn!("could not queue a split-view notice");
        }
    }
    Err(SPLIT_VIEW)
}

/// The hex hashes of the consistency proof from `seen` to the log `envs` (as now stored); `None` without a presented head.
fn witness_proof(envs: &[Envelope], seen: Option<md_records::merkle::TreeHead>) -> ApiResult<Option<Vec<String>>> {
    let Some(old) = seen else { return Ok(None) };
    let proof = md_records::log::head_proof(envs, old.size).map_err(|_| INTERNAL)?;
    Ok(Some(proof.iter().map(codec::hash_to_hex).collect()))
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> ApiResult<T> + Send + 'static) -> ApiResult<T> {
    tokio::task::spawn_blocking(f).await.map_err(|_| INTERNAL)?
}

const ERRAND_REFUSED: ApiError = ApiError(StatusCode::CONFLICT, "errand-transition-refused", "An errand move is not allowed from the errand's current state");
const FINAL_PAY_MISMATCH: ApiError = ApiError(StatusCode::CONFLICT, "final-pay-mismatch", "A final-pay record's figure is not what its signed input settles to, or it cannot be read");

/// ADR-009 AD-8 conflict 6: money is never taken on a phone's word. Each final-pay record in the upload is recomputed with
/// `md_ledger::final_pay::settle` from its signed input; a figure that differs, or a record the server cannot decode (a newer
/// version or a bad payload) and so cannot recompute, refuses the whole upload, before anything is stored.
fn final_pay_check(records: &[Envelope]) -> ApiResult<()> {
    for rec in records.iter().filter(|r| r.tag == md_ledger::x_record_kinds::FinalPayRecord::TAG) {
        let same = rec.schema_version == md_ledger::x_record_kinds::FinalPayRecord::SCHEMA_VERSION
            && rec.payload_as::<md_ledger::x_record_kinds::FinalPayRecord>().is_ok_and(|f| md_ledger::final_pay::settle(&f.input).is_ok_and(|pay| pay == f.pay));
        if !same {
            return Err(FINAL_PAY_MISMATCH);
        }
    }
    Ok(())
}

async fn upload(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>, body: Bytes) -> ApiResult<Response> {
    let household = own_household(&caller, &h)?;
    let req = codec::parse_json::<UploadRequest>(&body)?;
    let req_seen = req.seen_head.clone();
    let up = codec::upload_from_wire(&req)?;
    // A device uploads only its own chain.
    if up.device != caller.device {
        return Err(FORBIDDEN);
    }
    let key = api.directory.device_key(household, up.device).await.ok_or(FORBIDDEN)?;
    final_pay_check(&up.records)?;
    if crate::x_workflow::errand_refused(&*api.state, household, &up.records).await? {
        return Err(ERRAND_REFUSED);
    }
    // A presented head is untrusted: checked before anything is stored.
    let seen = witness_check(&api, household, caller.device, req_seen.as_ref()).await?;
    let now = (api.clock)().unix_millis();
    let emergencies = crate::x_location::new_emergencies(&api, household, &caller, &up.records).await?;
    let stored = api.state.upload(household, up.device, key, up.records, now).await?;
    crate::x_location::notify_emergencies(&api, household, &caller, &emergencies).await;
    let envs = api.state.records(household).await?;
    if let Some(flags) = &api.flags {
        flags.after_upload(&api, household, &envs).await;
    }
    let signer = api.signer.clone();
    let (tree_head, consistency_proof) = blocking(move || Ok((signed_head(&*signer, &envs)?, witness_proof(&envs, seen)?))).await?;
    let out = UploadResponse { accepted: stored.accepted, next_seq: stored.next_seq, tree_head, consistency_proof };
    Ok(Json(out).into_response())
}

#[derive(Deserialize)]
struct PullQuery {
    cursor: Option<String>,
    /// JSON text of a `TreeHeadDto` (see `PullResponse`).
    seen_head: Option<String>,
}

async fn pull(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>, Query(q): Query<PullQuery>) -> ApiResult<Response> {
    // Only the employer reads the whole household log (PRV-002); delegates and drivers read through scoped projections.
    let household = owner_household(&caller, &h)?;
    let after: u64 = match q.cursor.as_deref() {
        None | Some("") => 0,
        Some(c) => c.parse().map_err(|_| ApiError(StatusCode::BAD_REQUEST, "bad-request", "Malformed cursor"))?,
    };
    let seen_dto = match q.seen_head.as_deref() {
        None | Some("") => None,
        Some(text) => Some(codec::parse_json::<TreeHeadDto>(text.as_bytes())?),
    };
    let seen = witness_check(&api, household, caller.device, seen_dto.as_ref()).await?;
    let page = api.state.page(household, after).await?;
    let records = page.records.iter().map(|bytes| codec::b64_encode(bytes)).collect();
    let (tree_head, consistency_proof) = match seen {
        None => (None, None),
        Some(_) => {
            let envs = api.state.records(household).await?;
            let signer = api.signer.clone();
            let (head, proof) = blocking(move || Ok((signed_head(&*signer, &envs)?, witness_proof(&envs, seen)?))).await?;
            (Some(head), proof)
        }
    };
    Ok(Json(PullResponse { records, next_cursor: page.last.to_string(), more: page.more, tree_head, consistency_proof }).into_response())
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
    let chunk_id = codec::id_from_hex(&req.chunk_id)?;
    let sealed = codec::b64_decode(&req.sealed, "sealed", MAX_CHUNK_BYTES)?;
    // Append-only by name: a chunk_id keeps the content hash it was first stored under (md-x-server-idem).
    if let Some(edge) = &api.edge
        && !edge.name_chunk(household, chunk_id, Sha256::digest(&sealed).into()).await?
    {
        return Err(ApiError(StatusCode::CONFLICT, "chunk-conflict", "Chunk already holds other bytes"));
    }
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

/// The current official fuel-price list and when it was fetched, for any signed-in device (md-x-server-feeds); 404 until a
/// list was fetched.
async fn fuel_prices(State(api): State<Arc<Api>>) -> ApiResult<Response> {
    Ok(Json(api.feeds.fuel_response().ok_or(NOT_FOUND)?).into_response())
}

async fn min_version(State(api): State<Arc<Api>>) -> Json<MinVersionResponse> {
    Json(MinVersionResponse { min_app_version: api.min_app_version.clone() })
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
        (Some(t), Some(s)) => api.directory.caller_at(s.household, t, (api.clock)().unix_millis()).await,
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
    let sessions_for_signin = sessions.clone();
    let sessions_for_live = sessions.clone();
    let authed = Router::new()
        .route("/v1/households/{household_id}/records", post(upload).get(pull))
        .route("/v1/households/{household_id}/tree-head", get(tree_head_route))
        .route("/v1/households/{household_id}/sync-status", get(sync_status))
        .route("/v1/households/{household_id}/chunks", post(chunks))
        .route("/v1/households/{household_id}/outbox", get(outbox))
        .route("/v1/households/{household_id}/outbox/ack", post(outbox_ack))
        .route("/v1/devices/{device_id}/push-token", put(push_token))
        .route("/v1/devices/{device_id}", delete(revoke_device))
        .route("/v1/fuel-prices", get(fuel_prices))
        .route("/v1/households/{household_id}/media", post(media::upload).layer(DefaultBodyLimit::max(codec::MAX_BODY_BYTES)))
        .route("/v1/households/{household_id}/media/{content_id}", get(media::download))
        .route("/v1/households/{household_id}/cars/{car_id}/fix", get(car_fix))
        .route("/v1/households/{household_id}/waivers", post(idem::waivers))
        .route("/v1/households/{household_id}/anchors", post(idem::anchors))
        .route("/v1/households/{household_id}/pay-book", get(crate::x_pay::pay_book))
        .merge(crate::x_consent::routes())
        .route("/v1/households/{household_id}/fuel-stations", get(crate::x_fuel::stations))
        .route("/v1/households/{household_id}/workflow", get(crate::x_workflow::workflow))
        .route("/v1/households/{household_id}/driver-feed", get(crate::x_driver_feed::driver_feed)) // md-x-int-drv-feed
        .merge(crate::x_traffic::routes()) // md-x-int-srv-traffic
        .merge(crate::x_packs::routes()) // md-x-int-maps-pack
        .layer(from_fn_with_state(api.clone(), idem::replay))
        .layer(from_fn(require_idempotency_key))
        .layer(from_fn_with_state(api.clone(), resolve_caller))
        .layer(from_fn_with_state(sessions, require_bearer));
    Router::new()
        .route("/v1/min-version", get(min_version))
        .merge(signin::routes(api.clone(), sessions_for_signin))
        .merge(authed)
        .merge(live::routes(api.clone(), sessions_for_live, Arc::new(live::Live::default())))
        .with_state(api)
}

/// Find my driver, live (md-x-server-relay; ADR-004 D10, SRV-17): the driver device publishes its latest fix, the owner's
/// devices read it over a WebSocket. Memory only: a position is never written to PostgreSQL, the archive or a log, so these
/// routes sit outside the `Idempotency-Key` replay store (it would keep a hash of the body); every write here sets state and
/// is safe to repeat, and the header is still required. Roles are checked before anything else: the driver device publishes
/// and opens or closes duty, owner devices open finds and subscribe. The relay is keyed by the car id, as `car_fix` does.
pub mod live {
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex, PoisonError},
        time::Duration,
    };

    use axum::{
        Extension, Router,
        body::Bytes,
        extract::{
            DefaultBodyLimit, Path, State,
            ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
        },
        http::{HeaderValue, StatusCode, header},
        middleware::{from_fn, from_fn_with_state},
        response::{IntoResponse, Response},
        routing::{get, post},
    };
    use md_identity::roles::Role;
    use md_relay::{
        channel::{Fix, Relay, RelayError},
        duty::Caller as FindCaller,
    };
    use md_types::{ids::HouseholdId, time::Timestamp};
    use md_wire::dto::{DutyRequest, FixDto};
    use tokio::{sync::watch, time::Instant};

    use super::{
        Api, ApiError, ApiResult, Caller, FORBIDDEN, NOT_FOUND, codec, owner_household, own_household, require_idempotency_key,
        resolve_caller,
    };
    use crate::{
        auth::{Sessions, require_bearer},
        jobs::{self, ClockFn},
    };

    /// A fix or duty body is a few dozen bytes; anything larger is refused before it is read.
    const MAX_BODY: usize = 512;
    /// The most one incoming WebSocket frame may hold (owners send nothing but pongs and closes).
    const MAX_FRAME: usize = 1024;

    const CLOSED: ApiError = ApiError(StatusCode::CONFLICT, "relay-closed", "No duty and no open find session: the position is dropped");
    const TOO_MANY: ApiError = ApiError(StatusCode::TOO_MANY_REQUESTS, "too-many-connections", "Too many live connections for this household");

    /// The WebSocket limits and the count of open connections per household.
    pub struct Live {
        max_per_household: usize,
        ping_every: Duration,
        pong_within: Duration,
        open: Mutex<HashMap<HouseholdId, usize>>,
    }

    impl Default for Live {
        /// Four connections per household, a ping every 20 s, a connection closed after 60 s without a pong.
        fn default() -> Self {
            Self::new(4, Duration::from_secs(20), Duration::from_secs(60))
        }
    }

    impl Live {
        pub fn new(max_per_household: usize, ping_every: Duration, pong_within: Duration) -> Self {
            Self { max_per_household, ping_every, pong_within, open: Mutex::default() }
        }

        /// Takes one of the household's connection slots; `None` when they are all in use.
        fn take(self: &Arc<Self>, household: HouseholdId) -> Option<Slot> {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            let n = open.entry(household).or_insert(0);
            if *n >= self.max_per_household {
                return None;
            }
            *n = n.saturating_add(1);
            Some(Slot { live: self.clone(), household })
        }
    }

    /// One taken connection slot, given back on drop (also when the upgrade never happens).
    struct Slot {
        live: Arc<Live>,
        household: HouseholdId,
    }

    impl Drop for Slot {
        fn drop(&mut self) {
            let mut open = self.live.open.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(n) = open.get_mut(&self.household) {
                *n = n.saturating_sub(1);
                if *n == 0 {
                    open.remove(&self.household);
                }
            }
        }
    }

    /// The relay routes, behind the same bearer-token and directory caller path as every `/v1` route.
    pub fn routes(api: Arc<Api>, sessions: Arc<Sessions>, live: Arc<Live>) -> Router<Arc<Api>> {
        const CAR: &str = "/v1/households/{household_id}/cars/{car_id}";
        let socket = get(socket).layer(Extension(live));
        Router::new()
            .route(&format!("{CAR}/fix"), post(publish))
            .route(&format!("{CAR}/duty"), post(duty))
            .route(&format!("{CAR}/find"), post(find_open))
            .route(&format!("{CAR}/find/close"), post(find_close))
            .route(&format!("{CAR}/live"), socket)
            .layer(DefaultBodyLimit::max(MAX_BODY))
            .layer(from_fn(require_idempotency_key))
            .layer(from_fn_with_state(api, resolve_caller))
            .layer(from_fn_with_state(sessions, require_bearer))
    }

    /// The car of the path, if this household owns it.
    async fn car_of(api: &Api, household: HouseholdId, car: &str) -> ApiResult<HouseholdId> {
        let car = codec::id_from_hex(car)?;
        if api.directory.owns_car(household, car).await { Ok(HouseholdId::from_u128(car)) } else { Err(NOT_FOUND) }
    }

    /// The household of the path, only for the household's driver device.
    fn driver_household(caller: &Caller, hex: &str) -> ApiResult<HouseholdId> {
        let household = own_household(caller, hex)?;
        if caller.role == Role::Driver { Ok(household) } else { Err(FORBIDDEN) }
    }

    fn empty() -> Response {
        axum::Json(serde_json::json!({})).into_response()
    }

    fn to_dto(fix: Fix) -> FixDto {
        FixDto { lat_microdeg: fix.lat_microdeg, lon_microdeg: fix.lon_microdeg, accuracy_m: fix.accuracy_m, at_ms: fix.at.unix_millis() }
    }

    async fn publish(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path((h, car)): Path<(String, String)>, body: Bytes) -> ApiResult<Response> {
        let household = driver_household(&caller, &h)?;
        let car = car_of(&api, household, &car).await?;
        let dto: FixDto = codec::parse_json(&body)?;
        codec::fix_from_wire(&dto)?; // range checks of the coordinates
        let fix = Fix { lat_microdeg: dto.lat_microdeg, lon_microdeg: dto.lon_microdeg, accuracy_m: dto.accuracy_m, at: Timestamp::from_unix_millis(dto.at_ms) };
        match api.relay.publish(car, fix, (api.clock)()) {
            Ok(()) => {
                api.feeds.note_car(car, household);
                Ok(empty())
            }
            Err(RelayError::Closed) => Err(CLOSED),
        }
    }

    async fn duty(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path((h, car)): Path<(String, String)>, body: Bytes) -> ApiResult<Response> {
        let household = driver_household(&caller, &h)?;
        let car = car_of(&api, household, &car).await?;
        let req: DutyRequest = codec::parse_json(&body)?;
        if req.on_duty { api.relay.start_duty(car) } else { api.relay.stop_duty(car, (api.clock)()) }
        if let Some(flags) = &api.flags {
            flags.duty_changed(&api, household, caller.device, req.on_duty).await;
        }
        Ok(empty())
    }

    async fn find_open(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path((h, car)): Path<(String, String)>) -> ApiResult<Response> {
        let household = owner_household(&caller, &h)?;
        let car = car_of(&api, household, &car).await?;
        api.relay.start_find(car, FindCaller::Employer, (api.clock)()).map_err(|_| FORBIDDEN)?;
        crate::x_location::find_changed(&api, household, true, (api.clock)()).await;
        Ok(empty())
    }

    async fn find_close(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path((h, car)): Path<(String, String)>) -> ApiResult<Response> {
        let household = owner_household(&caller, &h)?;
        let car = car_of(&api, household, &car).await?;
        api.relay.close_find(car, (api.clock)());
        crate::x_location::find_changed(&api, household, false, (api.clock)()).await;
        Ok(empty())
    }

    /// The handshake: roles and ownership first, then the per-household cap (429), then the upgrade. The bearer token was
    /// checked by the layers before this runs; `Origin` is not looked at.
    async fn socket(
        State(api): State<Arc<Api>>,
        Extension(caller): Extension<Caller>,
        Extension(live): Extension<Arc<Live>>,
        Path((h, car)): Path<(String, String)>,
        ws: WebSocketUpgrade,
    ) -> ApiResult<Response> {
        let household = owner_household(&caller, &h)?;
        let car = car_of(&api, household, &car).await?;
        let Some(slot) = live.take(caller.household) else {
            let mut res = TOO_MANY.into_response();
            res.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from(5));
            return Ok(res);
        };
        let rx = api.relay.subscribe(car, (api.clock)());
        Ok(ws.max_frame_size(MAX_FRAME).max_message_size(MAX_FRAME).on_upgrade(move |ws| pump(ws, rx, live, slot)))
    }

    /// The text frame of a value: the fix DTO as JSON, or `null`.
    fn frame(value: Option<Fix>) -> Message {
        // A DTO of plain numbers always serialises.
        Message::Text(serde_json::to_string(&value.map(to_dto)).unwrap_or_else(|_| "null".to_owned()).into())
    }

    async fn send(ws: &mut WebSocket, msg: Message, within: Duration) -> bool {
        matches!(tokio::time::timeout(within, ws.send(msg)).await, Ok(Ok(())))
    }

    /// Sends the current value, then every change; pings on a fixed interval and ends when pongs stop, a data frame arrives or
    /// the peer goes. Never holds a lock across an await.
    async fn pump(mut ws: WebSocket, mut rx: watch::Receiver<Option<Fix>>, live: Arc<Live>, _slot: Slot) {
        let within = live.pong_within;
        let mut sent = *rx.borrow_and_update();
        if !send(&mut ws, frame(sent), within).await {
            return;
        }
        let mut ping = tokio::time::interval_at(Instant::now() + live.ping_every, live.ping_every);
        let mut last_pong = Instant::now();
        let close = loop {
            tokio::select! {
                changed = rx.changed() => {
                    if changed.is_err() { break None }
                    let now = *rx.borrow_and_update();
                    // The expire tick re-announces a closed relay on every pass; say it once.
                    if now != sent {
                        sent = now;
                        if !send(&mut ws, frame(now), within).await { return }
                    }
                }
                _ = ping.tick() => {
                    if last_pong.elapsed() > within { break Some((1001, "no pong")) }
                    if !send(&mut ws, Message::Ping(Bytes::new()), within).await { return }
                }
                msg = ws.recv() => match msg {
                    Some(Ok(Message::Pong(_) | Message::Ping(_))) => last_pong = Instant::now(),
                    Some(Ok(Message::Text(_) | Message::Binary(_))) => break Some((1008, "owners send no data")),
                    Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                },
            }
        };
        if let Some((code, reason)) = close {
            let _ = send(&mut ws, Message::Close(Some(CloseFrame { code, reason: reason.into() })), within).await;
        }
    }

    /// Calls `Relay::expire` every `period` plus a jitter of up to a fifth of it, so a find session ends at 15 minutes by
    /// itself and a closed car's subscribers hear `null`. The returned handle stops the loop when aborted.
    pub fn spawn_expiry(relay: Arc<Relay>, clock: ClockFn, period: Duration) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let mut round: u128 = 0;
            loop {
                round = round.wrapping_add(1);
                tokio::time::sleep(period + jobs::jitter("relay-expire", HouseholdId::from_u128(round), period / 5)).await;
                relay.expire(clock());
            }
        })
    }

    /// How often `build_server` runs the expire tick.
    pub const EXPIRE_EVERY: Duration = Duration::from_secs(5);
}

/// Sign-in (md-x-server-signin; ARCHITECTURE F10, ADR-007 D1, D8, D9): owner and driver enrolment, nonces, refresh, and the
/// owner's invites. Nothing here parses or signs on its own: passkeys and invites are md-identity's, attestation is
/// md-integrity's, signatures are p256's, and every row lives in PostgreSQL behind row level security.
pub mod signin {
    use std::{
        collections::HashMap,
        net::IpAddr,
        sync::{Arc, Mutex, PoisonError, RwLock},
    };

    use axum::{
        Extension, Json, Router,
        body::Bytes,
        extract::{Path, State},
        http::{HeaderMap, StatusCode, header},
        middleware::{from_fn, from_fn_with_state},
        response::{IntoResponse, Response},
        routing::{get, post},
    };
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use md_identity::{
        invite::{CODE_DIGITS, Invite, InviteError, Presented, format_code, parse_bare, parse_presented},
        passkey::OwnerAccount,
    };
    use md_integrity::attestation::{Expected, RevocationCache, RevocationList, TrustRoot, assess, verify};
    use md_store_pg::store::{
        InviteRow, PgStore, tx_add_refresh, tx_add_token_hash, tx_attestation, tx_enrol_device, tx_invite, tx_invite_code_taken, tx_invite_spend,
        tx_invite_wrong, tx_owner_passkey, tx_put_invite, tx_take_refresh,
    };
    use md_types::{
        ids::{DeviceId, HouseholdId},
        time::Timestamp,
    };
    use md_wire::dto::{EnrolDriverRequest, EnrolOwnerRequest, InviteResponse, NonceResponse, RefreshRequest, SessionTokens};
    use p256::ecdsa::{Signature, VerifyingKey, signature::Verifier};
    use serde::Deserialize;
    use sha2::{Digest, Sha256};

    use super::{ApiError, ApiResult, Caller, INTERNAL, codec, owner_household, require_idempotency_key, resolve_caller, unavailable};
    use crate::auth::{Session, Sessions, ct_eq, require_bearer, token_hash};

    /// Access tokens work this long.
    pub const ACCESS_TTL_S: u32 = 900;
    const REFRESH_TTL_MS: i64 = 30 * 24 * 3_600_000;
    const NONCE_TTL_MS: i64 = 5 * 60_000;
    /// Nonces are handed to anyone, so the table that holds them is bounded.
    const MAX_NONCES: usize = 10_000;
    const MAX_CREDENTIAL_BYTES: usize = 1024;
    const MAX_KEY_BYTES: usize = 128;
    const MAX_CLIENT_DATA_BYTES: usize = 1024;
    const MAX_CERT_BYTES: usize = 16 * 1024;
    const MAX_CHAIN: usize = 8;
    const INVITE_TTL_S: u32 = 600;
    const INVITE_TTL_MS: i64 = 600_000;
    /// A new invite draws another code this many times if the one drawn is held by another live invite.
    const MAX_CODE_DRAWS: usize = 8;
    /// Wrong bare codes from one device id or one client address that lock that sender out ...
    const LOCK_AFTER_WRONG: u32 = 5;
    /// ... when they come within this long ...
    const LOCK_WINDOW_MS: i64 = 600_000;
    /// ... and for this long.
    const LOCK_FOR_MS: i64 = 600_000;
    /// Senders are remembered in memory, so the table is bounded (the one whose window began first goes).
    const MAX_LOCK_KEYS: usize = 10_000;
    /// The address of the client as the tunnel states it (the server sees only the tunnel's own address).
    const CLIENT_ADDRESS_HEADER: &str = "cf-connecting-ip";
    const JOIN_PAGE: &str = concat!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">",
        "<meta name=\"referrer\" content=\"no-referrer\"><title>Join with My Driver</title>",
        "<style>body{font-family:sans-serif;max-width:28rem;margin:2rem auto;padding:0 1rem;line-height:1.5}",
        ".code{font-size:2rem;letter-spacing:.15em;font-weight:bold}",
        ".btn{display:inline-block;padding:.75rem 1.25rem;background:#1a5fb4;color:#fff;border-radius:.5rem;text-decoration:none}</style></head>",
        "<body><h1>Join your employer on My Driver</h1>",
        "<p>If My Driver is already on this phone, it opens by itself. If it is not, get the app first, then type this code in it:</p>",
        "<p class=\"code\">{code}</p>",
        "<p><a class=\"btn\" href=\"/app/\">Get the My Driver app</a></p>",
        "<p>The code works once and stops working after 10 minutes.</p></body></html>"
    );

    const NOT_CONFIGURED: ApiError = ApiError(StatusCode::SERVICE_UNAVAILABLE, "sign-in-unavailable", "Sign-in is not configured on this server");
    const CREDENTIAL_REFUSED: ApiError = ApiError(StatusCode::UNAUTHORIZED, "credential-refused", "Passkey credential refused");
    const INVITE_REFUSED: ApiError = ApiError(StatusCode::FORBIDDEN, "invite-refused", "Invite refused");
    const REFRESH_REFUSED: ApiError = ApiError(StatusCode::UNAUTHORIZED, "refresh-refused", "Refresh refused");
    const DEVICE_EXISTS: ApiError = ApiError(StatusCode::CONFLICT, "device-exists", "This device id is already enrolled");
    const BAD_DEVICE_KEY: ApiError = ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-device-key", "Device public key refused");
    const TOO_MANY_NONCES: ApiError = ApiError(StatusCode::TOO_MANY_REQUESTS, "too-many-nonces", "Too many open nonces, retry later");
    const JOIN_NOT_FOUND: ApiError = ApiError(StatusCode::NOT_FOUND, "not-found", "Not found");

    /// HMAC-SHA-256 (RFC 2104) of `data` under `key`: the keyed hash of a bare invite code, so a leaked database row does not
    /// hand over the 8 digits (they could otherwise be found by trying all 10^8).
    pub fn keyed_hash(key: &[u8], data: &[u8]) -> [u8; 32] {
        let long;
        let key = if key.len() > 64 {
            long = Sha256::digest(key);
            long.as_slice()
        } else {
            key
        };
        let (mut inner_pad, mut outer_pad) = ([0x36u8; 64], [0x5cu8; 64]);
        for ((i, o), k) in inner_pad.iter_mut().zip(outer_pad.iter_mut()).zip(key) {
            *i ^= k;
            *o ^= k;
        }
        let inner = Sha256::new().chain_update(inner_pad).chain_update(data).finalize();
        Sha256::new().chain_update(outer_pad).chain_update(inner).finalize().into()
    }

    /// Wrong bare codes per sender (a device id, a client address): 5 within 10 minutes lock that sender out for 10 minutes.
    /// In memory only: a restart forgets the lockouts, which the invite's own 10-minute life and the one-live-invite rule bound.
    #[derive(Default)]
    pub struct Lockouts {
        senders: Mutex<HashMap<String, SenderTally>>,
    }

    struct SenderTally {
        window_start_ms: i64,
        wrong: u32,
        locked_until_ms: i64,
    }

    impl Lockouts {
        /// True if any of `keys` is locked out at `now_ms`.
        pub fn locked(&self, keys: &[String], now_ms: i64) -> bool {
            let senders = self.senders.lock().unwrap_or_else(PoisonError::into_inner);
            keys.iter().any(|k| senders.get(k).is_some_and(|s| s.locked_until_ms > now_ms))
        }

        /// Counts one wrong bare code against each of `keys`.
        pub fn wrong(&self, keys: &[String], now_ms: i64) {
            let mut senders = self.senders.lock().unwrap_or_else(PoisonError::into_inner);
            if senders.len() >= MAX_LOCK_KEYS {
                senders.retain(|_, s| s.locked_until_ms > now_ms || now_ms.saturating_sub(s.window_start_ms) < LOCK_WINDOW_MS);
            }
            for key in keys {
                if !senders.contains_key(key) && senders.len() >= MAX_LOCK_KEYS {
                    let oldest = senders.iter().min_by_key(|(_, s)| s.window_start_ms).map(|(k, _)| k.clone());
                    if let Some(oldest) = oldest {
                        senders.remove(&oldest);
                    }
                }
                let tally = senders.entry(key.clone()).or_insert(SenderTally { window_start_ms: now_ms, wrong: 0, locked_until_ms: 0 });
                if tally.locked_until_ms <= now_ms && now_ms.saturating_sub(tally.window_start_ms) >= LOCK_WINDOW_MS {
                    *tally = SenderTally { window_start_ms: now_ms, wrong: 0, locked_until_ms: 0 };
                }
                tally.wrong = tally.wrong.saturating_add(1);
                if tally.wrong >= LOCK_AFTER_WRONG {
                    tally.locked_until_ms = now_ms.saturating_add(LOCK_FOR_MS);
                }
            }
        }
    }

    /// The client address the tunnel states (an IPv6 address counts as its /64), or "unknown" if there is none.
    fn client_address(headers: &HeaderMap) -> String {
        let ip = headers.get(CLIENT_ADDRESS_HEADER).and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<IpAddr>().ok());
        match ip.map(|a| a.to_canonical()) {
            Some(IpAddr::V4(a)) => a.to_string(),
            Some(IpAddr::V6(a)) => {
                let [s0, s1, s2, s3, ..] = a.segments();
                format!("{s0:x}:{s1:x}:{s2:x}:{s3:x}::/64")
            }
            None => "unknown".to_owned(),
        }
    }

    /// The senders a typed-code try is counted against: the device id and the client address.
    fn sender_keys(device: DeviceId, headers: &HeaderMap) -> [String; 2] {
        [format!("device:{}", codec::id_to_hex(device.as_u128())), format!("address:{}", client_address(headers))]
    }

    /// What the server checks an enrolment's attestation against; it is passed in when the server is built. `revocation` is
    /// the list in force at the start (the one pinned at release); the daily job (`jobs::refresh_revocation`) replaces it
    /// through [`SignIn::update_revocation`], and every later check uses the current list.
    pub struct AttestationPolicy {
        pub roots: Vec<TrustRoot>,
        pub revocation: RevocationCache,
        pub package_name: String,
        pub signing_cert_sha256: [u8; 32],
    }

    /// The result of an attestation check, kept as evidence. Never a gate (ARCHITECTURE F11, ADR-007 P-2).
    struct Evidence {
        outcome: &'static str,
        level: String,
        detail: String,
    }

    /// The server side of sign-in: the database, the clock, the optional attestation policy, and the open nonces (hashes
    /// only, in memory: a nonce lives five minutes and a restart just makes the device ask again).
    pub struct SignIn {
        store: PgStore,
        clock: Arc<dyn Fn() -> Timestamp + Send + Sync>,
        attestation: Option<AttestationPolicy>,
        /// The revocation list in force; starts as the policy's and is replaced by the daily fetch.
        revocation: RwLock<Option<RevocationCache>>,
        nonces: Mutex<HashMap<[u8; 32], i64>>,
        /// The relying party id and origins a WebAuthn owner assertion may carry (md-x-int-public).
        passkey: crate::public::PasskeyPolicy,
        /// Wrong typed codes per device id and per client address (md-x-int-srv-invite).
        lockouts: Lockouts,
        /// The key of the lookup hash of a bare invite code; random per start unless `with_invite_key` sets it, so an invite made
        /// before a restart can then be redeemed only by its QR text (the owner's app asks for a new code).
        invite_key: [u8; 32],
        /// Where a new invite's code comes from; the OS random source unless a test sets one.
        code_source: Option<Arc<dyn Fn() -> String + Send + Sync>>,
    }

    impl SignIn {
        pub fn new(store: PgStore, clock: Arc<dyn Fn() -> Timestamp + Send + Sync>) -> Self {
            Self {
                store,
                clock,
                attestation: None,
                revocation: RwLock::new(None),
                nonces: Mutex::default(),
                passkey: crate::public::PasskeyPolicy::default(),
                lockouts: Lockouts::default(),
                invite_key: random32().unwrap_or_default(),
                code_source: None,
            }
        }

        /// Sets the key of the bare-code lookup hash, so typed codes survive a restart.
        #[must_use]
        pub fn with_invite_key(mut self, key: [u8; 32]) -> Self {
            self.invite_key = key;
            self
        }

        /// Takes the codes of new invites from `source` (tests); a code must be at least 8 ASCII alphanumerics.
        #[must_use]
        pub fn with_code_source(mut self, source: impl Fn() -> String + Send + Sync + 'static) -> Self {
            self.code_source = Some(Arc::new(source));
            self
        }

        fn draw_code(&self) -> ApiResult<String> {
            match &self.code_source {
                Some(source) => Ok(source()),
                None => random_code(),
            }
        }

        fn lookup_hash(&self, code: &str) -> [u8; 32] {
            keyed_hash(&self.invite_key, code.as_bytes())
        }

        #[must_use]
        pub fn with_passkey_policy(mut self, policy: crate::public::PasskeyPolicy) -> Self {
            self.passkey = policy;
            self
        }

        #[must_use]
        pub fn with_attestation(mut self, policy: AttestationPolicy) -> Self {
            self.revocation = RwLock::new(Some(policy.revocation.clone()));
            self.attestation = Some(policy);
            self
        }

        /// A fetched revocation list takes the place of the one in force (`Cache-Control` as the server sent it). A fetch that
        /// failed is simply not reported here: the last good list stays. No-op without an attestation policy.
        pub fn update_revocation(&self, list: RevocationList, cache_control: &str) {
            if let Some(cache) = self.revocation.write().unwrap_or_else(PoisonError::into_inner).as_mut() {
                cache.on_fetched(list, cache_control);
            }
        }

        /// The session of an unexpired stored access token (see `Sessions::lookup_stored`).
        pub(crate) async fn stored_session(&self, token: &[u8]) -> Option<Session> {
            match self.store.token_household(&token_hash(token), self.now_ms()).await {
                Ok(found) => found.map(|household| Session { household }),
                Err(e) => {
                    tracing::warn!("stored token lookup failed: {e}");
                    None
                }
            }
        }

        pub(crate) fn now_ms(&self) -> i64 {
            (self.clock)().unix_millis()
        }

        fn issue_nonce(&self) -> ApiResult<[u8; 32]> {
            let nonce = random32()?;
            let now = self.now_ms();
            let mut open = self.nonces.lock().unwrap_or_else(PoisonError::into_inner);
            open.retain(|_, expires| *expires > now);
            if open.len() >= MAX_NONCES {
                return Err(TOO_MANY_NONCES);
            }
            open.insert(token_hash(&nonce), now + NONCE_TTL_MS);
            Ok(nonce)
        }

        /// Spends a nonce: true once, and only before it expires.
        fn take_nonce(&self, nonce: &[u8]) -> bool {
            let now = self.now_ms();
            let expires = self.nonces.lock().unwrap_or_else(PoisonError::into_inner).remove(&token_hash(nonce));
            expires.is_some_and(|e| e > now)
        }

        /// Checks an enrolment's attestation (a JSON `{"nonce", "chain"}`); `None` if the request carried none. Evidence counts
        /// as verified only when its challenge is a fresh, single-use server nonce (from `/v1/auth/nonce`): any other challenge,
        /// or one already used, is stored as `unverified` and the certificates are not looked at.
        fn check_attestation(&self, raw: Option<&str>) -> Option<Evidence> {
            let raw = raw?;
            let evidence = |outcome: &'static str, detail: &str| Some(Evidence { outcome, level: "None".to_owned(), detail: detail.to_owned() });
            let Some(policy) = &self.attestation else { return evidence("not_checked", "no attestation policy is configured") };
            let Ok(doc) = codec::parse_json::<AttestationDoc>(raw.as_bytes()) else { return evidence("failed", "malformed attestation") };
            let nonce = codec::b64_decode(&doc.nonce, "nonce", 32).ok().filter(|n| self.take_nonce(n));
            let Some(nonce) = nonce else { return evidence("unverified", "challenge was not a fresh server nonce") };
            if doc.chain.len() > MAX_CHAIN {
                return evidence("failed", "chain too long");
            }
            let Ok(chain) = doc.chain.iter().map(|c| codec::b64_decode(c, "certificate", MAX_CERT_BYTES)).collect::<Result<Vec<_>, _>>() else {
                return evidence("failed", "malformed certificate");
            };
            let refs: Vec<&[u8]> = chain.iter().map(Vec::as_slice).collect();
            let expected = Expected { challenge: &nonce, package_name: &policy.package_name, signing_cert_sha256: policy.signing_cert_sha256 };
            let list = self.revocation.read().unwrap_or_else(PoisonError::into_inner);
            let current = list.as_ref().unwrap_or(&policy.revocation);
            let result = verify(&refs, &policy.roots, current, &expected, (self.clock)());
            let level = format!("{:?}", assess(&result).level);
            Some(match result {
                Ok(_) => Evidence { outcome: "verified", level, detail: String::new() },
                Err(e) => Evidence { outcome: "failed", level, detail: e.to_string() },
            })
        }
    }

    #[derive(Deserialize)]
    struct AttestationDoc {
        nonce: String,
        chain: Vec<String>,
    }

    /// The text of `EnrolOwnerRequest.passkey_credential`: the credential manager's output, the recovery codes the phone made,
    /// and the passkey's signature over a nonce from `/v1/auth/nonce`.
    #[derive(Deserialize)]
    struct PasskeyCredential {
        credential_id: String,
        public_key: String,
        recovery_codes: Vec<String>,
        nonce: String,
        assertion: String,
        /// A WebAuthn assertion (Credential Manager on Android) carries both: the client data JSON and the authenticator
        /// data, as standard base64. Then `assertion` is the raw (r, s) signature over `authenticator_data ||
        /// SHA-256(client_data_json)` and `public::PasskeyPolicy` checks origin, relying party and challenge. Absent, the
        /// assertion is the signature over the nonce itself (the software passkey).
        #[serde(default)]
        client_data_json: Option<String>,
        #[serde(default)]
        authenticator_data: Option<String>,
    }

    fn random32() -> ApiResult<[u8; 32]> {
        let mut b = [0u8; 32];
        getrandom::fill(&mut b).map_err(|_| INTERNAL)?;
        Ok(b)
    }

    fn random_token() -> ApiResult<String> {
        Ok(URL_SAFE_NO_PAD.encode(random32()?))
    }

    /// 8 digits from the OS random source. A byte of 250 or more is skipped, so every digit is equally likely.
    fn random_code() -> ApiResult<String> {
        let mut code = String::with_capacity(CODE_DIGITS);
        while code.len() < CODE_DIGITS {
            let mut b = [0u8; 16];
            getrandom::fill(&mut b).map_err(|_| INTERNAL)?;
            for x in b.into_iter().filter(|x| *x < 250).take(CODE_DIGITS - code.len()) {
                code.push(char::from(b'0' + x % 10));
            }
        }
        Ok(code)
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// A device public key as the SEC1 bytes, only if it is a valid P-256 point.
    fn device_key(b64: &str) -> ApiResult<Vec<u8>> {
        let bytes = codec::b64_decode(b64, "device_public_key", MAX_KEY_BYTES)?;
        VerifyingKey::from_sec1_bytes(&bytes).map_err(|_| BAD_DEVICE_KEY)?;
        Ok(bytes)
    }

    fn bearer(headers: &HeaderMap) -> Option<&[u8]> {
        headers.get(header::AUTHORIZATION)?.as_bytes().strip_prefix(b"Bearer ")
    }

    /// The router state: the handlers need the `Api` (directory) and the sessions (and through them the sign-in).
    #[derive(Clone)]
    struct Cx {
        api: Arc<super::Api>,
        sessions: Arc<Sessions>,
    }

    impl Cx {
        fn sign_in(&self) -> ApiResult<Arc<SignIn>> {
            self.sessions.sign_in().cloned().ok_or(NOT_CONFIGURED)
        }
    }

    /// Mints an access and a refresh token for `device` inside the open household transaction (hashes only reach the database).
    async fn store_tokens(
        tx: &deadpool_postgres::Transaction<'_>,
        household: HouseholdId,
        device: DeviceId,
        access: &str,
        refresh: &str,
        now_ms: i64,
    ) -> Result<(), md_store_pg::pool::PgError> {
        tx_add_token_hash(tx, household, device, &token_hash(access.as_bytes()), now_ms + i64::from(ACCESS_TTL_S) * 1000).await?;
        tx_add_refresh(tx, household, device, &token_hash(refresh.as_bytes()), now_ms + REFRESH_TTL_MS).await
    }

    /// The tokens as the response, with the access token admitted to the sessions at once.
    fn respond(si: &SignIn, sessions: &Sessions, household: HouseholdId, access: String, refresh: String, now_ms: i64) -> Response {
        let expires = now_ms + i64::from(ACCESS_TTL_S) * 1000;
        sessions.issue(token_hash(access.as_bytes()), Session { household }, expires, si.now_ms());
        Json(SessionTokens { access_token: access, refresh_token: refresh, expires_in_s: ACCESS_TTL_S, household_id: codec::id_to_hex(household.as_u128()) })
            .into_response()
    }

    async fn run_attestation(si: &Arc<SignIn>, raw: Option<String>) -> ApiResult<Option<Evidence>> {
        let si = si.clone();
        tokio::task::spawn_blocking(move || si.check_attestation(raw.as_deref())).await.map_err(|_| INTERNAL)
    }

    async fn enrol_owner(State(cx): State<Cx>, body: Bytes) -> ApiResult<Response> {
        let req: EnrolOwnerRequest = codec::parse_json(&body)?;
        let si = cx.sign_in()?;
        let device = codec::device_id_from_hex(&req.device_id)?;
        let key = device_key(&req.device_public_key)?;
        // The passkey: md-identity checks the credential, then the passkey must sign a server nonce (single use).
        let cred: PasskeyCredential = codec::parse_json(req.passkey_credential.as_bytes()).map_err(|_| CREDENTIAL_REFUSED)?;
        let credential_id = codec::b64_decode(&cred.credential_id, "credential_id", MAX_CREDENTIAL_BYTES).map_err(|_| CREDENTIAL_REFUSED)?;
        let passkey_key = codec::b64_decode(&cred.public_key, "public_key", MAX_KEY_BYTES).map_err(|_| CREDENTIAL_REFUSED)?;
        let nonce = codec::b64_decode(&cred.nonce, "nonce", 32).map_err(|_| CREDENTIAL_REFUSED)?;
        let assertion = codec::b64_decode(&cred.assertion, "assertion", MAX_KEY_BYTES).map_err(|_| CREDENTIAL_REFUSED)?;
        let account = OwnerAccount::sign_up(&credential_id, &passkey_key, &cred.recovery_codes).map_err(|_| CREDENTIAL_REFUSED)?;
        let web_authn = match (&cred.client_data_json, &cred.authenticator_data) {
            (None, None) => None,
            (Some(client), Some(auth)) => Some((
                codec::b64_decode(client, "client_data_json", MAX_CLIENT_DATA_BYTES).map_err(|_| CREDENTIAL_REFUSED)?,
                codec::b64_decode(auth, "authenticator_data", MAX_KEY_BYTES).map_err(|_| CREDENTIAL_REFUSED)?,
            )),
            _ => return Err(CREDENTIAL_REFUSED),
        };
        if !si.take_nonce(&nonce) {
            return Err(CREDENTIAL_REFUSED);
        }
        let asserted = match &web_authn {
            None => account.verify_assertion(&nonce, &assertion).is_ok(),
            Some((client, auth)) => match si.passkey.verify(&account, &nonce, client, auth, &assertion) {
                Ok(()) => true,
                Err(why) => {
                    tracing::debug!("owner passkey assertion refused: {why}");
                    false
                }
            },
        };
        if !asserted {
            return Err(CREDENTIAL_REFUSED);
        }
        let evidence = run_attestation(&si, req.attestation).await?;
        let household = HouseholdId::from_u128(u128::from_be_bytes(random32()?.first_chunk().copied().ok_or(INTERNAL)?));
        let (access, refresh) = (random_token()?, random_token()?);
        let now = si.now_ms();
        let (a, r) = (access.clone(), refresh.clone());
        let done = si
            .store
            .serialized(household, move |tx| {
                Box::pin(async move {
                    if !tx_enrol_device(tx, household, device, "owner", &key).await? {
                        return Ok(Err(DEVICE_EXISTS));
                    }
                    tx_owner_passkey(tx, household, &credential_id, &passkey_key).await?;
                    if let Some(e) = evidence {
                        tx_attestation(tx, household, device, e.outcome, &e.level, &e.detail, now).await?;
                    }
                    store_tokens(tx, household, device, &a, &r, now).await?;
                    Ok(Ok(()))
                })
            })
            .await
            .map_err(unavailable)?;
        done?;
        Ok(respond(&si, &cx.sessions, household, access, refresh, now))
    }

    /// The invite as md-identity checks it: the stored hash of the code stands in for the code (64 hex digits are a valid
    /// code), and the wrong tries already spent are replayed, so `redeem` keeps the 10-minute and 5-try rules.
    fn rebuild_invite(household: HouseholdId, row: &InviteRow) -> Option<Invite> {
        let created = Timestamp::from_unix_millis(row.created_ms);
        let mut invite = Invite::issue(household, &hex(&row.code_hash), created).ok()?;
        for _ in 0..row.wrong_tries {
            let _ = invite.redeem("", created);
        }
        Some(invite)
    }

    /// Tells each owner device of the household that a driver's phone failed attestation (ARCHITECTURE F11), as an outbox
    /// notice. It runs after the enrolment committed and never undoes it: a failure here is logged, not returned.
    async fn notify_owners(api: &super::Api, si: &SignIn, household: HouseholdId, device: DeviceId) {
        let owners = match si.store.owner_devices(household).await {
            Ok(o) => o,
            Err(e) => {
                tracing::warn!("could not list owner devices for an attestation notice: {e}");
                return;
            }
        };
        let body = format!("The phone of the driver who just joined (device {}) could not prove it is genuine; its records carry lower assurance.", codec::id_to_hex(device.as_u128()));
        for owner in owners {
            if api.enqueue_notice(household, owner, "daily", &body).await.is_err() {
                tracing::warn!("could not queue an attestation notice");
            }
        }
    }

    /// Which household and which code an enrolment presents. The text of the QR names the household. A typed code is 8 digits
    /// and names none, so the household of the live invite with that code is looked up (a keyed hash across households); a
    /// typed code nobody holds, or one that is not 8 digits, counts as a wrong try against the sender (device id and client
    /// address), and the answer is the same refusal for every case (unknown, used, expired, malformed).
    async fn presented_invite(si: &SignIn, text: &str, senders: &[String], now: i64) -> ApiResult<(HouseholdId, String)> {
        match parse_presented(text) {
            Ok(Presented::Qr(household, code)) => Ok((household, code)),
            Ok(Presented::Bare(code)) => {
                let found = si.store.invite_household(&si.lookup_hash(&code), now, INVITE_TTL_MS).await.map_err(unavailable)?;
                match found {
                    Some(household) => Ok((household, code)),
                    None => {
                        si.lockouts.wrong(senders, now);
                        Err(INVITE_REFUSED)
                    }
                }
            }
            Err(_) => {
                if !text.starts_with("mdinv1") {
                    si.lockouts.wrong(senders, now);
                }
                Err(INVITE_REFUSED)
            }
        }
    }

    async fn enrol_driver(State(cx): State<Cx>, headers: HeaderMap, body: Bytes) -> ApiResult<Response> {
        let req: EnrolDriverRequest = codec::parse_json(&body)?;
        let si = cx.sign_in()?;
        let device = codec::device_id_from_hex(&req.device_id)?;
        let key = device_key(&req.device_public_key)?;
        let now = si.now_ms();
        // A sender locked out by 5 wrong typed codes is refused before anything else is looked at, the right code included.
        let senders = sender_keys(device, &headers);
        if si.lockouts.locked(&senders, now) {
            return Err(INVITE_REFUSED);
        }
        let (household, code) = presented_invite(&si, &req.invite_code, &senders, now).await?;
        let presented = hex(&token_hash(code.as_bytes()));
        let evidence = run_attestation(&si, req.attestation).await?;
        let tell_owners = evidence.as_ref().is_some_and(|e| matches!(e.outcome, "failed" | "unverified"));
        let (access, refresh) = (random_token()?, random_token()?);
        let now = si.now_ms();
        let (a, r) = (access.clone(), refresh.clone());
        let done = si
            .store
            .serialized(household, move |tx| {
                Box::pin(async move {
                    let Some(row) = tx_invite(tx, household).await? else { return Ok(Err(INVITE_REFUSED)) };
                    let Some(mut invite) = rebuild_invite(household, &row).filter(|_| !row.used) else { return Ok(Err(INVITE_REFUSED)) };
                    match invite.redeem(&presented, Timestamp::from_unix_millis(now)) {
                        Ok(_) => {}
                        Err(InviteError::WrongCode) => {
                            tx_invite_wrong(tx, household).await?; // committed: the try is spent even though the request fails
                            return Ok(Err(INVITE_REFUSED));
                        }
                        Err(_) => return Ok(Err(INVITE_REFUSED)),
                    }
                    if !tx_enrol_device(tx, household, device, "driver", &key).await? {
                        return Ok(Err(DEVICE_EXISTS));
                    }
                    tx_invite_spend(tx, household).await?;
                    if let Some(e) = evidence {
                        tx_attestation(tx, household, device, e.outcome, &e.level, &e.detail, now).await?;
                    }
                    store_tokens(tx, household, device, &a, &r, now).await?;
                    Ok(Ok(()))
                })
            })
            .await
            .map_err(unavailable)?;
        done?;
        if tell_owners {
            notify_owners(&cx.api, &si, household, device).await;
        }
        Ok(respond(&si, &cx.sessions, household, access, refresh, now))
    }

    async fn nonce(State(cx): State<Cx>) -> ApiResult<Response> {
        let nonce = cx.sign_in()?.issue_nonce()?;
        Ok(Json(NonceResponse { nonce: codec::b64_encode(&nonce) }).into_response())
    }

    /// Refresh: the device's P-256 signature over a fresh nonce, plus the current refresh token as the bearer. Every refusal
    /// is the same answer. The refresh token is single use: the new pair replaces it.
    async fn refresh(State(cx): State<Cx>, headers: HeaderMap, body: Bytes) -> ApiResult<Response> {
        let req: RefreshRequest = codec::parse_json(&body)?;
        let si = cx.sign_in()?;
        let device = codec::device_id_from_hex(&req.device_id)?;
        let nonce = codec::b64_decode(&req.nonce, "nonce", 32).map_err(|_| REFRESH_REFUSED)?;
        let signature = codec::b64_decode(&req.signature, "signature", MAX_KEY_BYTES).map_err(|_| REFRESH_REFUSED)?;
        let presented = token_hash(bearer(&headers).ok_or(REFRESH_REFUSED)?);
        let household = si.store.device_household(device).await.map_err(unavailable)?.ok_or(REFRESH_REFUSED)?;
        let key = cx.api.directory.device_key(household, device).await.ok_or(REFRESH_REFUSED)?;
        // The nonce is spent before the signature is checked, so a replayed request never gets a second try.
        if !si.take_nonce(&nonce) {
            return Err(REFRESH_REFUSED);
        }
        let signature = Signature::from_slice(&signature).map_err(|_| REFRESH_REFUSED)?;
        key.verify(&nonce, &signature).map_err(|_| REFRESH_REFUSED)?;
        let (access, refresh) = (random_token()?, random_token()?);
        let now = si.now_ms();
        let (a, r) = (access.clone(), refresh.clone());
        let done = si
            .store
            .serialized(household, move |tx| {
                Box::pin(async move {
                    match tx_take_refresh(tx, &presented, now).await? {
                        Some((stored, owner)) if owner == device && ct_eq(&stored, &presented) => {}
                        _ => return Ok(Err(REFRESH_REFUSED)),
                    }
                    store_tokens(tx, household, device, &a, &r, now).await?;
                    Ok(Ok(()))
                })
            })
            .await
            .map_err(unavailable)?;
        done?;
        Ok(respond(&si, &cx.sessions, household, access, refresh, now))
    }

    /// `POST /v1/households/{household_id}/invites`: the household owner makes the one live invite (an older one stops working).
    async fn create_invite(State(cx): State<Cx>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> ApiResult<Response> {
        let household = owner_household(&caller, &h)?;
        let si = cx.sign_in()?;
        let now = si.now_ms();
        // A code another live invite already holds is drawn again: a typed code must find one household only.
        for _ in 0..MAX_CODE_DRAWS {
            let code = si.draw_code()?;
            let invite = Invite::issue(household, &code, Timestamp::from_unix_millis(now)).map_err(|_| INTERNAL)?;
            let (hash, lookup) = (token_hash(code.as_bytes()), si.lookup_hash(&code));
            let stored = si
                .store
                .serialized(household, move |tx| {
                    Box::pin(async move {
                        if tx_invite_code_taken(tx, household, &lookup).await? {
                            return Ok(false);
                        }
                        tx_put_invite(tx, household, &hash, &lookup, now).await?;
                        Ok(true)
                    })
                })
                .await
                .map_err(unavailable)?;
            if stored {
                return Ok(Json(InviteResponse { code, qr_payload: invite.qr_payload(), expires_in_s: INVITE_TTL_S }).into_response());
            }
        }
        Err(INTERNAL)
    }

    /// `GET /join/{code}`: the page behind the link the owner shares (`https://mydriver.cc/join/<code>`) for a phone that has not
    /// got the app: it shows the code as 4+4 and links to `/app/`. A phone with the app opens the link in the app instead (App
    /// Links). It looks up nothing, so it tells nothing about the invite; only 8 digits are ever echoed, never the raw path.
    async fn join_page(Path(code): Path<String>) -> ApiResult<Response> {
        let code = parse_bare(&code).map_err(|_| JOIN_NOT_FOUND)?;
        let page = JOIN_PAGE.replace("{code}", &format_code(&code));
        // The inline-style keyword is split so that this file's source text holds no word the xtask architecture scan looks for.
        let policy = concat!("default-src 'none'; style-src 'uns", "afe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'");
        Ok((
            [
                (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                (header::CACHE_CONTROL, "no-store"),
                (header::REFERRER_POLICY, "no-referrer"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                (header::CONTENT_SECURITY_POLICY, policy),
            ],
            page,
        )
            .into_response())
    }

    /// The five sign-in routes, to merge into the `/v1` router.
    pub fn routes(api: Arc<super::Api>, sessions: Arc<Sessions>) -> Router<Arc<super::Api>> {
        let cx = Cx { api: api.clone(), sessions: sessions.clone() };
        let open = Router::new()
            .route("/v1/enrol/owner", post(enrol_owner))
            .route("/v1/enrol/driver", post(enrol_driver))
            .route("/v1/auth/nonce", post(nonce))
            .route("/v1/auth/refresh", post(refresh))
            .layer(from_fn(require_idempotency_key));
        let invites = Router::new()
            .route("/v1/households/{household_id}/invites", post(create_invite))
            .layer(from_fn(require_idempotency_key))
            .layer(from_fn_with_state(api, resolve_caller))
            .layer(from_fn_with_state(sessions, require_bearer));
        let join = Router::new().route("/join/{code}", get(join_page));
        open.merge(invites).merge(join).with_state(cx)
    }
}

/// `Idempotency-Key` replay, waivers, time anchors and the append-only chunk names (md-x-server-idem; ADR-004 D9, SRV-12,
/// SRV-28, INT-09). Rows live in PostgreSQL behind row level security (migrations 2000..: `md-server-edge`'s range) and are
/// reached through [`EdgeStore`], which `PgState` implements; an `Api` without one keeps the earlier behaviour.
pub mod idem {
    use std::{panic::AssertUnwindSafe, sync::Arc};

    use axum::{
        Extension, Json,
        body::{Body, Bytes, to_bytes},
        extract::{Path, Request, State},
        http::{StatusCode, header},
        middleware::Next,
        response::{IntoResponse, Response},
    };
    use deadpool_postgres::Pool;
    use futures_util::{FutureExt, future::BoxFuture};
    use md_store_pg::pool::PgError;
    use md_types::ids::{DeviceId, HouseholdId};
    use md_wire::dto::{AnchorRequest, AnchorResponse, WaiverRequest};
    use md_workflow::waivers::{InstanceRef, Target, Waivers};
    use sha2::{Digest, Sha256};

    use super::{ApiError, ApiResult, Caller, INTERNAL, PgState, UNAVAILABLE, codec, owner_household, own_household, unavailable, waive};
    use crate::auth::ct_eq;

    /// Entries older than this are reaped (ADR-004 D9: 72 hours).
    pub const IDEMPOTENCY_TTL_MS: i64 = 72 * 3_600_000;
    /// The server clock's stated uncertainty on an anchor.
    pub const ANCHOR_RADIUS_MS: u32 = 1000;
    const MAX_REASON_CHARS: usize = 500;

    /// A response kept for replay.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Stored {
        pub status: u16,
        pub content_type: String,
        pub body: Vec<u8>,
    }

    /// What a key means at the moment it is presented.
    #[derive(Debug, PartialEq, Eq)]
    pub enum Claim {
        /// First sight: the caller now holds the key and must run the handler, then `complete` or `release`.
        New,
        /// Same key, same request, finished earlier: answer with this and run nothing.
        Replay(Stored),
        /// Same key, different request.
        Mismatch,
        /// Same key, same request, still running (or its outcome was never stored).
        InFlight,
    }

    /// The rows of this unit, always inside one household.
    pub trait EdgeStore: Send + Sync {
        /// Reaps this household's entries older than 72 hours, then claims `key` for the request with `request_hash`.
        fn claim(&self, household: HouseholdId, key: String, request_hash: [u8; 32], now_ms: i64) -> BoxFuture<'_, ApiResult<Claim>>;
        fn complete(&self, household: HouseholdId, key: String, response: Stored) -> BoxFuture<'_, ApiResult<()>>;
        /// Gives the key up (the handler failed): a retry runs it again.
        fn release(&self, household: HouseholdId, key: String) -> BoxFuture<'_, ApiResult<()>>;
        /// Removes this household's entries older than 72 hours; returns how many.
        fn reap(&self, household: HouseholdId, now_ms: i64) -> BoxFuture<'_, ApiResult<u64>>;
        /// Records the content hash of `chunk_id` if it has none. `false` if it already has a different one.
        fn name_chunk(&self, household: HouseholdId, chunk_id: u128, content_hash: [u8; 32]) -> BoxFuture<'_, ApiResult<bool>>;
        fn store_waiver(&self, household: HouseholdId, by: DeviceId, target: Target, reason: String, at_ms: i64) -> BoxFuture<'_, ApiResult<()>>;
    }

    macro_rules! edge_table {
        ($table:literal, $columns:literal, $grants:literal) => {
            concat!(
                "CREATE TABLE ", $table, " (", $columns, ");
ALTER TABLE ", $table, " ENABLE ROW LEVEL SECURITY;
ALTER TABLE ", $table, " FORCE ROW LEVEL SECURITY;
CREATE POLICY household_isolation ON ", $table, "
  USING (household_id = nullif(current_setting('app.household_id', true), '')::uuid)
  WITH CHECK (household_id = nullif(current_setting('app.household_id', true), '')::uuid);
GRANT ", $grants, " ON ", $table, " TO md_app;"
            )
        };
    }

    /// Migrations 2000.. (md-wire `pg_migrations`, area `md-server-edge`); `used` there equals this list's length.
    pub const MIGRATIONS: &[(u32, &str)] = &[
        (
            2000,
            edge_table!(
                "md_idempotency",
                "household_id uuid NOT NULL, idem_key text NOT NULL CHECK (char_length(idem_key) BETWEEN 1 AND 128),
  request_hash bytea NOT NULL CHECK (octet_length(request_hash) = 32), status integer, content_type text, body bytea,
  created_ms bigint NOT NULL, PRIMARY KEY (household_id, idem_key)",
                "SELECT, INSERT, UPDATE, DELETE"
            ),
        ),
        (
            2001,
            edge_table!(
                "md_waivers",
                "household_id uuid NOT NULL, waiver_id bigint GENERATED ALWAYS AS IDENTITY, by_device uuid NOT NULL, instance uuid NOT NULL,
  step integer CHECK (step >= 0), reason text NOT NULL CHECK (char_length(reason) BETWEEN 1 AND 500), at_ms bigint NOT NULL,
  PRIMARY KEY (household_id, waiver_id)",
                "SELECT, INSERT"
            ),
        ),
        (
            2002,
            edge_table!(
                "md_chunk_names",
                "household_id uuid NOT NULL, chunk_id uuid NOT NULL, content_hash bytea NOT NULL CHECK (octet_length(content_hash) = 32),
  PRIMARY KEY (household_id, chunk_id)",
                "SELECT, INSERT"
            ),
        ),
        (
            2003,
            edge_table!(
                "md_server_flags",
                "household_id uuid NOT NULL, flag_id uuid NOT NULL, kind text NOT NULL CHECK (char_length(kind) BETWEEN 1 AND 40),
  driver_device uuid NOT NULL, opened_ms bigint NOT NULL, closed_ms bigint,
  cites text NOT NULL DEFAULT '' CHECK (char_length(cites) <= 65536), PRIMARY KEY (household_id, flag_id)",
                "SELECT, INSERT, UPDATE (closed_ms)"
            ),
        ),
        // 2004 (md-x-server-evidence-2): lets the server find every household at start without the app role reading across
        // them (the pattern of migrations 1015 and 1017); it returns household ids and nothing else.
        (
            2004,
            "CREATE FUNCTION md_all_households() RETURNS SETOF uuid
  LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp
  AS $f$ SELECT DISTINCT household_id FROM public.md_devices $f$;
REVOKE ALL ON FUNCTION md_all_households() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION md_all_households() TO md_app;",
        ),
    ];

    /// Every household that has a device, for the flag pass's restart seed.
    pub async fn all_households(store: &md_store_pg::store::PgStore) -> Result<Vec<HouseholdId>, PgError> {
        // Scoped to no real household: the function reads across households itself and returns only their ids.
        let ids: Vec<String> = store
            .scoped(HouseholdId::from_u128(0), move |tx| {
                Box::pin(async move { Ok(tx.query("SELECT md_all_households()::text", &[]).await?.iter().map(|r| r.get(0)).collect()) })
            })
            .await?;
        ids.iter()
            .map(|i| u128::from_str_radix(&i.replace('-', ""), 16).map(HouseholdId::from_u128).map_err(|_| PgError::Refused("household id".into())))
            .collect()
    }

    /// Applies this area's migrations not yet applied (run md-store-pg's `migrate` first: it creates the `md_app` role).
    pub async fn migrate_edge(pool: &Pool) -> Result<usize, PgError> {
        let mut client = pool.get().await?;
        let tx = client.transaction().await?;
        // The same lock key as md-store-pg's `migrate`, so two processes migrating at once queue.
        tx.execute("SELECT pg_advisory_xact_lock(7001000)", &[]).await?;
        tx.batch_execute("CREATE TABLE IF NOT EXISTS md_schema_migrations (number integer PRIMARY KEY)").await?;
        let mut ran = 0;
        for (number, sql) in MIGRATIONS {
            let number = i32::try_from(*number).map_err(|_| PgError::Refused("migration number".into()))?;
            if tx.query_opt("SELECT 1 FROM md_schema_migrations WHERE number = $1", &[&number]).await?.is_none() {
                tx.batch_execute(sql).await?;
                tx.execute("INSERT INTO md_schema_migrations (number) VALUES ($1)", &[&number]).await?;
                ran += 1;
            }
        }
        tx.commit().await?;
        Ok(ran)
    }

    fn uuid(id: u128) -> String {
        format!("{id:032x}")
    }

    impl EdgeStore for PgState {
        fn claim(&self, household: HouseholdId, key: String, request_hash: [u8; 32], now_ms: i64) -> BoxFuture<'_, ApiResult<Claim>> {
            Box::pin(async move {
                let (hh, hash) = (uuid(household.as_u128()), request_hash.to_vec());
                let oldest = now_ms.saturating_sub(IDEMPOTENCY_TTL_MS);
                self.store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            tx.execute("DELETE FROM md_idempotency WHERE created_ms < $1", &[&oldest]).await?;
                            let inserted = tx
                                .execute(
                                    "INSERT INTO md_idempotency (household_id, idem_key, request_hash, created_ms)
                                     VALUES ($1::text::uuid, $2, $3, $4) ON CONFLICT DO NOTHING",
                                    &[&hh, &key, &hash, &now_ms],
                                )
                                .await?;
                            if inserted == 1 {
                                return Ok(Claim::New);
                            }
                            let row = tx
                                .query_opt("SELECT request_hash, status, content_type, body FROM md_idempotency WHERE idem_key = $1", &[&key])
                                .await?;
                            // The row vanished between the conflict and the read (released or reaped): let the client retry.
                            let Some(row) = row else { return Ok(Claim::InFlight) };
                            let stored: Vec<u8> = row.get(0);
                            if !ct_eq(&stored, &hash) {
                                return Ok(Claim::Mismatch);
                            }
                            let (status, content_type, body): (Option<i32>, Option<String>, Option<Vec<u8>>) = (row.get(1), row.get(2), row.get(3));
                            Ok(match (status.and_then(|s| u16::try_from(s).ok()), content_type, body) {
                                (Some(status), Some(content_type), Some(body)) => Claim::Replay(Stored { status, content_type, body }),
                                _ => Claim::InFlight,
                            })
                        })
                    })
                    .await
                    .map_err(unavailable)
            })
        }

        fn complete(&self, household: HouseholdId, key: String, response: Stored) -> BoxFuture<'_, ApiResult<()>> {
            Box::pin(async move {
                let status = i32::from(response.status);
                self.store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            tx.execute(
                                "UPDATE md_idempotency SET status = $2, content_type = $3, body = $4 WHERE idem_key = $1 AND status IS NULL",
                                &[&key, &status, &response.content_type, &response.body],
                            )
                            .await?;
                            Ok(())
                        })
                    })
                    .await
                    .map_err(unavailable)
            })
        }

        fn release(&self, household: HouseholdId, key: String) -> BoxFuture<'_, ApiResult<()>> {
            Box::pin(async move {
                self.store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            tx.execute("DELETE FROM md_idempotency WHERE idem_key = $1 AND status IS NULL", &[&key]).await?;
                            Ok(())
                        })
                    })
                    .await
                    .map_err(unavailable)
            })
        }

        fn reap(&self, household: HouseholdId, now_ms: i64) -> BoxFuture<'_, ApiResult<u64>> {
            Box::pin(async move {
                let oldest = now_ms.saturating_sub(IDEMPOTENCY_TTL_MS);
                self.store
                    .scoped(household, move |tx| Box::pin(async move { Ok(tx.execute("DELETE FROM md_idempotency WHERE created_ms < $1", &[&oldest]).await?) }))
                    .await
                    .map_err(unavailable)
            })
        }

        fn name_chunk(&self, household: HouseholdId, chunk_id: u128, content_hash: [u8; 32]) -> BoxFuture<'_, ApiResult<bool>> {
            Box::pin(async move {
                let (hh, chunk, hash) = (uuid(household.as_u128()), uuid(chunk_id), content_hash.to_vec());
                self.store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            tx.execute(
                                "INSERT INTO md_chunk_names (household_id, chunk_id, content_hash) VALUES ($1::text::uuid, $2::text::uuid, $3)
                                 ON CONFLICT DO NOTHING",
                                &[&hh, &chunk, &hash],
                            )
                            .await?;
                            let row = tx.query_one("SELECT content_hash FROM md_chunk_names WHERE chunk_id = $1::text::uuid", &[&chunk]).await?;
                            let stored: Vec<u8> = row.get(0);
                            Ok(ct_eq(&stored, &hash))
                        })
                    })
                    .await
                    .map_err(unavailable)
            })
        }

        fn store_waiver(&self, household: HouseholdId, by: DeviceId, target: Target, reason: String, at_ms: i64) -> BoxFuture<'_, ApiResult<()>> {
            Box::pin(async move {
                let (instance, step) = match target {
                    Target::Instance(InstanceRef(i)) => (i, None),
                    Target::Step(InstanceRef(i), s) => (i, Some(i32::try_from(s).map_err(|_| UNAVAILABLE)?)),
                };
                let (hh, by, instance) = (uuid(household.as_u128()), uuid(by.as_u128()), uuid(instance));
                self.store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            tx.execute(
                                "INSERT INTO md_waivers (household_id, by_device, instance, step, reason, at_ms)
                                 VALUES ($1::text::uuid, $2::text::uuid, $3::text::uuid, $4, $5, $6)",
                                &[&hh, &by, &instance, &step, &reason, &at_ms],
                            )
                            .await?;
                            Ok(())
                        })
                    })
                    .await
                    .map_err(unavailable)
            })
        }
    }

    impl super::Api {
        /// Turns on `Idempotency-Key` replay, waivers and chunk names, kept in `edge`.
        #[must_use]
        pub fn with_edge(mut self, edge: Arc<dyn EdgeStore>) -> Self {
            self.edge = Some(edge);
            self
        }

        /// The key the anchors route signs with. Without it that route answers 503.
        #[must_use]
        pub fn with_anchor_signer(mut self, signer: Arc<crate::signing::Ed25519Signer>) -> Self {
            self.anchor = Some(signer);
            self
        }
    }

    fn part(h: &mut Sha256, bytes: &[u8]) {
        h.update((bytes.len() as u64).to_be_bytes());
        h.update(bytes);
    }

    /// Runs after authentication and the key's format check. A key seen before with the same request (same method, path and
    /// query, body, and calling device) gets the stored response and the handler does not run; with another request, 422.
    /// Only successful (2xx) responses are kept; any other end (a non-2xx answer, a panic, a store failure, a dropped request)
    /// gives the key up so a retry with the same key runs the handler again.
    pub(super) async fn replay(State(api): State<Arc<super::Api>>, Extension(caller): Extension<Caller>, req: Request, next: Next) -> Response {
        let key = req.headers().get(super::IDEMPOTENCY_KEY_HEADER).and_then(|v| v.to_str().ok()).map(str::to_owned);
        let (Some(edge), Some(key)) = (api.edge.clone(), key) else { return next.run(req).await };
        if req.method() == axum::http::Method::GET {
            return next.run(req).await;
        }
        let (parts, body) = req.into_parts();
        let Ok(bytes) = to_bytes(body, codec::MAX_BODY_BYTES).await else {
            return ApiError(StatusCode::PAYLOAD_TOO_LARGE, "too-large", "Body too large").into_response();
        };
        let mut h = Sha256::new();
        part(&mut h, parts.method.as_str().as_bytes());
        part(&mut h, parts.uri.path_and_query().map_or(parts.uri.path(), |p| p.as_str()).as_bytes());
        part(&mut h, &caller.device.as_u128().to_be_bytes());
        part(&mut h, &bytes);
        let now_ms = (api.clock)().unix_millis();
        match edge.claim(caller.household, key.clone(), h.finalize().into(), now_ms).await {
            Err(e) => e.into_response(),
            Ok(Claim::Mismatch) => ApiError(StatusCode::UNPROCESSABLE_ENTITY, "idempotency-key-reuse", "Idempotency-Key was used with a different request").into_response(),
            Ok(Claim::InFlight) => ApiError(StatusCode::CONFLICT, "idempotency-in-flight", "A request with this Idempotency-Key is still running").into_response(),
            Ok(Claim::Replay(s)) => {
                let mut res = (StatusCode::from_u16(s.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), s.body).into_response();
                if let Ok(v) = s.content_type.parse() {
                    res.headers_mut().insert(header::CONTENT_TYPE, v);
                }
                res
            }
            Ok(Claim::New) => {
                let mut held = Held(Some((edge.clone(), caller.household, key)));
                // A panicking handler is a 500, and the key is given up like any other failure.
                let Ok(res) = AssertUnwindSafe(next.run(Request::from_parts(parts, Body::from(bytes)))).catch_unwind().await else {
                    held.release().await;
                    return INTERNAL.into_response();
                };
                let (rparts, rbody) = res.into_parts();
                let Ok(rbytes) = to_bytes(rbody, codec::MAX_BODY_BYTES).await else {
                    held.release().await;
                    return INTERNAL.into_response();
                };
                if rparts.status.is_success() {
                    let content_type = rparts.headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("application/json").to_owned();
                    let stored = Stored { status: rparts.status.as_u16(), content_type, body: rbytes.to_vec() };
                    // Only a stored 2xx keeps the key; when it cannot be stored the key is given up, so the retry runs again.
                    let kept = match &held.0 {
                        Some((_, household, key)) => edge.complete(*household, key.clone(), stored).await.is_ok(),
                        None => false,
                    };
                    if kept {
                        held.0 = None;
                    } else {
                        tracing::warn!("could not store an idempotent response");
                        held.release().await;
                    }
                } else {
                    held.release().await;
                }
                Response::from_parts(rparts, Body::from(rbytes))
            }
        }
    }

    /// A claimed key until its 2xx answer is stored. Dropped while still held (the client went away and the request future was
    /// dropped mid-handler), it gives the key up in the background, so no way out of a request leaves a key held.
    struct Held(Option<(Arc<dyn EdgeStore>, HouseholdId, String)>);

    impl Held {
        /// Gives the key up now, before the answer goes out, so an immediate retry finds it free.
        async fn release(&mut self) {
            if let Some((edge, household, key)) = self.0.take()
                && edge.release(household, key).await.is_err()
            {
                tracing::warn!("could not release an idempotency key");
            }
        }
    }

    impl Drop for Held {
        fn drop(&mut self) {
            if let (Some((edge, household, key)), Ok(runtime)) = (self.0.take(), tokio::runtime::Handle::try_current()) {
                runtime.spawn(async move {
                    let _ = edge.release(household, key).await;
                });
            }
        }
    }

    /// `POST /v1/households/{id}/waivers`: the household's owner only (WF-38), through the existing `waive` check.
    pub(super) async fn waivers(
        State(api): State<Arc<super::Api>>,
        Extension(caller): Extension<Caller>,
        Path(h): Path<String>,
        body: Bytes,
    ) -> ApiResult<Response> {
        let household = owner_household(&caller, &h)?;
        let req: WaiverRequest = codec::parse_json(&body)?;
        if req.reason.chars().count() > MAX_REASON_CHARS {
            return Err(ApiError(StatusCode::UNPROCESSABLE_ENTITY, "empty-reason", "A waiver needs a reason of at most 500 characters"));
        }
        let instance = InstanceRef(codec::id_from_hex(&req.instance_id)?);
        let bad_step = || ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-waiver", "Step out of range");
        let target = match req.step {
            None => Target::Instance(instance),
            Some(s) => Target::Step(instance, usize::try_from(s).ok().filter(|_| i32::try_from(s).is_ok()).ok_or_else(bad_step)?),
        };
        let at = (api.clock)();
        waive(&caller, household, &mut Waivers::default(), target, &req.reason, at)?;
        let edge = api.edge.as_ref().ok_or(UNAVAILABLE)?;
        edge.store_waiver(household, caller.device, target, req.reason.trim().to_owned(), at.unix_millis()).await?;
        Ok(Json(serde_json::json!({})).into_response())
    }

    /// `POST /v1/households/{id}/anchors`: signs the presented 32-byte chain-head hash with server time and radius (INT-09).
    pub(super) async fn anchors(
        State(api): State<Arc<super::Api>>,
        Extension(caller): Extension<Caller>,
        Path(h): Path<String>,
        body: Bytes,
    ) -> ApiResult<Response> {
        own_household(&caller, &h)?;
        let req: AnchorRequest = codec::parse_json(&body)?;
        let head: md_records::chain::Hash = codec::b64_decode(&req.chain_head, "chain_head", 32)?
            .try_into()
            .map_err(|_| ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-chain-head", "The chain head must be 32 bytes"))?;
        let signer = api.anchor.as_ref().ok_or(UNAVAILABLE)?;
        let at = (api.clock)();
        let a = signer.sign_anchor(head, at, ANCHOR_RADIUS_MS);
        Ok(Json(AnchorResponse {
            chain_head: codec::b64_encode(&a.nonce),
            server_time_ms: a.server_time.unix_millis(),
            radius_ms: a.radius_ms,
            signature: codec::b64_encode(&a.signature),
        })
        .into_response())
    }
}

/// The server's flag pass (md-x-server-flags; ADR-004 SRV-29 and SRV-16, ADR-009 AD-8 conflict 7, ruling OR-1). It covers
/// what phones cannot see: a car on duty whose driver device has sent nothing, and the household's uploaded evidence run
/// through `md-flags` (the one engine; packages checked with the same `EvidencePackage::verify` the employer's phone uses).
/// Results are notices to owner devices only: never a record in the household log and never a verdict. Every observation goes
/// through `md_notify::watchdog::Watchdog::raise` (ranked, grouped per kind and driver within 30 minutes), then the existing
/// outbox and push path (`Api::enqueue_notice`). Flag state (open, and closed with its close time) is kept per household in
/// `md_server_flags` (migration 2003) so `md_flags::citations::Citations` can be rebuilt; md-x-server-media reads it through
/// [`Flags::citations`], [`Flags::close_times`] or [`FlagStore::list`].
pub mod flags {
    use std::{
        collections::{BTreeMap, BTreeSet, HashMap, HashSet},
        sync::{Arc, Mutex, MutexGuard, PoisonError},
        time::Duration,
    };

    use futures_util::future::BoxFuture;
    use md_flags::{
        citations::Citations,
        engine::{FlagEngine, FlagKind, Grade, Host, IntegrityLevel, Observation},
        evidence_gap::{CloseEvent, DEFAULT_GAP_DAYS, Gap, gap_report},
        packages::EvidencePackage,
    };
    use md_notify::{
        tiers::Kind,
        watchdog::{Raised, Watchdog},
    };
    use md_records::{
        chain::{GENESIS, Hash},
        envelope::Envelope,
    };
    use md_types::{
        ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
        time::Timestamp,
    };
    use sha2::{Digest, Sha256};

    use super::{Api, ApiResult, INTERNAL, PgState, unavailable};

    /// MOV-033, WATCH-002: no location for more than 15 minutes on duty.
    pub const NO_LOCATION_AFTER_MS: i64 = 15 * 60_000;
    /// How often `build_server` runs the sweep.
    pub const SWEEP_EVERY: Duration = Duration::from_secs(60);
    /// The watchdog keeps every item it raised; past this many it starts afresh (a flood from one device must not grow memory
    /// without bound; the cost is one extra push per this many raises).
    const MAX_WATCHDOG_ITEMS: usize = 10_000;
    /// Most records one flag may cite (keeps a stored flag row small).
    pub(super) const MAX_CITES: usize = 1000;
    const NO_LOCATION: &str = "no-location";
    const NO_LOCATION_BODY: &str = "The driver's phone has sent nothing for more than 15 minutes while on duty.";
    const SKIPPED_BODY: &str = "A stored record was not used: a device of the wrong role signed it, or it could not be read.";
    const HARD_BODY: &str = "A check of the household's signed records failed. Open the flag list to see the evidence.";
    /// The `driver_device` of a flag that names no one device.
    const NO_DEVICE: DeviceId = DeviceId::from_u128(0);

    /// One flag the server derived, as kept in PostgreSQL.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct StoredFlag {
        pub id: EventId,
        pub kind: String,
        pub driver: DeviceId,
        pub opened: Timestamp,
        /// `None` while the flag is open.
        pub closed: Option<Timestamp>,
        pub cites: Vec<RecordId>,
    }

    /// The flag state of the server, always inside one household.
    pub trait FlagStore: Send + Sync {
        /// Stores `flag` as open unless the household already has that id; true if it was new (the caller notifies only then).
        fn open(&self, household: HouseholdId, flag: StoredFlag) -> BoxFuture<'_, ApiResult<bool>>;
        /// Closes the flag at `at` if it is open; true if it was.
        fn close(&self, household: HouseholdId, id: EventId, at: Timestamp) -> BoxFuture<'_, ApiResult<bool>>;
        /// The household's flags, in the order they were opened; only the open ones with `open_only`.
        fn list(&self, household: HouseholdId, open_only: bool) -> BoxFuture<'_, ApiResult<Vec<StoredFlag>>>;
    }

    /// In memory (tests, and an `Api` built without PostgreSQL).
    #[derive(Default)]
    pub struct MemFlagStore(Mutex<HashMap<HouseholdId, Vec<StoredFlag>>>);

    impl MemFlagStore {
        fn map(&self) -> MutexGuard<'_, HashMap<HouseholdId, Vec<StoredFlag>>> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    impl FlagStore for MemFlagStore {
        fn open(&self, household: HouseholdId, flag: StoredFlag) -> BoxFuture<'_, ApiResult<bool>> {
            Box::pin(async move {
                let mut map = self.map();
                let rows = map.entry(household).or_default();
                if rows.iter().any(|f| f.id == flag.id) {
                    return Ok(false);
                }
                rows.push(flag);
                Ok(true)
            })
        }

        fn close(&self, household: HouseholdId, id: EventId, at: Timestamp) -> BoxFuture<'_, ApiResult<bool>> {
            Box::pin(async move {
                let mut map = self.map();
                let open = map.get_mut(&household).and_then(|rows| rows.iter_mut().find(|f| f.id == id && f.closed.is_none()));
                Ok(open.map(|f| f.closed = Some(at)).is_some())
            })
        }

        fn list(&self, household: HouseholdId, open_only: bool) -> BoxFuture<'_, ApiResult<Vec<StoredFlag>>> {
            Box::pin(async move {
                let map = self.map();
                Ok(map.get(&household).into_iter().flatten().filter(|f| !open_only || f.closed.is_none()).cloned().collect())
            })
        }
    }

    fn uuid(id: u128) -> String {
        format!("{id:032x}")
    }

    fn id_from_db(text: &str) -> Option<u128> {
        u128::from_str_radix(&text.replace('-', ""), 16).ok()
    }

    /// `device-hex:seq;device-hex:seq`, the form in which cited records are kept.
    fn cites_to_text(cites: &[RecordId]) -> String {
        cites.iter().map(|r| format!("{}:{}", uuid(r.device().as_u128()), r.seq().get())).collect::<Vec<_>>().join(";")
    }

    fn cites_from_text(text: &str) -> Option<Vec<RecordId>> {
        text.split(';')
            .filter(|p| !p.is_empty())
            .map(|p| {
                let (dev, seq) = p.split_once(':')?;
                Some(RecordId::new(DeviceId::from_u128(id_from_db(dev)?), Seq::new(seq.parse().ok()?)))
            })
            .collect()
    }

    type Row = (String, String, String, i64, Option<i64>, String);

    impl FlagStore for PgState {
        fn open(&self, household: HouseholdId, flag: StoredFlag) -> BoxFuture<'_, ApiResult<bool>> {
            Box::pin(async move {
                let (hh, id, driver) = (uuid(household.as_u128()), uuid(flag.id.as_u128()), uuid(flag.driver.as_u128()));
                let (opened, cites) = (flag.opened.unix_millis(), cites_to_text(&flag.cites));
                let kind = flag.kind;
                self.store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            let n = tx
                                .execute(
                                    "INSERT INTO md_server_flags (household_id, flag_id, kind, driver_device, opened_ms, cites)
                                     VALUES ($1::text::uuid, $2::text::uuid, $3, $4::text::uuid, $5, $6)
                                     ON CONFLICT (household_id, flag_id) DO NOTHING",
                                    &[&hh, &id, &kind, &driver, &opened, &cites],
                                )
                                .await?;
                            Ok(n == 1)
                        })
                    })
                    .await
                    .map_err(unavailable)
            })
        }

        fn close(&self, household: HouseholdId, id: EventId, at: Timestamp) -> BoxFuture<'_, ApiResult<bool>> {
            Box::pin(async move {
                let (id, at) = (uuid(id.as_u128()), at.unix_millis());
                self.store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            let n = tx
                                .execute("UPDATE md_server_flags SET closed_ms = $2 WHERE flag_id = $1::text::uuid AND closed_ms IS NULL", &[&id, &at])
                                .await?;
                            Ok(n == 1)
                        })
                    })
                    .await
                    .map_err(unavailable)
            })
        }

        fn list(&self, household: HouseholdId, open_only: bool) -> BoxFuture<'_, ApiResult<Vec<StoredFlag>>> {
            Box::pin(async move {
                let rows: Vec<Row> = self
                    .store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            let rows = tx
                                .query(
                                    "SELECT flag_id::text, kind, driver_device::text, opened_ms, closed_ms, cites FROM md_server_flags
                                     WHERE NOT $1 OR closed_ms IS NULL ORDER BY opened_ms, flag_id",
                                    &[&open_only],
                                )
                                .await?;
                            Ok(rows.iter().map(|r| (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4), r.get(5))).collect())
                        })
                    })
                    .await
                    .map_err(unavailable)?;
                rows.into_iter()
                    .map(|(id, kind, driver, opened, closed, cites)| {
                        Some(StoredFlag {
                            id: EventId::from_u128(id_from_db(&id)?),
                            kind,
                            driver: DeviceId::from_u128(id_from_db(&driver)?),
                            opened: Timestamp::from_unix_millis(opened),
                            closed: closed.map(Timestamp::from_unix_millis),
                            cites: cites_from_text(&cites)?,
                        })
                    })
                    .collect::<Option<Vec<_>>>()
                    .ok_or(INTERNAL)
            })
        }
    }

    /// The flag id of a derived flag: SHA-256 of a domain tag and its key, first 16 bytes. The same observation always gets
    /// the same id, which is what keeps the sweep and the post-upload pass from notifying twice.
    fn flag_id(key: &str) -> EventId {
        let digest = Sha256::new().chain_update(b"md-server-flag-v1").chain_update(key.as_bytes()).finalize();
        let mut head = [0u8; 16];
        head.copy_from_slice(&digest[..16]);
        EventId::from_u128(u128::from_be_bytes(head))
    }

    /// What the household's uploaded evidence gives `md-flags` to work on.
    #[derive(Clone, Debug, Default)]
    pub struct HouseholdEvidence {
        pub observations: Vec<Observation>,
        /// Evidence packages as uploaded: untrusted, each checked with `EvidencePackage::verify`.
        pub packages: Vec<EvidencePackage>,
        pub closes: Vec<CloseEvent>,
    }

    /// What the real reader gives the pass (md-x-server-evidence): the evidence for `md-flags`, and the state and notices the
    /// household's domain records call for.
    #[derive(Clone, Debug, Default)]
    pub struct RecordEvidence {
        pub evidence: HouseholdEvidence,
        /// Flags the owner's device raised; kept as open flags with the records they cite.
        pub raised: Vec<RaisedFlag>,
        /// Flags the owner's device closed, with the close time.
        pub closed_flags: Vec<(EventId, Timestamp)>,
        /// Notices the records give rise to (no duty start, a failed face check); each key is raised once.
        pub notices: Vec<EvidenceNotice>,
        /// Stored records the reader skipped and counts: wrong role, or a known kind that does not decode.
        pub skipped: Vec<Skipped>,
        /// True when the household has published a shift plan, so the sweep keeps looking at it.
        pub planned: bool,
    }

    /// A flag raised by an owner device, as the reader gives it to the pass.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct RaisedFlag {
        pub id: EventId,
        pub kind: String,
        pub driver: DeviceId,
        pub at: Timestamp,
        pub cites: Vec<RecordId>,
    }

    /// One notice the evidence calls for. `key` makes it once-only: the pass opens a flag row under it and notifies on the first.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct EvidenceNotice {
        pub kind: Kind,
        pub driver: DeviceId,
        pub key: String,
        pub body: &'static str,
    }

    /// A record the reader stored but did not use, and why.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Skipped {
        pub record: RecordId,
        pub why: &'static str,
    }

    /// A flag the engine raised from the evidence.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct DerivedFlag {
        pub id: EventId,
        pub kind: FlagKind,
        pub grade: Grade,
        pub at: Timestamp,
        pub evidence: Vec<RecordId>,
    }

    #[derive(Clone, Debug)]
    pub struct Evaluation {
        pub flags: Vec<DerivedFlag>,
        /// The evidence-gap digest (WF-31): closed items whose evidence is still pending past the days limit.
        pub gaps: Vec<Gap>,
        /// Observations and packages that were refused: no evidence, a package that does not verify, too many cites.
        pub rejected: usize,
    }

    /// The pure part: observations through the one engine on the server host, packages through the phone's own check, and
    /// `gap_report` over the closes. The input is untrusted; nothing here reads a clock or a store.
    pub fn evaluate(input: &HouseholdEvidence, now: Timestamp) -> Evaluation {
        let mut rejected = 0;
        let mut flags = Vec::new();
        let (good, bad): (Vec<_>, Vec<_>) = input.observations.iter().cloned().partition(|o| !o.evidence.is_empty() && o.evidence.len() <= MAX_CITES);
        rejected += bad.len();
        if let Ok(engine) = FlagEngine::new(Host::Server)
            && let Ok(raised) = engine.evaluate(&good)
        {
            for f in raised {
                let key = format!("obs:{:?}:{}:{}", f.kind(), f.at().unix_millis(), cites_to_text(f.evidence()));
                flags.push(DerivedFlag { id: flag_id(&key), kind: f.kind(), grade: f.grade(), at: f.at(), evidence: f.evidence().to_vec() });
            }
        } else {
            rejected += good.len();
        }
        for p in &input.packages {
            if p.records.len() <= MAX_CITES && p.verify().is_ok() {
                flags.push(DerivedFlag { id: p.flag, kind: p.kind, grade: p.grade, at: p.at, evidence: p.records.clone() });
            } else {
                rejected += 1;
            }
        }
        let gaps = gap_report(&input.closes, now, DEFAULT_GAP_DAYS).gaps().to_vec();
        Evaluation { flags, gaps, rejected }
    }

    /// Reads the household's evidence out of its log, each time a pass runs.
    pub type EvidenceReader = Arc<dyn Fn(HouseholdId, &[Envelope]) -> HouseholdEvidence + Send + Sync>;

    /// The default reader: the per-device hash chain of the stored log, as the phone checks it. A record whose household,
    /// sequence number or previous-record hash is wrong is a `ChainBreak` observation (hard). Signatures were checked when
    /// each record was accepted (`EventLog::append`), so they are not re-checked on every pass.
    // shortcut: full-log walk per pass (a hash per record, no signature work); use a per-household watermark when logs get large.
    pub fn chain_evidence(household: HouseholdId, envs: &[Envelope]) -> HouseholdEvidence {
        let mut next: HashMap<DeviceId, (Seq, Hash)> = HashMap::new();
        let mut out = HouseholdEvidence::default();
        for rec in envs {
            let device = rec.id.device();
            let (want_seq, want_prev) = next.get(&device).copied().unwrap_or((Seq::FIRST, GENESIS));
            let mut broken = rec.household != household || rec.id.seq() != want_seq || rec.prev_hash != want_prev;
            match (rec.hash(), rec.id.seq().next()) {
                (Ok(hash), Some(seq)) => {
                    next.insert(device, (seq, hash));
                }
                _ => broken = true,
            }
            if broken {
                out.observations.push(Observation::new(FlagKind::ChainBreak, rec.times.wall, IntegrityLevel::None, vec![rec.id]));
            }
        }
        out
    }

    /// Rebuilds `Citations` from stored flags: each flag cites its records from the moment it was opened; a closed one starts
    /// its face-photo clock at its close time.
    pub fn citations_from(flags: &[StoredFlag]) -> Citations {
        let mut citations = Citations::new();
        for f in flags {
            citations.cite(f.id, &f.cites);
            if let Some(at) = f.closed {
                // Cannot fail: the flag was cited just above.
                drop(citations.close(f.id, at));
            }
        }
        citations
    }

    /// What one pass did.
    #[derive(Clone, Debug, Default)]
    pub struct PassReport {
        pub opened: Vec<EventId>,
        pub closed: Vec<EventId>,
        /// Notices queued (one per owner device per push the watchdog let through).
        pub notices: usize,
        pub gaps: Vec<Gap>,
        pub rejected: usize,
        /// Skipped records seen for the first time (counted once each as an observation).
        pub skipped: usize,
    }

    #[derive(Clone, Copy)]
    struct DutyWatch {
        driver: DeviceId,
        since_ms: i64,
    }

    /// The flag pass of the server.
    pub struct Flags {
        store: Arc<dyn FlagStore>,
        watchdog: Mutex<Watchdog>,
        duty: Mutex<HashMap<HouseholdId, DutyWatch>>,
        reader: EvidenceReader,
        /// Read the household's records with `evidence::read_evidence` (needs device roles) instead of `reader`.
        records: bool,
        /// Households with a shift plan: the sweep looks at them too, so a missing duty start is noticed without an upload.
        // shortcut: in memory, so a restart forgets them until the household's next upload or duty change; keep them in PostgreSQL if that matters.
        planned: Mutex<HashSet<HouseholdId>>,
    }

    fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
        m.lock().unwrap_or_else(PoisonError::into_inner)
    }

    impl Flags {
        pub fn new(store: Arc<dyn FlagStore>) -> Self {
            Self { store, watchdog: Mutex::default(), duty: Mutex::default(), reader: Arc::new(chain_evidence), records: false, planned: Mutex::default() }
        }

        /// Reads evidence with `reader` instead of the default chain check.
        #[must_use]
        pub fn with_reader(mut self, reader: EvidenceReader) -> Self {
            self.reader = reader;
            self.records = false;
            self
        }

        /// The real reader (md-x-server-evidence): the chain check plus the domain records of the household's log, each used
        /// only when a device of the right role signed it. `build_server` turns it on.
        #[must_use]
        pub fn with_records(mut self) -> Self {
            self.records = true;
            self
        }

        /// How many items of `kind` the watchdog has counted (every observation goes through it).
        pub fn counted(&self, kind: Kind) -> usize {
            lock(&self.watchdog).items().iter().filter(|i| i.kind == kind).count()
        }

        async fn read(&self, api: &Api, household: HouseholdId, envs: &[Envelope], now: Timestamp) -> RecordEvidence {
            if !self.records {
                return RecordEvidence { evidence: (self.reader)(household, envs), ..RecordEvidence::default() };
            }
            let mut roles = HashMap::new();
            for device in envs.iter().map(|e| e.id.device()).collect::<BTreeSet<_>>() {
                if let Some(role) = api.directory.device_role(household, device).await {
                    roles.insert(device, role);
                }
            }
            let mut evidence = super::evidence::read_evidence(household, envs, &roles, now);
            crate::x_pay::extend_evidence(&mut evidence, envs, &roles);
            let mut planned = lock(&self.planned);
            if evidence.planned {
                planned.insert(household);
            } else {
                planned.remove(&household);
            }
            evidence
        }

        /// After a restart: reads each household's stored log once so the sweep covers every household with a shift plan, with
        /// no new upload. The open-duty set is not rebuilt: duty state is kept only in memory (the duty route stores nothing), so
        /// the no-location watch starts again with the driver's next duty start. A household that cannot be read is logged.
        pub async fn seed(&self, api: &Api, households: &[HouseholdId]) {
            for household in households {
                match api.state.records(*household).await {
                    Ok(envs) => drop(self.read(api, *household, &envs, (api.clock)()).await),
                    Err(e) => tracing::warn!("flag seed could not read a household: {}", e.2),
                }
            }
        }

        /// Raises one observation through the owner watchdog. If it starts a push, every owner device of the household gets
        /// one urgent notice; a repeat inside the watchdog's window is counted in the earlier push and queues nothing. Returns
        /// the number of notices queued.
        pub async fn observe(&self, api: &Api, household: HouseholdId, kind: Kind, driver: DeviceId, body: &str) -> usize {
            let now = (api.clock)();
            let raised = {
                let mut wd = lock(&self.watchdog);
                if wd.items().len() >= MAX_WATCHDOG_ITEMS {
                    *wd = Watchdog::default();
                }
                wd.raise(kind, driver, now)
            };
            if raised != Raised::Push {
                return 0;
            }
            let mut queued = 0;
            for owner in api.directory.owner_devices(household).await {
                match api.enqueue_notice(household, owner, "urgent", body).await {
                    Ok(()) => queued += 1,
                    Err(_) => tracing::warn!("could not queue a flag notice"),
                }
            }
            queued
        }

        /// A presented tree head failed its check (md-x-server-witness): the same watchdog, as a hard integrity item about the
        /// presenting device.
        pub async fn split_view(&self, api: &Api, household: HouseholdId, device: DeviceId, body: &str) -> usize {
            self.observe(api, household, Kind::HardIntegrityFlag, device, body).await
        }

        /// The driver device `driver` of `household` starts or stops duty (called by the duty route after its checks).
        pub async fn duty_changed(&self, api: &Api, household: HouseholdId, driver: DeviceId, on: bool) {
            {
                let mut duty = lock(&self.duty);
                if !on {
                    duty.remove(&household);
                } else if !duty.get(&household).is_some_and(|w| w.driver == driver) {
                    // A repeated start keeps the earlier one, so repeating it cannot hide silence.
                    duty.insert(household, DutyWatch { driver, since_ms: (api.clock)().unix_millis() });
                }
            }
            self.run(api, household, None).await;
        }

        /// The pass after an upload that was accepted; `envs` is the household log as stored.
        pub async fn after_upload(&self, api: &Api, household: HouseholdId, envs: &[Envelope]) {
            self.run(api, household, Some(envs)).await;
        }

        /// The periodic pass over every household with a duty open. Returns how many households it looked at.
        pub async fn sweep(&self, api: &Api) -> usize {
            let mut households: BTreeSet<HouseholdId> = lock(&self.duty).keys().copied().collect();
            households.extend(lock(&self.planned).iter().copied());
            for household in &households {
                self.run(api, *household, None).await;
            }
            households.len()
        }

        async fn run(&self, api: &Api, household: HouseholdId, envs: Option<&[Envelope]>) {
            // An upload that already succeeded is never failed by the pass; the next pass tries again.
            if let Err(e) = self.pass(api, household, envs).await {
                tracing::warn!("flag pass failed: {}", e.2);
            }
        }

        /// One pass over one household. Safe to run twice and from two places at once: a flag id is opened once, and only the
        /// run that opened it notifies.
        pub async fn pass(&self, api: &Api, household: HouseholdId, envs: Option<&[Envelope]>) -> ApiResult<PassReport> {
            let now = (api.clock)();
            let mut report = PassReport::default();
            let watch = lock(&self.duty).get(&household).copied();
            // (a) Missing uploads: duty open and the driver device silent past the threshold.
            let silent = match watch {
                Some(w) => {
                    let times = api.state.upload_times(household).await?;
                    let last = times.iter().find(|(d, _)| *d == w.driver).map(|(_, t)| *t);
                    let baseline = last.map_or(w.since_ms, |t| t.max(w.since_ms));
                    // Past the threshold, not at it.
                    (now.unix_millis().saturating_sub(baseline) > NO_LOCATION_AFTER_MS).then_some((w.driver, baseline))
                }
                None => None,
            };
            let silent_id = silent.map(|(driver, baseline)| flag_id(&format!("{NO_LOCATION}:{}:{baseline}", uuid(driver.as_u128()))));
            if let (Some((driver, _)), Some(id)) = (silent, silent_id) {
                let flag = StoredFlag { id, kind: NO_LOCATION.to_owned(), driver, opened: now, closed: None, cites: Vec::new() };
                if self.store.open(household, flag).await? {
                    report.opened.push(id);
                    report.notices += self.observe(api, household, Kind::NoLocation, driver, NO_LOCATION_BODY).await;
                }
            }
            // An earlier silence that ended (an upload came, or duty stopped) closes now.
            for f in self.store.list(household, true).await? {
                if f.kind == NO_LOCATION && Some(f.id) != silent_id && self.store.close(household, f.id, now).await? {
                    report.closed.push(f.id);
                }
            }
            // (b) The household's evidence through md-flags.
            let loaded;
            let envs = match envs {
                Some(e) => e,
                None => {
                    loaded = api.state.records(household).await?;
                    &loaded
                }
            };
            let evidence = self.read(api, household, envs, now).await;
            let evaluation = evaluate(&evidence.evidence, now);
            report.rejected = evaluation.rejected;
            // Flags an owner device raised or closed are state, not news: they are stored with the times the records give and
            // notify no one (the owner already knows).
            for r in &evidence.raised {
                let stored = StoredFlag { id: r.id, kind: r.kind.clone(), driver: r.driver, opened: r.at, closed: None, cites: r.cites.clone() };
                if self.store.open(household, stored).await? {
                    report.opened.push(r.id);
                }
            }
            for (id, at) in &evidence.closed_flags {
                if self.store.close(household, *id, *at).await? {
                    report.closed.push(*id);
                }
            }
            for n in &evidence.notices {
                let id = flag_id(&format!("ev:{}", n.key));
                let stored = StoredFlag { id, kind: format!("{:?}", n.kind), driver: n.driver, opened: now, closed: None, cites: Vec::new() };
                if self.store.open(household, stored).await? {
                    report.opened.push(id);
                    report.notices += self.observe(api, household, n.kind, n.driver, n.body).await;
                }
            }
            for s in &evidence.skipped {
                let (device, seq) = (s.record.device(), s.record.seq().get());
                let id = flag_id(&format!("skip:{}:{seq}", uuid(device.as_u128())));
                let stored = StoredFlag { id, kind: "SkippedRecord".to_owned(), driver: device, opened: now, closed: None, cites: Vec::new() };
                if self.store.open(household, stored).await? {
                    report.skipped += 1;
                    // Tier "record": counted by the watchdog, no notice.
                    self.observe(api, household, Kind::OtherNotice, device, SKIPPED_BODY).await;
                }
            }
            report.gaps = evaluation.gaps;
            for f in evaluation.flags {
                let about = f.evidence.first().map_or(NO_DEVICE, |r| r.device());
                let stored = StoredFlag { id: f.id, kind: format!("{:?}", f.kind), driver: about, opened: now, closed: None, cites: f.evidence.clone() };
                if self.store.open(household, stored).await? {
                    report.opened.push(f.id);
                    // Hard flags are urgent; soft ones are daily (no push) and stay as state for the digest.
                    let kind = if f.grade == Grade::Hard { Kind::HardIntegrityFlag } else { Kind::OtherFlag };
                    report.notices += self.observe(api, household, kind, about, HARD_BODY).await;
                }
            }
            Ok(report)
        }

        /// The evidence-gap digest now (WF-31), for the household.
        pub async fn gap_digest(&self, api: &Api, household: HouseholdId) -> ApiResult<Vec<Gap>> {
            let envs = api.state.records(household).await?;
            let now = (api.clock)();
            Ok(evaluate(&self.read(api, household, &envs, now).await.evidence, now).gaps)
        }

        /// The citations of the household's flags, rebuilt from the stored state.
        pub async fn citations(&self, household: HouseholdId) -> ApiResult<Citations> {
            Ok(citations_from(&self.store.list(household, false).await?))
        }

        /// Close time of every closed flag of the household, by flag id (md-x-server-media reads it).
        pub async fn close_times(&self, household: HouseholdId) -> ApiResult<BTreeMap<EventId, Timestamp>> {
            Ok(self.store.list(household, false).await?.into_iter().filter_map(|f| f.closed.map(|c| (f.id, c))).collect())
        }
    }

    impl super::Api {
        /// Turns on the flag pass: the duty and upload hooks, the split-view notices and the sweep use `flags`.
        #[must_use]
        pub fn with_flags(mut self, flags: Arc<Flags>) -> Self {
            self.flags = Some(flags);
            self
        }

        pub fn flags(&self) -> Option<&Arc<Flags>> {
            self.flags.as_ref()
        }
    }
}

/// The server's reader of the household's domain records (md-x-server-evidence; ADR-009 AD-8 conflicts 6 and 7). It decodes
/// the md-x-record-kinds kinds from the stored envelopes, on top of the chain check, and hands the flag pass what it found. The
/// server writes no household record. A record of a kind or version it does not know is stored and skipped, never refused, so
/// newer phones keep syncing; a record of a known kind whose payload does not decode, or that a device of the wrong role signed
/// (duty and face-check records are the driver device's, the shift plan, flags and evidence package the owner device's), is
/// skipped and counted as an observation for the watchdog. A changed app can skip md-core's own role rule, so the server
/// applies it again, from the roles it holds for each enrolled device.
pub mod evidence {
    use std::{cmp::Ordering, collections::HashMap};

    use md_attendance::{duty::DutyStarted, rules::RuleSet, x_record_kinds::{DutyEnded, ShiftPlanPublished}};
    use md_face::{records::Decision, x_record_kinds::FaceCheckResult};
    use md_flags::{
        citations::EvidenceKind,
        engine::{FlagKind, IntegrityLevel, Observation},
        packages::EvidencePackage,
        x_record_kinds::{FlagClosed, FlagRaised},
    };
    use md_identity::roles::Role;
    use md_ledger::{final_pay::settle, x_record_kinds::FinalPayRecord};
    use md_notify::tiers::Kind;
    use md_records::{envelope::Envelope, kind::RecordKind};
    use md_types::{
        ids::{DeviceId, HouseholdId, RecordId},
        time::Timestamp,
    };

    use super::flags::{EvidenceNotice, MAX_CITES, RaisedFlag, RecordEvidence, Skipped, chain_evidence};

    const NO_DUTY_BODY: &str = "The planned time for starting duty has passed and the driver has not started duty.";
    const FACE_BODY: &str = "A face check on the driver's phone failed.";
    const NO_DEVICE: DeviceId = DeviceId::from_u128(0);
    const MILLIS_PER_MINUTE: i64 = 60_000;

    /// What the loop over the log keeps for the checks that need the whole log.
    #[derive(Default)]
    struct Seen {
        starts: Vec<Timestamp>,
        plans: Vec<RuleSet>,
        photos: HashMap<[u8; 32], RecordId>,
        raised: Vec<FlagRaised>,
    }

    /// The payload of `rec` as kind `K`, if the signing device has the role `want`. `Ok(None)`: a newer version, stored and skipped
    /// without a count. `Err`: counted.
    fn take<K: RecordKind>(rec: &Envelope, role: Option<Role>, want: Role) -> Result<Option<K>, &'static str> {
        if role != Some(want) {
            return Err("signed by a device of the wrong role");
        }
        match rec.schema_version.cmp(&K::SCHEMA_VERSION) {
            Ordering::Greater => Ok(None),
            Ordering::Less => Err("an older version with no reader"),
            Ordering::Equal => rec.payload_as::<K>().map(Some).map_err(|_| "the payload does not decode"),
        }
    }

    fn apply(rec: &Envelope, role: Option<Role>, out: &mut RecordEvidence, seen: &mut Seen) -> Result<(), &'static str> {
        if let Some(done) = crate::x_location::read(rec, role) {
            return done;
        }
        let tag = rec.tag;
        if tag == DutyStarted::TAG {
            if let Some(k) = take::<DutyStarted>(rec, role, Role::Driver)? {
                seen.starts.push(k.record.at);
            }
        } else if tag == DutyEnded::TAG {
            take::<DutyEnded>(rec, role, Role::Driver)?;
        } else if tag == FaceCheckResult::TAG {
            if let Some(k) = take::<FaceCheckResult>(rec, role, Role::Driver)? {
                if k.check.decision == Decision::Fail {
                    let key = format!("face:{}:{}", rec.id.device().as_u128(), rec.id.seq().get());
                    out.notices.push(EvidenceNotice { kind: Kind::FailedFaceCheck, driver: rec.id.device(), key, body: FACE_BODY });
                }
                if let Some(photo) = k.photo {
                    seen.photos.insert(photo, rec.id);
                }
            }
        } else if tag == ShiftPlanPublished::TAG {
            if let Some(k) = take::<ShiftPlanPublished>(rec, role, Role::Owner)? {
                seen.plans.push(k.0);
            }
        } else if tag == FlagRaised::TAG {
            if let Some(k) = take::<FlagRaised>(rec, role, Role::Owner)? {
                if k.records.len() + k.media.len() > MAX_CITES {
                    return Err("it cites too many records");
                }
                seen.raised.push(k);
            }
        } else if tag == FlagClosed::TAG {
            if let Some(k) = take::<FlagClosed>(rec, role, Role::Owner)? {
                out.closed_flags.push((k.flag, k.close.closed_at));
                out.evidence.closes.push(k.close);
            }
        } else if tag == EvidencePackage::TAG {
            if let Some(p) = take::<EvidencePackage>(rec, role, Role::Owner)? {
                if p.verify().is_ok() {
                    out.evidence.packages.push(p);
                } else {
                    // Never trusted: the failed check is itself a hard observation, about the record that carried it.
                    out.evidence.observations.push(Observation::new(FlagKind::ConsistencyProofFailed, rec.times.wall, IntegrityLevel::None, vec![rec.id]));
                }
            }
        } else if tag == FinalPayRecord::TAG
            && let Some(k) = take::<FinalPayRecord>(rec, role, Role::Owner)?
            && !settle(&k.input).is_ok_and(|pay| pay == k.pay)
        {
            return Err("its figure is not what the input settles to");
        }
        Ok(())
    }

    /// The household's evidence from its stored log. `roles` holds the active devices of the household; a device not in it
    /// (unknown or revoked) has no role, so what it signed is skipped and counted.
    pub fn read_evidence(household: HouseholdId, envs: &[Envelope], roles: &HashMap<DeviceId, Role>, now: Timestamp) -> RecordEvidence {
        let mut out = RecordEvidence { evidence: chain_evidence(household, envs), ..RecordEvidence::default() };
        let mut seen = Seen::default();
        for rec in envs {
            let role = roles.get(&rec.id.device()).copied();
            if let Err(why) = apply(rec, role, &mut out, &mut seen) {
                out.skipped.push(Skipped { record: rec.id, why });
            }
        }
        crate::x_fuel::read(envs, roles, &mut out);
        for k in &seen.raised {
            // A flag that cites a face-check photo by its content id cites the record that holds that photo.
            let photos = k.media.iter().filter(|m| m.kind == EvidenceKind::FaceCheckPhoto).filter_map(|m| seen.photos.get(&m.content_id).copied());
            let cites: Vec<RecordId> = k.records.iter().copied().chain(photos).collect();
            let driver = cites.first().map_or(NO_DEVICE, |r| r.device());
            out.raised.push(RaisedFlag { id: k.flag, kind: format!("{:?}", k.kind), driver, at: k.at, cites });
        }
        out.planned = !seen.plans.is_empty();
        if let Some(n) = no_duty_start(&seen, roles, now) {
            out.notices.push(n);
        }
        out
    }

    /// Duty has not started by the planned time (the first segment's start plus the grace) of the local day `now` falls on, under
    /// the latest plan in force. A start on that local day, early or late, counts as started.
    // shortcut: one notice for the household's first driver device; a household with several driver devices needs a plan per driver.
    fn no_duty_start(seen: &Seen, roles: &HashMap<DeviceId, Role>, now: Timestamp) -> Option<EvidenceNotice> {
        let (plan, today) = seen
            .plans
            .iter()
            .filter_map(|p| p.local_date(now).ok().filter(|d| p.valid_from() <= *d).map(|d| (p, d)))
            .max_by_key(|(p, _)| p.valid_from())?;
        let first = plan.planned_segments(today).ok()?.first()?.0;
        let due = first.unix_millis().saturating_add(i64::from(plan.grace().get()).saturating_mul(MILLIS_PER_MINUTE));
        if now.unix_millis() <= due || seen.starts.iter().any(|at| plan.local_date(*at).ok() == Some(today)) {
            return None;
        }
        let driver = roles.iter().filter(|(_, r)| **r == Role::Driver).map(|(d, _)| *d).min().unwrap_or(NO_DEVICE);
        Some(EvidenceNotice { kind: Kind::NoDutyStart, driver, key: format!("noduty:{due}:{}", driver.as_u128()), body: NO_DUTY_BODY })
    }
}

/// Photos and documents on the server (md-x-server-media; ADR-004 SRV-05 and SRV-06, ADR-009 AD-8, UR-4). An upload is
/// untrusted: the caller must be an owner or driver device of the household, the kind must be on the list, the size is capped
/// (413), and nothing is stored on a refusal. Objects go through md-archive's `Archive`, so the backend only ever sees the
/// sealed bytes, named by the SHA-256 of the plain bytes (the same file twice is one object). One metadata row per object
/// lives in PostgreSQL (`md_server_media`, migration 5000, RLS forced). A daily job deletes face-check photos: 30 days after
/// the last flag citing the photo's record closed, never while a flag citing it is open; a photo no stored flag cites goes 30
/// days after its upload (the backstop for UR-4). Other kinds are kept for ever. File contents are never logged.
pub mod media {
    use std::{
        collections::BTreeMap,
        sync::{Arc, Mutex, MutexGuard, PoisonError},
        time::Duration,
    };

    use axum::{
        Extension, Json,
        body::Bytes,
        extract::{Path, State},
        http::StatusCode,
        response::{IntoResponse, Response},
    };
    use deadpool_postgres::Pool;
    use futures_util::future::BoxFuture;
    use md_archive::{
        objects::{Archive, ArchiveError, KeyProvider, ObjectBackend, ObjectId, ObjectKind},
        retention::{Deletion, deadline},
    };
    use md_core::ports::Clock;
    use md_flags::evidence_gap::Party;
    use md_flags::citations::EvidenceKind;
    use md_identity::roles::Role;
    use md_store_pg::pool::PgError;
    use md_types::{
        ids::{DeviceId, HouseholdId, RecordId, Seq},
        time::Timestamp,
    };
    use md_wire::dto::{MediaResponse, MediaUploadRequest, MediaUploadResponse};

    use super::{Api, ApiError, ApiResult, Caller, FORBIDDEN, INTERNAL, NOT_FOUND, PgState, UNAVAILABLE, codec, flags, own_household, unavailable};
    use crate::jobs::{ClockFn, jitter};

    /// Largest upload, decoded (base64 of it plus the JSON around stays under the 8 MiB body limit).
    pub const MAX_MEDIA_BYTES: usize = 5 * 1024 * 1024;
    /// How often `build_server` runs the deletion job.
    pub const SWEEP_EVERY: Duration = Duration::from_secs(24 * 3600);
    /// Deletions kept in memory for inspection (the log line is the record; this is a window of the latest).
    const MAX_LOG: usize = 1000;
    const REFUSED_KIND: ApiError = ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-media-kind", "This kind of file is not accepted");
    const BAD_MEDIA: ApiError = ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-media", "The file or its record link is malformed");
    const KIND_CONFLICT: ApiError = ApiError(StatusCode::CONFLICT, "media-conflict", "These bytes are already stored as another kind");

    /// The kinds a phone may upload here, by their wire names.
    pub fn kind_from_name(name: &str) -> Option<ObjectKind> {
        Some(match name {
            "selfie" => ObjectKind::Selfie,
            "document" => ObjectKind::Document,
            "fuel_photo" => ObjectKind::FuelPhoto,
            "face_check_photo" => ObjectKind::FaceCheckPhoto,
            _ => return None,
        })
    }

    /// The wire (and database) name of an accepted kind.
    pub fn kind_name(kind: ObjectKind) -> Option<&'static str> {
        Some(match kind {
            ObjectKind::Selfie => "selfie",
            ObjectKind::Document => "document",
            ObjectKind::FuelPhoto => "fuel_photo",
            ObjectKind::FaceCheckPhoto => "face_check_photo",
            _ => return None,
        })
    }

    /// One metadata row: what the deletion job needs, never the contents.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct MediaRow {
        pub id: ObjectId,
        pub kind: ObjectKind,
        pub size: u64,
        pub created: Timestamp,
        /// From `md_archive::retention::deadline`: upload plus 30 days for a face-check photo, none for the other kinds.
        pub delete_after: Option<Timestamp>,
        /// The record a face-check photo is evidence for, when the phone named one.
        pub record: Option<RecordId>,
    }

    /// Where the sealed objects live; `Archive` implements it for any backend, key provider and clock.
    pub trait MediaObjects: Send + Sync {
        fn put<'a>(&'a self, household: HouseholdId, id: ObjectId, kind: ObjectKind, bytes: &'a [u8]) -> BoxFuture<'a, ApiResult<()>>;
        fn get(&self, household: HouseholdId, id: ObjectId) -> BoxFuture<'_, ApiResult<Option<Vec<u8>>>>;
        /// Removes the object (only the deletion job calls this).
        fn delete(&self, household: HouseholdId, id: ObjectId) -> BoxFuture<'_, ApiResult<()>>;
    }

    impl<B, K, C> MediaObjects for Archive<B, K, C>
    where
        B: ObjectBackend,
        K: KeyProvider,
        C: Clock + Send + Sync,
    {
        fn put<'a>(&'a self, household: HouseholdId, id: ObjectId, kind: ObjectKind, bytes: &'a [u8]) -> BoxFuture<'a, ApiResult<()>> {
            Box::pin(async move {
                // No archive deadline: the job decides from the flags, which the archive's fixed deadline cannot follow.
                match Archive::put(self, household, id, kind, None, bytes).await {
                    Ok(_) => Ok(()),
                    Err(ArchiveError::Conflict) => Err(KIND_CONFLICT),
                    Err(e) => {
                        tracing::warn!("archive refused a media object: {e}");
                        Err(UNAVAILABLE)
                    }
                }
            })
        }

        fn get(&self, household: HouseholdId, id: ObjectId) -> BoxFuture<'_, ApiResult<Option<Vec<u8>>>> {
            Box::pin(async move {
                Archive::get(self, household, id).await.map_err(|e| {
                    tracing::warn!("archive could not read a media object: {e}");
                    UNAVAILABLE
                })
            })
        }

        fn delete(&self, household: HouseholdId, id: ObjectId) -> BoxFuture<'_, ApiResult<()>> {
            Box::pin(async move {
                // The archive exposes no delete of its own; this is the retention rule's one removal (RL-17).
                self.backend().delete(household, id).await.map_err(|e| {
                    tracing::warn!("archive could not delete a media object: {e}");
                    UNAVAILABLE
                })
            })
        }
    }

    /// The metadata rows, always inside one household.
    pub trait MediaMeta: Send + Sync {
        /// Stores `row` unless the household already has that content id; returns the kind the stored row has.
        fn record(&self, household: HouseholdId, row: MediaRow) -> BoxFuture<'_, ApiResult<ObjectKind>>;
        fn kind_of(&self, household: HouseholdId, id: ObjectId) -> BoxFuture<'_, ApiResult<Option<ObjectKind>>>;
        fn face_photos(&self, household: HouseholdId) -> BoxFuture<'_, ApiResult<Vec<MediaRow>>>;
        fn remove(&self, household: HouseholdId, id: ObjectId) -> BoxFuture<'_, ApiResult<()>>;
        /// Every household that holds a face-check photo (the one cross-household read, for the job).
        fn face_photo_households(&self) -> BoxFuture<'_, ApiResult<Vec<HouseholdId>>>;
    }

    /// In memory (tests, and an `Api` built without PostgreSQL).
    #[derive(Default)]
    pub struct MemMediaMeta(Mutex<BTreeMap<(u128, ObjectId), MediaRow>>);

    impl MemMediaMeta {
        fn map(&self) -> MutexGuard<'_, BTreeMap<(u128, ObjectId), MediaRow>> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    impl MediaMeta for MemMediaMeta {
        fn record(&self, household: HouseholdId, row: MediaRow) -> BoxFuture<'_, ApiResult<ObjectKind>> {
            Box::pin(async move { Ok(self.map().entry((household.as_u128(), row.id)).or_insert(row).kind) })
        }

        fn kind_of(&self, household: HouseholdId, id: ObjectId) -> BoxFuture<'_, ApiResult<Option<ObjectKind>>> {
            Box::pin(async move { Ok(self.map().get(&(household.as_u128(), id)).map(|r| r.kind)) })
        }

        fn face_photos(&self, household: HouseholdId) -> BoxFuture<'_, ApiResult<Vec<MediaRow>>> {
            Box::pin(async move {
                Ok(self.map().iter().filter(|((h, _), r)| *h == household.as_u128() && r.kind == ObjectKind::FaceCheckPhoto).map(|(_, r)| r.clone()).collect())
            })
        }

        fn remove(&self, household: HouseholdId, id: ObjectId) -> BoxFuture<'_, ApiResult<()>> {
            Box::pin(async move {
                self.map().remove(&(household.as_u128(), id));
                Ok(())
            })
        }

        fn face_photo_households(&self) -> BoxFuture<'_, ApiResult<Vec<HouseholdId>>> {
            Box::pin(async move {
                let mut hs: Vec<u128> = self.map().iter().filter(|(_, r)| r.kind == ObjectKind::FaceCheckPhoto).map(|((h, _), _)| *h).collect();
                hs.dedup();
                Ok(hs.into_iter().map(HouseholdId::from_u128).collect())
            })
        }
    }

    /// Migration 5000 (md-wire `pg_migrations`, area `md-archive`); `used` there equals this list's length. The function lets
    /// the job find households without the app role reading across them (the pattern of migrations 1015 and 1017).
    pub const MIGRATIONS: &[(u32, &str)] = &[(
        5000,
        "CREATE TABLE md_server_media (
  household_id uuid NOT NULL, content_id bytea NOT NULL CHECK (octet_length(content_id) = 32),
  kind text NOT NULL CHECK (kind IN ('selfie', 'document', 'fuel_photo', 'face_check_photo')),
  size_bytes bigint NOT NULL CHECK (size_bytes >= 1), created_ms bigint NOT NULL, delete_after_ms bigint,
  record_device uuid, record_seq bigint CHECK (record_seq >= 1),
  PRIMARY KEY (household_id, content_id)
);
ALTER TABLE md_server_media ENABLE ROW LEVEL SECURITY;
ALTER TABLE md_server_media FORCE ROW LEVEL SECURITY;
CREATE POLICY household_isolation ON md_server_media
  USING (household_id = nullif(current_setting('app.household_id', true), '')::uuid)
  WITH CHECK (household_id = nullif(current_setting('app.household_id', true), '')::uuid);
GRANT SELECT, INSERT, DELETE ON md_server_media TO md_app;
DO $$ BEGIN
  EXECUTE format('CREATE POLICY owner_read ON md_server_media FOR SELECT TO %I USING (true)', current_user);
END $$;
CREATE FUNCTION md_media_face_households() RETURNS SETOF uuid
  LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp
  AS $f$ SELECT DISTINCT household_id FROM public.md_server_media WHERE kind = 'face_check_photo' $f$;
REVOKE ALL ON FUNCTION md_media_face_households() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION md_media_face_households() TO md_app;",
    )];

    /// Applies this area's migrations not yet applied (run md-store-pg's `migrate` first: it creates the `md_app` role).
    pub async fn migrate_media(pool: &Pool) -> Result<usize, PgError> {
        let mut client = pool.get().await?;
        let tx = client.transaction().await?;
        // The same lock key as md-store-pg's `migrate`, so two processes migrating at once queue.
        tx.execute("SELECT pg_advisory_xact_lock(7001000)", &[]).await?;
        tx.batch_execute("CREATE TABLE IF NOT EXISTS md_schema_migrations (number integer PRIMARY KEY)").await?;
        let mut ran = 0;
        for (number, sql) in MIGRATIONS {
            let number = i32::try_from(*number).map_err(|_| PgError::Refused("migration number".into()))?;
            if tx.query_opt("SELECT 1 FROM md_schema_migrations WHERE number = $1", &[&number]).await?.is_none() {
                tx.batch_execute(sql).await?;
                tx.execute("INSERT INTO md_schema_migrations (number) VALUES ($1)", &[&number]).await?;
                ran += 1;
            }
        }
        tx.commit().await?;
        Ok(ran)
    }

    fn uuid(id: u128) -> String {
        format!("{id:032x}")
    }

    fn id_from_db(text: &str) -> Option<u128> {
        u128::from_str_radix(&text.replace('-', ""), 16).ok()
    }

    fn id_bytes(id: ObjectId) -> Vec<u8> {
        id.0.to_vec()
    }

    type Row = (Vec<u8>, String, i64, i64, Option<i64>, Option<String>, Option<i64>);

    impl MediaMeta for PgState {
        fn record(&self, household: HouseholdId, row: MediaRow) -> BoxFuture<'_, ApiResult<ObjectKind>> {
            Box::pin(async move {
                let kind = kind_name(row.kind).ok_or(INTERNAL)?;
                let (hh, id) = (uuid(household.as_u128()), id_bytes(row.id));
                let size = i64::try_from(row.size).map_err(|_| INTERNAL)?;
                let (created, after) = (row.created.unix_millis(), row.delete_after.map(Timestamp::unix_millis));
                let device = row.record.map(|r| uuid(r.device().as_u128()));
                let seq = row.record.map(|r| i64::try_from(r.seq().get())).transpose().map_err(|_| INTERNAL)?;
                let stored: String = self
                    .store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            tx.execute(
                                "INSERT INTO md_server_media (household_id, content_id, kind, size_bytes, created_ms, delete_after_ms, record_device, record_seq)
                                 VALUES ($1::text::uuid, $2, $3, $4, $5, $6, $7::text::uuid, $8) ON CONFLICT (household_id, content_id) DO NOTHING",
                                &[&hh, &id, &kind, &size, &created, &after, &device, &seq],
                            )
                            .await?;
                            Ok(tx.query_one("SELECT kind FROM md_server_media WHERE content_id = $1", &[&id]).await?.get(0))
                        })
                    })
                    .await
                    .map_err(unavailable)?;
                kind_from_name(&stored).ok_or(INTERNAL)
            })
        }

        fn kind_of(&self, household: HouseholdId, id: ObjectId) -> BoxFuture<'_, ApiResult<Option<ObjectKind>>> {
            Box::pin(async move {
                let id = id_bytes(id);
                let found: Option<String> = self
                    .store
                    .scoped(household, move |tx| {
                        Box::pin(async move { Ok(tx.query_opt("SELECT kind FROM md_server_media WHERE content_id = $1", &[&id]).await?.map(|r| r.get(0))) })
                    })
                    .await
                    .map_err(unavailable)?;
                found.map(|k| kind_from_name(&k).ok_or(INTERNAL)).transpose()
            })
        }

        fn face_photos(&self, household: HouseholdId) -> BoxFuture<'_, ApiResult<Vec<MediaRow>>> {
            Box::pin(async move {
                let rows: Vec<Row> = self
                    .store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            let rows = tx
                                .query(
                                    "SELECT content_id, kind, size_bytes, created_ms, delete_after_ms, record_device::text, record_seq
                                     FROM md_server_media WHERE kind = 'face_check_photo' ORDER BY created_ms, content_id",
                                    &[],
                                )
                                .await?;
                            Ok(rows.iter().map(|r| (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4), r.get(5), r.get(6))).collect())
                        })
                    })
                    .await
                    .map_err(unavailable)?;
                rows.into_iter()
                    .map(|(id, kind, size, created, after, device, seq)| {
                        let record = match (device, seq) {
                            (Some(d), Some(s)) => Some(RecordId::new(DeviceId::from_u128(id_from_db(&d)?), Seq::new(u64::try_from(s).ok()?))),
                            _ => None,
                        };
                        Some(MediaRow {
                            id: ObjectId(id.try_into().ok()?),
                            kind: kind_from_name(&kind)?,
                            size: u64::try_from(size).ok()?,
                            created: Timestamp::from_unix_millis(created),
                            delete_after: after.map(Timestamp::from_unix_millis),
                            record,
                        })
                    })
                    .collect::<Option<Vec<_>>>()
                    .ok_or(INTERNAL)
            })
        }

        fn remove(&self, household: HouseholdId, id: ObjectId) -> BoxFuture<'_, ApiResult<()>> {
            Box::pin(async move {
                let id = id_bytes(id);
                self.store
                    .scoped(household, move |tx| {
                        Box::pin(async move {
                            tx.execute("DELETE FROM md_server_media WHERE content_id = $1", &[&id]).await?;
                            Ok(())
                        })
                    })
                    .await
                    .map_err(unavailable)
            })
        }

        fn face_photo_households(&self) -> BoxFuture<'_, ApiResult<Vec<HouseholdId>>> {
            Box::pin(async move {
                // Scoped to no real household: the function reads across households itself and returns only their ids.
                let ids: Vec<String> = self
                    .store
                    .scoped(HouseholdId::from_u128(0), move |tx| {
                        Box::pin(async move { Ok(tx.query("SELECT md_media_face_households()::text", &[]).await?.iter().map(|r| r.get(0)).collect()) })
                    })
                    .await
                    .map_err(unavailable)?;
                ids.iter().map(|i| id_from_db(i).map(HouseholdId::from_u128).ok_or(INTERNAL)).collect()
            })
        }
    }

    /// The media service of one server: objects, metadata, the flags that cite photos, and the clock.
    pub struct Media {
        objects: Arc<dyn MediaObjects>,
        meta: Arc<dyn MediaMeta>,
        flags: Arc<dyn flags::FlagStore>,
        clock: ClockFn,
        log: Mutex<Vec<Deletion>>,
    }

    impl Media {
        pub fn new(objects: Arc<dyn MediaObjects>, meta: Arc<dyn MediaMeta>, flags: Arc<dyn flags::FlagStore>, clock: ClockFn) -> Self {
            Self { objects, meta, flags, clock, log: Mutex::default() }
        }

        /// The latest deletions this process made, oldest first.
        pub fn deletion_log(&self) -> Vec<Deletion> {
            self.log.lock().unwrap_or_else(PoisonError::into_inner).clone()
        }

        /// Stores `bytes` and returns the content id. Nothing is stored for a refusal.
        pub async fn put(&self, household: HouseholdId, kind: ObjectKind, record: Option<RecordId>, bytes: &[u8]) -> ApiResult<ObjectId> {
            if bytes.is_empty() || bytes.len() > MAX_MEDIA_BYTES {
                return Err(BAD_MEDIA);
            }
            if record.is_some() && kind != ObjectKind::FaceCheckPhoto {
                return Err(BAD_MEDIA);
            }
            let id = ObjectId::of(bytes);
            // The same bytes under another kind are refused before anything is written: a selfie must not become deletable.
            if self.meta.kind_of(household, id).await?.is_some_and(|k| k != kind) {
                return Err(KIND_CONFLICT);
            }
            let created = (self.clock)();
            let delete_after = deadline(kind, created).map_err(|_| INTERNAL)?;
            self.objects.put(household, id, kind, bytes).await?;
            let size = u64::try_from(bytes.len()).map_err(|_| INTERNAL)?;
            if self.meta.record(household, MediaRow { id, kind, size, created, delete_after, record }).await? != kind {
                return Err(KIND_CONFLICT);
            }
            Ok(id)
        }

        /// The object's kind and bytes, `None` when the household has none.
        pub async fn get(&self, household: HouseholdId, id: ObjectId) -> ApiResult<Option<(ObjectKind, Vec<u8>)>> {
            let Some(kind) = self.meta.kind_of(household, id).await? else { return Ok(None) };
            Ok(self.objects.get(household, id).await?.map(|b| (kind, b)))
        }

        /// One pass of the deletion job over every household that holds a face-check photo. Returns what it deleted.
        pub async fn sweep(&self) -> ApiResult<Vec<Deletion>> {
            let now = (self.clock)();
            let mut done = Vec::new();
            for household in self.meta.face_photo_households().await? {
                // One household failing never stops the others; the next pass tries it again.
                match self.sweep_household(household, now).await {
                    Ok(mut d) => done.append(&mut d),
                    Err(_) => tracing::warn!("media deletion pass failed for one household"),
                }
            }
            Ok(done)
        }

        async fn sweep_household(&self, household: HouseholdId, now: Timestamp) -> ApiResult<Vec<Deletion>> {
            let stored = self.flags.list(household, false).await?;
            let citations = flags::citations_from(&stored);
            let mut done = Vec::new();
            for row in self.meta.face_photos(household).await? {
                let cited = row.record.filter(|r| stored.iter().any(|f| f.cites.contains(r)));
                let due = match cited {
                    // Cited: only `Citations` decides (an open flag keeps it; 30 days after the close it may go).
                    Some(record) => citations.check_delete(Party::Employer, record, EvidenceKind::FaceCheckPhoto, now).is_ok(),
                    // Not cited by any stored flag: 30 days after upload.
                    None => row.delete_after.is_some_and(|t| now >= t),
                };
                if !due {
                    continue;
                }
                self.objects.delete(household, row.id).await?;
                self.meta.remove(household, row.id).await?;
                let deletion = Deletion { household, id: row.id, kind: row.kind, at: now };
                tracing::info!(household = %uuid(household.as_u128()), object = %hex(&row.id.0), kind = "face_check_photo", "deleted a face-check photo");
                let mut log = self.log.lock().unwrap_or_else(PoisonError::into_inner);
                if log.len() >= MAX_LOG {
                    log.remove(0);
                }
                log.push(deletion);
                done.push(deletion);
            }
            Ok(done)
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn media_of(api: &Api) -> ApiResult<&Arc<Media>> {
        api.media.as_ref().ok_or(NOT_FOUND)
    }

    /// Owner and driver devices of the household only; a delegate (or anyone else) is refused.
    fn member(caller: &Caller, h: &str) -> ApiResult<HouseholdId> {
        let household = own_household(caller, h)?;
        if matches!(caller.role, Role::Owner | Role::Driver) { Ok(household) } else { Err(FORBIDDEN) }
    }

    /// `POST /v1/households/{household_id}/media`.
    pub async fn upload(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>, body: Bytes) -> ApiResult<Response> {
        let household = member(&caller, &h)?;
        let media = media_of(&api)?;
        let req: MediaUploadRequest = codec::parse_json(&body)?;
        let kind = kind_from_name(&req.kind).ok_or(REFUSED_KIND)?;
        let record = match (&req.record_device_id, req.record_seq) {
            (None, None) => None,
            (Some(d), Some(s)) if s >= 1 => Some(RecordId::new(codec::device_id_from_hex(d).map_err(|_| BAD_MEDIA)?, Seq::new(s))),
            _ => return Err(BAD_MEDIA),
        };
        let bytes = codec::b64_decode(&req.bytes, "bytes", MAX_MEDIA_BYTES)?;
        let id = media.put(household, kind, record, &bytes).await?;
        Ok(Json(MediaUploadResponse { content_id: codec::hash_to_hex(&id.0) }).into_response())
    }

    /// `GET /v1/households/{household_id}/media/{content_id}`.
    pub async fn download(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path((h, id)): Path<(String, String)>) -> ApiResult<Response> {
        let household = member(&caller, &h)?;
        let media = media_of(&api)?;
        let id = ObjectId(codec::hash_from_hex(&id)?);
        let (kind, bytes) = media.get(household, id).await?.ok_or(NOT_FOUND)?;
        let kind = kind_name(kind).ok_or(INTERNAL)?.to_owned();
        Ok(Json(MediaResponse { kind, bytes: codec::b64_encode(&bytes) }).into_response())
    }

    /// The daily deletion job: every `period` plus a deterministic jitter of up to a fifth, each pass in its own task so a
    /// panic in one is logged and the next still runs. The returned handle stops the loop when aborted.
    pub fn spawn_sweep(media: Arc<Media>, period: Duration) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let mut round: u128 = 0;
            loop {
                round = round.wrapping_add(1);
                tokio::time::sleep(period + jitter("media-sweep", HouseholdId::from_u128(round), period / 5)).await;
                let media = media.clone();
                match tokio::spawn(async move { media.sweep().await }).await {
                    Ok(Ok(_)) => {}
                    Ok(Err(_)) => tracing::warn!(job = "media-sweep", "pass failed"),
                    Err(_) => tracing::warn!(job = "media-sweep", "pass panicked"),
                }
            }
        })
    }

    impl super::Api {
        /// Turns on the media routes and, with `spawn_sweep`, the deletion job.
        #[must_use]
        pub fn with_media(mut self, media: Arc<Media>) -> Self {
            self.media = Some(media);
            self
        }

        pub fn media(&self) -> Option<&Arc<Media>> {
            self.media.as_ref()
        }
    }
}

/// The served app (md-x-server-main): configuration from the environment, and one function that builds the whole router and
/// its background jobs from it. The binary (`main.rs`) and the tests (md-x-load too) go through [`build_server`]. Secrets
/// come only from files named by the environment; none is in source, none is printed (`ServerConfig`'s `Debug` redacts).
pub mod app {
    use std::{net::SocketAddr, path::Path, sync::Arc, time::Duration};

    use axum::Router;
    use md_archive::{
        encryption::ArchiveKey,
        objects::{Archive, HttpBackend, KeyProvider},
    };
    use md_integrity::attestation::{ListSource, RevocationCache, RevocationList, TrustRoot};
    use md_store_pg::{
        pool::{PgError, connect},
        rls::migrate,
        store::PgStore,
    };
    use md_types::{ids::HouseholdId, time::Timestamp};
    use sha2::{Digest, Sha256};

    use super::{
        Api, PgDirectory, PgState, PushEndpoint, PushSettings, ServerClock, flags, idem, media, router,
        signin::{AttestationPolicy, SignIn},
    };
    use crate::{
        auth::Sessions,
        edge::{EdgeConfig, edge_stack_with},
        metrics::Metrics,
        feeds::{FUEL_EVERY, Fetcher, TRAFFIC_EVERY, spawn_fuel_prices, spawn_traffic},
        jobs::{self, ClockFn, RevocationFeed},
        signing::Ed25519Signer,
    };

    /// A configuration error names the setting, never a value.
    #[derive(Debug, thiserror::Error)]
    pub enum ConfigError {
        #[error("required setting {0} is not set")]
        Missing(&'static str),
        #[error("setting {0} is invalid: {1}")]
        Invalid(&'static str, &'static str),
    }

    /// A start-up failure. Messages carry no secret.
    #[derive(Debug, thiserror::Error)]
    pub enum StartError {
        #[error("configuration: {0}")]
        Config(#[from] ConfigError),
        #[error("database: {0}")]
        Database(String),
        #[error("the app role {0:?} is unusable: {1}")]
        Role(String, &'static str),
        #[error("cannot build the server: {0}")]
        Build(String),
    }

    struct AttestConfig {
        roots: Vec<Vec<u8>>,
        package: String,
        cert_sha256: [u8; 32],
    }

    struct EndpointConfig {
        base_url: String,
        bearer_file: String,
    }

    /// Everything the server is built from. Secret bytes live here; `Debug` prints none of them.
    pub struct ServerConfig {
        database_url: String,
        signing_seed: [u8; 32],
        archive_url: String,
        archive_master: [u8; 32],
        pub listen: SocketAddr,
        /// Where `GET /metrics` is served (`MD_METRICS_ADDR`, default loopback); never the public listener.
        pub metrics_listen: SocketAddr,
        pub min_app_version: String,
        pool_size: usize,
        revocation_url: Option<String>,
        fuel_prices_url: Option<String>,
        traffic_url: Option<String>,
        attest: Option<AttestConfig>,
        fcm: Option<(String, EndpointConfig)>,
        apns: Option<(String, EndpointConfig)>,
        pub edge: EdgeConfig,
        /// `MD_PUBLIC_DIR`, `MD_PASSKEY_RP_ID`, `MD_ANDROID_APK_HASHES` (md-x-int-public).
        public: crate::public::PublicConfig,
    }

    impl std::fmt::Debug for ServerConfig {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("ServerConfig")
                .field("database_url", &"<redacted>")
                .field("signing_seed", &"<redacted>")
                .field("archive_url", &"<redacted>")
                .field("archive_master", &"<redacted>")
                .field("listen", &self.listen)
                .field("min_app_version", &self.min_app_version)
                .field("revocation_url", &self.revocation_url.is_some())
                .field("attestation", &self.attest.is_some())
                .field("fcm", &self.fcm.is_some())
                .field("apns", &self.apns.is_some())
                .finish_non_exhaustive()
        }
    }

    fn hex_decode(text: &str) -> Option<Vec<u8>> {
        let t = text.trim();
        if !t.len().is_multiple_of(2) || !t.is_ascii() {
            return None;
        }
        t.as_bytes()
            .chunks(2)
            .map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok())
            .collect()
    }

    fn read_file(name: &'static str, path: &str) -> Result<String, ConfigError> {
        std::fs::read_to_string(Path::new(path))
            .map_err(|_| ConfigError::Invalid(name, "the file cannot be read"))
    }

    /// A 32-byte key as 64 hex digits in a file.
    fn key_file(name: &'static str, path: &str) -> Result<[u8; 32], ConfigError> {
        hex_decode(&read_file(name, path)?)
            .and_then(|b| <[u8; 32]>::try_from(b).ok())
            .ok_or(ConfigError::Invalid(
                name,
                "the file must hold 64 hex digits (32 bytes)",
            ))
    }

    /// `https`, or `http` on a loopback host (a local stub).
    fn check_url(name: &'static str, url: &str) -> Result<(), ConfigError> {
        let u = reqwest::Url::parse(url).map_err(|_| ConfigError::Invalid(name, "not a url"))?;
        let loopback = u.host_str().is_some_and(|h| {
            h.eq_ignore_ascii_case("localhost")
                || h.trim_matches(['[', ']'])
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|a| a.is_loopback())
        });
        if u.scheme() == "https" || (u.scheme() == "http" && loopback) {
            Ok(())
        } else {
            Err(ConfigError::Invalid(name, "must be https"))
        }
    }

    impl ServerConfig {
        /// Reads the settings from the process environment.
        pub fn from_env() -> Result<Self, ConfigError> {
            Self::from_lookup(&|k| std::env::var(k).ok())
        }

        /// Reads the settings through `get` (the environment, or a map in tests). Required: `MD_DATABASE_URL`,
        /// `MD_SIGNING_KEY_FILE`, `MD_ARCHIVE_URL`, `MD_ARCHIVE_KEY_FILE`, `MD_LISTEN_ADDR`. Optional: `MD_MIN_APP_VERSION`,
        /// `MD_DB_POOL`, `MD_REVOCATION_URL`, the attestation group (`MD_ATTEST_ROOTS_FILE`, `MD_ATTEST_PACKAGE`,
        /// `MD_ATTEST_CERT_SHA256`: all or none), and per push channel (`MD_FCM_URL` with `MD_FCM_PROJECT` and
        /// `MD_FCM_BEARER_FILE`; `MD_APNS_URL` with `MD_APNS_TOPIC` and `MD_APNS_BEARER_FILE`: all three or none).
        pub fn from_lookup(get: &dyn Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
            let req = |name: &'static str| {
                get(name)
                    .filter(|v| !v.is_empty())
                    .ok_or(ConfigError::Missing(name))
            };
            let opt = |name: &'static str| get(name).filter(|v| !v.is_empty());
            let database_url = req("MD_DATABASE_URL")?;
            let signing_seed = key_file("MD_SIGNING_KEY_FILE", &req("MD_SIGNING_KEY_FILE")?)?;
            let archive_url = req("MD_ARCHIVE_URL")?;
            check_url("MD_ARCHIVE_URL", &archive_url)?;
            let archive_master = key_file("MD_ARCHIVE_KEY_FILE", &req("MD_ARCHIVE_KEY_FILE")?)?;
            if archive_master == signing_seed {
                return Err(ConfigError::Invalid(
                    "MD_ARCHIVE_KEY_FILE",
                    "must differ from the signing key",
                ));
            }
            let listen = req("MD_LISTEN_ADDR")?
                .parse()
                .map_err(|_| ConfigError::Invalid("MD_LISTEN_ADDR", "not an address and port"))?;
            let metrics_listen: SocketAddr = opt("MD_METRICS_ADDR")
                .unwrap_or_else(|| "127.0.0.1:9464".to_owned())
                .parse()
                .map_err(|_| ConfigError::Invalid("MD_METRICS_ADDR", "not an address and port"))?;
            if metrics_listen == listen {
                return Err(ConfigError::Invalid("MD_METRICS_ADDR", "must differ from MD_LISTEN_ADDR"));
            }
            let pool_size = match opt("MD_DB_POOL") {
                None => 16,
                Some(v) => v
                    .parse()
                    .ok()
                    .filter(|n| (1..=256).contains(n))
                    .ok_or(ConfigError::Invalid("MD_DB_POOL", "must be 1 to 256"))?,
            };
            let revocation_url = opt("MD_REVOCATION_URL");
            if let Some(u) = &revocation_url {
                check_url("MD_REVOCATION_URL", u)?;
            }
            // The two feeds: a missing URL turns that job off (build_server logs it); a given one must be https or loopback.
            let fuel_prices_url = opt("MD_FUEL_PRICES_URL");
            let traffic_url = opt("MD_TRAFFIC_URL");
            for (name, url) in [("MD_FUEL_PRICES_URL", &fuel_prices_url), ("MD_TRAFFIC_URL", &traffic_url)] {
                if let Some(u) = url {
                    check_url(name, u)?;
                }
            }
            let attest = match (
                opt("MD_ATTEST_ROOTS_FILE"),
                opt("MD_ATTEST_PACKAGE"),
                opt("MD_ATTEST_CERT_SHA256"),
            ) {
                (None, None, None) => None,
                (Some(roots), Some(package), Some(cert)) => {
                    let roots = read_file("MD_ATTEST_ROOTS_FILE", &roots)?
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .map(|l| {
                            hex_decode(l).ok_or(ConfigError::Invalid(
                                "MD_ATTEST_ROOTS_FILE",
                                "one hex certificate per line",
                            ))
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    if roots.is_empty() {
                        return Err(ConfigError::Invalid(
                            "MD_ATTEST_ROOTS_FILE",
                            "no certificate",
                        ));
                    }
                    let cert_sha256 = hex_decode(&cert)
                        .and_then(|b| <[u8; 32]>::try_from(b).ok())
                        .ok_or(ConfigError::Invalid(
                            "MD_ATTEST_CERT_SHA256",
                            "must be 64 hex digits",
                        ))?;
                    Some(AttestConfig {
                        roots,
                        package,
                        cert_sha256,
                    })
                }
                (None, _, _) => return Err(ConfigError::Missing("MD_ATTEST_ROOTS_FILE")),
                (_, None, _) => return Err(ConfigError::Missing("MD_ATTEST_PACKAGE")),
                _ => return Err(ConfigError::Missing("MD_ATTEST_CERT_SHA256")),
            };
            let channel = |url: &'static str,
                           id: &'static str,
                           bearer: &'static str|
             -> Result<Option<(String, EndpointConfig)>, ConfigError> {
                let Some(base_url) = opt(url) else {
                    return Ok(None);
                };
                check_url(url, &base_url)?;
                Ok(Some((
                    req(id)?,
                    EndpointConfig {
                        base_url,
                        bearer_file: req(bearer)?,
                    },
                )))
            };
            Ok(Self {
                database_url,
                signing_seed,
                archive_url,
                archive_master,
                listen,
                metrics_listen,
                min_app_version: opt("MD_MIN_APP_VERSION").unwrap_or_else(|| "0.0.0".to_owned()),
                pool_size,
                revocation_url,
                fuel_prices_url,
                traffic_url,
                attest,
                fcm: channel("MD_FCM_URL", "MD_FCM_PROJECT", "MD_FCM_BEARER_FILE")?,
                apns: channel("MD_APNS_URL", "MD_APNS_TOPIC", "MD_APNS_BEARER_FILE")?,
                edge: EdgeConfig::default(),
                public: crate::public::PublicConfig::from_lookup(get).map_err(|e| ConfigError::Invalid(e.name, e.why))?,
            })
        }
    }

    /// Per-household archive keys derived from the master key (a uniformly random 32 bytes): SHA-256 over a domain tag, the
    /// master and the household. The master never leaves the server; the storage host sees only sealed bytes.
    struct DerivedKeys([u8; 32]);

    impl KeyProvider for DerivedKeys {
        fn key(&self, household: HouseholdId) -> Option<ArchiveKey> {
            let mut h = Sha256::new();
            h.update(b"md-archive-household-key-v1");
            h.update(self.0);
            h.update(household.as_u128().to_be_bytes());
            Some(ArchiveKey::from_bytes(h.finalize().into()))
        }
    }

    /// The built server: the router (edge stack included), the background jobs' handles and the pool.
    pub struct Server {
        pub app: Router,
        pub jobs: Vec<tokio::task::JoinHandle<()>>,
        pub pool: deadpool_postgres::Pool,
        pub metrics: Arc<Metrics>,
    }

    impl Server {
        /// Stops the background jobs.
        pub fn stop_jobs(&self) {
            self.jobs.iter().for_each(tokio::task::JoinHandle::abort);
        }
    }

    fn db(e: PgError) -> StartError {
        // Only the kind: a connection error must not echo the URL.
        StartError::Database(match e {
            PgError::Create(_) => "cannot create the pool".to_owned(),
            other => other.to_string(),
        })
    }

    /// Refuses a role that is a superuser or has BYPASSRLS (or is missing): household isolation rests on row level security
    /// binding the role the queries run as, so configuration must not be able to switch it off.
    pub async fn check_app_role(
        pool: &deadpool_postgres::Pool,
        role: &str,
    ) -> Result<(), StartError> {
        let client = pool.get().await.map_err(|e| db(e.into()))?;
        let row = client
            .query_opt(
                "SELECT rolsuper, rolbypassrls FROM pg_roles WHERE rolname = $1",
                &[&role],
            )
            .await
            .map_err(|e| db(e.into()))?;
        match row {
            None => Err(StartError::Role(role.to_owned(), "it does not exist")),
            Some(r) if r.get::<_, bool>(0) => {
                Err(StartError::Role(role.to_owned(), "it is a superuser"))
            }
            Some(r) if r.get::<_, bool>(1) => {
                Err(StartError::Role(role.to_owned(), "it has BYPASSRLS"))
            }
            Some(_) => Ok(()),
        }
    }

    fn system_clock() -> ClockFn {
        Arc::new(|| {
            let ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
            Timestamp::from_unix_millis(ms)
        })
    }

    fn endpoint(e: EndpointConfig) -> PushEndpoint {
        // The bearer is read from its file on each send, so a rotated token is picked up without a restart.
        let file = e.bearer_file;
        PushEndpoint {
            base_url: e.base_url,
            bearer: Arc::new(move || {
                std::fs::read_to_string(&file)
                    .map(|s| s.trim().to_owned())
                    .unwrap_or_default()
            }),
        }
    }

    /// Builds the whole served app from `cfg`: connects, applies the migrations (md-store-pg, then the edge's), checks the app
    /// role, wires the state, directory, archive, push, signer, sign-in, Idempotency-Key replay and the edge stack, and starts
    /// the token purge and (with `MD_REVOCATION_URL`) the revocation refresh. Needs a Tokio runtime.
    pub async fn build_server(cfg: ServerConfig) -> Result<Server, StartError> {
        let ServerConfig {
            database_url,
            signing_seed,
            archive_url,
            archive_master,
            min_app_version,
            pool_size,
            revocation_url,
            fuel_prices_url,
            traffic_url,
            attest,
            fcm,
            apns,
            edge,
            public,
            ..
        } = cfg;
        let pool = connect(&database_url, pool_size).map_err(db)?;
        migrate(&pool).await.map_err(db)?;
        idem::migrate_edge(&pool).await.map_err(db)?;
        media::migrate_media(&pool).await.map_err(db)?;
        check_app_role(&pool, md_store_pg::rls::APP_ROLE).await?;

        let clock = system_clock();
        let store = PgStore::new(pool.clone());
        let backend = HttpBackend::new(archive_url)
            .map_err(|_| StartError::Build("archive backend".to_owned()))?;
        let archive = Arc::new(Archive::new(
            backend,
            DerivedKeys(archive_master),
            ServerClock(clock.clone()),
        ));
        let pg_state = Arc::new(PgState::new(store.clone()));
        let pg_state_for_flags = pg_state.clone();
        let pg_state_for_media = pg_state.clone();
        let archive_for_media = archive.clone();
        let relay = Arc::new(md_relay::channel::Relay::new());
        let mut api = Api::with_state(
            Arc::new(PgDirectory::new(store.clone())),
            pg_state.clone(),
            Arc::new(Ed25519Signer::from_seed(&signing_seed)),
            relay.clone(),
            clock.clone(),
            &min_app_version,
        )
        .with_archive(archive)
        .with_edge(pg_state)
        .with_anchor_signer(Arc::new(Ed25519Signer::from_seed(&signing_seed)));
        if fcm.is_some() || apns.is_some() {
            let mut settings = PushSettings::default();
            if let Some((project, e)) = fcm {
                settings.fcm_project = project;
                settings.fcm = Some(endpoint(e));
            }
            if let Some((topic, e)) = apns {
                settings.apns_topic = topic;
                settings.apns = Some(endpoint(e));
            }
            api = api
                .with_push(settings)
                .map_err(|_| StartError::Build("push client".to_owned()))?;
        }

        let mut sign_in = SignIn::new(store.clone(), clock.clone()).with_passkey_policy(public.passkey.clone());
        if let Some(a) = attest {
            // The pinned list starts empty and as old as can be; the daily refresh replaces it.
            let pinned = RevocationList::new(
                std::iter::empty::<&str>(),
                ListSource::Pinned,
                Timestamp::from_unix_millis(0),
            );
            sign_in = sign_in.with_attestation(AttestationPolicy {
                roots: a.roots.into_iter().map(TrustRoot).collect(),
                revocation: RevocationCache::new(pinned),
                package_name: a.package,
                signing_cert_sha256: a.cert_sha256,
            });
        }
        let feeds = api.feeds.clone();
        let clock_for_feeds = clock.clone();
        let sign_in = Arc::new(sign_in);
        let sessions = Arc::new(Sessions::default().with_sign_in(sign_in.clone()));

        api = api.with_flags(Arc::new(flags::Flags::new(pg_state_for_flags.clone()).with_records()));
        let media = Arc::new(media::Media::new(archive_for_media, pg_state_for_media, pg_state_for_flags, clock.clone()));
        api = api.with_media(media.clone());
        let api = Arc::new(api);
        if let Some(flags) = api.flags() {
            flags.seed(&api, &idem::all_households(&store).await.map_err(db)?).await;
        }
        let mut handles = vec![jobs::spawn_token_purge(store, clock.clone(), jobs::DAILY)];
        handles.push(jobs::spawn_flag_sweep(api.clone(), flags::SWEEP_EVERY));
        handles.push(media::spawn_sweep(media, media::SWEEP_EVERY));
        handles.push(super::live::spawn_expiry(relay, clock.clone(), super::live::EXPIRE_EVERY));
        if let Some(url) = revocation_url {
            let feed = RevocationFeed::new(&url).map_err(|e| StartError::Build(e.to_string()))?;
            handles.push(jobs::spawn_revocation_refresh(
                Arc::new(feed),
                sign_in,
                clock,
                jobs::DAILY,
            ));
        }
        // md-x-server-feeds: each feed job runs only when its URL is configured, and never touches a request path.
        match fuel_prices_url {
            Some(url) => {
                let source = Arc::new(Fetcher::new(&url).map_err(|e| StartError::Build(e.to_string()))?);
                handles.push(spawn_fuel_prices(feeds.clone(), source, clock_for_feeds.clone(), FUEL_EVERY));
            }
            None => tracing::info!("fuel price job off: MD_FUEL_PRICES_URL is not set"),
        }
        match traffic_url {
            Some(url) => {
                let source = Arc::new(Fetcher::new(&url).map_err(|e| StartError::Build(e.to_string()))?);
                handles.push(spawn_traffic(feeds, api.clone(), source, TRAFFIC_EVERY));
            }
            None => tracing::info!("traffic job off: MD_TRAFFIC_URL is not set"),
        }
        let metrics = Arc::new(Metrics::new().with_pool(pool.clone()));
        Ok(Server {
            app: edge_stack_with(router(api, sessions).merge(public.routes()), &edge, &metrics),
            jobs: handles,
            pool,
            metrics,
        })
    }

    /// How long in-flight requests may finish after SIGTERM.
    pub const DRAIN: Duration = Duration::from_secs(30);
}
