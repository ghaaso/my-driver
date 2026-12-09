//! Tests of `md-x-server-relay`: find-my-driver live (ADR-004 D10, SRV-17). The PostgreSQL test needs `MD_PG_URL` and runs with
//! `-- --include-ignored`.

use std::{
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicI64, Ordering},
    },
    time::Duration,
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::StreamExt;
use futures_util::future::BoxFuture;
use md_identity::roles::Role;
use md_records::ports::{Appended, Store, StoreError};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{Api, Caller, ChunkStore, Directory, live, router},
    signing::Ed25519Signer,
};
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::dto::FixDto;
use p256::ecdsa::VerifyingKey;
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Error as WsError, Message, client::IntoClientRequest, http::HeaderValue},
};
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const B: HouseholdId = HouseholdId::from_u128(0xb);
const CAR: u128 = 0xca;
const T0: i64 = 1_700_000_000_000;
const T_OWNER_A: &[u8] = b"token-owner-a";
const T_DRIVER_A: &[u8] = b"token-driver-a";
const T_OWNER_B: &[u8] = b"token-owner-b";
const FIX: &str = r#"{"lat_microdeg":12345678,"lon_microdeg":87654321,"accuracy_m":5,"at_ms":1700000000000}"#;

struct NoStore;
impl Store for NoStore {
    fn append(&self, _: RecordId, _: &[u8]) -> Result<Appended, StoreError> {
        Err(StoreError::Unavailable)
    }
    fn get(&self, _: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(None)
    }
    fn last_seq(&self, _: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(None)
    }
}

struct Dir(Vec<(&'static [u8], Caller)>);

impl Directory for Dir {
    fn caller<'a>(&'a self, _: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move { self.0.iter().find(|(t, _)| ct_eq(t, token)).map(|(_, c)| *c) })
    }
    fn device_key(&self, _: HouseholdId, _: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async { None })
    }
    fn owns_car(&self, household: HouseholdId, car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async move { household == A && car == CAR })
    }
    fn revoke(&self, _: HouseholdId, _: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
}

fn caller(household: HouseholdId, device: u128, role: Role) -> Caller {
    Caller { household, device: DeviceId::from_u128(device), role }
}

struct Harness {
    app: Router,
    api: Arc<Api>,
    addr: SocketAddr,
    clock: Arc<AtomicI64>,
    server: tokio::task::JoinHandle<()>,
}

impl Drop for Harness {
    fn drop(&mut self) {
        self.server.abort();
    }
}

/// The server over a real socket. `live` of `None` is the whole `router`; with a value only the relay routes (with those limits).
async fn harness(live: Option<Arc<live::Live>>) -> Harness {
    let clock = Arc::new(AtomicI64::new(T0));
    let c = clock.clone();
    let tokens = vec![
        (T_OWNER_A, caller(A, 0xd1, Role::Owner)),
        (T_DRIVER_A, caller(A, 0xd2, Role::Driver)),
        (T_OWNER_B, caller(B, 0xe1, Role::Owner)),
    ];
    let mut sessions = Sessions::default();
    for (t, c) in &tokens {
        sessions.insert(t, Session { household: c.household });
    }
    let api = Arc::new(Api::new(
        Arc::new(Dir(tokens)),
        Arc::new(NoStore),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst))),
        "1.0.0",
    ));
    let sessions = Arc::new(sessions);
    let app = match live {
        None => router(api.clone(), sessions),
        Some(l) => Router::new().merge(live::routes(api.clone(), sessions, l)).with_state(api.clone()),
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let serving = app.clone();
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, serving).await;
    });
    Harness { app, api, addr, clock, server }
}

fn car_uri(household: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{:032x}/cars/{CAR:032x}/{tail}", household.as_u128())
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

type Ws = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn open(addr: SocketAddr, household: HouseholdId, token: Option<&[u8]>) -> Result<Ws, WsError> {
    let mut req = format!("ws://{addr}{}", car_uri(household, "live")).into_client_request().expect("request");
    if let Some(t) = token {
        req.headers_mut().insert("authorization", HeaderValue::from_bytes(&[b"Bearer ".as_slice(), t].concat()).expect("header"));
    }
    connect_async(req).await.map(|(ws, _)| ws)
}

fn refused(r: Result<Ws, WsError>) -> StatusCode {
    match r {
        Err(WsError::Http(res)) => res.status(),
        Err(e) => panic!("expected an HTTP refusal, got {e}"),
        Ok(_) => panic!("the handshake was accepted"),
    }
}

/// The next text frame, within 3 s (pings and pongs are skipped).
async fn text(ws: &mut Ws) -> String {
    loop {
        match tokio::time::timeout(Duration::from_secs(3), ws.next()).await.expect("a frame in time") {
            Some(Ok(Message::Text(t))) => return t.to_string(),
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
            other => panic!("expected a text frame, got {other:?}"),
        }
    }
}

fn fix_json(s: &str) -> FixDto {
    serde_json::from_str(s).expect("fix json")
}

async fn publish(h: &Harness) -> StatusCode {
    call(&h.app, Method::POST, &car_uri(A, "fix"), T_DRIVER_A, FIX).await.0
}

/// A fix published by the household's on-duty driver device is returned by `GET .../fix` and arrives on an owner WebSocket
/// opened before the publish, and a WebSocket opened afterwards gets the current value first
#[tokio::test]
async fn server_relay_inv_001() {
    let h = harness(None).await;
    let mut early = open(h.addr, A, Some(T_OWNER_A)).await.expect("open");
    assert_eq!(text(&mut early).await, "null", "nothing relayed yet");
    assert_eq!(call(&h.app, Method::POST, &car_uri(A, "duty"), T_DRIVER_A, r#"{"on_duty":true}"#).await.0, StatusCode::OK);
    assert_eq!(publish(&h).await, StatusCode::OK);
    let want: FixDto = fix_json(FIX);
    assert_eq!(fix_json(&text(&mut early).await), want, "the early socket hears the publish");
    let (s, body) = call(&h.app, Method::GET, &car_uri(A, "fix"), T_OWNER_A, "").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(serde_json::from_slice::<FixDto>(&body).expect("dto"), want);
    let mut late = open(h.addr, A, Some(T_OWNER_A)).await.expect("open");
    assert_eq!(fix_json(&text(&mut late).await), want, "a later socket gets the current value first");
}

/// With duty closed and no find session, a publish is refused with 409 and nothing is held (`GET .../fix` 404, the WebSocket
/// sends null)
#[tokio::test]
async fn server_relay_inv_002() {
    let h = harness(None).await;
    let (s, body) = call(&h.app, Method::POST, &car_uri(A, "fix"), T_DRIVER_A, FIX).await;
    assert_eq!(s, StatusCode::CONFLICT);
    let problem: serde_json::Value = serde_json::from_slice(&body).expect("problem");
    assert_eq!(problem["type"], "urn:my-driver:problem:relay-closed");
    assert_eq!(call(&h.app, Method::GET, &car_uri(A, "fix"), T_OWNER_A, "").await.0, StatusCode::NOT_FOUND);
    let mut ws = open(h.addr, A, Some(T_OWNER_A)).await.expect("open");
    assert_eq!(text(&mut ws).await, "null");
    // Duty opened then closed again leaves nothing behind either.
    call(&h.app, Method::POST, &car_uri(A, "duty"), T_DRIVER_A, r#"{"on_duty":true}"#).await;
    assert_eq!(publish(&h).await, StatusCode::OK);
    assert_eq!(fix_json(&text(&mut ws).await), fix_json(FIX));
    call(&h.app, Method::POST, &car_uri(A, "duty"), T_DRIVER_A, r#"{"on_duty":false}"#).await;
    assert_eq!(text(&mut ws).await, "null", "closing duty clears the held fix");
    assert_eq!(call(&h.app, Method::GET, &car_uri(A, "fix"), T_OWNER_A, "").await.0, StatusCode::NOT_FOUND);
    assert_eq!(publish(&h).await, StatusCode::CONFLICT);
}

/// An owner's find session opens the gate outside duty and closes by itself after 15 minutes of injected-clock time through the
/// expire tick
#[tokio::test]
async fn server_relay_inv_003() {
    let h = harness(None).await;
    let clock = h.clock.clone();
    let tick = live::spawn_expiry(h.api.relay.clone(), Arc::new(move || Timestamp::from_unix_millis(clock.load(Ordering::SeqCst))), Duration::from_millis(10));
    assert_eq!(call(&h.app, Method::POST, &car_uri(A, "find"), T_OWNER_A, "").await.0, StatusCode::OK);
    assert_eq!(publish(&h).await, StatusCode::OK, "outside duty, a find opens the gate");
    let mut ws = open(h.addr, A, Some(T_OWNER_A)).await.expect("open");
    assert_eq!(fix_json(&text(&mut ws).await), fix_json(FIX));
    h.clock.store(T0 + 14 * 60 * 1000, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(call(&h.app, Method::GET, &car_uri(A, "fix"), T_OWNER_A, "").await.0, StatusCode::OK, "still open at 14 minutes");
    h.clock.store(T0 + 15 * 60 * 1000, Ordering::SeqCst);
    assert_eq!(text(&mut ws).await, "null", "the tick closes the find session and the subscriber hears it");
    assert_eq!(publish(&h).await, StatusCode::CONFLICT);
    // The owner can close a find early too.
    h.clock.store(T0 + 16 * 60 * 1000, Ordering::SeqCst);
    call(&h.app, Method::POST, &car_uri(A, "find"), T_OWNER_A, "").await;
    assert_eq!(publish(&h).await, StatusCode::OK);
    assert_eq!(fix_json(&text(&mut ws).await), fix_json(FIX));
    assert_eq!(call(&h.app, Method::POST, &car_uri(A, "find/close"), T_OWNER_A, "").await.0, StatusCode::OK);
    assert_eq!(text(&mut ws).await, "null");
    tick.abort();
}

/// A caller from another household, a driver subscribing or opening a find, and an owner publishing are each refused, and a
/// WebSocket handshake without a valid token is refused before the upgrade
#[tokio::test]
async fn server_relay_inv_004() {
    let h = harness(None).await;
    let post = |token: &'static [u8], tail: &'static str, body: &'static str| {
        let (app, uri) = (&h.app, car_uri(A, tail));
        async move { call(app, Method::POST, &uri, token, body).await }
    };
    // Another household's owner, on this household's path.
    assert_eq!(post(T_OWNER_B, "find", "").await.0, StatusCode::NOT_FOUND);
    assert_eq!(post(T_OWNER_B, "fix", FIX).await.0, StatusCode::NOT_FOUND);
    assert_eq!(refused(open(h.addr, A, Some(T_OWNER_B)).await), StatusCode::NOT_FOUND);
    // A driver cannot open a find or subscribe.
    assert_eq!(post(T_DRIVER_A, "find", "").await.0, StatusCode::FORBIDDEN);
    assert_eq!(post(T_DRIVER_A, "find/close", "").await.0, StatusCode::FORBIDDEN);
    assert_eq!(refused(open(h.addr, A, Some(T_DRIVER_A)).await), StatusCode::FORBIDDEN);
    // An owner cannot publish or change duty.
    assert_eq!(post(T_OWNER_A, "fix", FIX).await.0, StatusCode::FORBIDDEN);
    assert_eq!(post(T_OWNER_A, "duty", r#"{"on_duty":true}"#).await.0, StatusCode::FORBIDDEN);
    // No valid token: refused before the upgrade.
    assert_eq!(refused(open(h.addr, A, None).await), StatusCode::UNAUTHORIZED);
    assert_eq!(refused(open(h.addr, A, Some(b"nope")).await), StatusCode::UNAUTHORIZED);
    // Nothing of the refused calls reached the relay; bad bodies are refused, not stored.
    assert_eq!(h.api.relay.latest(HouseholdId::from_u128(CAR), Timestamp::from_unix_millis(T0)), None);
    call(&h.app, Method::POST, &car_uri(A, "duty"), T_DRIVER_A, r#"{"on_duty":true}"#).await;
    assert_eq!(post(T_DRIVER_A, "fix", r#"{"lat_microdeg":2000000000,"lon_microdeg":0,"accuracy_m":1,"at_ms":1}"#).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(post(T_DRIVER_A, "fix", "{").await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&h.app, Method::POST, &car_uri(A, "fix"), T_DRIVER_A, &"x".repeat(4096)).await.0, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(h.api.relay.latest(HouseholdId::from_u128(CAR), Timestamp::from_unix_millis(T0)), None);
}

/// The server pings an open WebSocket and closes one that stops answering, and a handshake over the per-household connection cap
/// is refused with 429
#[tokio::test]
async fn server_relay_inv_005() {
    let h = harness(Some(Arc::new(live::Live::new(2, Duration::from_millis(100), Duration::from_millis(300))))).await;
    // An answering client: reading answers every ping (the library replies on its own), and the connection stays open.
    let mut good = open(h.addr, A, Some(T_OWNER_A)).await.expect("open");
    assert_eq!(text(&mut good).await, "null");
    let pings = tokio::spawn(async move {
        let mut n = 0;
        let end = tokio::time::Instant::now() + Duration::from_millis(900);
        while let Ok(Some(Ok(m))) = tokio::time::timeout_at(end, good.next()).await {
            if matches!(m, Message::Ping(_)) {
                n += 1;
            }
        }
        (n, good)
    });
    // A silent client: connected, never read, so it never answers.
    let silent = open(h.addr, A, Some(T_OWNER_A)).await.expect("open");
    // Both slots are taken: the third handshake is refused with 429.
    assert_eq!(refused(open(h.addr, A, Some(T_OWNER_A)).await), StatusCode::TOO_MANY_REQUESTS);
    let (n, mut good) = pings.await.expect("join");
    assert!(n >= 3, "the server pinged the answering client {n} times");
    assert!(!matches!(tokio::time::timeout(Duration::from_millis(1), good.next()).await, Ok(None)), "the answering client was not closed");
    // The silent one was closed by the server: draining it ends in a close or the end of the stream.
    let mut silent = silent;
    let mut saw_ping = false;
    loop {
        match tokio::time::timeout(Duration::from_secs(3), silent.next()).await.expect("the server closed the silent socket") {
            Some(Ok(Message::Ping(_))) => saw_ping = true,
            Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
            Some(Ok(_)) => {}
        }
    }
    assert!(saw_ping, "the silent client was pinged before it was closed");
    // Its slot is free again.
    drop(silent);
    open(h.addr, A, Some(T_OWNER_A)).await.expect("a slot is free after the close");
    // A data frame from an owner is a policy violation: the server closes.
    let mut chatty = open(h.addr, A, Some(T_OWNER_A)).await.expect("open slot");
    assert_eq!(text(&mut chatty).await, "null");
    futures_util::SinkExt::send(&mut chatty, Message::Text("hi".into())).await.expect("send");
    loop {
        match tokio::time::timeout(Duration::from_secs(3), chatty.next()).await.expect("closed") {
            Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
            Some(Ok(_)) => {}
        }
    }
}

#[derive(Default)]
struct Recorder(std::sync::atomic::AtomicUsize);

impl ChunkStore for Recorder {
    fn store<'a>(&'a self, _: HouseholdId, _: &'a [u8]) -> BoxFuture<'a, Result<bool, md_server::routes::ApiError>> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Box::pin(async { Ok(true) })
    }
}

/// After several publishes no PostgreSQL table and no archive object contains the position
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_relay_inv_006() {
    use md_server::routes::{PgDirectory, PgState};
    use md_store_pg::{pool::connect, rls::migrate, store::PgStore};

    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let household = HouseholdId::from_u128((nanos << 8) | (1 << 127));
    let (owner, driver, car) = (DeviceId::from_u128(nanos | 1), DeviceId::from_u128(nanos | 2), (nanos << 4) | (1 << 126));
    let token = |n: usize| -> Vec<u8> {
        let mut raw = vec![0u8; n];
        getrandom::fill(&mut raw).expect("os random");
        raw.iter().flat_map(|b| format!("{b:02x}").into_bytes()).collect()
    };
    let (t_owner, t_driver) = (token(32), token(32));
    let pool = connect(&url, 8).expect("pool");
    migrate(&pool).await.expect("migrate");
    let store = PgStore::new(pool);
    let dir = PgDirectory::new(store.clone());
    for (d, role, t) in [(owner, "owner", &t_owner), (driver, "driver", &t_driver)] {
        store.enrol_device(household, d, role, &[2; 33]).await.expect("enrol");
        dir.issue_token(household, d, t).await.expect("token");
    }
    store.add_car(household, car).await.expect("car");
    let mut sessions = Sessions::default();
    for t in [&t_owner, &t_driver] {
        sessions.insert(t, Session { household });
    }
    let archive = Arc::new(Recorder::default());
    let api = Arc::new(
        Api::with_state(
            Arc::new(dir),
            Arc::new(PgState::new(store)),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])),
            Arc::new(md_relay::channel::Relay::new()),
            Arc::new(|| Timestamp::from_unix_millis(T0)),
            "1.0.0",
        )
        .with_archive(archive.clone()),
    );
    let app = router(api, Arc::new(sessions));
    let uri = |tail: &str| format!("/v1/households/{:032x}/cars/{car:032x}/{tail}", household.as_u128());
    assert_eq!(call(&app, Method::POST, &uri("duty"), &t_driver, r#"{"on_duty":true}"#).await.0, StatusCode::OK);
    for (i, lat) in [12_345_678, 12_345_679, 12_345_680].into_iter().enumerate() {
        let body = format!(r#"{{"lat_microdeg":{lat},"lon_microdeg":87654321,"accuracy_m":5,"at_ms":{}}}"#, T0 + i64::try_from(i).expect("small"));
        assert_eq!(call(&app, Method::POST, &uri("fix"), &t_driver, &body).await.0, StatusCode::OK);
    }
    assert_eq!(call(&app, Method::GET, &uri("fix"), &t_owner, "").await.0, StatusCode::OK, "the relay holds it in memory");

    // Every table, read as a role that sees all rows, holds none of the position (text or the binary form of the integers).
    let (client, conn) = tokio_postgres::connect(&url, tokio_postgres::NoTls).await.expect("connect");
    let conn = tokio::spawn(conn);
    let sees_all: bool = client.query_one("SELECT rolsuper OR rolbypassrls FROM pg_roles WHERE rolname = current_user", &[]).await.expect("role").get(0);
    assert!(sees_all, "the check role must bypass row level security, or the scan proves nothing");
    let mut needles = vec!["12345678".to_owned(), "87654321".to_owned(), "12345679".to_owned(), "12345680".to_owned()];
    for v in [12_345_678u32, 87_654_321] {
        needles.push(format!("{v:08x}"));
        needles.push(v.to_le_bytes().iter().map(|b| format!("{b:02x}")).collect());
    }
    let tables = client
        .query("SELECT table_schema, table_name FROM information_schema.tables WHERE table_type = 'BASE TABLE' AND table_schema NOT IN ('pg_catalog', 'information_schema')", &[])
        .await
        .expect("tables");
    let (mut seen_rows, mut seen_car) = (0usize, false);
    for t in &tables {
        let (schema, name): (String, String) = (t.get(0), t.get(1));
        let rows = client.query(&format!("SELECT x::text FROM \"{schema}\".\"{name}\" x"), &[]).await.expect("dump");
        for r in rows {
            let text: String = r.get(0);
            seen_rows += 1;
            seen_car |= text.contains(&format!("{car:032x}")[..8]);
            for n in &needles {
                assert!(!text.contains(n.as_str()), "table {name} holds the position ({n})");
            }
        }
    }
    assert!(seen_rows > 0 && seen_car, "the scan reads the rows (it saw {seen_rows}, the car row: {seen_car})");
    assert_eq!(archive.0.load(Ordering::SeqCst), 0, "no archive object was written");
    drop(client);
    conn.abort();
}
