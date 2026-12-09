//! Tests of `md-x-server-harden`: the device lookup function, one household per device id, token expiry that survives a
//! restart and the purge job, the employer's notice and the revocation list for a failed attestation, nonce-bound attestation
//! evidence, and the release of an `Idempotency-Key` whenever no 2xx answer is stored. All against PostgreSQL (`MD_PG_URL`;
//! run with `-- --include-ignored`). Every id, key and token is random per run.

use std::{
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering},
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
use deadpool_postgres::Pool;
use futures_util::future::BoxFuture;
use md_integrity::attestation::{ListSource, RevocationCache, RevocationList};
use md_server::{
    auth::{Session, Sessions},
    jobs::{ClockFn, RevocationFeed, purge_expired_tokens, refresh_revocation},
    routes::{
        Api, ApiError, PgDirectory, PgState,
        idem::{Claim, EdgeStore, Stored, migrate_edge},
        router,
        signin::{AttestationPolicy, SignIn},
    },
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{
    ids::{DeviceId, HouseholdId},
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use md_workflow::waivers::Target;
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use tower::ServiceExt;

/// Inside the validity of the certificate `fake_cert` makes (2020 to 2049).
const CERT_TIME_MS: i64 = 1_700_000_000_000;
/// Far from the clocks of the other test files, so a purge here never touches a token they are still using.
const PURGE_TIME_MS: i64 = 1_000_000_000_000;

fn url() -> String {
    std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run")
}

/// An id no other test (or earlier run) uses.
fn fresh() -> u128 {
    static N: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    ((nanos << 16) | u128::from(N.fetch_add(1, Ordering::Relaxed) + 1)) | (1 << 127)
}

fn random_key() -> SigningKey {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).expect("os random");
    SigningKey::from_slice(&seed).expect("seed")
}

fn pub_b64(k: &SigningKey) -> String {
    codec::b64_encode(&k.verifying_key().to_sec1_bytes())
}

fn sign_b64(k: &SigningKey, msg: &[u8]) -> String {
    let sig: Signature = k.sign(msg);
    codec::b64_encode(&sig.to_bytes())
}

fn token() -> Vec<u8> {
    let mut t = [0u8; 32];
    getrandom::fill(&mut t).expect("os random");
    t.iter().flat_map(|b| format!("{b:02x}").into_bytes()).collect()
}

fn unique_key() -> String {
    format!("key-{}", fresh())
}

fn hex(id: u128) -> String {
    codec::id_to_hex(id)
}

/// One household with an owner device and a random owner token (a fixed token of the sessions table).
struct Home {
    household: HouseholdId,
    owner: DeviceId,
    t_owner: Vec<u8>,
}

struct Boot {
    app: Router,
    pool: Pool,
    store: PgStore,
    sign_in: Arc<SignIn>,
    clock: Arc<AtomicI64>,
    homes: Vec<Home>,
}

impl Boot {
    fn advance(&self, ms: i64) {
        self.clock.fetch_add(ms, Ordering::SeqCst);
    }

    fn clock_fn(&self) -> ClockFn {
        let c = self.clock.clone();
        Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst)))
    }

    /// A server started again over the same database and clock: nothing issued before is in its memory.
    fn restarted(&self) -> Boot {
        let (app, sign_in) = build(&self.store, self.clock_fn(), None, None, &self.homes);
        Boot { app, pool: self.pool.clone(), store: self.store.clone(), sign_in, clock: self.clock.clone(), homes: Vec::new() }
    }
}

fn build(store: &PgStore, clock: ClockFn, policy: Option<AttestationPolicy>, edge: Option<Arc<dyn EdgeStore>>, homes: &[Home]) -> (Router, Arc<SignIn>) {
    let mut sign_in = SignIn::new(store.clone(), clock.clone());
    if let Some(p) = policy {
        sign_in = sign_in.with_attestation(p);
    }
    let sign_in = Arc::new(sign_in);
    let mut sessions = Sessions::default().with_sign_in(sign_in.clone());
    for h in homes {
        sessions.insert(&h.t_owner, Session { household: h.household });
    }
    let mut api = Api::with_state(
        Arc::new(PgDirectory::new(store.clone())),
        Arc::new(PgState::new(store.clone())),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        clock,
        "1.0.0",
    );
    if let Some(e) = edge {
        api = api.with_edge(e);
    }
    (router(Arc::new(api), Arc::new(sessions)), sign_in)
}

async fn boot_with(start_ms: i64, homes: usize, policy: Option<AttestationPolicy>, edge: impl FnOnce(Arc<PgState>) -> Option<Arc<dyn EdgeStore>>) -> Boot {
    let pool = connect(&url(), 16).expect("pool");
    migrate(&pool).await.expect("migrate");
    migrate_edge(&pool).await.expect("migrate edge");
    let store = PgStore::new(pool.clone());
    let dir = PgDirectory::new(store.clone());
    let mut made = Vec::new();
    for _ in 0..homes {
        let h = Home { household: HouseholdId::from_u128(fresh()), owner: DeviceId::from_u128(fresh()), t_owner: token() };
        store.enrol_device(h.household, h.owner, "owner", b"unused-public-key").await.expect("enrol owner");
        dir.issue_token(h.household, h.owner, &h.t_owner).await.expect("owner token");
        made.push(h);
    }
    let clock = Arc::new(AtomicI64::new(start_ms));
    let c = clock.clone();
    let clock_fn: ClockFn = Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst)));
    let edge = edge(Arc::new(PgState::new(store.clone())));
    let (app, sign_in) = build(&store, clock_fn, policy, edge, &made);
    Boot { app, pool, store, sign_in, clock, homes: made }
}

async fn boot(start_ms: i64, homes: usize, policy: Option<AttestationPolicy>) -> Boot {
    boot_with(start_ms, homes, policy, |_| None).await
}

fn policy() -> AttestationPolicy {
    AttestationPolicy {
        roots: Vec::new(),
        revocation: RevocationCache::new(RevocationList::new(Vec::<String>::new(), ListSource::Pinned, Timestamp::from_unix_millis(CERT_TIME_MS))),
        package_name: "pk.mydriver.test".to_owned(),
        signing_cert_sha256: [7; 32],
    }
}

async fn call(app: &Router, method: Method, uri: &str, bearer: Option<&[u8]>, key: &str, body: &str) -> (StatusCode, Vec<u8>) {
    let mut req = Request::builder().method(method).uri(uri).header("Idempotency-Key", key);
    if let Some(t) = bearer {
        req = req.header("authorization", [b"Bearer ".as_slice(), t].concat());
    }
    let res = app.clone().oneshot(req.body(Body::from(body.to_owned())).expect("request")).await.expect("response");
    let status = res.status();
    (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
}

fn uri(household: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", hex(household.as_u128()))
}

async fn nonce(b: &Boot) -> Vec<u8> {
    let (s, body) = call(&b.app, Method::POST, "/v1/auth/nonce", None, &unique_key(), "{}").await;
    assert_eq!(s, StatusCode::OK);
    let n: NonceResponse = serde_json::from_slice(&body).expect("nonce");
    codec::b64_decode(&n.nonce, "nonce", 64).expect("b64")
}

/// The text of a fresh QR code for the household.
async fn invite(b: &Boot, h: &Home) -> String {
    let (s, body) = call(&b.app, Method::POST, &uri(h.household, "invites"), Some(&h.t_owner), &unique_key(), "{}").await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    serde_json::from_slice::<InviteResponse>(&body).expect("invite").qr_payload
}

async fn join(b: &Boot, qr: &str, device: DeviceId, key: &SigningKey, attestation: Option<String>) -> (StatusCode, Vec<u8>) {
    let body = serde_json::to_string(&EnrolDriverRequest {
        device_id: hex(device.as_u128()),
        device_public_key: pub_b64(key),
        invite_code: qr.to_owned(),
        attestation,
        date_of_birth: "1970-01-01".to_owned(),
    })
    .expect("json");
    call(&b.app, Method::POST, "/v1/enrol/driver", None, &unique_key(), &body).await
}

fn tokens(body: &[u8]) -> SessionTokens {
    serde_json::from_slice(body).expect("session tokens")
}

/// 403 when the token is a valid driver token (the route is the owner's), 401 when it is not a valid token.
async fn probe(b: &Boot, household: &str, token: &str) -> StatusCode {
    let path = format!("/v1/households/{household}/sync-status");
    call(&b.app, Method::GET, &path, Some(token.as_bytes()), &unique_key(), "").await.0
}

async fn refresh(b: &Boot, device: DeviceId, key: &SigningKey, refresh_token: &str) -> SessionTokens {
    let n = nonce(b).await;
    let body = serde_json::to_string(&RefreshRequest { device_id: hex(device.as_u128()), nonce: codec::b64_encode(&n), signature: sign_b64(key, &n) }).expect("json");
    let (s, out) = call(&b.app, Method::POST, "/v1/auth/refresh", Some(refresh_token.as_bytes()), &unique_key(), &body).await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&out));
    tokens(&out)
}

fn attestation_json(nonce: &[u8], chain: &[Vec<u8>]) -> String {
    serde_json::json!({ "nonce": codec::b64_encode(nonce), "chain": chain.iter().map(|c| codec::b64_encode(c)).collect::<Vec<_>>() }).to_string()
}

fn tlv(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    // DER wants the shortest length form.
    match u8::try_from(content.len()) {
        Ok(n) if n < 128 => out.push(n),
        Ok(n) => out.extend([0x81, n]),
        Err(_) => {
            out.push(0x82);
            out.extend(u16::try_from(content.len()).expect("short test certificate").to_be_bytes());
        }
    }
    out.extend_from_slice(content);
    out
}

/// A certificate that parses and is valid from 2020 to 2049, with the given serial and no usable signature: enough for the
/// verifier's revocation check, which runs before any signature or root check.
fn fake_cert(serial: u32) -> Vec<u8> {
    let alg = tlv(0x30, &[0x06, 0x08, 0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x02]);
    let validity = tlv(0x30, &[tlv(0x17, b"200101000000Z"), tlv(0x17, b"491231235959Z")].concat());
    let ec_key = [0x06, 0x07, 0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01];
    let p256 = [0x06, 0x08, 0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07];
    let point = [&[0u8][..], &[4u8; 65]].concat();
    let spki = tlv(0x30, &[tlv(0x30, &[ec_key.as_slice(), p256.as_slice()].concat()), tlv(0x03, &point)].concat());
    let tbs = tlv(0x30, &[tlv(0x02, &serial.to_be_bytes()), alg.clone(), tlv(0x30, &[]), validity, tlv(0x30, &[]), spki].concat());
    tlv(0x30, &[tbs, alg, tlv(0x03, &[0, 1, 2, 3])].concat())
}

/// Owns "under the app role a SELECT on `md_devices` never returns another household's rows, and the lookup function returns
/// only the household id": no household set sees no device, a household sees its own devices only, the function finds one
/// device's household (and nothing else) for the app role, and the old `device_lookup` policy is gone.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_harden_inv_001() {
    let b = boot(CERT_TIME_MS, 2, None).await;
    let (a, c) = (&b.homes[0], &b.homes[1]);
    let mut client = b.pool.get().await.expect("client");
    let tx = client.transaction().await.expect("tx");
    tx.batch_execute("SET LOCAL ROLE md_app").await.expect("role");
    let none: i64 = tx.query_one("SELECT count(*) FROM md_devices", &[]).await.expect("count").get(0);
    assert_eq!(none, 0, "no household set: no device is visible");
    tx.query_one("SELECT set_config('app.household_id', $1, true)", &[&format!("{:032x}", a.household.as_u128())]).await.expect("set");
    let rows = tx.query("SELECT household_id::text, device_id::text FROM md_devices", &[]).await.expect("rows");
    assert!(!rows.is_empty());
    for r in &rows {
        assert_eq!(r.get::<_, String>(0).replace('-', ""), format!("{:032x}", a.household.as_u128()), "only this household's rows");
    }
    let other = tx.query("SELECT 1 FROM md_devices WHERE device_id = $1::text::uuid", &[&format!("{:032x}", c.owner.as_u128())]).await.expect("other");
    assert!(other.is_empty(), "another household's device is invisible to a SELECT");
    // The function answers across households with the household id and nothing else.
    let found: String = tx.query_one("SELECT md_device_household($1::text::uuid)::text", &[&format!("{:032x}", c.owner.as_u128())]).await.expect("lookup").get(0);
    assert_eq!(found.replace('-', ""), format!("{:032x}", c.household.as_u128()));
    let missing: Option<String> = tx.query_one("SELECT md_device_household($1::text::uuid)::text", &[&format!("{:032x}", fresh())]).await.expect("lookup").get(0);
    assert_eq!(missing, None);
    let shape: String = tx.query_one("SELECT pg_get_function_result('md_device_household(uuid)'::regprocedure)", &[]).await.expect("shape").get(0);
    assert_eq!(shape, "uuid");
    let policies: i64 = tx.query_one("SELECT count(*) FROM pg_policies WHERE tablename = 'md_devices' AND policyname = 'device_lookup'", &[]).await.expect("policies").get(0);
    assert_eq!(policies, 0, "the cross-household SELECT policy is dropped");
    tx.rollback().await.expect("rollback");
    // The store finds a household through the function; a revoked device finds none.
    assert_eq!(b.store.device_household(c.owner).await.expect("db"), Some(c.household));
    assert!(b.store.revoke_device(c.household, c.owner).await.expect("revoke"));
    assert_eq!(b.store.device_household(c.owner).await.expect("db"), None);
}

/// Owns "enrolling a device id that already exists is refused with 409, including two enrolments at the same moment": a
/// device id of one household is refused in the same and in another household, and of two households racing for a new id
/// exactly one wins.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_harden_inv_002() {
    let b = boot(CERT_TIME_MS, 2, None).await;
    let (a, c) = (&b.homes[0], &b.homes[1]);
    let (device, key) = (DeviceId::from_u128(fresh()), random_key());
    let (s, body) = join(&b, &invite(&b, a).await, device, &key, None).await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    assert_eq!(join(&b, &invite(&b, a).await, device, &key, None).await.0, StatusCode::CONFLICT, "same household");
    assert_eq!(join(&b, &invite(&b, c).await, device, &key, None).await.0, StatusCode::CONFLICT, "another household");
    // The owner's own device id is taken too.
    assert_eq!(join(&b, &invite(&b, c).await, a.owner, &key, None).await.0, StatusCode::CONFLICT);
    // Two enrolments of one new id at the same moment, from two households (two writer locks): one wins.
    for _ in 0..4 {
        let device = DeviceId::from_u128(fresh());
        let (qa, qc) = (invite(&b, a).await, invite(&b, c).await);
        let (ka, kc) = (random_key(), random_key());
        let ((s1, _), (s2, _)) = tokio::join!(join(&b, &qa, device, &ka, None), join(&b, &qc, device, &kc, None));
        let mut got = [s1, s2];
        got.sort();
        assert_eq!(got, [StatusCode::OK, StatusCode::CONFLICT]);
        assert!(b.store.device_household(device).await.expect("db").is_some());
    }
}

/// Owns "after a restart an unexpired access token still works and an expired one is refused, and the job deletes expired
/// rows": a token issued before a restart works on the restarted server until it expires, then is refused; the purge job
/// deletes the expired access token and the used refresh token and keeps the live ones.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_harden_inv_003() {
    let b = boot(PURGE_TIME_MS, 1, None).await;
    let (device, key) = (DeviceId::from_u128(fresh()), random_key());
    let (s, body) = join(&b, &invite(&b, &b.homes[0]).await, device, &key, None).await;
    assert_eq!(s, StatusCode::OK);
    let first = tokens(&body);
    let (household, hh) = (b.homes[0].household, first.household_id.clone());
    assert_eq!(probe(&b, &hh, &first.access_token).await, StatusCode::FORBIDDEN, "works on the server that issued it");
    b.advance(600_000);
    let second = refresh(&b, device, &key, &first.refresh_token).await;
    b.advance(400_000); // 1000 s after the first token: past its 900 s, before the second's
    let later = b.restarted();
    assert_eq!(probe(&later, &hh, &first.access_token).await, StatusCode::UNAUTHORIZED, "expired token refused after a restart");
    assert_eq!(probe(&b, &hh, &first.access_token).await, StatusCode::UNAUTHORIZED, "and without one");
    assert_eq!(probe(&later, &hh, &second.access_token).await, StatusCode::FORBIDDEN, "an unexpired token works after a restart");
    assert_eq!(probe(&later, &hh, &second.refresh_token).await, StatusCode::UNAUTHORIZED, "a refresh token is no access token");
    let hash_of = |t: &str| md_server::auth::token_hash(t.as_bytes()).to_vec();
    let count = |table: &'static str, hash: Vec<u8>| {
        let store = b.store.clone();
        async move {
            let sql = format!("SELECT count(*) FROM {table} WHERE token_hash = $1");
            let n: i64 = store.scoped(household, move |tx| Box::pin(async move { Ok(tx.query_one(&sql, &[&hash]).await?.get(0)) })).await.expect("count");
            n
        }
    };
    assert_eq!(count("md_tokens", hash_of(&first.access_token)).await, 1);
    assert_eq!(count("md_refresh_tokens", hash_of(&first.refresh_token)).await, 1);
    let (access, refresh_rows) = purge_expired_tokens(&b.store, &b.clock_fn()).await.expect("purge");
    assert!(access >= 1 && refresh_rows >= 1, "deleted {access} access and {refresh_rows} refresh rows");
    assert_eq!(count("md_tokens", hash_of(&first.access_token)).await, 0, "expired access token deleted");
    assert_eq!(count("md_refresh_tokens", hash_of(&first.refresh_token)).await, 0, "used refresh token deleted");
    assert_eq!(count("md_tokens", hash_of(&second.access_token)).await, 1, "live access token kept");
    assert_eq!(count("md_refresh_tokens", hash_of(&second.refresh_token)).await, 1, "live refresh token kept");
    assert_eq!(probe(&later, &hh, &second.access_token).await, StatusCode::FORBIDDEN);
    // The refresh token that was replaced is refused, deleted or not.
    let n = nonce(&b).await;
    let body = serde_json::to_string(&RefreshRequest { device_id: hex(device.as_u128()), nonce: codec::b64_encode(&n), signature: sign_b64(&key, &n) }).expect("json");
    assert_eq!(call(&b.app, Method::POST, "/v1/auth/refresh", Some(first.refresh_token.as_bytes()), &unique_key(), &body).await.0, StatusCode::UNAUTHORIZED);
}

/// Owns "a driver enrolment with a failing attestation succeeds and queues a notice for the owner's device": every owner
/// device of the household gets one outbox notice, the other household's owner gets none, and a driver who sent no
/// attestation causes no notice.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_harden_inv_004() {
    let b = boot(CERT_TIME_MS, 2, Some(policy())).await;
    let (a, c) = (&b.homes[0], &b.homes[1]);
    let second_owner = DeviceId::from_u128(fresh());
    b.store.enrol_device(a.household, second_owner, "owner", b"unused-public-key").await.expect("second owner");
    let (device, key) = (DeviceId::from_u128(fresh()), random_key());
    let bad = attestation_json(&nonce(&b).await, &[b"not a certificate".to_vec()]);
    let (s, body) = join(&b, &invite(&b, a).await, device, &key, Some(bad)).await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let evidence = b.store.attestation(a.household, device).await.expect("db").expect("evidence");
    assert_eq!(evidence.0, "failed");
    for owner in [a.owner, second_owner] {
        let notices = b.store.outbox(a.household, owner).await.expect("outbox");
        assert_eq!(notices.len(), 1, "one notice per owner device");
        assert!(notices[0].body.contains(&hex(device.as_u128())), "the notice names the driver's device");
    }
    assert!(b.store.outbox(c.household, c.owner).await.expect("outbox").is_empty(), "another household hears nothing");
    // A driver who sent no attestation: enrolled, no new notice.
    let plain = DeviceId::from_u128(fresh());
    assert_eq!(join(&b, &invite(&b, a).await, plain, &random_key(), None).await.0, StatusCode::OK);
    assert_eq!(b.store.outbox(a.household, a.owner).await.expect("outbox").len(), 1);
}

type Answer = Arc<Mutex<(u16, String)>>;

/// A local revocation list endpoint on a loopback port; the test sets what it answers.
async fn stub_list() -> (String, Answer) {
    let answer: Answer = Arc::new(Mutex::new((200, String::new())));
    let app = Router::new()
        .route(
            "/list.json",
            get(|State(a): State<Answer>| async move {
                let (code, body) = a.lock().unwrap_or_else(PoisonError::into_inner).clone();
                (StatusCode::from_u16(code).expect("status"), [("cache-control", "max-age=86400")], body)
            }),
        )
        .with_state(answer.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!("http://{}/list.json", listener.local_addr().expect("addr"));
    tokio::spawn(async move { axum::serve(listener, app).await });
    (url, answer)
}

/// Owns "a failing revocation-list fetch keeps the previous list, and a serial on the current list makes the attestation
/// check report revoked": the list comes from a configured URL, a bad answer or a list that cannot be read changes nothing,
/// and a certificate whose serial is on the list in force is reported revoked.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_harden_inv_005() {
    let b = boot(CERT_TIME_MS, 1, Some(policy())).await;
    let home = &b.homes[0];
    let (url, answer) = stub_list().await;
    let feed = RevocationFeed::new(&url).expect("loopback http is allowed");
    let revoked_detail = |detail: &str| detail.to_lowercase().contains("revoked");
    // A driver enrols with a certificate of serial 0x12345678 and says what the check found.
    let check = || async {
        let device = DeviceId::from_u128(fresh());
        let att = attestation_json(&nonce(&b).await, &[fake_cert(0x1234_5678)]);
        assert_eq!(join(&b, &invite(&b, home).await, device, &random_key(), Some(att)).await.0, StatusCode::OK);
        b.store.attestation(home.household, device).await.expect("db").expect("evidence").2
    };
    assert!(!revoked_detail(&check().await), "not on any list yet");
    // The serial is listed: the next check reports revoked.
    *answer.lock().unwrap_or_else(PoisonError::into_inner) = (200, r#"{"entries": {"12345678": {"status": "REVOKED"}}}"#.to_owned());
    refresh_revocation(&feed, &b.sign_in, &b.clock_fn()).await.expect("fetch");
    let d = check().await;
    assert!(revoked_detail(&d), "serial on the list: revoked, got {d:?}");
    // A failing fetch (server error) and a list that cannot be read both keep the previous list.
    for (code, body) in [(500, "{}"), (200, "not json"), (200, r#"{"entries": {}}"#), (200, r#"{"entries": {"zz": {}}}"#)] {
        *answer.lock().unwrap_or_else(PoisonError::into_inner) = (code, body.to_owned());
        assert!(refresh_revocation(&feed, &b.sign_in, &b.clock_fn()).await.is_err(), "{code} {body}");
        assert!(revoked_detail(&check().await), "the previous list is kept after {code} {body}");
    }
    // A good list without the serial replaces it: checks use the current list.
    *answer.lock().unwrap_or_else(PoisonError::into_inner) = (200, r#"{"entries": {"abcdef": {}}}"#.to_owned());
    refresh_revocation(&feed, &b.sign_in, &b.clock_fn()).await.expect("fetch");
    assert!(!revoked_detail(&check().await), "the new list does not hold the serial");
    // The URL is configuration and must be https (loopback excepted).
    assert!(RevocationFeed::new("http://example.com/list.json").is_err());
    assert!(RevocationFeed::new("not a url").is_err());
    assert!(RevocationFeed::new("https://example.com/list.json").is_ok());
}

/// Owns "an attestation whose challenge is not a fresh server nonce, or reuses one, is stored as unverified": a nonce the
/// server never issued, one of the wrong length and one already spent are stored as unverified (and the owner is told); a
/// fresh nonce is looked at (here the certificate is junk, so it fails instead).
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_harden_inv_006() {
    let b = boot(CERT_TIME_MS, 1, Some(policy())).await;
    let home = &b.homes[0];
    let outcome = |att: String| {
        let b = &b;
        async move {
            let device = DeviceId::from_u128(fresh());
            assert_eq!(join(b, &invite(b, home).await, device, &random_key(), Some(att)).await.0, StatusCode::OK, "evidence never blocks enrolment");
            b.store.attestation(home.household, device).await.expect("db").expect("evidence").0
        }
    };
    let junk = vec![b"not a certificate".to_vec()];
    assert_eq!(outcome(attestation_json(&[5u8; 32], &junk)).await, "unverified", "a nonce the server never issued");
    assert_eq!(outcome(attestation_json(&[5u8; 8], &junk)).await, "unverified", "a challenge of the wrong length");
    let fresh_nonce = nonce(&b).await;
    assert_eq!(outcome(attestation_json(&fresh_nonce, &junk)).await, "failed", "a fresh nonce is accepted as the challenge");
    assert_eq!(outcome(attestation_json(&fresh_nonce, &junk)).await, "unverified", "the same nonce again");
    assert_eq!(b.store.outbox(home.household, home.owner).await.expect("outbox").len(), 4, "the owner is told each time");
}

/// An edge store that fails, panics or hangs once on request, to show that no way out of a request keeps its key held.
struct Flaky {
    inner: Arc<PgState>,
    fail_store: AtomicBool,
    panic_store: AtomicBool,
    hang_store: AtomicBool,
    fail_complete: AtomicBool,
}

impl Flaky {
    fn new(inner: Arc<PgState>) -> Self {
        Self { inner, fail_store: AtomicBool::new(false), panic_store: AtomicBool::new(false), hang_store: AtomicBool::new(false), fail_complete: AtomicBool::new(false) }
    }
}

impl EdgeStore for Flaky {
    fn claim(&self, household: HouseholdId, key: String, request_hash: [u8; 32], now_ms: i64) -> BoxFuture<'_, Result<Claim, ApiError>> {
        self.inner.claim(household, key, request_hash, now_ms)
    }

    fn complete(&self, household: HouseholdId, key: String, mut response: Stored) -> BoxFuture<'_, Result<(), ApiError>> {
        if self.fail_complete.swap(false, Ordering::SeqCst) {
            response.content_type = "\0".to_owned(); // PostgreSQL refuses a NUL in text: the store fails for real
        }
        self.inner.complete(household, key, response)
    }

    fn release(&self, household: HouseholdId, key: String) -> BoxFuture<'_, Result<(), ApiError>> {
        self.inner.release(household, key)
    }

    fn reap(&self, household: HouseholdId, now_ms: i64) -> BoxFuture<'_, Result<u64, ApiError>> {
        self.inner.reap(household, now_ms)
    }

    fn name_chunk(&self, household: HouseholdId, chunk_id: u128, content_hash: [u8; 32]) -> BoxFuture<'_, Result<bool, ApiError>> {
        self.inner.name_chunk(household, chunk_id, content_hash)
    }

    fn store_waiver(&self, household: HouseholdId, by: DeviceId, target: Target, reason: String, at_ms: i64) -> BoxFuture<'_, Result<(), ApiError>> {
        if self.panic_store.swap(false, Ordering::SeqCst) {
            return Box::pin(async { panic!("store_waiver panics once") });
        }
        if self.hang_store.swap(false, Ordering::SeqCst) {
            return Box::pin(futures_util::future::pending());
        }
        let target = match target {
            // A step number PostgreSQL's integer cannot hold: the real store answers 503.
            Target::Step(i, _) if self.fail_store.swap(false, Ordering::SeqCst) => Target::Step(i, usize::MAX),
            Target::Instance(i) if self.fail_store.swap(false, Ordering::SeqCst) => Target::Step(i, usize::MAX),
            other => other,
        };
        self.inner.store_waiver(household, by, target, reason, at_ms)
    }
}

fn waiver_body(reason: &str) -> String {
    serde_json::to_string(&WaiverRequest { instance_id: hex(7), step: Some(1), reason: reason.to_owned() }).expect("json")
}

async fn waiver_rows(b: &Boot, household: HouseholdId) -> i64 {
    b.store.scoped(household, |tx| Box::pin(async move { Ok(tx.query_one("SELECT count(*) FROM md_waivers", &[]).await?.get(0)) })).await.expect("count")
}

/// Owns "a request whose handler fails (a store error or a non-2xx answer) leaves its Idempotency-Key free, so a retry with
/// the same key and body runs again and succeeds, while a key whose first answer was 2xx still replays it": a store error, a
/// panic, a non-2xx answer, an answer that could not be stored and a request dropped mid-handler each leave the key free;
/// a 2xx answer is replayed and its effect happens once.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_harden_inv_007() {
    let flaky: Arc<Mutex<Option<Arc<Flaky>>>> = Arc::default();
    let slot = flaky.clone();
    let b = boot_with(CERT_TIME_MS, 1, None, move |state| {
        let f = Arc::new(Flaky::new(state));
        *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(f.clone());
        Some(f as Arc<dyn EdgeStore>)
    })
    .await;
    let f = flaky.lock().unwrap_or_else(PoisonError::into_inner).clone().expect("flaky edge");
    let home = &b.homes[0];
    let (path, owner) = (uri(home.household, "waivers"), Some(home.t_owner.as_slice()));
    let post = |key: &str, body: String| {
        let (app, path, key) = (b.app.clone(), path.clone(), key.to_owned());
        async move { call(&app, Method::POST, &path, owner, &key, &body).await }
    };
    // A store error: 503, then the retry with the same key and body runs and succeeds.
    f.fail_store.store(true, Ordering::SeqCst);
    assert_eq!(post("k-store", waiver_body("one")).await.0, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(post("k-store", waiver_body("one")).await.0, StatusCode::OK, "the key was free");
    assert_eq!(waiver_rows(&b, home.household).await, 1);
    // A handler that panics: 500, then the retry succeeds.
    f.panic_store.store(true, Ordering::SeqCst);
    assert_eq!(post("k-panic", waiver_body("two")).await.0, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(post("k-panic", waiver_body("two")).await.0, StatusCode::OK);
    assert_eq!(waiver_rows(&b, home.household).await, 2);
    // A non-2xx answer (422) twice: never the "still running" 409.
    for _ in 0..2 {
        assert_eq!(post("k-422", waiver_body("")).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    }
    // The answer could not be stored: the first call answers 200, the key is free, the retry runs again.
    f.fail_complete.store(true, Ordering::SeqCst);
    assert_eq!(post("k-complete", waiver_body("three")).await.0, StatusCode::OK);
    assert_eq!(post("k-complete", waiver_body("three")).await.0, StatusCode::OK, "not a 409");
    assert_eq!(waiver_rows(&b, home.household).await, 4);
    // The client goes away mid-handler: the request future is dropped and the key still ends up free.
    f.hang_store.store(true, Ordering::SeqCst);
    let dropped = tokio::time::timeout(Duration::from_millis(300), post("k-drop", waiver_body("four"))).await;
    assert!(dropped.is_err(), "the handler hangs, so the request is dropped");
    let mut status = StatusCode::CONFLICT;
    for _ in 0..40 {
        status = post("k-drop", waiver_body("four")).await.0;
        if status != StatusCode::CONFLICT {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(status, StatusCode::OK, "the key of a dropped request is released");
    assert_eq!(waiver_rows(&b, home.household).await, 5);
    // A 2xx is still replayed, and its effect happened once.
    let first = post("k-ok", waiver_body("five")).await;
    let again = post("k-ok", waiver_body("five")).await;
    assert_eq!(first.0, StatusCode::OK);
    assert_eq!(first, again, "a 2xx answer is replayed");
    assert_eq!(waiver_rows(&b, home.household).await, 6);
}
