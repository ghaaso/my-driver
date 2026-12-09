//! Tests of `md-x-int-srv-traffic` (TRAF-003, TRAF-005): drivers upload edge speed summaries to the running router; three cars
//! well under 40 % of the usual speed on one edge within 15 minutes raise a jam through md-traffic's `detect_jams`, and the
//! owner devices of the households whose own summaries covered that edge find a traffic notice in their outbox.

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::future::BoxFuture;
use md_identity::roles::Role;
use md_records::ports::{Appended, ServerSigner, Store, StoreError};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{Api, Caller, Directory, router},
    signing::Ed25519Signer,
    x_traffic::{SpeedSummary, SpeedUpload, SpeedUploadResponse},
};
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::{codec, dto::OutboxResponse};
use p256::ecdsa::VerifyingKey;
use tower::ServiceExt;

const START: i64 = 1_700_000_000_000;
const MIN: i64 = 60_000;
const ROAD: u64 = 7;
const SIDE_ROAD: u64 = 8;

#[derive(Default)]
struct MemStore(Mutex<HashMap<RecordId, Vec<u8>>>);

impl Store for MemStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut m = self.0.lock().unwrap_or_else(PoisonError::into_inner);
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
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).get(&id).cloned())
    }
    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

struct Dir(Vec<(Vec<u8>, Caller)>);

impl Directory for Dir {
    fn caller<'a>(&'a self, _household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move { self.0.iter().find(|(t, _)| ct_eq(t, token)).map(|(_, c)| *c) })
    }
    fn device_key(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async { None::<VerifyingKey> })
    }
    fn owns_car(&self, _household: HouseholdId, _car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn revoke(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn owner_devices(&self, household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async move { self.0.iter().filter(|(_, c)| c.household == household && c.role == Role::Owner).map(|(_, c)| c.device).collect() })
    }
}

/// Four households, each with an owner and a driver phone: A, B and C drive on the road, D only on a side road, E never.
struct World {
    app: Router,
    houses: Vec<HouseholdId>,
}

fn token(house: usize, role: &str) -> Vec<u8> {
    format!("token-{house}-{role}").into_bytes()
}

impl World {
    fn new() -> Self {
        static H: AtomicU64 = AtomicU64::new(0xC00);
        let base = H.fetch_add(16, Ordering::Relaxed);
        let houses: Vec<HouseholdId> = (0..5).map(|i| HouseholdId::from_u128(u128::from(base + i))).collect();
        let mut tokens = Vec::new();
        let mut sessions = Sessions::default();
        for (i, &house) in houses.iter().enumerate() {
            let n = u128::try_from(i).expect("small");
            for (role, role_id, dev) in [("owner", Role::Owner, 0x100 + n), ("driver", Role::Driver, 0x200 + n)] {
                let t = token(i, role);
                sessions.insert(&t, Session { household: house });
                tokens.push((t, Caller { household: house, device: DeviceId::from_u128(dev + u128::from(base) * 0x1000), role: role_id }));
            }
        }
        let now: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(|| Timestamp::from_unix_millis(START));
        let api = Arc::new(Api::new(
            Arc::new(Dir(tokens)),
            Arc::new(MemStore::default()),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            now,
            "1.0.0",
        ));
        World { app: router(api, Arc::new(sessions)), houses }
    }

    async fn call(&self, method: Method, house: HouseholdId, tail: &str, tok: &[u8], body: String) -> (StatusCode, Vec<u8>) {
        static N: AtomicU64 = AtomicU64::new(0);
        let req = Request::builder()
            .method(method)
            .uri(format!("/v1/households/{}/{tail}", codec::id_to_hex(house.as_u128())))
            .header("authorization", [b"Bearer ".as_slice(), tok].concat())
            .header("Idempotency-Key", format!("k{}", N.fetch_add(1, Ordering::Relaxed)))
            .body(Body::from(body))
            .expect("request");
        let res = self.app.clone().oneshot(req).await.expect("response");
        let status = res.status();
        (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
    }

    /// The driver of household `i` uploads `summaries`.
    async fn upload(&self, i: usize, summaries: Vec<SpeedSummary>) -> (StatusCode, Vec<u8>) {
        let body = serde_json::to_string(&SpeedUpload { city: "Lahore".to_owned(), summaries }).expect("json");
        self.call(Method::POST, self.houses[i], "traffic-speeds", &token(i, "driver"), body).await
    }

    async fn upload_ok(&self, i: usize, summaries: Vec<SpeedSummary>) -> SpeedUploadResponse {
        let (st, b) = self.upload(i, summaries).await;
        assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
        serde_json::from_slice(&b).expect("response")
    }

    /// The traffic notices in the outbox of household `i`'s owner.
    async fn notices(&self, i: usize) -> Vec<String> {
        let (st, b) = self.call(Method::GET, self.houses[i], "outbox", &token(i, "owner"), String::new()).await;
        assert_eq!(st, StatusCode::OK);
        serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices.into_iter().map(|n| n.body).collect()
    }
}

/// One slow summary: 15 km/h where 60 is usual (25 %), `ago` minutes before the server's clock.
fn slow(edge: u64, ago: i64) -> SpeedSummary {
    SpeedSummary { edge_id: edge, bucket: 34, at_ms: START - ago * MIN, speed_kmh: 15, usual_kmh: 60 }
}

#[tokio::test]
async fn int_srv_traffic_001() {
    let w = World::new();
    let first = w.upload_ok(0, vec![slow(ROAD, 5), slow(SIDE_ROAD, 5)]).await;
    assert_eq!(first, SpeedUploadResponse { accepted: 2, ignored: 0 });
    // The same summaries again were stored the first time: nothing is new.
    assert_eq!(w.upload_ok(0, vec![slow(ROAD, 5)]).await, SpeedUploadResponse { accepted: 0, ignored: 1 });
    // A summary over an hour old is ignored and counted.
    assert_eq!(w.upload_ok(0, vec![slow(ROAD, 90)]).await, SpeedUploadResponse { accepted: 0, ignored: 1 });
    // Malformed bodies are refused whole with 400.
    let bad = |f: fn(&mut SpeedSummary)| {
        let mut s = slow(ROAD, 1);
        f(&mut s);
        vec![s]
    };
    for summaries in [
        bad(|s| s.speed_kmh = 999),
        bad(|s| s.bucket = 96),
        bad(|s| s.usual_kmh = 0),
        bad(|s| s.at_ms = START + 10 * MIN),
        bad(|s| s.at_ms = -1),
        Vec::new(),
    ] {
        assert_eq!(w.upload(0, summaries).await.0, StatusCode::BAD_REQUEST);
    }
    for raw in [r#"{"city":"Lahore"}"#, r#"{"city":"","summaries":[]}"#, r#"{"city":"L","summaries":[],"x":1}"#, "not json"] {
        let (st, _) = w.call(Method::POST, w.houses[0], "traffic-speeds", &token(0, "driver"), raw.to_owned()).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{raw}");
    }
}

#[tokio::test]
async fn int_srv_traffic_002() {
    let w = World::new();
    // Two cars are not a jam; three cars within 15 minutes are.
    w.upload_ok(0, vec![slow(ROAD, 9)]).await;
    w.upload_ok(1, vec![slow(ROAD, 6)]).await;
    for i in 0..5 {
        assert!(w.notices(i).await.is_empty(), "no jam from two cars (household {i})");
    }
    w.upload_ok(2, vec![slow(ROAD, 3)]).await;
    for i in 0..3 {
        let notices = w.notices(i).await;
        assert_eq!(notices.len(), 1, "household {i}: {notices:?}");
        assert!(notices[0].contains("jam") && notices[0].contains("Lahore"), "{}", notices[0]);
    }
    // The same jam reported again is shown once.
    w.upload_ok(2, vec![slow(ROAD, 1)]).await;
    for i in 0..3 {
        assert_eq!(w.notices(i).await.len(), 1);
    }
}

#[tokio::test]
async fn int_srv_traffic_003() {
    let w = World::new();
    // D drove only on the side road; E never uploaded.
    w.upload_ok(3, vec![slow(SIDE_ROAD, 4)]).await;
    for i in 0..3 {
        w.upload_ok(i, vec![slow(ROAD, 3)]).await;
    }
    assert_eq!(w.notices(0).await.len(), 1);
    assert!(w.notices(3).await.is_empty(), "a household not on the road gets no notice");
    assert!(w.notices(4).await.is_empty(), "a household with no summaries gets no notice");
    // Cars at 45 % of the usual speed make no jam.
    let w = World::new();
    for i in 0..3 {
        w.upload_ok(i, vec![SpeedSummary { speed_kmh: 27, ..slow(ROAD, 3) }]).await;
    }
    assert!(w.notices(0).await.is_empty());
}

#[tokio::test]
async fn int_srv_traffic_004() {
    let w = World::new();
    let body = serde_json::to_string(&SpeedUpload { city: "Lahore".to_owned(), summaries: vec![slow(ROAD, 1)] }).expect("json");
    // A driver of household 0 on the path of household 1: 404, and nothing stored.
    let (st, _) = w.call(Method::POST, w.houses[1], "traffic-speeds", &token(0, "driver"), body.clone()).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    // The owner of the household: 403 (a wrong role); an owner of another household: 404 first.
    let (st, _) = w.call(Method::POST, w.houses[0], "traffic-speeds", &token(0, "owner"), body.clone()).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = w.call(Method::POST, w.houses[1], "traffic-speeds", &token(0, "owner"), body.clone()).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    // A token nobody knows is refused before the route.
    let (st, _) = w.call(Method::POST, w.houses[0], "traffic-speeds", b"no-such-token", body).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    // Nothing of the refused calls was stored: the same summary is new for the driver.
    assert_eq!(w.upload_ok(0, vec![slow(ROAD, 1)]).await, SpeedUploadResponse { accepted: 1, ignored: 0 });
}
