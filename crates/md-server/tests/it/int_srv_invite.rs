//! Tests of `md-x-int-srv-invite`: pairing by a typed 8-digit code. 001 to 004 run over PostgreSQL (`MD_PG_URL`; run with
//! `-- --include-ignored`); 005 to 007 need no database. Every key, nonce and household is random per run.

use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicI64, AtomicU64, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use md_identity::invite::{Presented, format_code, parse_bare, parse_presented};
use md_server::{
    auth::Sessions,
    routes::{
        Api, PgDirectory, PgState, router,
        signin::{Lockouts, SignIn, keyed_hash},
    },
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{ids::DeviceId, time::Timestamp};
use md_wire::{codec, dto::*};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use tower::ServiceExt;

const START_MS: i64 = 1_700_000_000_000;
const MINUTE_MS: i64 = 60_000;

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

struct Boot {
    app: Router,
    clock: Arc<AtomicI64>,
}

impl Boot {
    fn advance(&self, ms: i64) {
        self.clock.fetch_add(ms, Ordering::SeqCst);
    }
}

/// A server over PostgreSQL; `codes` (if given) are the codes new invites draw, in order.
async fn boot(codes: Option<Vec<&str>>) -> Boot {
    let pool = connect(&url(), 8).expect("pool");
    migrate(&pool).await.expect("migrate");
    build(PgStore::new(pool), codes, true)
}

fn build(store: PgStore, codes: Option<Vec<&str>>, with_sign_in: bool) -> Boot {
    let dir = PgDirectory::new(store.clone());
    let clock = Arc::new(AtomicI64::new(START_MS));
    let c = clock.clone();
    let clock_fn: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst)));
    let mut sessions = Sessions::default();
    if with_sign_in {
        let mut sign_in = SignIn::new(store.clone(), clock_fn.clone());
        if let Some(codes) = codes {
            let queue: Mutex<VecDeque<String>> = Mutex::new(codes.into_iter().map(str::to_owned).collect());
            sign_in = sign_in.with_code_source(move || queue.lock().expect("queue").pop_front().unwrap_or_else(|| "55556666".to_owned()));
        }
        sessions = sessions.with_sign_in(Arc::new(sign_in));
    }
    let api = Arc::new(Api::with_state(
        Arc::new(dir),
        Arc::new(PgState::new(store)),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        clock_fn,
        "1.0.0",
    ));
    Boot { app: router(api, Arc::new(sessions)), clock }
}

/// The server without a database: the pool opens no connection until a query is made, and the join page makes none.
fn boot_without_database() -> Boot {
    let pool = connect("postgres://md:md@127.0.0.1:1/md", 1).expect("pool");
    build(PgStore::new(pool), None, false)
}

async fn call(app: &Router, method: Method, uri: &str, bearer: Option<&str>, address: Option<&str>, body: &str) -> (StatusCode, String, Vec<u8>) {
    let mut req = Request::builder().method(method).uri(uri).header("Idempotency-Key", "k-1");
    if let Some(t) = bearer {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    if let Some(a) = address {
        req = req.header("cf-connecting-ip", a);
    }
    let res = app.clone().oneshot(req.body(Body::from(body.to_owned())).expect("request")).await.expect("response");
    let status = res.status();
    let ctype = res.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or_default().to_owned();
    (status, ctype, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
}

fn tokens(body: &[u8]) -> SessionTokens {
    serde_json::from_slice(body).expect("session tokens")
}

struct Owner {
    tokens: SessionTokens,
}

async fn enrol_owner(b: &Boot) -> Owner {
    let (device, key, passkey) = (DeviceId::from_u128(fresh()), random_key(), random_key());
    let (s, _, body) = call(&b.app, Method::POST, "/v1/auth/nonce", None, None, "{}").await;
    assert_eq!(s, StatusCode::OK);
    let nonce = codec::b64_decode(&serde_json::from_slice::<NonceResponse>(&body).expect("nonce").nonce, "nonce", 64).expect("b64");
    let credential = serde_json::json!({
        "credential_id": codec::b64_encode(&fresh().to_be_bytes()),
        "public_key": pub_b64(&passkey),
        "recovery_codes": ["RECOVER0001", "RECOVER0002"],
        "nonce": codec::b64_encode(&nonce),
        "assertion": sign_b64(&passkey, &nonce),
    })
    .to_string();
    let request = EnrolOwnerRequest {
        device_id: codec::id_to_hex(device.as_u128()),
        device_public_key: pub_b64(&key),
        passkey_credential: credential,
        attestation: None,
    };
    let (s, _, body) = call(&b.app, Method::POST, "/v1/enrol/owner", None, None, &serde_json::to_string(&request).expect("json")).await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    Owner { tokens: tokens(&body) }
}

async fn make_invite(b: &Boot, o: &Owner) -> InviteResponse {
    let path = format!("/v1/households/{}/invites", o.tokens.household_id);
    let (s, _, body) = call(&b.app, Method::POST, &path, Some(&o.tokens.access_token), None, "{}").await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    serde_json::from_slice(&body).expect("invite")
}

/// A new device (random id and key) presents `code` from `address`.
async fn enrol_driver_from(b: &Boot, device: DeviceId, code: &str, address: Option<&str>) -> (StatusCode, String, Vec<u8>) {
    let body = serde_json::to_string(&EnrolDriverRequest {
        device_id: codec::id_to_hex(device.as_u128()),
        device_public_key: pub_b64(&random_key()),
        invite_code: code.to_owned(),
        attestation: None,
    })
    .expect("json");
    call(&b.app, Method::POST, "/v1/enrol/driver", None, address, &body).await
}

fn new_device() -> DeviceId {
    DeviceId::from_u128(fresh())
}

/// A code of 8 digits that differs from `live` in every place.
fn wrong_code(live: &str) -> String {
    live.bytes().map(|d| char::from(b'0' + (d - b'0' + 1 + u8::try_from(fresh() % 8).expect("small")) % 10)).collect()
}

/// 001: a typed 8-digit code (grouped 4+4 as shown) finds its household and enrols the driver as a driver of it; the code
/// works once.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn int_srv_invite_001() {
    let b = boot(None).await;
    let owner = enrol_owner(&b).await;
    let invite = make_invite(&b, &owner).await;
    assert_eq!(invite.code.len(), 8);
    assert!(invite.code.bytes().all(|c| c.is_ascii_digit()));
    let typed = format_code(&invite.code);
    assert_eq!(typed.len(), 9, "shown 4+4");
    let (s, _, body) = enrol_driver_from(&b, new_device(), &typed, None).await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let driver = tokens(&body);
    assert_eq!(driver.household_id, owner.tokens.household_id, "the code found its household");
    let outbox = format!("/v1/households/{}/outbox", driver.household_id);
    assert_eq!(call(&b.app, Method::GET, &outbox, Some(&driver.access_token), None, "").await.0, StatusCode::OK);
    // Single use: neither the typed code, nor the bare digits, nor the QR text works again.
    for again in [typed.as_str(), invite.code.as_str(), invite.qr_payload.as_str()] {
        let (s, ctype, _) = enrol_driver_from(&b, new_device(), again, None).await;
        assert_eq!((s, ctype.as_str()), (StatusCode::FORBIDDEN, "application/problem+json"), "{again}");
    }
}

/// 002: a code older than 10 minutes is refused with the one no-longer-works answer (the same as a wrong code).
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn int_srv_invite_002() {
    let b = boot(None).await;
    let owner = enrol_owner(&b).await;
    let old = make_invite(&b, &owner).await;
    b.advance(10 * MINUTE_MS + 1);
    let (s, ctype, expired) = enrol_driver_from(&b, new_device(), &old.code, None).await;
    assert_eq!((s, ctype.as_str()), (StatusCode::FORBIDDEN, "application/problem+json"));
    let (_, _, unknown) = enrol_driver_from(&b, new_device(), &wrong_code(&old.code), None).await;
    assert_eq!(expired, unknown, "an expired code and an unknown one get the same answer");
    // A new invite made now works.
    let again = make_invite(&b, &owner).await;
    assert_eq!(enrol_driver_from(&b, new_device(), &again.code, None).await.0, StatusCode::OK);
}

/// 003: 5 wrong bare codes from one device id lock that device out for 10 minutes (a sixth with the right code is refused);
/// likewise 5 from one client address, whatever the device ids; another sender is not affected; the lock ends after 10 minutes.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn int_srv_invite_003() {
    let b = boot(None).await;
    let owner = enrol_owner(&b).await;
    let (device_a, address_a) = (new_device(), "203.0.113.7");

    // One device id, a different address each time.
    let invite = make_invite(&b, &owner).await;
    for i in 0..5 {
        let address = format!("198.51.100.{}", i + 1);
        let (s, _, _) = enrol_driver_from(&b, device_a, &wrong_code(&invite.code), Some(&address)).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "wrong try {i}");
    }
    let (s, _, _) = enrol_driver_from(&b, device_a, &invite.code, Some("198.51.100.99")).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "the locked device is refused with the right code");

    // One address, a different device id each time.
    for i in 0..5 {
        let (s, _, _) = enrol_driver_from(&b, new_device(), &wrong_code(&invite.code), Some(address_a)).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "wrong try {i}");
    }
    let (s, _, _) = enrol_driver_from(&b, new_device(), &invite.code, Some(address_a)).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "the locked address is refused with the right code");

    // Neither lock touches another sender: a new device from a new address enrols with the right code.
    let other = enrol_driver_from(&b, new_device(), &invite.code, Some("192.0.2.55")).await;
    assert_eq!(other.0, StatusCode::OK, "{}", String::from_utf8_lossy(&other.2));

    // 10 minutes later both senders may try again (with a new invite: the first one is spent and old).
    b.advance(10 * MINUTE_MS + 1);
    let invite = make_invite(&b, &owner).await;
    assert_eq!(enrol_driver_from(&b, device_a, &invite.code, Some("198.51.100.99")).await.0, StatusCode::OK, "the device is free again");
    let invite = make_invite(&b, &owner).await;
    assert_eq!(enrol_driver_from(&b, new_device(), &invite.code, Some(address_a)).await.0, StatusCode::OK, "the address is free again");
}

/// 004: the keyed hash is unique among live invites: an invite whose drawn code is held by another household's live invite
/// draws another code, and each code finds its own household.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn int_srv_invite_004() {
    // The second household's first draw is the code the first household's live invite already holds.
    let (first, second, third) = ("11112222", "11112222", "33334444");
    let b = boot(Some(vec![first, second, third])).await;
    let (a, c) = (enrol_owner(&b).await, enrol_owner(&b).await);
    let invite_a = make_invite(&b, &a).await;
    let invite_c = make_invite(&b, &c).await;
    assert_eq!(invite_a.code, first);
    assert_eq!(invite_c.code, third, "the collision drew another code");
    let (s, _, body) = enrol_driver_from(&b, new_device(), &invite_a.code, None).await;
    assert_eq!((s, tokens(&body).household_id), (StatusCode::OK, a.tokens.household_id.clone()));
    let (s, _, body) = enrol_driver_from(&b, new_device(), &invite_c.code, None).await;
    assert_eq!((s, tokens(&body).household_id), (StatusCode::OK, c.tokens.household_id.clone()));
}

/// 005: `GET /join/{code}` answers a page that links to `/app/` and shows the code as 4+4; a path that is not 8 digits is
/// 404 and is never echoed. No database is needed.
#[tokio::test]
async fn int_srv_invite_005() {
    let b = boot_without_database();
    let get = |uri: &'static str| call(&b.app, Method::GET, uri, None, None, "");
    let (s, ctype, body) = get("/join/12345678").await;
    let page = String::from_utf8(body).expect("utf-8");
    assert_eq!((s, ctype.as_str()), (StatusCode::OK, "text/html; charset=utf-8"));
    assert!(page.contains("href=\"/app/\""), "{page}");
    assert!(page.contains("1234 5678"));
    assert!(!page.contains("{code}"));
    assert_eq!(get("/join/1234-5678").await.0, StatusCode::OK, "the grouped form too");
    for bad in ["/join/1234567", "/join/123456789", "/join/abcdefgh", "/join/%3Cscript%3Ealert(1)%3C%2Fscript%3E", "/join/1234%205a78"] {
        let (s, _, body) = call(&b.app, Method::GET, bad, None, None, "").await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{bad}");
        assert!(!String::from_utf8_lossy(&body).contains("script"), "{bad} was echoed");
    }
}

/// 006: the keyed hash is HMAC-SHA-256 (RFC 4231 test case 2), the key matters, and the sender lockouts count 5 wrong tries in a
/// window of 10 minutes per key and lock for 10 minutes. No database is needed.
#[test]
fn int_srv_invite_006() {
    let expected = "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843";
    let got: String = keyed_hash(b"Jefe", b"what do ya want for nothing?").iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(got, expected);
    assert_ne!(keyed_hash(&[1; 32], b"12345678"), keyed_hash(&[2; 32], b"12345678"));
    assert_eq!(keyed_hash(&[1; 32], b"12345678"), keyed_hash(&[1; 32], b"12345678"));
    assert_eq!(keyed_hash(&[7; 100], b"x"), keyed_hash(&[7; 100], b"x"), "a key longer than a block is hashed first");

    let locks = Lockouts::default();
    let (a, b) = ([String::from("device:a"), String::from("address:x")], [String::from("device:b"), String::from("address:y")]);
    let t0 = START_MS;
    for i in 0..4 {
        locks.wrong(&a, t0 + i);
        assert!(!locks.locked(&a, t0 + i), "{i} wrong tries do not lock");
    }
    locks.wrong(&a, t0 + 4);
    assert!(locks.locked(&a, t0 + 5), "the fifth locks");
    assert!(locks.locked(&[String::from("address:x")], t0 + 5), "each key of the sender is locked");
    assert!(!locks.locked(&b, t0 + 5), "another sender is not");
    assert!(locks.locked(&a, t0 + 4 + 10 * MINUTE_MS - 1), "locked for 10 minutes");
    assert!(!locks.locked(&a, t0 + 4 + 10 * MINUTE_MS), "free after 10 minutes");
    // Four wrong tries, then a pause longer than the window: the count starts again.
    for i in 0..4 {
        locks.wrong(&b, t0 + i);
    }
    locks.wrong(&b, t0 + 10 * MINUTE_MS + 10);
    assert!(!locks.locked(&b, t0 + 10 * MINUTE_MS + 11));
}

/// 007: what a person types or scans is read strictly (md-identity). No database is needed.
#[test]
fn int_srv_invite_007() {
    for ok in ["12345678", "1234 5678", "1234-5678", " 1234 5678 "] {
        assert_eq!(parse_bare(ok).as_deref(), Ok("12345678"), "{ok:?}");
    }
    let (long, blanks) = ("1".repeat(40), " ".repeat(40));
    for bad in ["", "1234567", "123456789", "1234 567a", "1234.5678", "１２３４５６７８", long.as_str(), blanks.as_str()] {
        assert!(parse_bare(bad).is_err(), "{bad:?}");
    }
    assert_eq!(format_code("12345678"), "1234 5678");
    assert_eq!(format_code("abc"), "abc");
    let qr = format!("mdinv1.{:032x}.12345678", 7u128);
    assert!(matches!(parse_presented(&qr), Ok(Presented::Qr(_, code)) if code == "12345678"));
    assert_eq!(parse_presented("1234 5678"), Ok(Presented::Bare("12345678".to_owned())));
    assert!(parse_presented("mdinv1.nothex.12345678").is_err());
    assert!(parse_presented("not a code").is_err());
}
