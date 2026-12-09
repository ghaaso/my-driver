//! Owner unit: md-x-int-drv-feed. Tests of `GET /v1/households/{h}/driver-feed?cursor=` (K-D5): a driver reads the owner-written
//! records addressed to it, the cursor advances, nothing else is served, and the refusals (owner 403, other household 404,
//! malformed cursor 400). Records are signed envelopes uploaded through the running router, as the phones do.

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
use md_records::{
    chain::GENESIS,
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    ports::{Appended, ServerSigner, Store, StoreError},
};
use md_rewards::x_record_kinds::{GoalAccepted, GoalProposed};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{Api, Caller, Directory, router},
    signing::Ed25519Signer,
};
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::{codec, dto::UploadRequest};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const B: HouseholdId = HouseholdId::from_u128(0xb);
const OWNER_A: DeviceId = DeviceId::from_u128(0xd1);
const DRIVER_A: DeviceId = DeviceId::from_u128(0xd2);
const OWNER_B: DeviceId = DeviceId::from_u128(0xe1);
const DRIVER_B: DeviceId = DeviceId::from_u128(0xe2);
const T_OWNER_A: &[u8] = b"token-owner-a";
const T_DRIVER_A: &[u8] = b"token-driver-a";
const T_OWNER_B: &[u8] = b"token-owner-b";
const T_DRIVER_B: &[u8] = b"token-driver-b";
const START: i64 = 1_700_000_000_000;

fn dev_key(device: DeviceId) -> SigningKey {
    let mut seed = [5u8; 32];
    seed[0] = u8::try_from(device.as_u128() & 0xFF).expect("low byte");
    SigningKey::from_slice(&seed).expect("seed")
}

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

struct Dir(Vec<(&'static [u8], Caller)>);

impl Directory for Dir {
    fn caller<'a>(&'a self, _household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move { self.0.iter().find(|(t, _)| ct_eq(t, token)).map(|(_, c)| *c) })
    }
    fn device_key(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async move { self.0.iter().any(|(_, c)| c.household == household && c.device == device).then(|| *dev_key(device).verifying_key()) })
    }
    fn owns_car(&self, _household: HouseholdId, _car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn revoke(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn device_role(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<Role>> {
        Box::pin(async move { self.0.iter().find(|(_, c)| c.household == household && c.device == device).map(|(_, c)| c.role) })
    }
}

fn times(n: u64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: 5_000 + n, boot_id: 0xB007, wall: Timestamp::from_unix_millis(START + i64::try_from(n).expect("small")), gnss: None, last_anchor: None }
}

/// One device's signed chain of records, written below md-core (the tests need no domain rule, only authors and kinds).
struct Writer {
    house: HouseholdId,
    device: DeviceId,
    last: Option<Envelope>,
    unsent: Vec<Envelope>,
    first_unsent: u64,
}

impl Writer {
    fn new(house: HouseholdId, device: DeviceId) -> Self {
        Self { house, device, last: None, unsent: Vec::new(), first_unsent: 1 }
    }

    /// Appends a record of `kind` to the device's chain and returns its wire bytes.
    fn write<K: md_records::kind::RecordKind>(&mut self, kind: &K) -> Vec<u8> {
        let (seq, lamport, prev) = match &self.last {
            None => (1, 1, GENESIS),
            Some(l) => (l.id.seq().get() + 1, l.lamport + 1, l.hash().expect("hash")),
        };
        let mut env = Envelope::new(RecordId::new(self.device, Seq::new(seq)), lamport, prev, self.house, AuthorId(1), KeyId(1), 1, times(seq), None, None, kind).expect("envelope");
        let sig: Signature = dev_key(self.device).sign(&env.signing_bytes().expect("bytes"));
        env.signature = sig.to_bytes().to_vec();
        let bytes = env.encode().expect("encode");
        self.last = Some(env.clone());
        self.unsent.push(env);
        bytes
    }

    fn body(&mut self) -> String {
        let records = self.unsent.drain(..).map(|e| codec::record_to_wire(&e).expect("wire")).collect::<Vec<_>>();
        let first_seq = self.first_unsent;
        self.first_unsent += u64::try_from(records.len()).expect("small");
        serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(self.device.as_u128()), first_seq, records, seen_head: None }).expect("json")
    }
}

struct Server {
    app: Router,
}

impl Server {
    fn new() -> Self {
        let tokens = vec![
            (T_OWNER_A, Caller { household: A, device: OWNER_A, role: Role::Owner }),
            (T_DRIVER_A, Caller { household: A, device: DRIVER_A, role: Role::Driver }),
            (T_OWNER_B, Caller { household: B, device: OWNER_B, role: Role::Owner }),
            (T_DRIVER_B, Caller { household: B, device: DRIVER_B, role: Role::Driver }),
        ];
        let mut sessions = Sessions::default();
        for (t, c) in &tokens {
            sessions.insert(t, Session { household: c.household });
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
        Self { app: router(api, Arc::new(sessions)) }
    }

    async fn call(&self, method: Method, house: HouseholdId, tail: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
        static N: AtomicU64 = AtomicU64::new(0);
        let req = Request::builder()
            .method(method)
            .uri(format!("/v1/households/{}/{tail}", codec::id_to_hex(house.as_u128())))
            .header("authorization", [b"Bearer ".as_slice(), token].concat())
            .header("Idempotency-Key", format!("k{}", N.fetch_add(1, Ordering::Relaxed)))
            .body(Body::from(body.to_owned()))
            .expect("request");
        let res = self.app.clone().oneshot(req).await.expect("response");
        let status = res.status();
        (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
    }

    async fn upload(&self, w: &mut Writer, token: &[u8]) {
        let body = w.body();
        let (st, b) = self.call(Method::POST, w.house, "records", token, &body).await;
        assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    }

    /// The driver-feed answer: status and parsed body.
    async fn feed(&self, house: HouseholdId, token: &[u8], cursor: Option<&str>) -> (StatusCode, serde_json::Value) {
        let tail = cursor.map_or_else(|| "driver-feed".to_owned(), |c| format!("driver-feed?cursor={c}"));
        let (st, b) = self.call(Method::GET, house, &tail, token, "").await;
        (st, serde_json::from_slice(&b).expect("json"))
    }
}

fn proposed(goal: u64) -> GoalProposed {
    GoalProposed { goal, metric: 0, target: 10, at: Timestamp::from_unix_millis(START) }
}

fn records_of(v: &serde_json::Value) -> Vec<Vec<u8>> {
    v["records"].as_array().expect("records").iter().map(|r| codec::b64_decode(r.as_str().expect("text"), "record", 1 << 20).expect("b64")).collect()
}

fn cursor_of(v: &serde_json::Value) -> String {
    v["cursor"].as_str().expect("cursor").to_owned()
}

/// int_drv_feed_001: a driver of the household reads the owner-written records addressed to drivers; the cursor advances, so a second call returns only newer ones.
#[tokio::test]
async fn int_drv_feed_001() {
    let s = Server::new();
    let mut owner = Writer::new(A, OWNER_A);
    let one = owner.write(&proposed(1));
    let two = owner.write(&proposed(2));
    s.upload(&mut owner, T_OWNER_A).await;

    let (st, v) = s.feed(A, T_DRIVER_A, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(records_of(&v), vec![one, two.clone()], "both records, as stored, in log order");
    let cursor = cursor_of(&v);
    assert_eq!(cursor, "2");

    let (st, v) = s.feed(A, T_DRIVER_A, Some(&cursor)).await;
    assert_eq!(st, StatusCode::OK);
    assert!(records_of(&v).is_empty(), "nothing newer yet");
    assert_eq!(cursor_of(&v), cursor);

    let three = owner.write(&proposed(3));
    s.upload(&mut owner, T_OWNER_A).await;
    let (st, v) = s.feed(A, T_DRIVER_A, Some(&cursor)).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(records_of(&v), vec![three], "only the newer record");
    assert_eq!(cursor_of(&v), "3");
    // An empty cursor is the start.
    let (_, v) = s.feed(A, T_DRIVER_A, Some("")).await;
    assert_eq!(records_of(&v).len(), 3);
}

/// int_drv_feed_002: records not addressed to drivers (another kind, a driver's own record) and records of other households are absent.
#[tokio::test]
async fn int_drv_feed_002() {
    let s = Server::new();
    let mut owner = Writer::new(A, OWNER_A);
    let mut driver = Writer::new(A, DRIVER_A);
    let mut other_owner = Writer::new(B, OWNER_B);
    let served = owner.write(&proposed(1));
    owner.write(&GoalAccepted { goal: 1, at: Timestamp::from_unix_millis(START) }); // an owner record of a kind not addressed to drivers
    driver.write(&proposed(9)); // the right kind, written by the driver device
    let other = other_owner.write(&proposed(7));
    s.upload(&mut owner, T_OWNER_A).await;
    s.upload(&mut driver, T_DRIVER_A).await;
    s.upload(&mut other_owner, T_OWNER_B).await;

    let (st, v) = s.feed(A, T_DRIVER_A, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(records_of(&v), vec![served.clone()], "only the owner's addressed record");
    assert!(!records_of(&v).contains(&other));

    let (st, v) = s.feed(B, T_DRIVER_B, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(records_of(&v), vec![other], "the other household's driver reads its own household's record only");
}

/// int_drv_feed_003: the owner is refused 403; a caller of another household gets 404 with the not-found body and no records.
#[tokio::test]
async fn int_drv_feed_003() {
    let s = Server::new();
    let mut owner = Writer::new(A, OWNER_A);
    owner.write(&proposed(1));
    s.upload(&mut owner, T_OWNER_A).await;

    let (st, v) = s.feed(A, T_OWNER_A, None).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert!(v.get("records").is_none());

    for token in [T_DRIVER_B, T_OWNER_B] {
        let (st, v) = s.feed(A, token, None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert_eq!(v["type"], "urn:my-driver:problem:not-found");
        assert!(v.get("records").is_none());
    }
}

/// int_drv_feed_004: a malformed cursor is refused 400 and nothing is returned.
#[tokio::test]
async fn int_drv_feed_004() {
    let s = Server::new();
    let mut owner = Writer::new(A, OWNER_A);
    owner.write(&proposed(1));
    s.upload(&mut owner, T_OWNER_A).await;

    for bad in ["abc", "-1", "1.5", "0x10", "99999999999999999999999"] {
        let (st, v) = s.feed(A, T_DRIVER_A, Some(bad)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "cursor {bad}");
        assert!(v.get("records").is_none(), "cursor {bad}");
        assert!(v.get("cursor").is_none(), "cursor {bad}");
    }
}
