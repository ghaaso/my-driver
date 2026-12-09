//! Tests of `md-x-server-signin`: owner and driver enrolment, nonces, refresh and the owner's invites over PostgreSQL
//! (`MD_PG_URL`; run with `-- --include-ignored`). Every key, nonce, code and token is random per run.

use std::sync::{
    Arc,
    atomic::{AtomicI64, AtomicU64, Ordering},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use md_integrity::attestation::{ListSource, RevocationCache, RevocationList};
use md_server::{
    auth::Sessions,
    routes::{
        Api, Directory, PgDirectory, PgState, router,
        signin::{AttestationPolicy, SignIn},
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
    store: PgStore,
    dir: PgDirectory,
    clock: Arc<AtomicI64>,
}

impl Boot {
    fn advance(&self, ms: i64) {
        self.clock.fetch_add(ms, Ordering::SeqCst);
    }
}

async fn boot(policy: Option<AttestationPolicy>) -> Boot {
    let pool = connect(&url(), 8).expect("pool");
    migrate(&pool).await.expect("migrate");
    let store = PgStore::new(pool);
    let dir = PgDirectory::new(store.clone());
    let clock = Arc::new(AtomicI64::new(START_MS));
    let c = clock.clone();
    let clock_fn: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(c.load(Ordering::SeqCst)));
    let mut sign_in = SignIn::new(store.clone(), clock_fn.clone());
    if let Some(p) = policy {
        sign_in = sign_in.with_attestation(p);
    }
    let sessions = Arc::new(Sessions::default().with_sign_in(Arc::new(sign_in)));
    let api = Arc::new(Api::with_state(
        Arc::new(dir.clone()),
        Arc::new(PgState::new(store.clone())),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        clock_fn,
        "1.0.0",
    ));
    Boot { app: router(api, sessions), store, dir, clock }
}

async fn call(app: &Router, method: Method, uri: &str, bearer: Option<&str>, body: &str) -> (StatusCode, String, Vec<u8>) {
    let mut req = Request::builder().method(method).uri(uri).header("Idempotency-Key", "k-1");
    if let Some(t) = bearer {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    let res = app.clone().oneshot(req.body(Body::from(body.to_owned())).expect("request")).await.expect("response");
    let status = res.status();
    let ctype = res.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or_default().to_owned();
    (status, ctype, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
}

fn tokens(body: &[u8]) -> SessionTokens {
    serde_json::from_slice(body).expect("session tokens")
}

async fn nonce(b: &Boot) -> Vec<u8> {
    let (s, _, body) = call(&b.app, Method::POST, "/v1/auth/nonce", None, "{}").await;
    assert_eq!(s, StatusCode::OK);
    let n: NonceResponse = serde_json::from_slice(&body).expect("nonce");
    let bytes = codec::b64_decode(&n.nonce, "nonce", 64).expect("b64");
    assert_eq!(bytes.len(), 32);
    bytes
}

/// A passkey credential whose assertion is signed with `signer` (the passkey's own key unless a test says otherwise) over `nonce`.
fn credential(passkey: &SigningKey, signer: &SigningKey, nonce: &[u8]) -> String {
    serde_json::json!({
        "credential_id": codec::b64_encode(&fresh().to_be_bytes()),
        "public_key": pub_b64(passkey),
        "recovery_codes": ["RECOVER0001", "RECOVER0002"],
        "nonce": codec::b64_encode(nonce),
        "assertion": sign_b64(signer, nonce),
    })
    .to_string()
}

fn owner_body(device: DeviceId, key: &SigningKey, credential: String, attestation: Option<String>) -> String {
    serde_json::to_string(&EnrolOwnerRequest {
        device_id: codec::id_to_hex(device.as_u128()),
        device_public_key: pub_b64(key),
        passkey_credential: credential,
        attestation,
    })
    .expect("json")
}

/// A household with an enrolled owner device: the owner's tokens, device, key.
struct Owner {
    tokens: SessionTokens,
    device: DeviceId,
    key: SigningKey,
}

async fn enrol_owner(b: &Boot) -> Owner {
    let (device, key, passkey) = (DeviceId::from_u128(fresh()), random_key(), random_key());
    let n = nonce(b).await;
    let (s, _, body) = call(&b.app, Method::POST, "/v1/enrol/owner", None, &owner_body(device, &key, credential(&passkey, &passkey, &n), None)).await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    Owner { tokens: tokens(&body), device, key }
}

fn uri(household: &str, tail: &str) -> String {
    format!("/v1/households/{household}/{tail}")
}

async fn make_invite(b: &Boot, o: &Owner) -> InviteResponse {
    let (s, _, body) = call(&b.app, Method::POST, &uri(&o.tokens.household_id, "invites"), Some(&o.tokens.access_token), "{}").await;
    assert_eq!(s, StatusCode::OK);
    serde_json::from_slice(&body).expect("invite")
}

async fn enrol_driver_with(b: &Boot, device: DeviceId, key: &SigningKey, invite_code: &str) -> (StatusCode, String, Vec<u8>) {
    let body = serde_json::to_string(&EnrolDriverRequest {
        device_id: codec::id_to_hex(device.as_u128()),
        device_public_key: pub_b64(key),
        invite_code: invite_code.to_owned(),
        attestation: None,
        date_of_birth: "1990-01-31".to_owned(),
    })
    .expect("json");
    call(&b.app, Method::POST, "/v1/enrol/driver", None, &body).await
}

async fn refresh_with(b: &Boot, device: DeviceId, nonce: &[u8], signer: &SigningKey, refresh_token: &str) -> (StatusCode, String, Vec<u8>) {
    let body = serde_json::to_string(&RefreshRequest {
        device_id: codec::id_to_hex(device.as_u128()),
        nonce: codec::b64_encode(nonce),
        signature: sign_b64(signer, nonce),
    })
    .expect("json");
    call(&b.app, Method::POST, "/v1/auth/refresh", Some(refresh_token), &body).await
}

/// 200 when the token reaches an owner-only route of the household, 403 for another role, 401 for no valid token.
async fn probe(b: &Boot, household: &str, token: &str) -> StatusCode {
    call(&b.app, Method::GET, &uri(household, "sync-status"), Some(token), "").await.0
}

fn household_of(t: &SessionTokens) -> md_types::ids::HouseholdId {
    md_types::ids::HouseholdId::from_u128(codec::id_from_hex(&t.household_id).expect("hex"))
}

/// Owns "owner enrolment verifies the passkey credential ... creates the household with the owner's device as role Owner",
/// "tokens are 32 random bytes, base64url ... a newly issued token works without a restart", and "an attestation is verified
/// and stored as evidence, not a gate": a valid credential returns tokens that work on the household's routes at once, a
/// failing attestation does not stop the enrolment, and the access token stops working after `expires_in_s`.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_signin_inv_001() {
    let policy = AttestationPolicy {
        roots: Vec::new(),
        revocation: RevocationCache::new(RevocationList::new(Vec::<String>::new(), ListSource::Pinned, Timestamp::from_unix_millis(START_MS))),
        package_name: "pk.mydriver.test".to_owned(),
        signing_cert_sha256: [7; 32],
    };
    let b = boot(Some(policy)).await;
    let (device, key, passkey) = (DeviceId::from_u128(fresh()), random_key(), random_key());
    let (n_pass, n_att) = (nonce(&b).await, nonce(&b).await);
    let attestation = serde_json::json!({ "nonce": codec::b64_encode(&n_att), "chain": [codec::b64_encode(b"not a certificate")] }).to_string();
    let (s, _, body) = call(&b.app, Method::POST, "/v1/enrol/owner", None, &owner_body(device, &key, credential(&passkey, &passkey, &n_pass), Some(attestation))).await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let t = tokens(&body);
    // Tokens: 32 random bytes in base64url (43 characters), a different pair every time.
    assert_eq!(t.access_token.len(), 43);
    assert_eq!(t.refresh_token.len(), 43);
    assert_ne!(t.access_token, t.refresh_token);
    assert_eq!(t.expires_in_s, 900);
    // The access token works on the new household's routes at once, as role Owner.
    assert_eq!(probe(&b, &t.household_id, &t.access_token).await, StatusCode::OK);
    // The refresh token is not an access token.
    assert_eq!(probe(&b, &t.household_id, &t.refresh_token).await, StatusCode::UNAUTHORIZED);
    // The attestation failed (no roots), was stored as evidence, and did not stop the enrolment.
    let (outcome, _, detail) = b.store.attestation(household_of(&t), device).await.expect("db").expect("evidence row");
    assert_eq!(outcome, "failed");
    assert!(!detail.is_empty());
    // The access token expires.
    b.advance(i64::from(t.expires_in_s) * 1000 + 1);
    assert_eq!(probe(&b, &t.household_id, &t.access_token).await, StatusCode::UNAUTHORIZED);
}

/// Owns "owner enrolment verifies the passkey credential with md-identity ... creates the household": a credential with a
/// wrong assertion, a reused nonce, an invalid passkey key or no nonce is refused with problem+json and no household or device is created.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_signin_inv_002() {
    let b = boot(None).await;
    let passkey = random_key();
    let try_enrol = |device: DeviceId, key: SigningKey, cred: String| {
        let (app, body) = (b.app.clone(), owner_body(device, &key, cred, None));
        async move { call(&app, Method::POST, "/v1/enrol/owner", None, &body).await }
    };
    let none_created = |device: DeviceId| {
        let store = b.store.clone();
        async move { assert_eq!(store.device_household(device).await.expect("db"), None, "no household was created") }
    };
    // The assertion is signed by another key.
    let (device, n) = (DeviceId::from_u128(fresh()), nonce(&b).await);
    let (s, ctype, _) = try_enrol(device, random_key(), credential(&passkey, &random_key(), &n)).await;
    assert_eq!((s, ctype.as_str()), (StatusCode::UNAUTHORIZED, "application/problem+json"));
    none_created(device).await;
    // A nonce the server never issued.
    let device = DeviceId::from_u128(fresh());
    let stray = [5u8; 32];
    assert_eq!(try_enrol(device, random_key(), credential(&passkey, &passkey, &stray)).await.0, StatusCode::UNAUTHORIZED);
    none_created(device).await;
    // The passkey public key is not a P-256 point.
    let (device, n) = (DeviceId::from_u128(fresh()), nonce(&b).await);
    let bad = serde_json::json!({ "credential_id": "AAAA", "public_key": codec::b64_encode(&[1, 2, 3]), "recovery_codes": ["RECOVER0001"],
        "nonce": codec::b64_encode(&n), "assertion": sign_b64(&passkey, &n) })
    .to_string();
    assert_eq!(try_enrol(device, random_key(), bad).await.0, StatusCode::UNAUTHORIZED);
    none_created(device).await;
    // Not JSON at all.
    assert_eq!(try_enrol(DeviceId::from_u128(fresh()), random_key(), "garbage".to_owned()).await.0, StatusCode::UNAUTHORIZED);
    // A good credential works once; the same nonce again is refused.
    let (device, key, n) = (DeviceId::from_u128(fresh()), random_key(), nonce(&b).await);
    let cred = credential(&passkey, &passkey, &n);
    assert_eq!(try_enrol(device, key.clone(), cred.clone()).await.0, StatusCode::OK);
    let device2 = DeviceId::from_u128(fresh());
    assert_eq!(try_enrol(device2, random_key(), cred).await.0, StatusCode::UNAUTHORIZED);
    none_created(device2).await;
}

/// Owns "driver enrolment redeems the invite with md-identity `Invite::redeem` (10-minute validity, 5 wrong tries) and enrols
/// the device as role Driver": the right code returns tokens that act as Driver, and a used code, an expired code and any
/// code after 5 wrong tries are refused.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_signin_inv_003() {
    let b = boot(None).await;
    let owner = enrol_owner(&b).await;
    let h = owner.tokens.household_id.clone();

    // The right code: tokens as role Driver (a driver reads its own outbox but not the owner-only routes).
    let invite = make_invite(&b, &owner).await;
    assert_eq!(invite.expires_in_s, 600);
    assert!(invite.qr_payload.ends_with(&invite.code));
    let (device, key) = (DeviceId::from_u128(fresh()), random_key());
    let (s, _, body) = enrol_driver_with(&b, device, &key, &invite.qr_payload).await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let driver = tokens(&body);
    assert_eq!(driver.household_id, h);
    assert_eq!(call(&b.app, Method::GET, &uri(&h, "outbox"), Some(&driver.access_token), "").await.0, StatusCode::OK);
    assert_eq!(probe(&b, &h, &driver.access_token).await, StatusCode::FORBIDDEN);
    // Single use: the same invite again is refused.
    let (s, ctype, _) = enrol_driver_with(&b, DeviceId::from_u128(fresh()), &random_key(), &invite.qr_payload).await;
    assert_eq!((s, ctype.as_str()), (StatusCode::FORBIDDEN, "application/problem+json"));

    // Expired after 10 minutes.
    let invite = make_invite(&b, &owner).await;
    b.advance(10 * MINUTE_MS + 1);
    assert_eq!(enrol_driver_with(&b, DeviceId::from_u128(fresh()), &random_key(), &invite.qr_payload).await.0, StatusCode::FORBIDDEN);

    // A wrong code is refused; 5 wrong tries lock the invite, even for the right code.
    let invite = make_invite(&b, &owner).await;
    let wrong = format!("mdinv1.{h}.AAAAAAAA");
    for _ in 0..5 {
        assert_eq!(enrol_driver_with(&b, DeviceId::from_u128(fresh()), &random_key(), &wrong).await.0, StatusCode::FORBIDDEN);
    }
    let late = DeviceId::from_u128(fresh());
    assert_eq!(enrol_driver_with(&b, late, &random_key(), &invite.qr_payload).await.0, StatusCode::FORBIDDEN);
    assert_eq!(b.store.device_household(late).await.expect("db"), None, "a refused enrolment enrols nothing");
    // A malformed payload and a household with no invite are refused too.
    assert_eq!(enrol_driver_with(&b, DeviceId::from_u128(fresh()), &random_key(), "not a qr").await.0, StatusCode::FORBIDDEN);
    assert_eq!(enrol_driver_with(&b, DeviceId::from_u128(fresh()), &random_key(), &format!("mdinv1.{:032x}.AAAAAAAA", fresh())).await.0, StatusCode::FORBIDDEN);
}

/// Owns "`/v1/auth/refresh` checks the device key's P-256 signature over that nonce ... it refuses a used, expired or
/// unknown nonce ... and it rotates: the old refresh token stops working": a fresh signature returns new tokens that work, and
/// the old refresh token, a reused nonce, an expired nonce, an unknown nonce and a signature by another key are refused.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_signin_inv_004() {
    let b = boot(None).await;
    let owner = enrol_owner(&b).await;
    let h = owner.tokens.household_id.clone();

    let n1 = nonce(&b).await;
    let (s, _, body) = refresh_with(&b, owner.device, &n1, &owner.key, &owner.tokens.refresh_token).await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let fresh_tokens = tokens(&body);
    assert_ne!(fresh_tokens.refresh_token, owner.tokens.refresh_token);
    assert_ne!(fresh_tokens.access_token, owner.tokens.access_token);
    assert_eq!(probe(&b, &h, &fresh_tokens.access_token).await, StatusCode::OK);

    // The old refresh token no longer works, with a fresh nonce and a valid signature.
    let n2 = nonce(&b).await;
    let (s, ctype, _) = refresh_with(&b, owner.device, &n2, &owner.key, &owner.tokens.refresh_token).await;
    assert_eq!((s, ctype.as_str()), (StatusCode::UNAUTHORIZED, "application/problem+json"));
    // A reused nonce is refused (n1 was spent), even with the current refresh token.
    assert_eq!(refresh_with(&b, owner.device, &n1, &owner.key, &fresh_tokens.refresh_token).await.0, StatusCode::UNAUTHORIZED);
    // A nonce the server never issued.
    assert_eq!(refresh_with(&b, owner.device, &[3u8; 32], &owner.key, &fresh_tokens.refresh_token).await.0, StatusCode::UNAUTHORIZED);
    // A signature by another key.
    let n3 = nonce(&b).await;
    assert_eq!(refresh_with(&b, owner.device, &n3, &random_key(), &fresh_tokens.refresh_token).await.0, StatusCode::UNAUTHORIZED);
    // An expired nonce (5 minutes).
    let n4 = nonce(&b).await;
    b.advance(5 * MINUTE_MS + 1);
    assert_eq!(refresh_with(&b, owner.device, &n4, &owner.key, &fresh_tokens.refresh_token).await.0, StatusCode::UNAUTHORIZED);
    // None of those spent the current refresh token: it still works with a fresh nonce.
    let n5 = nonce(&b).await;
    assert_eq!(refresh_with(&b, owner.device, &n5, &owner.key, &fresh_tokens.refresh_token).await.0, StatusCode::OK);
    // No bearer at all.
    let n6 = nonce(&b).await;
    let body = serde_json::to_string(&RefreshRequest { device_id: codec::id_to_hex(owner.device.as_u128()), nonce: codec::b64_encode(&n6), signature: sign_b64(&owner.key, &n6) }).expect("json");
    assert_eq!(call(&b.app, Method::POST, "/v1/auth/refresh", None, &body).await.0, StatusCode::UNAUTHORIZED);
}

/// Owns "it refuses ... a revoked device": a device the owner has revoked cannot refresh, and the access token it held stops working.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_signin_inv_005() {
    let b = boot(None).await;
    let owner = enrol_owner(&b).await;
    let h = owner.tokens.household_id.clone();
    let invite = make_invite(&b, &owner).await;
    let (device, key) = (DeviceId::from_u128(fresh()), random_key());
    let driver = tokens(&enrol_driver_with(&b, device, &key, &invite.qr_payload).await.2);
    // Before revocation the driver refreshes fine.
    let n = nonce(&b).await;
    let (s, _, body) = refresh_with(&b, device, &n, &key, &driver.refresh_token).await;
    assert_eq!(s, StatusCode::OK);
    let driver = tokens(&body);
    assert_eq!(call(&b.app, Method::GET, &uri(&h, "outbox"), Some(&driver.access_token), "").await.0, StatusCode::OK);
    // The owner's device revokes it.
    assert!(b.dir.revoke(household_of(&owner.tokens), device).await);
    let n = nonce(&b).await;
    let (s, ctype, _) = refresh_with(&b, device, &n, &key, &driver.refresh_token).await;
    assert_eq!((s, ctype.as_str()), (StatusCode::UNAUTHORIZED, "application/problem+json"));
    // Its access token is refused as well, and the owner is unaffected.
    assert_eq!(call(&b.app, Method::GET, &uri(&h, "outbox"), Some(&driver.access_token), "").await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(probe(&b, &h, &owner.tokens.access_token).await, StatusCode::OK);
}

/// Owns "an owner-only `POST /v1/households/{household_id}/invites`": the owner gets a code and QR payload from the OS random
/// source; a driver's token, another household's owner and a request without a token are refused.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_signin_inv_006() {
    let b = boot(None).await;
    let owner = enrol_owner(&b).await;
    let other = enrol_owner(&b).await;
    let h = owner.tokens.household_id.clone();
    let first = make_invite(&b, &owner).await;
    let second = make_invite(&b, &owner).await;
    assert_eq!(first.code.len(), 10);
    assert_ne!(first.code, second.code);
    assert!(first.code.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()));
    // A new invite replaces the old one: only the newest QR redeems.
    assert_eq!(enrol_driver_with(&b, DeviceId::from_u128(fresh()), &random_key(), &first.qr_payload).await.0, StatusCode::FORBIDDEN);
    let (device, key) = (DeviceId::from_u128(fresh()), random_key());
    let (s, _, body) = enrol_driver_with(&b, device, &key, &second.qr_payload).await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let driver = tokens(&body);
    let path = uri(&h, "invites");
    assert_eq!(call(&b.app, Method::POST, &path, Some(&driver.access_token), "{}").await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&b.app, Method::POST, &path, Some(&other.tokens.access_token), "{}").await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&b.app, Method::POST, &path, None, "{}").await.0, StatusCode::UNAUTHORIZED);
}
