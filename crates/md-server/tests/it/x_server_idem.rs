//! Tests of `md-x-server-idem`: `Idempotency-Key` replay, waivers, time anchors, append-only chunk names and atomic notice
//! numbers, all against PostgreSQL (`MD_PG_URL`; run with `-- --include-ignored`). Every test uses fresh random ids.

use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use md_archive::objects::{Archive, ObjectId, StaticKeys, MemoryBackend};
use md_server::{
    auth::{Session, Sessions},
    routes::{Api, PgDirectory, PgState, ServerClock, idem::{Claim, EdgeStore, Stored, migrate_edge}, router},
    signing::{Ed25519Signer, TimeAnchor, verify_anchor},
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    ids::{DeviceId, HouseholdId},
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use tower::ServiceExt;

const NOW: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);
const IGNORE: &str = "needs MD_PG_URL (PostgreSQL); run with --include-ignored";
const HOUR_MS: i64 = 3_600_000;

fn url() -> String {
    std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run")
}

/// An id no other test (or earlier run) uses.
fn fresh() -> u128 {
    static N: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    ((nanos << 16) | u128::from(N.fetch_add(1, Ordering::Relaxed) + 1)) | (1 << 127)
}

fn token() -> Vec<u8> {
    let mut t = [0u8; 32];
    getrandom::fill(&mut t).expect("os random");
    t.iter().flat_map(|b| format!("{b:02x}").into_bytes()).collect()
}

/// One household with an owner and a driver device and a random bearer token for each.
struct Fixture {
    household: HouseholdId,
    owner: DeviceId,
    driver: DeviceId,
    t_owner: Vec<u8>,
    t_driver: Vec<u8>,
}

fn fixture() -> Fixture {
    let h = fresh();
    Fixture {
        household: HouseholdId::from_u128(h),
        owner: DeviceId::from_u128(h.wrapping_add(1)),
        driver: DeviceId::from_u128(h.wrapping_add(2)),
        t_owner: token(),
        t_driver: token(),
    }
}

struct Boot {
    app: Router,
    api: Arc<Api>,
    store: PgStore,
    state: Arc<PgState>,
}

/// A server over the database; `customise` can add an archive or the anchor signer before the router is built.
async fn boot(fixtures: &[&Fixture], customise: impl FnOnce(Api) -> Api) -> Boot {
    let pool = connect(&url(), 16).expect("pool");
    migrate(&pool).await.expect("migrate");
    migrate_edge(&pool).await.expect("migrate edge");
    let store = PgStore::new(pool);
    let dir = PgDirectory::new(store.clone());
    let state = Arc::new(PgState::new(store.clone()));
    let mut table = Sessions::default();
    for f in fixtures {
        for (device, role, t) in [(f.owner, "owner", &f.t_owner), (f.driver, "driver", &f.t_driver)] {
            store.enrol_device(f.household, device, role, b"unused-public-key").await.expect("enrol");
            dir.issue_token(f.household, device, t).await.expect("token");
            table.insert(t, Session { household: f.household });
        }
    }
    let api = Api::with_state(
        Arc::new(dir),
        state.clone(),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        Arc::new(|| NOW),
        "1.0.0",
    )
    .with_edge(state.clone());
    let api = Arc::new(customise(api));
    Boot { app: router(api.clone(), Arc::new(table)), api, store, state }
}

async fn call(app: &Router, uri: &str, token: &[u8], key: &str, body: &str) -> (StatusCode, Vec<u8>) {
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("authorization", [b"Bearer ".as_slice(), token].concat())
        .header("Idempotency-Key", key)
        .body(Body::from(body.to_owned()))
        .expect("request");
    let res = app.clone().oneshot(req).await.expect("response");
    let status = res.status();
    (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
}

fn uri(h: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(h.as_u128()))
}

fn waiver_body(reason: &str) -> String {
    serde_json::to_string(&WaiverRequest { instance_id: codec::id_to_hex(7), step: Some(1), reason: reason.to_owned() }).expect("json")
}

async fn waiver_rows(b: &Boot, household: HouseholdId) -> i64 {
    b.store
        .scoped(household, |tx| Box::pin(async move { Ok(tx.query_one("SELECT count(*) FROM md_waivers", &[]).await?.get(0)) }))
        .await
        .expect("count")
}

/// The same key and request sent twice give byte-identical responses and the handler's effect happens once
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_idem_inv_001() {
    let _ = IGNORE;
    let f = fixture();
    let b = boot(&[&f], |a| a).await;
    let path = uri(f.household, "waivers");
    let first = call(&b.app, &path, &f.t_owner, "key-1", &waiver_body("paid in cash")).await;
    let second = call(&b.app, &path, &f.t_owner, "key-1", &waiver_body("paid in cash")).await;
    assert_eq!(first.0, StatusCode::OK);
    assert_eq!(first, second, "status and body are identical");
    assert_eq!(waiver_rows(&b, f.household).await, 1, "the handler ran once");
    // A new key is a new request: it runs again.
    assert_eq!(call(&b.app, &path, &f.t_owner, "key-2", &waiver_body("paid in cash")).await.0, StatusCode::OK);
    assert_eq!(waiver_rows(&b, f.household).await, 2);
}

/// The same key with a different body is refused
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_idem_inv_002() {
    let f = fixture();
    let b = boot(&[&f], |a| a).await;
    let path = uri(f.household, "waivers");
    assert_eq!(call(&b.app, &path, &f.t_owner, "key-1", &waiver_body("one")).await.0, StatusCode::OK);
    let (s, body) = call(&b.app, &path, &f.t_owner, "key-1", &waiver_body("two")).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(String::from_utf8_lossy(&body).contains("urn:my-driver:problem:idempotency-key-reuse"));
    // Another device with the same key and body is a different request too: a stored answer is never shared across callers.
    let (s, _) = call(&b.app, &path, &f.t_driver, "key-1", &waiver_body("one")).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(waiver_rows(&b, f.household).await, 1);
}

/// An entry older than 72 hours is reaped, after which the key counts as new
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_idem_inv_003() {
    let f = fixture();
    let b = boot(&[&f], |a| a).await;
    let (h, hash, t0) = (f.household, [5u8; 32], NOW.unix_millis());
    let done = Stored { status: 200, content_type: "application/json".into(), body: b"{}".to_vec() };
    assert_eq!(b.state.claim(h, "k".into(), hash, t0).await.expect("claim"), Claim::New);
    assert_eq!(b.state.claim(h, "k".into(), hash, t0).await.expect("claim"), Claim::InFlight);
    b.state.complete(h, "k".into(), done.clone()).await.expect("complete");
    assert_eq!(b.state.claim(h, "k".into(), hash, t0 + 71 * HOUR_MS).await.expect("claim"), Claim::Replay(done.clone()));
    assert_eq!(b.state.reap(h, t0 + 71 * HOUR_MS).await.expect("reap"), 0);
    assert_eq!(b.state.reap(h, t0 + 73 * HOUR_MS).await.expect("reap"), 1);
    assert_eq!(b.state.claim(h, "k".into(), hash, t0 + 73 * HOUR_MS).await.expect("claim"), Claim::New, "the key counts as new");
    // The claim itself reaps, so a key older than 72 hours is new even when no reaper ran.
    b.state.complete(h, "k".into(), done).await.expect("complete");
    assert_eq!(b.state.claim(h, "k".into(), [6u8; 32], t0 + 146 * HOUR_MS).await.expect("claim"), Claim::New);
}

/// The waivers route accepts the household's owner and refuses a driver and another household's owner
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_idem_inv_004() {
    let (f, g) = (fixture(), fixture());
    let b = boot(&[&f, &g], |a| a).await;
    let path = uri(f.household, "waivers");
    assert_eq!(call(&b.app, &path, &f.t_driver, "k1", &waiver_body("x")).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&b.app, &path, &g.t_owner, "k2", &waiver_body("x")).await.0, StatusCode::FORBIDDEN);
    assert_eq!(waiver_rows(&b, f.household).await, 0);
    assert_eq!(call(&b.app, &path, &f.t_owner, "k3", &waiver_body("  ")).await.0, StatusCode::UNPROCESSABLE_ENTITY, "a reason is required");
    assert_eq!(call(&b.app, &path, &f.t_owner, "k4", &waiver_body("paid in cash")).await.0, StatusCode::OK);
    assert_eq!(waiver_rows(&b, f.household).await, 1);
    assert_eq!(waiver_rows(&b, g.household).await, 0, "the other household sees nothing");
}

/// An anchor from the anchors route verifies with the server's public key over the presented chain-head hash, and fails for a changed hash
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_idem_inv_005() {
    let f = fixture();
    let signer = Arc::new(Ed25519Signer::from_seed(&[11; 32]));
    let s2 = signer.clone();
    let b = boot(&[&f], move |a| a.with_anchor_signer(s2)).await;
    let head = [0x42u8; 32];
    let body = serde_json::to_string(&AnchorRequest { chain_head: codec::b64_encode(&head) }).expect("json");
    let (s, bytes) = call(&b.app, &uri(f.household, "anchors"), &f.t_driver, "a1", &body).await;
    assert_eq!(s, StatusCode::OK);
    let r: AnchorResponse = serde_json::from_slice(&bytes).expect("response");
    let anchor = |nonce: [u8; 32]| TimeAnchor {
        nonce,
        server_time: Timestamp::from_unix_millis(r.server_time_ms),
        radius_ms: r.radius_ms,
        signature: codec::b64_decode(&r.signature, "signature", 128).expect("signature"),
    };
    assert_eq!(codec::b64_decode(&r.chain_head, "chain_head", 32).expect("head"), head);
    assert_eq!(r.server_time_ms, NOW.unix_millis());
    assert!(verify_anchor(&signer.verifying_key(), &anchor(head)));
    let mut changed = head;
    changed[0] ^= 1;
    assert!(!verify_anchor(&signer.verifying_key(), &anchor(changed)));
    let short = serde_json::to_string(&AnchorRequest { chain_head: codec::b64_encode(&head[..8]) }).expect("json");
    assert_eq!(call(&b.app, &uri(f.household, "anchors"), &f.t_driver, "a2", &short).await.0, StatusCode::UNPROCESSABLE_ENTITY);
}

/// A chunk_id posted again with the same bytes is accepted as a repeat, and with different bytes is refused with 409 while the stored chunk is unchanged
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_idem_inv_006() {
    let f = fixture();
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).expect("os random");
    let archive = Arc::new(Archive::new(MemoryBackend::default(), StaticKeys(BTreeMap::from([(f.household.as_u128(), key)])), ServerClock(Arc::new(|| NOW))));
    let a2 = archive.clone();
    let b = boot(&[&f], move |a| a.with_archive(a2)).await;
    let body = |bytes: &[u8]| {
        serde_json::to_string(&ChunkUploadRequest { device_id: codec::id_to_hex(f.driver.as_u128()), chunk_id: codec::id_to_hex(0xc1), sealed: codec::b64_encode(bytes) }).expect("json")
    };
    let path = uri(f.household, "chunks");
    let stored = |b: &[u8]| serde_json::from_slice::<ChunkUploadResponse>(b).expect("response").stored;
    let (s, r) = call(&b.app, &path, &f.t_driver, "c1", &body(b"first bytes of the chunk")).await;
    assert!(s == StatusCode::OK && stored(&r));
    let (s, r) = call(&b.app, &path, &f.t_driver, "c2", &body(b"first bytes of the chunk")).await;
    assert!(s == StatusCode::OK && !stored(&r), "a repeat");
    let (s, _) = call(&b.app, &path, &f.t_driver, "c3", &body(b"other bytes, same chunk id")).await;
    assert_eq!(s, StatusCode::CONFLICT);
    let got = archive.get(f.household, ObjectId::of(b"first bytes of the chunk")).await.expect("get");
    assert_eq!(got.as_deref(), Some(b"first bytes of the chunk".as_slice()), "the stored chunk is unchanged");
    assert!(archive.get(f.household, ObjectId::of(b"other bytes, same chunk id")).await.expect("get").is_none(), "nothing stored for the refused bytes");
}

/// Notices queued concurrently for one device get distinct sequence numbers, and acking one leaves the other in the outbox
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_idem_inv_007() {
    let f = fixture();
    let b = boot(&[&f], |a| a).await;
    let tasks: Vec<_> = (0..8)
        .map(|i| {
            let (api, h, d) = (b.api.clone(), f.household, f.driver);
            tokio::spawn(async move { api.enqueue_notice(h, d, "normal", &format!("n{i}")).await })
        })
        .collect();
    for t in tasks {
        t.await.expect("task").expect("enqueue");
    }
    let outbox = |app: Router, h: HouseholdId, t: Vec<u8>| async move {
        let req = Request::builder().uri(uri(h, "outbox")).header("authorization", [b"Bearer ".as_slice(), &t].concat()).body(Body::empty()).expect("request");
        let res = app.oneshot(req).await.expect("response");
        serde_json::from_slice::<OutboxResponse>(&to_bytes(res.into_body(), usize::MAX).await.expect("body")).expect("outbox").notices
    };
    let seqs: Vec<u64> = outbox(b.app.clone(), f.household, f.t_driver.clone()).await.iter().map(|n| n.seq).collect();
    assert_eq!(seqs, (1..=8).collect::<Vec<_>>(), "eight distinct numbers, none skipped or shared");
    let ack = serde_json::to_string(&AckRequest { up_to_seq: 1 }).expect("json");
    assert_eq!(call(&b.app, &uri(f.household, "outbox/ack"), &f.t_driver, "ack-1", &ack).await.0, StatusCode::OK);
    let left: Vec<u64> = outbox(b.app.clone(), f.household, f.t_driver.clone()).await.iter().map(|n| n.seq).collect();
    assert_eq!(left, (2..=8).collect::<Vec<_>>());
}
