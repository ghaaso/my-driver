//! Owner unit: md-server-api
//! Module `routes` of md-server: the handlers of the md-wire `/v1` routes. Deny by default: every household route checks the
//! caller's household against the path, and every route that changes or reveals another person's data checks the caller's
//! role (md-identity `Role`) first. The four sign-in routes answer 501 until a passkey verifier and token issuer exist.
// shortcut: the acceptance order, upload times, push tokens, chunks and notices live in memory behind one lock; swap them
// for md-store-pg and md-archive adapters before more than one replica runs (ADR-004 single replica). The `Idempotency-Key`
// header is required but replays are not cached: uploads are idempotent per (device, seq) by themselves.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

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
    log::{EventLog, LogError, tree_head},
    ports::{Appended, ServerSigner, Store, StoreError},
};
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
use md_workflow::waivers::{Target, WaiverError, Waivers};
use p256::ecdsa::VerifyingKey;
use serde::Deserialize;

use crate::{
    auth::{Session, Sessions, require_bearer},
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
    /// The caller of a bearer token (compare tokens with `auth::ct_eq`); `None` for an unknown or revoked one.
    fn caller(&self, token: &[u8]) -> Option<Caller>;
    /// The active public key of `device` inside `household`; `None` if it is not an active device of that household.
    fn device_key(&self, household: HouseholdId, device: DeviceId) -> Option<VerifyingKey>;
    fn owns_car(&self, household: HouseholdId, car: u128) -> bool;
    /// Marks the device revoked; false if it was not an active device of the household.
    fn revoke(&self, household: HouseholdId, device: DeviceId) -> bool;
}

#[derive(Default)]
struct State_ {
    order: HashMap<HouseholdId, Vec<RecordId>>,
    last_upload_ms: HashMap<(HouseholdId, DeviceId), i64>,
    push: HashMap<DeviceId, (String, String)>,
    chunks: HashMap<(HouseholdId, u128), Vec<u8>>,
    acked: HashMap<(HouseholdId, DeviceId), u64>,
    notices: HashMap<(HouseholdId, DeviceId), Vec<NoticeDto>>,
}

pub struct Api {
    pub directory: Arc<dyn Directory>,
    pub store: Arc<dyn Store + Send + Sync>,
    pub signer: Arc<dyn ServerSigner + Send + Sync>,
    pub relay: Arc<Relay>,
    pub clock: Arc<dyn Fn() -> Timestamp + Send + Sync>,
    pub min_app_version: String,
    state: Mutex<State_>,
}

impl Api {
    pub fn new(
        directory: Arc<dyn Directory>,
        store: Arc<dyn Store + Send + Sync>,
        signer: Arc<dyn ServerSigner + Send + Sync>,
        relay: Arc<Relay>,
        clock: Arc<dyn Fn() -> Timestamp + Send + Sync>,
        min_app_version: &str,
    ) -> Self {
        Self { directory, store, signer, relay, clock, min_app_version: min_app_version.to_owned(), state: Mutex::default() }
    }

    fn lock(&self) -> MutexGuard<'_, State_> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Queues a notice for one device (the producer is the notify unit); numbered per recipient.
    pub fn enqueue_notice(&self, household: HouseholdId, recipient: DeviceId, tier: &str, body: &str) {
        let mut st = self.lock();
        let q = st.notices.entry((household, recipient)).or_default();
        let seq = q.last().map_or(1, |n| n.seq + 1);
        q.push(NoticeDto { seq, tier: tier.to_owned(), body: body.to_owned() });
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

fn signed_head(api: &Api, order: &[RecordId]) -> ApiResult<TreeHeadDto> {
    let head = tree_head(&load_all(&*api.store, order)?)?;
    let sig = api.signer.sign_tree_head(&head).map_err(|_| UNAVAILABLE)?;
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
    let key = api.directory.device_key(household, up.device).ok_or(FORBIDDEN)?;
    let now = (api.clock)().unix_millis();
    let out = blocking(move || {
        let log = EventLog::new(Shared(api.store.clone()), household);
        let mut st = api.lock(); // one writer at a time; released before any await
        let mut accepted = 0u32;
        for env in &up.records {
            let bytes = env.encode().map_err(|_| ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-record", "Record refused"))?;
            if log.append(&bytes, &key)? == Appended::New {
                st.order.entry(household).or_default().push(env.id);
            }
            accepted += 1;
        }
        st.last_upload_ms.insert((household, up.device), now);
        let next_seq = api.store.last_seq(up.device).map_err(|_| UNAVAILABLE)?.map_or(1, |s| s.get() + 1);
        let order = st.order.get(&household).cloned().unwrap_or_default();
        drop(st);
        let tree_head = signed_head(&api, &order)?;
        Ok(UploadResponse { accepted, next_seq, tree_head })
    })
    .await?;
    Ok(Json(out).into_response())
}

#[derive(Deserialize)]
struct PullQuery {
    cursor: Option<String>,
}

async fn pull(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>, Query(q): Query<PullQuery>) -> ApiResult<Response> {
    // Only the employer reads the whole household log (PRV-002); delegates and drivers read through scoped projections.
    let household = owner_household(&caller, &h)?;
    let start: usize = match q.cursor.as_deref() {
        None | Some("") => 0,
        Some(c) => c.parse().map_err(|_| ApiError(StatusCode::BAD_REQUEST, "bad-request", "Malformed cursor"))?,
    };
    let order = api.lock().order.get(&household).cloned().unwrap_or_default();
    let end = start.saturating_add(PULL_PAGE).min(order.len());
    let page = order.get(start.min(end)..end).unwrap_or_default();
    let records = page
        .iter()
        .map(|id| {
            let bytes = api.store.get(*id).map_err(|_| UNAVAILABLE)?.ok_or(INTERNAL)?;
            Ok(codec::b64_encode(&bytes))
        })
        .collect::<ApiResult<Vec<_>>>()?;
    Ok(Json(PullResponse { records, next_cursor: end.to_string(), more: end < order.len() }).into_response())
}

async fn tree_head_route(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> ApiResult<Response> {
    let household = owner_household(&caller, &h)?;
    let order = api.lock().order.get(&household).cloned().unwrap_or_default();
    Ok(Json(blocking(move || signed_head(&api, &order)).await?).into_response())
}

async fn sync_status(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> ApiResult<Response> {
    let household = owner_household(&caller, &h)?;
    let mut devices: Vec<_> = api
        .lock()
        .last_upload_ms
        .iter()
        .filter(|((hh, _), _)| *hh == household)
        .map(|((_, d), ms)| DeviceSyncDto { device_id: codec::id_to_hex(d.as_u128()), last_upload_ms: Some(*ms) })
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
    let id = codec::id_from_hex(&req.chunk_id)?;
    let sealed = codec::b64_decode(&req.sealed, "sealed", MAX_CHUNK_BYTES)?;
    let mut st = api.lock();
    let stored = match st.chunks.get(&(household, id)) {
        None => {
            st.chunks.insert((household, id), sealed);
            true
        }
        Some(old) if *old == sealed => false,
        Some(_) => return Err(ApiError(StatusCode::CONFLICT, "chunk-conflict", "Chunk id already holds other bytes")),
    };
    Ok(Json(ChunkUploadResponse { chunk_id: req.chunk_id, stored }).into_response())
}

async fn outbox(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> ApiResult<Response> {
    let household = own_household(&caller, &h)?;
    let st = api.lock();
    let key = (household, caller.device); // a caller reads only its own outbox
    let after = st.acked.get(&key).copied().unwrap_or(0);
    let notices = st.notices.get(&key).map(|q| q.iter().filter(|n| n.seq > after).cloned().collect()).unwrap_or_default();
    Ok(Json(OutboxResponse { notices }).into_response())
}

async fn outbox_ack(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>, body: Bytes) -> ApiResult<Response> {
    let household = own_household(&caller, &h)?;
    let req: AckRequest = codec::parse_json(&body)?;
    let mut st = api.lock();
    let acked = st.acked.entry((household, caller.device)).or_insert(0);
    *acked = (*acked).max(req.up_to_seq);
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
    api.lock().push.insert(caller.device, (req.channel, req.token));
    Ok(Json(serde_json::json!({})).into_response())
}

async fn revoke_device(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(d): Path<String>, body: Bytes) -> ApiResult<Response> {
    if caller.role != Role::Owner {
        return Err(FORBIDDEN);
    }
    let target = codec::device_id_from_hex(&d)?;
    // The target must be an active device of the caller's own household; another household's device looks absent.
    api.directory.device_key(caller.household, target).ok_or(NOT_FOUND)?;
    if target == caller.device {
        return Err(ApiError(StatusCode::CONFLICT, "self-revoke", "An owner device cannot revoke itself"));
    }
    // The approval is a record signed by the calling owner device, in this household.
    let req: RevokeDeviceRequest = codec::parse_json(&body)?;
    let bytes = codec::b64_decode(&req.approval_record, "approval_record", codec::MAX_RECORD_BYTES)?;
    let env = Envelope::decode(&bytes).map_err(|_| ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-approval", "Approval record refused"))?;
    let key = api.directory.device_key(caller.household, caller.device).ok_or(FORBIDDEN)?;
    if env.household != caller.household || env.id.device() != caller.device || env.verify(&key).is_err() {
        return Err(ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-approval", "Approval record refused"));
    }
    if !api.directory.revoke(caller.household, target) {
        return Err(NOT_FOUND);
    }
    api.lock().push.remove(&target);
    Ok(Json(serde_json::json!({})).into_response())
}

async fn car_fix(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path((h, car)): Path<(String, String)>) -> ApiResult<Response> {
    let household = owner_household(&caller, &h)?;
    let car = codec::id_from_hex(&car)?;
    if !api.directory.owns_car(household, car) {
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
    let token = req.headers().get(header::AUTHORIZATION).and_then(|v: &HeaderValue| v.as_bytes().strip_prefix(b"Bearer "));
    let caller = token.and_then(|t| api.directory.caller(t));
    let session = req.extensions().get::<Session>().copied();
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
