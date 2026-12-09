//! Tests of `md-x-server-archive`: chunks go through md-archive's `Archive`, queued notices are also pushed through md-push.
//! No test reaches the network: pushes go to a stub on 127.0.0.1 that records what it receives.

use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex, PoisonError},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::future::BoxFuture;
use md_archive::objects::{Archive, ObjectBackend, ObjectId, StaticKeys, MemoryBackend, StoredObject, BackendError, ObjectKind};
use md_identity::roles::Role;
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{Api, Caller, Directory, PushEndpoint, PushSettings, ServerClock, router},
    signing::Ed25519Signer,
};
use md_types::{
    ids::{DeviceId, HouseholdId},
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use p256::ecdsa::VerifyingKey;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const B: HouseholdId = HouseholdId::from_u128(0xb);
const DRIVER_A: DeviceId = DeviceId::from_u128(0xd2);
const DRIVER_B: DeviceId = DeviceId::from_u128(0xe2);
const NOW: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);
const T_DRIVER_A: &[u8] = b"token-driver-a";
const T_DRIVER_B: &[u8] = b"token-driver-b";

struct Dir(Vec<(&'static [u8], Caller)>);

impl Directory for Dir {
    fn caller<'a>(&'a self, _household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move { self.0.iter().find(|(t, _)| ct_eq(t, token)).map(|(_, c)| *c) })
    }
    fn device_key(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async { None })
    }
    fn owns_car(&self, _household: HouseholdId, _car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn revoke(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
}

#[derive(Default)]
struct NoRecords;

impl md_records::ports::Store for NoRecords {
    fn append(&self, _: md_types::ids::RecordId, _: &[u8]) -> Result<md_records::ports::Appended, md_records::ports::StoreError> {
        Err(md_records::ports::StoreError::Unavailable)
    }
    fn get(&self, _: md_types::ids::RecordId) -> Result<Option<Vec<u8>>, md_records::ports::StoreError> {
        Ok(None)
    }
    fn last_seq(&self, _: DeviceId) -> Result<Option<md_types::ids::Seq>, md_records::ports::StoreError> {
        Ok(None)
    }
}

/// A backend the test keeps a handle on, to look at what the server stored.
#[derive(Clone, Default)]
struct Shared(Arc<MemoryBackend>);

impl ObjectBackend for Shared {
    async fn put(&self, h: HouseholdId, id: ObjectId, o: StoredObject) -> Result<(), BackendError> {
        self.0.put(h, id, o).await
    }
    async fn get(&self, h: HouseholdId, id: ObjectId) -> Result<Option<StoredObject>, BackendError> {
        self.0.get(h, id).await
    }
    async fn expired(&self, now: Timestamp) -> Result<Vec<(HouseholdId, ObjectId, ObjectKind)>, BackendError> {
        self.0.expired(now).await
    }
    async fn delete(&self, h: HouseholdId, id: ObjectId) -> Result<(), BackendError> {
        self.0.delete(h, id).await
    }
}

fn clock() -> Arc<dyn Fn() -> Timestamp + Send + Sync> {
    Arc::new(|| NOW)
}

/// Archive keys made from the OS random source for this run, never fixed in source.
fn keys() -> BTreeMap<u128, [u8; 32]> {
    let mut m = BTreeMap::new();
    for h in [A, B] {
        let mut k = [0u8; 32];
        getrandom::fill(&mut k).expect("os random");
        m.insert(h.as_u128(), k);
    }
    m
}

fn api() -> Api {
    let tokens = vec![
        (T_DRIVER_A, Caller { household: A, device: DRIVER_A, role: Role::Driver }),
        (T_DRIVER_B, Caller { household: B, device: DRIVER_B, role: Role::Driver }),
    ];
    Api::new(
        Arc::new(Dir(tokens)),
        Arc::new(NoRecords),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        clock(),
        "1.0.0",
    )
}

fn app(api: Api) -> Router {
    let mut sessions = Sessions::default();
    sessions.insert(T_DRIVER_A, Session { household: A });
    sessions.insert(T_DRIVER_B, Session { household: B });
    router(Arc::new(api), Arc::new(sessions))
}

async fn call(app: &Router, method: Method, uri: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", [b"Bearer ".as_slice(), token].concat())
        .header("Idempotency-Key", "k-1")
        .body(Body::from(body.to_owned()))
        .expect("request");
    let res = app.clone().oneshot(req).await.expect("response");
    let status = res.status();
    (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
}

fn uri(h: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(h.as_u128()))
}

fn chunk_body(device: DeviceId, chunk: u128, bytes: &[u8]) -> String {
    serde_json::to_string(&ChunkUploadRequest { device_id: codec::id_to_hex(device.as_u128()), chunk_id: codec::id_to_hex(chunk), sealed: codec::b64_encode(bytes) }).expect("json")
}

/// An `Api` whose archive sits over `backend` with `keys`.
fn api_with_archive(backend: &Shared, keys: &BTreeMap<u128, [u8; 32]>) -> Api {
    api().with_archive(Arc::new(Archive::new(backend.clone(), StaticKeys(keys.clone()), ServerClock(clock()))))
}

/// Owns item 1: a chunk posted through the router is stored through `Archive`: the backend holds it sealed (never the posted
/// bytes), `Archive::get` reads the same bytes back, and posting the same chunk again stores nothing new.
#[tokio::test]
async fn server_archive_inv_001() {
    let (backend, keys) = (Shared::default(), keys());
    let app = app(api_with_archive(&backend, &keys));
    let chunk = b"sealed-trail-chunk-bytes-0123456789".to_vec();
    let (s, b) = call(&app, Method::POST, &uri(A, "chunks"), T_DRIVER_A, &chunk_body(DRIVER_A, 1, &chunk)).await;
    assert_eq!(s, StatusCode::OK);
    assert!(serde_json::from_slice::<ChunkUploadResponse>(&b).expect("response").stored);

    let id = ObjectId::of(&chunk);
    let raw = backend.get(A, id).await.expect("backend").expect("the backend holds the object");
    assert!(!raw.sealed.windows(chunk.len()).any(|w| w == chunk.as_slice()), "the backend never sees the posted bytes");
    let reader = Archive::new(backend.clone(), StaticKeys(keys), ServerClock(clock()));
    assert_eq!(reader.get(A, id).await.expect("archive").as_deref(), Some(chunk.as_slice()));

    let (s, b) = call(&app, Method::POST, &uri(A, "chunks"), T_DRIVER_A, &chunk_body(DRIVER_A, 1, &chunk)).await;
    assert_eq!(s, StatusCode::OK);
    assert!(!serde_json::from_slice::<ChunkUploadResponse>(&b).expect("response").stored, "the same bytes are already stored");
}

/// Owns item 1 (deny by default): a chunk posted to another household's path is refused and nothing is stored in either household.
#[tokio::test]
async fn server_archive_inv_002() {
    let (backend, keys) = (Shared::default(), keys());
    let app = app(api_with_archive(&backend, &keys));
    let chunk = b"another-households-chunk".to_vec();
    let (s, _) = call(&app, Method::POST, &uri(A, "chunks"), T_DRIVER_B, &chunk_body(DRIVER_B, 1, &chunk)).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let id = ObjectId::of(&chunk);
    assert!(backend.get(A, id).await.expect("backend").is_none());
    assert!(backend.get(B, id).await.expect("backend").is_none());
}

/// What the stub push endpoint received: (request line path, lower-cased headers, body).
type Seen = Arc<Mutex<Vec<(String, HashMap<String, String>, String)>>>;

/// A local push endpoint answering `status` to every request; returns its base URL and the requests it saw.
async fn stub(status: u16) -> (String, Seen) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let seen = Seen::default();
    let log = seen.clone();
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else { return };
            let log = log.clone();
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 4096];
                let (head_end, len) = loop {
                    let n = sock.read(&mut chunk).await.unwrap_or(0);
                    buf.extend_from_slice(&chunk[..n]);
                    let text = String::from_utf8_lossy(&buf).into_owned();
                    if let Some(i) = text.find("\r\n\r\n") {
                        let len = text[..i].lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok())).unwrap_or(0);
                        if buf.len() >= i + 4 + len {
                            break (i, len);
                        }
                    }
                    if n == 0 {
                        return;
                    }
                };
                let text = String::from_utf8_lossy(&buf).into_owned();
                let mut lines = text[..head_end].lines();
                let path = lines.next().unwrap_or_default().split(' ').nth(1).unwrap_or_default().to_owned();
                let headers = lines.filter_map(|l| l.split_once(':')).map(|(k, v)| (k.to_ascii_lowercase(), v.trim().to_owned())).collect();
                let body = text[head_end + 4..head_end + 4 + len].to_owned();
                log.lock().unwrap_or_else(PoisonError::into_inner).push((path, headers, body));
                let _ = sock.write_all(format!("HTTP/1.1 {status} X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").as_bytes()).await;
            });
        }
    });
    (base, seen)
}

fn fcm_settings(base: &str) -> PushSettings {
    PushSettings {
        fcm_project: "proj-1".into(),
        fcm: Some(PushEndpoint { base_url: base.to_owned(), bearer: Arc::new(|| "test-bearer".to_owned()) }),
        ..PushSettings::default()
    }
}

/// Registers the driver's push token through the router, queues one notice and returns the driver's outbox bodies.
async fn notify_and_outbox(api: Api) -> Vec<String> {
    let api = Arc::new(api);
    let mut sessions = Sessions::default();
    sessions.insert(T_DRIVER_A, Session { household: A });
    let app = router(api.clone(), Arc::new(sessions));
    let tok = serde_json::to_string(&PushTokenRequest { channel: "fcm".into(), token: "abc123".into() }).expect("json");
    let own = format!("/v1/devices/{}/push-token", codec::id_to_hex(DRIVER_A.as_u128()));
    assert_eq!(call(&app, Method::PUT, &own, T_DRIVER_A, &tok).await.0, StatusCode::OK);
    api.enqueue_notice(A, DRIVER_A, "info", "hello driver").await.expect("enqueue never fails for a push problem");
    let (s, b) = call(&app, Method::GET, &uri(A, "outbox"), T_DRIVER_A, "").await;
    assert_eq!(s, StatusCode::OK);
    serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices.into_iter().map(|n| n.body).collect()
}

/// Owns item 2: a queued notice for a device with a push token produces one push request, built by md-push, to the configured
/// endpoint; the notice is in the outbox as well.
#[tokio::test]
async fn server_archive_inv_003() {
    let (base, seen) = stub(200).await;
    let outbox = notify_and_outbox(api().with_push(fcm_settings(&base)).map_err(|_| "client").expect("push client")).await;
    assert_eq!(outbox, ["hello driver"]);
    let seen = seen.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(seen.len(), 1, "exactly one push");
    let (path, headers, body) = &seen[0];
    assert_eq!(path, "/v1/projects/proj-1/messages:send");
    assert_eq!(headers.get("authorization").map(String::as_str), Some("Bearer test-bearer"));
    assert!(body.contains("\"token\":\"abc123\"") && body.contains("\"line\":\"hello driver\"") && body.contains("\"seq\":\"1\""), "{body}");
}

/// Owns item 2 (no loss): with no push configuration nothing is sent, and when the push endpoint fails (an error status, or
/// nobody listening) the notice still stays in the outbox.
#[tokio::test]
async fn server_archive_inv_004() {
    // Not configured: nothing sent (the stub is not even given to the server), the notice stays.
    let (_base, untouched) = stub(200).await;
    assert_eq!(notify_and_outbox(api()).await, ["hello driver"]);
    assert!(untouched.lock().unwrap_or_else(PoisonError::into_inner).is_empty());
    // Channel left unconfigured while the other one is set: also nothing sent.
    let (base, seen) = stub(200).await;
    let apns_only = PushSettings { apns: Some(PushEndpoint { base_url: base.clone(), bearer: Arc::new(|| "b".to_owned()) }), apns_topic: "t".into(), ..PushSettings::default() };
    assert_eq!(notify_and_outbox(api().with_push(apns_only).map_err(|_| "client").expect("client")).await, ["hello driver"]);
    assert!(seen.lock().unwrap_or_else(PoisonError::into_inner).is_empty());
    // The endpoint answers 500: one attempt, notice kept.
    let (base, seen) = stub(500).await;
    assert_eq!(notify_and_outbox(api().with_push(fcm_settings(&base)).map_err(|_| "client").expect("client")).await, ["hello driver"]);
    assert_eq!(seen.lock().unwrap_or_else(PoisonError::into_inner).len(), 1);
    // Nobody listens on the endpoint: the send fails, the notice is kept.
    let closed = {
        let l = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        format!("http://{}", l.local_addr().expect("addr"))
    };
    assert_eq!(notify_and_outbox(api().with_push(fcm_settings(&closed)).map_err(|_| "client").expect("client")).await, ["hello driver"]);
}

/// Owns item 2 over PostgreSQL (`MD_PG_URL`; run with `-- --include-ignored`): the push token read for a notice is the one
/// stored in the database by `PgState`, and one push leaves for it while the notice stays in the stored outbox.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_archive_pg_push() {
    use md_server::routes::{PgDirectory, PgState};
    use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let mut random = [0u8; 16];
    getrandom::fill(&mut random).expect("os random");
    let (household, device) = (HouseholdId::from_u128((nanos << 8) | (1 << 127)), DeviceId::from_u128(u128::from_be_bytes(random) | (1 << 126)));
    let pool = connect(&url, 4).expect("pool");
    migrate(&pool).await.expect("migrate");
    let store = PgStore::new(pool);
    let key = p256::ecdsa::SigningKey::from_slice(&[7u8; 32]).expect("seed").verifying_key().to_sec1_bytes();
    store.enrol_device(household, device, "driver", &key).await.expect("enrol");
    store.set_push_token(household, device, "fcm", "pgtoken1").await.expect("token");
    let (base, seen) = stub(200).await;
    let api = Api::with_state(
        Arc::new(PgDirectory::new(store.clone())),
        Arc::new(PgState::new(store.clone())),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        clock(),
        "1.0.0",
    )
    .with_push(fcm_settings(&base))
    .map_err(|_| "client")
    .expect("client");
    api.enqueue_notice(household, device, "info", "from pg").await.expect("enqueue");
    assert_eq!(store.outbox(household, device).await.expect("outbox").into_iter().map(|n| n.body).collect::<Vec<_>>(), ["from pg"]);
    let seen = seen.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(seen.len(), 1);
    assert!(seen[0].2.contains("\"token\":\"pgtoken1\""));
}
