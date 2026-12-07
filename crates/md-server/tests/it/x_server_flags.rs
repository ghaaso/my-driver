//! Tests of `md-x-server-flags` (ADR-004 SRV-29, SRV-16; ADR-009 AD-8 conflict 7): the server's flag pass raises notices to owner
//! devices only, through the owner watchdog, and keeps flag state per household in PostgreSQL (`MD_PG_URL`; run with
//! `-- --include-ignored`).

use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicI64, AtomicU64, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::future::BoxFuture;
use md_flags::{
    citations::{CitationError, EvidenceKind},
    engine::{FlagKind, IntegrityLevel, Observation},
    evidence_gap::{CloseEvent, Party, Subject},
    packages::{Anchors, EvidencePackage, Proofs},
};
use md_identity::roles::Role;
use md_notify::tiers::Kind;
use md_records::{
    chain::{GENESIS, Hash},
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    merkle::TreeHead,
    ports::{Appended, ServerSigner, Store, StoreError},
    tags::{Tag, TagOwner},
};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{
        Api, Caller, Directory, PgDirectory, PgState, ServerState, router,
        flags::{EvidenceReader, FlagStore, Flags, HouseholdEvidence, MemFlagStore, StoredFlag, evaluate},
        idem::{MIGRATIONS, migrate_edge},
    },
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    ids::{DeviceId, EventId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const OWNER_A: DeviceId = DeviceId::from_u128(0xd1);
const DRIVER_A: DeviceId = DeviceId::from_u128(0xd2);
const OWNER_A2: DeviceId = DeviceId::from_u128(0xd3);
const T_OWNER_A: &[u8] = b"token-owner-a";
const T_DRIVER_A: &[u8] = b"token-driver-a";
const T_OWNER_A2: &[u8] = b"token-owner-a2";
const START: i64 = 1_700_000_000_000;
const MIN: i64 = 60_000;
const CAR: u128 = 0xca;
const IGNORE: &str = "needs MD_PG_URL (PostgreSQL); run with --include-ignored";

fn dev_key(device: DeviceId) -> SigningKey {
    let mut seed = [3u8; 32];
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
    fn owns_car(&self, _household: HouseholdId, car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async move { car == CAR })
    }
    fn revoke(&self, _household: HouseholdId, _device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
    }
    fn owner_devices(&self, household: HouseholdId) -> BoxFuture<'_, Vec<DeviceId>> {
        Box::pin(async move { self.0.iter().filter(|(_, c)| c.household == household && c.role == Role::Owner).map(|(_, c)| c.device).collect() })
    }
}

struct Server {
    app: Router,
    api: Arc<Api>,
    flags: Arc<Flags>,
    clock: Arc<AtomicI64>,
}

impl Server {
    fn advance(&self, ms: i64) {
        self.clock.fetch_add(ms, Ordering::SeqCst);
    }

    async fn call(&self, method: Method, uri: &str, token: &[u8], body: &str) -> (StatusCode, Vec<u8>) {
        static N: AtomicU64 = AtomicU64::new(0);
        let key = format!("k{}", N.fetch_add(1, Ordering::Relaxed));
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("authorization", [b"Bearer ".as_slice(), token].concat())
            .header("Idempotency-Key", key)
            .body(Body::from(body.to_owned()))
            .expect("request");
        let res = self.app.clone().oneshot(req).await.expect("response");
        let status = res.status();
        (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
    }

    async fn duty(&self, on: bool) {
        let path = uri(A, &format!("cars/{}/duty", codec::id_to_hex(CAR)));
        let (st, _) = self.call(Method::POST, &path, T_DRIVER_A, &format!("{{\"on_duty\":{on}}}")).await;
        assert_eq!(st, StatusCode::OK);
    }

    async fn driver_uploads(&self, from: u64, to: u64) {
        let (st, b) = self.call(Method::POST, &uri(A, "records"), T_DRIVER_A, &upload_body(DRIVER_A, A, from, to, None)).await;
        assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    }

    /// The bodies of the notices one device holds.
    async fn notices(&self, token: &[u8]) -> Vec<String> {
        let (st, b) = self.call(Method::GET, &uri(A, "outbox"), token, "").await;
        assert_eq!(st, StatusCode::OK);
        serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices.into_iter().map(|n| n.body).collect()
    }

    async fn head(&self) -> TreeHeadDto {
        let (st, b) = self.call(Method::GET, &uri(A, "tree-head"), T_OWNER_A, "").await;
        assert_eq!(st, StatusCode::OK);
        serde_json::from_slice(&b).expect("head")
    }
}

fn server(reader: Option<EvidenceReader>) -> Server {
    let tokens = vec![
        (T_OWNER_A, Caller { household: A, device: OWNER_A, role: Role::Owner }),
        (T_DRIVER_A, Caller { household: A, device: DRIVER_A, role: Role::Driver }),
        (T_OWNER_A2, Caller { household: A, device: OWNER_A2, role: Role::Owner }),
    ];
    let mut sessions = Sessions::default();
    for (t, c) in &tokens {
        sessions.insert(t, Session { household: c.household });
    }
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let mut flags = Flags::new(Arc::new(MemFlagStore::default()));
    if let Some(r) = reader {
        flags = flags.with_reader(r);
    }
    let flags = Arc::new(flags);
    let api = Arc::new(
        Api::new(
            Arc::new(Dir(tokens)),
            Arc::new(MemStore::default()),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst))),
            "1.0.0",
        )
        .with_flags(flags.clone()),
    );
    Server { app: router(api.clone(), Arc::new(sessions)), api, flags, clock }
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
        times: TimeFields { elapsed_realtime_ms: seq, boot_id: 1, wall: Timestamp::from_unix_millis(START), gnss: None, last_anchor: None },
        place: None,
        tree_head_seen: None,
        payload: vec![0x81, 0x01],
        signature: Vec::new(),
    };
    let sig: Signature = dev_key(device).sign(&e.signing_bytes().expect("bytes"));
    e.signature = sig.to_bytes().to_vec();
    e
}

fn upload_body(device: DeviceId, household: HouseholdId, from: u64, to: u64, seen: Option<TreeHeadDto>) -> String {
    let mut prev = GENESIS;
    let mut records = Vec::new();
    for seq in 1..=to {
        let e = record(device, seq, prev, household);
        prev = e.hash().expect("hash");
        if seq >= from {
            records.push(codec::record_to_wire(&e).expect("wire"));
        }
    }
    serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(device.as_u128()), first_seq: from, records, seen_head: seen }).expect("json")
}

fn uri(h: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(h.as_u128()))
}

/// One evidence observation the default reader never produces, so the evidence part of a pass has something to raise.
fn chain_break_reader() -> EvidenceReader {
    Arc::new(|_, _| HouseholdEvidence {
        observations: vec![Observation::new(FlagKind::ChainBreak, Timestamp::from_unix_millis(5), IntegrityLevel::None, vec![RecordId::new(DRIVER_A, Seq::new(1))])],
        ..HouseholdEvidence::default()
    })
}

/// server_flags_inv_001: a car on duty with no upload past the threshold (injected clock) raises one NoLocation notice for each owner device, and an upload before the threshold raises none.
#[tokio::test]
async fn server_flags_inv_001() {
    let s = server(None);
    s.duty(true).await;
    s.advance(15 * MIN);
    assert_eq!(s.flags.sweep(&s.api).await, 1, "one household has a duty open");
    assert!(s.notices(T_OWNER_A).await.is_empty(), "exactly at the threshold is not past it");
    s.advance(1);
    s.flags.sweep(&s.api).await;
    for owner in [T_OWNER_A, T_OWNER_A2] {
        assert_eq!(s.notices(owner).await.len(), 1, "one notice for each owner device");
    }
    assert!(s.notices(T_DRIVER_A).await.is_empty(), "never to the driver");
    s.advance(MIN);
    s.flags.sweep(&s.api).await;
    assert_eq!(s.notices(T_OWNER_A).await.len(), 1, "the same silence is not notified again");

    // An upload before the threshold: no notice, and the silence is measured from the upload.
    let s = server(None);
    s.duty(true).await;
    s.advance(14 * MIN);
    s.driver_uploads(1, 1).await;
    s.advance(14 * MIN);
    s.flags.sweep(&s.api).await;
    assert!(s.notices(T_OWNER_A).await.is_empty(), "28 minutes on duty but 14 since the upload");
    s.advance(2 * MIN);
    s.flags.sweep(&s.api).await;
    assert_eq!(s.notices(T_OWNER_A).await.len(), 1, "16 minutes since the upload");
    // Duty off: the silence ends and the flag closes with its time; with no duty a sweep has nothing to look at.
    s.duty(false).await;
    let closed = s.flags.close_times(A).await.expect("close times");
    assert_eq!(closed.len(), 1);
    assert_eq!(closed.values().next().map(|t| t.unix_millis()), Some(START + 30 * MIN));
    assert_eq!(s.flags.sweep(&s.api).await, 0);
}

/// server_flags_inv_002: the same observation raised twice inside the dedupe window gives one notice, and notices beyond the per-owner rate limit are held as md-notify defines.
#[tokio::test]
async fn server_flags_inv_002() {
    let s = server(None);
    let raise = || s.flags.observe(&s.api, A, Kind::NoLocation, DRIVER_A, "x");
    assert_eq!(raise().await, 2, "the first raise reaches both owner devices");
    s.advance(10 * MIN);
    assert_eq!(raise().await, 0, "the same observation inside the window is counted in the first push");
    s.advance(19 * MIN);
    assert_eq!(raise().await, 0, "29 minutes after the first is still inside the 30-minute window");
    for owner in [T_OWNER_A, T_OWNER_A2] {
        assert_eq!(s.notices(owner).await.len(), 1, "one notice per owner for the whole window");
    }
    s.advance(2 * MIN);
    assert_eq!(raise().await, 2, "past the window a new push leaves");
    assert_eq!(s.notices(T_OWNER_A).await.len(), 2);
    // Another kind about the same driver is its own group.
    assert_eq!(s.flags.observe(&s.api, A, Kind::HardIntegrityFlag, DRIVER_A, "y").await, 2);
}

/// server_flags_inv_003: the sweep and the post-upload pass over the same evidence give the same notices, with no duplicate when both run.
#[tokio::test]
async fn server_flags_inv_003() {
    async fn run(order: &[bool]) -> Vec<Vec<String>> {
        let s = server(Some(chain_break_reader()));
        s.duty(true).await;
        s.advance(16 * MIN);
        for &sweep in order {
            if sweep {
                s.flags.sweep(&s.api).await;
            } else {
                let envs = s.api.state.records(A).await.expect("records");
                s.flags.after_upload(&s.api, A, &envs).await;
            }
        }
        let mut out = Vec::new();
        for t in [T_OWNER_A, T_OWNER_A2] {
            let mut bodies = s.notices(t).await;
            bodies.sort();
            out.push(bodies);
        }
        out
    }
    let sweep_only = run(&[true]).await;
    assert_eq!(sweep_only[0].len(), 2, "one NoLocation and one hard-integrity notice");
    assert_eq!(run(&[false]).await, sweep_only, "the post-upload pass alone gives the same notices");
    assert_eq!(run(&[true, false, true, false]).await, sweep_only, "both, in any order and repeated, give no duplicate");
    assert_eq!(run(&[false, true]).await, sweep_only);

    // The evidence is untrusted and checked as the phone checks it: a package that does not verify raises nothing and is counted.
    let broken = EvidencePackage {
        flag: EventId::from_u128(1),
        kind: FlagKind::ChainBreak,
        grade: md_flags::engine::grade(FlagKind::ChainBreak, IntegrityLevel::None),
        level: IntegrityLevel::None,
        at: Timestamp::from_unix_millis(5),
        reason: String::new(),
        records: Vec::new(),
        anchors: Anchors { before: Timestamp::from_unix_millis(1), after: Timestamp::from_unix_millis(9) },
        sent_to_driver: false,
        proofs: Proofs { records: Vec::new(), head: TreeHead { size: 0, root: [0; 32] }, employer_head: TreeHead { size: 0, root: [0; 32] }, consistency: Vec::new() },
    };
    let closed = CloseEvent::close(Subject::Day(EventId::from_u128(7)), Timestamp::from_unix_millis(0), vec![EventId::from_u128(8)]);
    let input = HouseholdEvidence {
        observations: vec![Observation::new(FlagKind::ChainBreak, Timestamp::from_unix_millis(5), IntegrityLevel::None, Vec::new())],
        packages: vec![broken],
        closes: vec![closed],
    };
    let out = evaluate(&input, Timestamp::from_unix_millis(3 * 86_400_000));
    assert!(out.flags.is_empty(), "no flag from evidence that fails its check");
    assert_eq!(out.rejected, 2, "the observation without evidence and the package that does not verify");
    assert_eq!(out.gaps.len(), 1, "the evidence-gap digest lists the close with evidence still pending after 2 days");
}

/// server_flags_inv_004: a sweep never adds a record to the household log (log size and root unchanged).
#[tokio::test]
async fn server_flags_inv_004() {
    let s = server(Some(chain_break_reader()));
    s.driver_uploads(1, 2).await;
    s.duty(true).await;
    let (before, records_before) = (s.head().await, s.api.state.records(A).await.expect("records"));
    s.advance(20 * MIN);
    s.flags.sweep(&s.api).await;
    s.flags.after_upload(&s.api, A, &records_before).await;
    assert!(!s.notices(T_OWNER_A).await.is_empty(), "the sweep did raise notices");
    let (after, records_after) = (s.head().await, s.api.state.records(A).await.expect("records"));
    assert_eq!((before.size, &before.root), (after.size, &after.root));
    assert_eq!(records_before, records_after, "the log holds the same records");
    assert_eq!(after.size, 2);
}

/// server_flags_inv_005: flag open and close times are stored per household and another household's app-role session cannot read them.
#[tokio::test]
#[ignore = "needs MD_PG_URL (PostgreSQL); run with --include-ignored"]
async fn server_flags_inv_005() {
    let _ = IGNORE;
    static N: AtomicU64 = AtomicU64::new(0);
    let fresh = || {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        ((nanos << 16) | u128::from(N.fetch_add(1, Ordering::Relaxed) + 1)) | (1 << 127)
    };
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run");
    let pool = connect(&url, 8).expect("pool");
    migrate(&pool).await.expect("migrate");
    migrate_edge(&pool).await.expect("migrate edge");
    // The area's range counts the migrations, and the flag table is bound by RLS (ENABLE and FORCE) with the policy.
    let range = md_wire::pg_migrations::RANGES.iter().find(|r| r.area == "md-server-edge").expect("range");
    assert_eq!(usize::try_from(range.used).expect("small"), MIGRATIONS.len());
    assert_eq!(MIGRATIONS.last().map(|m| m.0), Some(2003));
    let (client, conn) = tokio_postgres::connect(&url, tokio_postgres::NoTls).await.expect("connect");
    let driver = tokio::spawn(conn);
    let row = client.query_one("SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = 'md_server_flags' AND relkind = 'r'", &[]).await.expect("table");
    assert!(row.get::<_, bool>(0) && row.get::<_, bool>(1), "ENABLE and FORCE row level security");
    let policy = client.query_opt("SELECT 1 FROM pg_policies WHERE tablename = 'md_server_flags' AND policyname = 'household_isolation'", &[]).await.expect("policy");
    assert!(policy.is_some(), "the household_isolation policy");
    driver.abort();

    let store = PgStore::new(pool);
    let state = Arc::new(PgState::new(store.clone()));
    let (mine, other) = (HouseholdId::from_u128(fresh()), HouseholdId::from_u128(fresh()));
    let (drv, rec) = (DeviceId::from_u128(fresh()), RecordId::new(DeviceId::from_u128(fresh()), Seq::new(3)));
    let id = EventId::from_u128(fresh());
    let (opened, closed) = (Timestamp::from_unix_millis(START), Timestamp::from_unix_millis(START + 40 * 86_400_000));
    let flag = StoredFlag { id, kind: "ChainBreak".to_owned(), driver: drv, opened, closed: None, cites: vec![rec] };
    assert!(state.open(mine, flag.clone()).await.expect("open"), "new");
    assert!(!state.open(mine, flag.clone()).await.expect("open again"), "a second open of the same flag is a no-op");
    assert!(state.close(mine, id, closed).await.expect("close"));
    assert!(!state.close(mine, id, Timestamp::from_unix_millis(1)).await.expect("close again"), "a close time is set once");
    let kept = state.list(mine, false).await.expect("list");
    assert_eq!(kept, vec![StoredFlag { closed: Some(closed), ..flag }], "open and close times are stored with the cited records");
    assert!(state.list(mine, true).await.expect("open only").is_empty());

    // The citations rebuild from the stored state: cited evidence cannot be deleted; a face photo may be, 30 days after the close.
    let flags = Flags::new(state.clone());
    let citations = flags.citations(mine).await.expect("citations");
    assert_eq!(citations.check_delete(Party::Employer, rec, EvidenceKind::Other, closed), Err(CitationError::Cited));
    assert_eq!(citations.check_delete(Party::Driver, rec, EvidenceKind::FaceCheckPhoto, opened), Err(CitationError::Cited));
    assert_eq!(citations.check_delete(Party::Employer, rec, EvidenceKind::FaceCheckPhoto, Timestamp::from_unix_millis(closed.unix_millis() + 30 * 86_400_000)), Ok(()));
    assert_eq!(flags.close_times(mine).await.expect("times").get(&id), Some(&closed));

    // Another household's session sees nothing, and can neither close nor write the row.
    assert!(state.list(other, false).await.expect("other list").is_empty());
    assert!(!state.close(other, id, Timestamp::from_unix_millis(2)).await.expect("other close"), "no row to close in another household");
    let count = |h: HouseholdId| {
        let store = store.clone();
        async move { store.scoped(h, |tx| Box::pin(async move { Ok(tx.query_one("SELECT count(*) FROM md_server_flags", &[]).await?.get::<_, i64>(0)) })).await.expect("count") }
    };
    assert_eq!((count(mine).await, count(other).await), (1, 0));
    assert_eq!(count(HouseholdId::from_u128(0)).await, 0, "no household set reads nothing");
    let (mine_hex, id_hex) = (format!("{:032x}", mine.as_u128()), format!("{:032x}", id.as_u128()));
    let forged = store
        .scoped(other, move |tx| {
            Box::pin(async move {
                tx.execute(
                    "INSERT INTO md_server_flags (household_id, flag_id, kind, driver_device, opened_ms) VALUES ($1::text::uuid, $2::text::uuid, 'x', $2::text::uuid, 1)",
                    &[&mine_hex, &id_hex],
                )
                .await?;
                Ok(())
            })
        })
        .await;
    assert!(forged.is_err(), "a row for another household is refused by the policy");
    let rewrite = store.scoped(mine, |tx| Box::pin(async move { tx.execute("UPDATE md_server_flags SET kind = 'x'", &[]).await?; Ok(()) })).await;
    assert!(rewrite.is_err(), "the app role may set only the close time");
    assert_eq!(state.list(mine, false).await.expect("list").len(), 1);

    // End to end over PostgreSQL: duty on, silence past the threshold, one notice, duty off closes the flag with its time.
    let (owner, drv) = (DeviceId::from_u128(fresh()), DeviceId::from_u128(fresh()));
    let (t_owner, t_drv) = (format!("tok-{:x}", fresh()).into_bytes(), format!("tok-{:x}", fresh()).into_bytes());
    let dir = PgDirectory::new(store.clone());
    let mut table = Sessions::default();
    for (device, role, t) in [(owner, "owner", &t_owner), (drv, "driver", &t_drv)] {
        store.enrol_device(mine, device, role, b"unused-public-key").await.expect("enrol");
        dir.issue_token(mine, device, t).await.expect("token");
        table.insert(t, Session { household: mine });
    }
    store.add_car(mine, CAR).await.expect("car");
    let clock = Arc::new(AtomicI64::new(START));
    let c = clock.clone();
    let flags = Arc::new(Flags::new(state.clone()));
    let api = Arc::new(
        Api::with_state(
            Arc::new(dir),
            state.clone(),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])),
            Arc::new(md_relay::channel::Relay::new()),
            Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst))),
            "1.0.0",
        )
        .with_flags(flags.clone()),
    );
    let app = router(api.clone(), Arc::new(table));
    let path = uri(mine, &format!("cars/{}/duty", codec::id_to_hex(CAR)));
    let duty = |on: bool| {
        let (app, path, t) = (app.clone(), path.clone(), t_drv.clone());
        async move {
            let req = Request::builder()
                .method(Method::POST)
                .uri(path)
                .header("authorization", [b"Bearer ".as_slice(), &t].concat())
                .header("Idempotency-Key", format!("k{on}"))
                .body(Body::from(format!("{{\"on_duty\":{on}}}")))
                .expect("request");
            app.oneshot(req).await.expect("response").status()
        }
    };
    assert_eq!(duty(true).await, StatusCode::OK);
    clock.fetch_add(16 * MIN, Ordering::SeqCst);
    flags.sweep(&api).await;
    assert_eq!(state.outbox(mine, owner).await.expect("outbox").len(), 1, "one NoLocation notice for the owner");
    assert!(state.outbox(mine, drv).await.expect("outbox").is_empty());
    assert_eq!(state.list(mine, true).await.expect("open").len(), 1);
    assert_eq!(duty(false).await, StatusCode::OK);
    let times = flags.close_times(mine).await.expect("times");
    assert!(times.values().any(|t| t.unix_millis() == START + 16 * MIN), "the close time is the time duty stopped");
    assert!(HashSet::<EventId>::from_iter(times.keys().copied()).contains(&id));
}

/// server_flags_inv_006: one device presenting a bad head many times inside the Watchdog's window gives the owners no more split-view notices than md-notify's per-owner limit allows.
#[tokio::test]
async fn server_flags_inv_006() {
    let s = server(None);
    s.driver_uploads(1, 1).await;
    let mut bad = s.head().await;
    bad.signature = codec::b64_encode(&[1u8; 64]);
    let mut refused = 0;
    for i in 0..12 {
        s.advance(i);
        let (st, b) = s.call(Method::POST, &uri(A, "records"), T_DRIVER_A, &upload_body(DRIVER_A, A, 2, 2, Some(bad.clone()))).await;
        assert_eq!(st, StatusCode::CONFLICT);
        assert!(String::from_utf8_lossy(&b).contains("witness-split-view"));
        refused += 1;
    }
    assert_eq!(refused, 12);
    for owner in [T_OWNER_A, T_OWNER_A2] {
        assert_eq!(s.notices(owner).await.len(), 1, "twelve refusals from one device, one notice for each owner");
    }
    assert!(s.notices(T_DRIVER_A).await.is_empty(), "only owner devices are told");
    assert_eq!(s.head().await.size, 1, "nothing from a refused request is stored");
    // Past the window the next refusal is a new push.
    s.advance(31 * MIN);
    let (st, _) = s.call(Method::POST, &uri(A, "records"), T_DRIVER_A, &upload_body(DRIVER_A, A, 2, 2, Some(bad))).await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(s.notices(T_OWNER_A).await.len(), 2);
}
