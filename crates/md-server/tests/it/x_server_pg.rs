//! Tests of `md-x-server-pg`: the server's state and directory in PostgreSQL (`MD_PG_URL`; run with `-- --include-ignored`).
//! A "restart" is a new pool, a new `Api` and a new router over the same database.

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use md_identity::roles::Role;
use md_records::{
    chain::{GENESIS, Hash},
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    tags::{Tag, TagOwner},
};
use md_server::{
    auth::{Session, Sessions},
    routes::{Api, PgDirectory, PgState, router},
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::{MIGRATIONS, migrate}, store::PgStore};
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use sha2::{Digest, Sha256};
use tower::ServiceExt;

const NOW: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);

fn url() -> String {
    std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run")
}

/// An id no other test (or earlier run) uses.
fn fresh() -> u128 {
    static N: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    ((nanos << 16) | u128::from(N.fetch_add(1, Ordering::Relaxed) + 1)) | (1 << 127)
}

fn dev_key(device: DeviceId) -> SigningKey {
    let mut seed = [3u8; 32];
    seed[0] = u8::try_from(device.as_u128() & 0xFF).expect("low byte");
    SigningKey::from_slice(&seed).expect("seed")
}

/// One household with an owner and a driver device, and a bearer token for each (random per run, never fixed in source).
struct Fixture {
    household: HouseholdId,
    owner: DeviceId,
    driver: DeviceId,
    t_owner: Vec<u8>,
    t_driver: Vec<u8>,
}

/// Header-safe token text from random bytes.
fn hex_text(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().flat_map(|b| format!("{b:02x}").into_bytes()).collect()
}

fn fixture() -> Fixture {
    let h = fresh();
    let mut t_owner = [0u8; 32];
    let mut t_driver = [0u8; 32];
    getrandom::fill(&mut t_owner).expect("os random");
    getrandom::fill(&mut t_driver).expect("os random");
    Fixture {
        household: HouseholdId::from_u128(h),
        owner: DeviceId::from_u128(fresh()),
        driver: DeviceId::from_u128(fresh()),
        t_owner: hex_text(&t_owner),
        t_driver: hex_text(&t_driver),
    }
}

struct Boot {
    app: Router,
    api: Arc<Api>,
    store: PgStore,
    dir: PgDirectory,
}

/// A server over the database with a fresh pool; `sessions` is (token, household) as the edge would know it.
async fn boot(sessions: &[(&[u8], HouseholdId)]) -> Boot {
    let pool = connect(&url(), 8).expect("pool");
    migrate(&pool).await.expect("migrate");
    let store = PgStore::new(pool);
    let dir = PgDirectory::new(store.clone());
    let mut table = Sessions::default();
    for (t, h) in sessions {
        table.insert(t, Session { household: *h });
    }
    let api = Arc::new(Api::with_state(
        Arc::new(dir.clone()),
        Arc::new(PgState::new(store.clone())),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        Arc::new(|| NOW),
        "1.0.0",
    ));
    Boot { app: router(api.clone(), Arc::new(table)), api, store, dir }
}

/// Enrols the fixture's two devices and issues their tokens.
async fn enrol(b: &Boot, f: &Fixture) {
    for (device, role, token) in [(f.owner, "owner", &f.t_owner), (f.driver, "driver", &f.t_driver)] {
        let key = dev_key(device).verifying_key().to_sec1_bytes();
        b.store.enrol_device(f.household, device, role, &key).await.expect("enrol");
        b.dir.issue_token(f.household, device, token).await.expect("token");
    }
}

async fn boot_fixture(f: &Fixture) -> Boot {
    boot(&[(&f.t_owner, f.household), (&f.t_driver, f.household)]).await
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

fn record(device: DeviceId, seq: u64, prev: Hash, household: HouseholdId) -> Envelope {
    let mut e = Envelope {
        id: RecordId::new(device, Seq::new(seq)),
        lamport: seq,
        prev_hash: prev,
        schema_version: 1,
        tag: Tag::new(TagOwner::Records, 0),
        household,
        author: AuthorId(1),
        key: KeyId(1),
        rule_version: 1,
        times: TimeFields { elapsed_realtime_ms: seq, boot_id: 1, wall: NOW, gnss: None, last_anchor: None },
        place: None,
        tree_head_seen: None,
        payload: vec![0x81, 0x01],
        signature: Vec::new(),
    };
    let sig: Signature = dev_key(device).sign(&e.signing_bytes().expect("bytes"));
    e.signature = sig.to_bytes().to_vec();
    e
}

fn upload_body(device: DeviceId, household: HouseholdId, n: u64) -> String {
    let mut prev = GENESIS;
    let mut records = Vec::new();
    for seq in 1..=n {
        let e = record(device, seq, prev, household);
        prev = e.hash().expect("hash");
        records.push(codec::record_to_wire(&e).expect("wire"));
    }
    serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(device.as_u128()), first_seq: 1, records, seen_head: None }).expect("json")
}

fn uri(h: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(h.as_u128()))
}

async fn upload(app: &Router, f: &Fixture, device: DeviceId, token: &[u8], n: u64) {
    let (s, _) = call(app, Method::POST, &uri(f.household, "records"), token, &upload_body(device, f.household, n)).await;
    assert_eq!(s, StatusCode::OK);
}

/// The record ids the owner pulls, in the order the server returns them.
async fn pulled(app: &Router, f: &Fixture, query: &str) -> Vec<RecordId> {
    let (s, b) = call(app, Method::GET, &format!("{}{query}", uri(f.household, "records")), &f.t_owner, "").await;
    assert_eq!(s, StatusCode::OK);
    let page: PullResponse = serde_json::from_slice(&b).expect("pull");
    page.records
        .iter()
        .map(|r| Envelope::decode(&codec::b64_decode(r, "record", codec::MAX_RECORD_BYTES).expect("b64")).expect("envelope").id)
        .collect()
}

fn ids(device: DeviceId, seqs: std::ops::RangeInclusive<u64>) -> Vec<RecordId> {
    seqs.map(|s| RecordId::new(device, Seq::new(s))).collect()
}

/// Owns item 1: records uploaded through the router are returned by pull in the same acceptance order, with the upload times,
/// by a new `Api` over the same database (the state survives a restart).
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_pg_inv_001() {
    let f = fixture();
    let first = boot_fixture(&f).await;
    enrol(&first, &f).await;
    upload(&first.app, &f, f.owner, &f.t_owner, 3).await;
    upload(&first.app, &f, f.driver, &f.t_driver, 2).await;
    let mut want = ids(f.owner, 1..=3);
    want.extend(ids(f.driver, 1..=2));
    assert_eq!(pulled(&first.app, &f, "").await, want);
    drop(first);

    let second = boot_fixture(&f).await;
    assert_eq!(pulled(&second.app, &f, "").await, want, "same records, same order after a restart");
    // The same upload again is idempotent and adds nothing.
    upload(&second.app, &f, f.owner, &f.t_owner, 3).await;
    assert_eq!(pulled(&second.app, &f, "").await, want);
    let (s, b) = call(&second.app, Method::GET, &uri(f.household, "sync-status"), &f.t_owner, "").await;
    assert_eq!(s, StatusCode::OK);
    let status: SyncStatusResponse = serde_json::from_slice(&b).expect("status");
    assert_eq!(status.devices.len(), 2);
    assert!(status.devices.iter().all(|d| d.last_upload_ms == Some(NOW.unix_millis())));
    let (s, b) = call(&second.app, Method::GET, &uri(f.household, "tree-head"), &f.t_owner, "").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(codec::tree_head_from_wire(&serde_json::from_slice(&b).expect("head")).expect("decode").0.size, 5);
}

/// Owns item 2: the PostgreSQL `Directory` answers per household. With two households in one database, pull for one never
/// returns the other's records, and a device, car or token of one household is unknown in the other.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_pg_inv_002() {
    let (a, b) = (fixture(), fixture());
    let app = boot(&[(&a.t_owner, a.household), (&a.t_driver, a.household), (&b.t_owner, b.household), (&b.t_driver, b.household)]).await;
    enrol(&app, &a).await;
    enrol(&app, &b).await;
    app.store.add_car(a.household, 0xca).await.expect("car");
    upload(&app.app, &a, a.owner, &a.t_owner, 2).await;
    upload(&app.app, &b, b.owner, &b.t_owner, 4).await;
    assert_eq!(pulled(&app.app, &a, "").await, ids(a.owner, 1..=2));
    assert_eq!(pulled(&app.app, &b, "").await, ids(b.owner, 1..=4));
    let rows = app.store.list_after(a.household, 0, 100).await.expect("list");
    assert_eq!(rows.len(), 2, "household A's list holds only A's records");

    use md_server::routes::Directory;
    assert!(app.dir.device_key(a.household, a.owner).await.is_some());
    assert!(app.dir.device_key(a.household, b.owner).await.is_none(), "B's device is not A's");
    assert!(app.dir.owns_car(a.household, 0xca).await);
    assert!(!app.dir.owns_car(b.household, 0xca).await, "A's car is not B's");
    assert!(app.dir.caller(a.household, &b.t_owner).await.is_none(), "B's token does not resolve inside A");
    let caller = app.dir.caller(b.household, &b.t_owner).await.expect("own token resolves");
    assert_eq!((caller.household, caller.device, caller.role), (b.household, b.owner, Role::Owner));

    // The edge session table wrongly maps B's token to A: still refused.
    let forged = boot(&[(&b.t_owner, a.household)]).await;
    assert_eq!(call(&forged.app, Method::GET, &uri(a.household, "records"), &b.t_owner, "").await.0, StatusCode::UNAUTHORIZED);
}

/// Owns item 3: `PgStore::list_after` returns a household's records in acceptance order after a position, paged. A push
/// token, a queued notice and its acknowledgement also survive a restart.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_pg_inv_003() {
    let f = fixture();
    let first = boot_fixture(&f).await;
    enrol(&first, &f).await;
    upload(&first.app, &f, f.owner, &f.t_owner, 3).await;
    upload(&first.app, &f, f.driver, &f.t_driver, 2).await;
    let positions = |rows: &[(u64, Vec<u8>)]| rows.iter().map(|(p, _)| *p).collect::<Vec<_>>();
    let page1 = first.store.list_after(f.household, 0, 2).await.expect("page 1");
    assert_eq!(positions(&page1), [1, 2]);
    let page2 = first.store.list_after(f.household, 2, 2).await.expect("page 2");
    assert_eq!(positions(&page2), [3, 4]);
    let page3 = first.store.list_after(f.household, 4, 2).await.expect("page 3");
    assert_eq!(positions(&page3), [5]);
    assert!(first.store.list_after(f.household, 5, 2).await.expect("end").is_empty());
    let ids_of = |rows: &[(u64, Vec<u8>)]| rows.iter().map(|(_, b)| Envelope::decode(b).expect("envelope").id).collect::<Vec<_>>();
    let mut all = ids_of(&page1);
    all.extend(ids_of(&page2));
    all.extend(ids_of(&page3));
    let mut want = ids(f.owner, 1..=3);
    want.extend(ids(f.driver, 1..=2));
    assert_eq!(all, want);
    assert_eq!(pulled(&first.app, &f, "?cursor=3").await, want[3..], "pull continues after a position");

    let tok = serde_json::to_string(&PushTokenRequest { channel: "fcm".into(), token: "abc123".into() }).expect("json");
    let own = format!("/v1/devices/{}/push-token", codec::id_to_hex(f.driver.as_u128()));
    assert_eq!(call(&first.app, Method::PUT, &own, &f.t_driver, &tok).await.0, StatusCode::OK);
    first.api.enqueue_notice(f.household, f.driver, "info", "one").await.expect("notice");
    first.api.enqueue_notice(f.household, f.driver, "info", "two").await.expect("notice");
    let outbox = |app: &Router, token: Vec<u8>| {
        let (app, path) = (app.clone(), uri(f.household, "outbox"));
        async move {
            let (s, b) = call(&app, Method::GET, &path, &token, "").await;
            assert_eq!(s, StatusCode::OK);
            serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices.into_iter().map(|n| (n.seq, n.body)).collect::<Vec<_>>()
        }
    };
    assert_eq!(outbox(&first.app, f.t_driver.clone()).await, [(1, "one".to_owned()), (2, "two".to_owned())]);
    let ack = serde_json::to_string(&AckRequest { up_to_seq: 1 }).expect("json");
    assert_eq!(call(&first.app, Method::POST, &uri(f.household, "outbox/ack"), &f.t_driver, &ack).await.0, StatusCode::OK);
    drop(first);

    let second = boot_fixture(&f).await;
    assert_eq!(second.store.push_token(f.household, f.driver).await.expect("push"), Some(("fcm".to_owned(), "abc123".to_owned())));
    assert_eq!(outbox(&second.app, f.t_driver.clone()).await, [(2, "two".to_owned())], "the ack and the queue survive");
    assert!(outbox(&second.app, f.t_owner.clone()).await.is_empty(), "a caller reads only its own outbox");
}

/// Owns item 4: every new table is a migration in md-store-pg's range with ENABLE and FORCE row level security and the
/// `household_isolation` policy, the queries run as the non-owner role, and a revoked device's token is refused after a restart.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_pg_inv_004() {
    let f = fixture();
    let first = boot_fixture(&f).await;
    enrol(&first, &f).await;
    let approval = codec::b64_encode(&record(f.owner, 1, GENESIS, f.household).encode().expect("encode"));
    let body = serde_json::to_string(&RevokeDeviceRequest { approval_record: approval }).expect("json");
    let target = format!("/v1/devices/{}", codec::id_to_hex(f.driver.as_u128()));
    assert_eq!(call(&first.app, Method::GET, &uri(f.household, "outbox"), &f.t_driver, "").await.0, StatusCode::OK);
    assert_eq!(call(&first.app, Method::DELETE, &target, &f.t_owner, &body).await.0, StatusCode::OK);
    assert_eq!(call(&first.app, Method::GET, &uri(f.household, "outbox"), &f.t_driver, "").await.0, StatusCode::UNAUTHORIZED);
    drop(first);
    let second = boot_fixture(&f).await;
    assert_eq!(call(&second.app, Method::GET, &uri(f.household, "outbox"), &f.t_driver, "").await.0, StatusCode::UNAUTHORIZED, "still refused after a restart");
    assert_eq!(call(&second.app, Method::GET, &uri(f.household, "outbox"), &f.t_owner, "").await.0, StatusCode::OK);

    // The migrations are numbered in the md-store-pg range and the range's `used` counts them.
    let range = md_wire::pg_migrations::RANGES.iter().find(|r| r.area == "md-store-pg").expect("range");
    assert_eq!(usize::try_from(range.used).expect("small"), MIGRATIONS.len());
    // Every table the migrations create is bound by RLS (ENABLE and FORCE) with the `household_isolation` policy, for a role that
    // is neither superuser nor BYPASSRLS.
    let (client, conn) = tokio_postgres::connect(&url(), tokio_postgres::NoTls).await.expect("connect");
    let driver = tokio::spawn(conn);
    for table in ["md_records", "md_acceptance", "md_devices", "md_cars", "md_tokens", "md_upload_times", "md_push_tokens", "md_notices", "md_acks"] {
        let row = client
            .query_one("SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = $1 AND relkind = 'r'", &[&table])
            .await
            .expect(table);
        assert_eq!((row.get::<_, bool>(0), row.get::<_, bool>(1)), (true, true), "{table}");
        let policies: i64 = client.query_one("SELECT count(*) FROM pg_policies WHERE tablename = $1 AND policyname = 'household_isolation'", &[&table]).await.expect(table).get(0);
        assert_eq!(policies, 1, "{table}");
    }
    let bypass: bool = client.query_one("SELECT rolbypassrls OR rolsuper FROM pg_roles WHERE rolname = 'md_app'", &[]).await.expect("role").get(0);
    assert!(!bypass, "the adapter role is bound by RLS");
    drop(client);
    driver.await.expect("join").expect("connection");
}

/// Owns item 5: the tokens table holds only SHA-256 hashes, never the presented token bytes (and the in-memory `Api::new`
/// the other md-server tests use still builds). A direct read as the non-owner role sees the hash and nothing else of the token.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_pg_inv_005() {
    let f = fixture();
    let app = boot_fixture(&f).await;
    enrol(&app, &f).await;
    let (mut client, conn) = tokio_postgres::connect(&url(), tokio_postgres::NoTls).await.expect("connect");
    let driver = tokio::spawn(conn);
    let tx = client.transaction().await.expect("begin");
    tx.batch_execute("SET LOCAL ROLE md_app").await.expect("role");
    tx.query_one("SELECT set_config('app.household_id', $1, true)", &[&format!("{:032x}", f.household.as_u128())]).await.expect("tenant");
    let columns: Vec<String> = tx
        .query("SELECT column_name FROM information_schema.columns WHERE table_name = 'md_tokens' ORDER BY column_name", &[])
        .await
        .expect("columns")
        .iter()
        .map(|r| r.get(0))
        .collect();
    assert_eq!(columns, ["device_id", "expires_ms", "household_id", "token_hash"], "no column can hold a token (expires_ms is a time)");
    let stored: Vec<Vec<u8>> = tx.query("SELECT token_hash FROM md_tokens", &[]).await.expect("rows").iter().map(|r| r.get(0)).collect();
    assert_eq!(stored.len(), 2);
    for token in [&f.t_owner, &f.t_driver] {
        assert!(!stored.contains(token), "the presented bytes are not stored");
        assert!(stored.iter().all(|h| h.len() == 32));
        assert!(stored.contains(&Sha256::digest(token).to_vec()), "the SHA-256 is stored");
    }
    tx.rollback().await.expect("rollback");
    drop(client);
    driver.await.expect("join").expect("connection");
    // The tokens work, and the in-memory constructor still exists for the other tests.
    assert_eq!(call(&app.app, Method::GET, &uri(f.household, "outbox"), &f.t_driver, "").await.0, StatusCode::OK);
    let _ = md_server::routes::MemState::new(Arc::new(NoStore));
}

struct NoStore;
impl md_records::ports::Store for NoStore {
    fn append(&self, _: RecordId, _: &[u8]) -> Result<md_records::ports::Appended, md_records::ports::StoreError> {
        Err(md_records::ports::StoreError::Unavailable)
    }
    fn get(&self, _: RecordId) -> Result<Option<Vec<u8>>, md_records::ports::StoreError> {
        Ok(None)
    }
    fn last_seq(&self, _: DeviceId) -> Result<Option<Seq>, md_records::ports::StoreError> {
        Ok(None)
    }
}
