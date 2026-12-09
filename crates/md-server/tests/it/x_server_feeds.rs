//! Tests of `md-x-server-feeds`: the fuel-price and traffic feeds (ADR-004 SRV-31, SRV-18). Feeds are fetched only from a
//! local stub on 127.0.0.1; no PostgreSQL is needed (the outbox is the in-memory one), so nothing here is ignored.

use std::{
    net::SocketAddr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicI64, Ordering},
    },
    time::Duration,
};

use axum::{
    Router,
    body::{Body, to_bytes},
    extract::State,
    http::{Method, Request, StatusCode},
    routing::get,
};
use futures_util::future::BoxFuture;
use md_fuel::{
    events::{CaptureStamp, CapturedPhoto, ElapsedMs, FuelEvent, FuelEventDraft, Millilitres, PhotoHash, PhotoSource},
    price::PriceVerdict,
    odometer::OdometerKm,
    vehicles::{DriverId, FuelType, VehicleId},
};
use md_identity::roles::Role;
use md_records::ports::{Appended, Store, StoreError};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    feeds::{Fetcher, spawn_traffic},
    routes::{Api, Caller, Directory, router},
    signing::Ed25519Signer,
};
use md_types::{
    geometry::{LatLon, Latitude, Longitude, Metres},
    ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
    money::Money,
    time::Timestamp,
};
use md_wire::dto::FuelPricesResponse;
use p256::ecdsa::VerifyingKey;
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const CAR: u128 = 0xca;
const OWNER_DEVICE: u128 = 0xd1;
const T0: i64 = 1_700_000_000_000;
const T_OWNER: &[u8] = b"token-owner-a";
const T_DRIVER: &[u8] = b"token-driver-a";
/// The car stands at 12.345678 N, 87.654321 E.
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
    fn owner_devices(&self, household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async move { if household == A { vec![DeviceId::from_u128(OWNER_DEVICE)] } else { Vec::new() } })
    }
}

fn caller(device: u128, role: Role) -> Caller {
    Caller { household: A, device: DeviceId::from_u128(device), role }
}

struct Harness {
    app: Router,
    api: Arc<Api>,
}

fn harness() -> Harness {
    let clock = Arc::new(AtomicI64::new(T0));
    let tokens = vec![(T_OWNER, caller(OWNER_DEVICE, Role::Owner)), (T_DRIVER, caller(0xd2, Role::Driver))];
    let mut sessions = Sessions::default();
    for (t, c) in &tokens {
        sessions.insert(t, Session { household: c.household });
    }
    let api = Arc::new(Api::new(
        Arc::new(Dir(tokens)),
        Arc::new(NoStore),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        Arc::new(move || Timestamp::from_unix_millis(clock.load(Ordering::SeqCst))),
        "1.0.0",
    ));
    Harness { app: router(api.clone(), Arc::new(sessions)), api }
}

async fn call(app: &Router, method: Method, uri: &str, token: Option<&[u8]>, body: &str) -> (StatusCode, Vec<u8>) {
    let mut req = Request::builder().method(method).uri(uri).header("Idempotency-Key", "k-1");
    if let Some(t) = token {
        req = req.header("authorization", [b"Bearer ".as_slice(), t].concat());
    }
    let res = app.clone().oneshot(req.body(Body::from(body.to_owned())).expect("request")).await.expect("response");
    let status = res.status();
    (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
}

fn car_uri(tail: &str) -> String {
    format!("/v1/households/{:032x}/cars/{CAR:032x}/{tail}", A.as_u128())
}

type Answer = Arc<Mutex<(StatusCode, Vec<u8>)>>;

/// A local feed source whose answer the test changes.
struct Stub {
    answer: Answer,
    addr: SocketAddr,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Stub {
    async fn start(body: &str) -> Stub {
        let answer = Arc::new(Mutex::new((StatusCode::OK, body.as_bytes().to_vec())));
        let app = Router::new()
            .route(
                "/feed",
                get(|State(a): State<Answer>| async move {
                    let (s, b) = a.lock().expect("lock").clone();
                    (s, b)
                }),
            )
            .with_state(answer.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub { answer, addr, task }
    }

    fn set(&self, status: StatusCode, body: &[u8]) {
        *self.answer.lock().expect("lock") = (status, body.to_vec());
    }

    fn fetcher(&self) -> Fetcher {
        Fetcher::new(&format!("http://{}/feed", self.addr)).expect("loopback http is allowed")
    }
}

fn pt(lat: i32, lon: i32) -> LatLon {
    LatLon::new(Latitude::from_e7(lat).expect("lat"), Longitude::from_e7(lon).expect("lon"))
}

fn fuel_event(amount_paise: i64) -> FuelEvent {
    let photo = |n: u8| CapturedPhoto { hash: PhotoHash([n; 32]), source: PhotoSource::InAppCamera };
    FuelEvent::record(FuelEventDraft {
        id: EventId::from_u128(1),
        vehicle: VehicleId::from_u128(1),
        driver: DriverId::from_u128(1),
        litres: Millilitres::from_litres(30),
        amount: Money::from_minor(amount_paise),
        fuel_type: FuelType::Petrol,
        full: true,
        odometer_km: OdometerKm::new(1000),
        odometer_photo: photo(1),
        pump_photo: photo(2),
        receipt_photo: None,
        capture: CaptureStamp { elapsed: ElapsedMs(0), at: Timestamp::from_unix_millis(T0), location: pt(0, 0), accuracy: Metres::new(5), mock_location: false },
    })
    .expect("event")
}

fn prices(rows: &str) -> String {
    format!(r#"{{"prices":[{rows}]}}"#)
}

const PETROL_300: &str = r#"{"fuel_type":"petrol","effective_from_ms":1699000000000,"per_litre_paise":30000}"#;

async fn served(h: &Harness) -> (StatusCode, Option<FuelPricesResponse>) {
    let (s, b) = call(&h.app, Method::GET, "/v1/fuel-prices", Some(T_OWNER), "").await;
    (s, serde_json::from_slice(&b).ok())
}

/// A price list fetched from a local fake endpoint is served by `GET /v1/fuel-prices`, and `PriceList::check` on a fuel event uses it
#[tokio::test]
async fn server_feeds_inv_001() {
    let h = harness();
    let stub = Stub::start(&prices(PETROL_300)).await;
    assert_eq!(served(&h).await.0, StatusCode::NOT_FOUND, "no list before the first fetch");
    assert_eq!(h.api.feeds.price_check(&fuel_event(900_000)), PriceVerdict::NoList);
    assert_eq!(call(&h.app, Method::GET, "/v1/fuel-prices", None, "").await.0, StatusCode::UNAUTHORIZED);

    h.api.feeds.refresh_fuel(&stub.fetcher(), Timestamp::from_unix_millis(T0)).await.expect("fetch");
    let (status, body) = served(&h).await;
    assert_eq!(status, StatusCode::OK);
    let body = body.expect("dto");
    assert_eq!(body.fetched_at_ms, T0);
    assert_eq!((body.prices[0].fuel_type.as_str(), body.prices[0].per_litre_paise), ("petrol", 30000));
    // any signed-in device reads it, the driver's too
    assert_eq!(call(&h.app, Method::GET, "/v1/fuel-prices", Some(T_DRIVER), "").await.0, StatusCode::OK);

    // 30 L at PKR 300 is exactly the notified price; one paisa more per litre-total is above it
    assert_eq!(h.api.feeds.price_check(&fuel_event(900_000)), PriceVerdict::Within);
    assert_eq!(h.api.feeds.price_check(&fuel_event(1_000_000)), PriceVerdict::Above { notified: Money::from_minor(30000) });
}

/// A failing or malformed fetch keeps the previous list
#[tokio::test]
async fn server_feeds_inv_002() {
    let h = harness();
    let stub = Stub::start(&prices(PETROL_300)).await;
    let source = stub.fetcher();
    let t = |ms| Timestamp::from_unix_millis(ms);
    h.api.feeds.refresh_fuel(&source, t(T0)).await.expect("first fetch");
    let (_, good) = served(&h).await;
    assert!(good.is_some());

    let big = format!(r#"{{"prices":[{PETROL_300}],"pad":"{}"}}"#, "x".repeat(2 * 1024 * 1024));
    let bad: Vec<(StatusCode, Vec<u8>)> = vec![
        (StatusCode::INTERNAL_SERVER_ERROR, prices(PETROL_300).into_bytes()),
        (StatusCode::OK, b"not json".to_vec()),
        (StatusCode::OK, prices("").into_bytes()),
        (StatusCode::OK, prices(r#"{"fuel_type":"coal","effective_from_ms":1,"per_litre_paise":5}"#).into_bytes()),
        (StatusCode::OK, prices(r#"{"fuel_type":"petrol","effective_from_ms":1,"per_litre_paise":0}"#).into_bytes()),
        (StatusCode::OK, prices(r#"{"fuel_type":"petrol","effective_from_ms":-1,"per_litre_paise":5}"#).into_bytes()),
        (StatusCode::OK, prices(r#"{"fuel_type":"petrol","effective_from_ms":1,"per_litre_paise":5,"extra":1}"#).into_bytes()),
        (StatusCode::OK, prices(&format!("{PETROL_300},{PETROL_300}")).into_bytes()),
        // one good row beside a bad one: the whole list is refused
        (StatusCode::OK, prices(&format!(r#"{PETROL_300},{{"fuel_type":"cng","effective_from_ms":1,"per_litre_paise":99999999}}"#)).into_bytes()),
        (StatusCode::OK, big.into_bytes()),
    ];
    for (i, (status, body)) in bad.iter().enumerate() {
        stub.set(*status, body);
        assert!(h.api.feeds.refresh_fuel(&source, t(T0 + 1000)).await.is_err(), "case {i} is refused");
        assert_eq!(served(&h).await.1, good, "case {i} keeps the previous list");
    }
    // a source that is gone
    drop(stub);
    assert!(h.api.feeds.refresh_fuel(&source, t(T0 + 1000)).await.is_err());
    assert_eq!(served(&h).await.1, good);

    // feed urls: https, or http on loopback only
    assert!(Fetcher::new("http://example.com/prices").is_err());
    assert!(Fetcher::new("ftp://127.0.0.1/prices").is_err());
    assert!(Fetcher::new("https://example.com/prices").is_ok());
}

fn item(kind: &str, lat_e7: i32, lon_e7: i32, at_ms: i64) -> String {
    format!(r#"{{"kind":"{kind}","location":{{"type":"point","lat_e7":{lat_e7},"lon_e7":{lon_e7}}},"city":"Lahore","at_ms":{at_ms},"source":"stub"}}"#)
}

fn items(rows: &[String]) -> String {
    format!(r#"{{"items":[{}]}}"#, rows.join(","))
}

async fn notices(h: &Harness) -> Vec<md_wire::dto::NoticeDto> {
    h.api.state.outbox(A, DeviceId::from_u128(OWNER_DEVICE)).await.expect("outbox")
}

/// A traffic item relevant to a car with an open gate produces one owner alert in the outbox, while an irrelevant or duplicate
/// item produces none
#[tokio::test]
async fn server_feeds_inv_003() {
    let h = harness();
    let stub = Stub::start("").await;
    let source = stub.fetcher();
    // the car is at 123_456_780 / 876_543_210 (e7); a gate that never opened queues nothing, whatever the feed says
    let near = item("jam", 123_456_780, 876_543_210, T0 - 60_000);
    let near_again = item("jam", 123_457_780, 876_543_210, T0 - 30_000); // about 11 m away, 30 s later: the same incident
    let far = item("accident", 300_000_000, 700_000_000, T0 - 60_000);
    let city_only = r#"{"kind":"protest","location":{"type":"city"},"city":"Lahore","at_ms":1699999990000,"source":"stub"}"#.to_owned();
    stub.set(StatusCode::OK, items(&[near.clone(), near_again, far, city_only]).as_bytes());
    assert_eq!(h.api.feeds.traffic_pass(&h.api, &source).await.expect("pass"), 0, "no car, no alert");

    assert_eq!(call(&h.app, Method::POST, &car_uri("duty"), Some(T_DRIVER), r#"{"on_duty":true}"#).await.0, StatusCode::OK);
    assert_eq!(call(&h.app, Method::POST, &car_uri("fix"), Some(T_DRIVER), FIX).await.0, StatusCode::OK);
    assert_eq!(h.api.feeds.traffic_pass(&h.api, &source).await.expect("pass"), 1, "one alert for the incident, reported twice");
    let got = notices(&h).await;
    assert_eq!(got.len(), 1);
    assert!(got[0].body.contains("jam near Lahore"), "{}", got[0].body);
    assert_eq!(got[0].tier, "urgent");
    // the same feed again is not told again
    assert_eq!(h.api.feeds.traffic_pass(&h.api, &source).await.expect("pass"), 0);
    assert_eq!(notices(&h).await.len(), 1);

    // an expired item is not delivered; and with the gate closed (duty off) nothing is queued
    let old = format!(
        r#"{{"kind":"closure","location":{{"type":"point","lat_e7":123456780,"lon_e7":876543210}},"city":"Lahore","at_ms":{},"expires_at_ms":{},"source":"stub"}}"#,
        T0 - 7_200_000,
        T0 - 3_600_000
    );
    stub.set(StatusCode::OK, items(&[old]).as_bytes());
    assert_eq!(h.api.feeds.traffic_pass(&h.api, &source).await.expect("pass"), 0);
    assert_eq!(call(&h.app, Method::POST, &car_uri("duty"), Some(T_DRIVER), r#"{"on_duty":false}"#).await.0, StatusCode::OK);
    stub.set(StatusCode::OK, items(&[item("closure", 123_456_780, 876_543_210, T0 - 1000)]).as_bytes());
    assert_eq!(h.api.feeds.traffic_pass(&h.api, &source).await.expect("pass"), 0, "the gate is closed");
    assert_eq!(notices(&h).await.len(), 1);

    // a malformed document changes nothing and queues nothing
    stub.set(StatusCode::OK, br#"{"items":[{"kind":"jam"}]}"#);
    assert!(h.api.feeds.traffic_pass(&h.api, &source).await.is_err());
    assert_eq!(notices(&h).await.len(), 1);
}

/// With the traffic source down or not configured, uploads and pulls answer exactly as before
#[tokio::test]
async fn server_feeds_inv_004() {
    async fn answers(h: &Harness) -> Vec<(StatusCode, Vec<u8>)> {
        let up = format!(r#"{{"device_id":"{:032x}","first_seq":1,"records":[]}}"#, OWNER_DEVICE);
        let records = format!("/v1/households/{:032x}/records", A.as_u128());
        vec![
            call(&h.app, Method::POST, &records, Some(T_OWNER), &up).await,
            call(&h.app, Method::GET, &records, Some(T_OWNER), "").await,
            call(&h.app, Method::GET, "/v1/min-version", None, "").await,
            call(&h.app, Method::GET, "/v1/fuel-prices", Some(T_OWNER), "").await,
        ]
    }
    let before = answers(&harness()).await;
    assert!(before.iter().all(|(s, _)| !s.is_server_error()), "{before:?}");

    // a source that is down (nothing listens on port 1) with the job running every 20 ms, and a source that answers 500
    let down = harness();
    let dead = Arc::new(Fetcher::new("http://127.0.0.1:1/feed").expect("loopback"));
    let job = spawn_traffic(down.api.feeds.clone(), down.api.clone(), dead, Duration::from_millis(20));
    let stub = Stub::start("").await;
    stub.set(StatusCode::INTERNAL_SERVER_ERROR, b"down");
    let broken = harness();
    let job2 = spawn_traffic(broken.api.feeds.clone(), broken.api.clone(), Arc::new(stub.fetcher()), Duration::from_millis(20));
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(answers(&down).await, before);
    assert_eq!(answers(&broken).await, before);
    assert!(!job.is_finished() && !job2.is_finished(), "a failing source does not stop the job");
    job.abort();
    job2.abort();
}
