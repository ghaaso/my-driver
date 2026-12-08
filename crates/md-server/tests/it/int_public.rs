//! Tests of `md-x-int-public`: the public files (`MD_PUBLIC_DIR`) and the owner passkey's origins. 001 needs no database;
//! 002 and 003 enrol an owner over PostgreSQL (`MD_PG_URL`; run with `-- --include-ignored`). Every key and nonce is random.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicI64, AtomicU64, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use md_server::{
    auth::Sessions,
    edge::{EdgeConfig, edge_stack},
    public::PublicConfig,
    routes::{Api, PgDirectory, PgState, router, signin::SignIn},
    signing::Ed25519Signer,
};
use md_store_pg::{pool::connect, rls::migrate, store::PgStore};
use md_types::{ids::DeviceId, time::Timestamp};
use md_wire::{codec, dto::*};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use sha2::{Digest, Sha256};
use tower::ServiceExt;

const START_MS: i64 = 1_700_000_000_000;
const ASSETLINKS: &str = r#"[{"relation":["delegate_permission/common.get_login_creds"],"target":{"namespace":"android_app","package_name":"cc.mydriver.app","sha256_cert_fingerprints":["00"]}}]"#;
const SECRET: &[u8] = b"outside the public folder";
const APK_KIND: &str = "application/vnd.android.package-archive";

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

/// A scratch folder under the system temp folder, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("md-int-public-{}", fresh()));
        std::fs::create_dir_all(root.join("public")).expect("scratch folder");
        Self(root)
    }

    fn public(&self) -> PathBuf {
        self.0.join("public")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn get(app: &Router, uri: &str) -> (StatusCode, String, Vec<u8>) {
    let res = app.clone().oneshot(Request::builder().method(Method::GET).uri(uri).body(Body::empty()).expect("request")).await.expect("response");
    let status = res.status();
    let ctype = res.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or_default().to_owned();
    (status, ctype, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
}

fn app_with(dir: Option<&Path>) -> Router {
    let get_env = |k: &str| (k == "MD_PUBLIC_DIR").then(|| dir.map(|d| d.to_string_lossy().into_owned())).flatten();
    let cfg = PublicConfig::from_lookup(&get_env).expect("public config");
    edge_stack(cfg.routes(), &EdgeConfig::default())
}

/// Owns "with MD_PUBLIC_DIR set, assetlinks.json and /app/ are served with the right content type and a path with .. is
/// refused; without MD_PUBLIC_DIR both answer 404": the three kinds of file arrive whole (the APK is larger than one read
/// chunk), nothing else in the folder is served, and no spelling of `..` reaches a file outside it.
#[tokio::test]
async fn int_public_001() {
    let s = Scratch::new();
    let apk: Vec<u8> = (0..200_000u32).map(|i| u8::try_from(i % 251).expect("byte")).collect();
    std::fs::write(s.public().join("assetlinks.json"), ASSETLINKS).expect("write");
    std::fs::write(s.public().join("index.html"), "<!doctype html><title>My Driver</title>").expect("write");
    std::fs::write(s.public().join("mydriver.apk"), &apk).expect("write");
    std::fs::write(s.public().join("notes.txt"), "not served").expect("write");
    std::fs::create_dir(s.public().join("folder.apk")).expect("dir");
    std::fs::write(s.0.join("secret.apk"), SECRET).expect("write");

    let app = app_with(Some(&s.public()));
    let (st, ct, body) = get(&app, "/.well-known/assetlinks.json").await;
    assert_eq!((st, ct.as_str(), body.as_slice()), (StatusCode::OK, "application/json", ASSETLINKS.as_bytes()));
    for uri in ["/app/", "/app/index.html"] {
        let (st, ct, body) = get(&app, uri).await;
        assert_eq!((st, ct.as_str()), (StatusCode::OK, "text/html; charset=utf-8"), "{uri}");
        assert!(String::from_utf8_lossy(&body).contains("My Driver"), "{uri}");
    }
    let (st, ct, body) = get(&app, "/app/mydriver.apk").await;
    assert_eq!((st, ct.as_str()), (StatusCode::OK, APK_KIND));
    assert_eq!(body, apk);

    // Refused: other files, a folder with an .apk name, a missing file, and every way to write `..`.
    for uri in [
        "/app/notes.txt",
        "/app/folder.apk",
        "/app/missing.apk",
        "/app/secret.apk",
        "/app/..%2Fsecret.apk",
        "/app/%2e%2e%2fsecret.apk",
        "/app/..%5Csecret.apk",
        "/app/..%2F..%2Fsecret.apk",
        "/app/../secret.apk",
        "/app/%2e%2e/secret.apk",
        "/.well-known/../app/mydriver.apk/../../secret.apk",
    ] {
        let (st, _, body) = get(&app, uri).await;
        assert_ne!(st, StatusCode::OK, "{uri}");
        assert!(!body.windows(SECRET.len()).any(|w| w == SECRET), "{uri} leaked the file");
    }
    for uri in ["/app/notes.txt", "/app/folder.apk", "/app/missing.apk", "/app/..%2Fsecret.apk", "/app/%2e%2e%2fsecret.apk", "/app/..%5Csecret.apk"] {
        assert_eq!(get(&app, uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }

    // Without MD_PUBLIC_DIR neither exists.
    let off = app_with(None);
    for uri in ["/.well-known/assetlinks.json", "/app/", "/app/mydriver.apk"] {
        assert_eq!(get(&off, uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
    // A folder that does not exist is a configuration error, not a silent 404.
    let missing = s.0.join("no-such-folder").to_string_lossy().into_owned();
    assert!(PublicConfig::from_lookup(&|k| (k == "MD_PUBLIC_DIR").then(|| missing.clone())).is_err());
}

fn url() -> String {
    std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run")
}

fn pub_b64(k: &SigningKey) -> String {
    codec::b64_encode(&k.verifying_key().to_sec1_bytes())
}

fn sign_raw(k: &SigningKey, msg: &[u8]) -> Vec<u8> {
    let sig: Signature = k.sign(msg);
    sig.to_bytes().to_vec()
}

/// The server built as `build_server` builds the sign-in: from the three settings the unit reads.
async fn boot(env: &HashMap<&str, String>) -> Router {
    let cfg = PublicConfig::from_lookup(&|k| env.get(k).cloned()).expect("public config");
    let pool = connect(&url(), 8).expect("pool");
    migrate(&pool).await.expect("migrate");
    let store = PgStore::new(pool);
    let dir = PgDirectory::new(store.clone());
    let clock = Arc::new(AtomicI64::new(START_MS));
    let clock_fn: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(move || Timestamp::from_unix_millis(clock.load(Ordering::SeqCst)));
    let sign_in = SignIn::new(store.clone(), clock_fn.clone()).with_passkey_policy(cfg.passkey.clone());
    let sessions = Arc::new(Sessions::default().with_sign_in(Arc::new(sign_in)));
    let api = Arc::new(Api::with_state(
        Arc::new(dir),
        Arc::new(PgState::new(store)),
        Arc::new(Ed25519Signer::from_seed(&[9; 32])),
        Arc::new(md_relay::channel::Relay::new()),
        clock_fn,
        "1.0.0",
    ));
    router(api, sessions).merge(cfg.routes())
}

async fn call(app: &Router, uri: &str, body: &str) -> (StatusCode, Vec<u8>) {
    let req = Request::builder().method(Method::POST).uri(uri).header("Idempotency-Key", "k-1").body(Body::from(body.to_owned())).expect("request");
    let res = app.clone().oneshot(req).await.expect("response");
    let status = res.status();
    (status, to_bytes(res.into_body(), usize::MAX).await.expect("body").to_vec())
}

async fn nonce(app: &Router) -> Vec<u8> {
    let (s, body) = call(app, "/v1/auth/nonce", "{}").await;
    assert_eq!(s, StatusCode::OK);
    let n: NonceResponse = serde_json::from_slice(&body).expect("nonce");
    codec::b64_decode(&n.nonce, "nonce", 64).expect("b64")
}

/// The credential of an owner passkey: the software passkey's (the assertion signs the nonce itself) when `web_authn` is
/// `None`, else the WebAuthn assertion Credential Manager makes for `origin` and `rp_id`.
fn credential(passkey: &SigningKey, nonce: &[u8], web_authn: Option<(&str, &str)>) -> String {
    let mut c = serde_json::json!({
        "credential_id": codec::b64_encode(&fresh().to_be_bytes()),
        "public_key": pub_b64(passkey),
        "recovery_codes": ["RECOVER0001", "RECOVER0002"],
        "nonce": codec::b64_encode(nonce),
        "assertion": codec::b64_encode(&sign_raw(passkey, nonce)),
    });
    if let Some((rp_id, origin)) = web_authn {
        let client = serde_json::json!({
            "type": "webauthn.get",
            "challenge": URL_SAFE_NO_PAD.encode(nonce),
            "origin": origin,
            "androidPackageName": "cc.mydriver.app",
        })
        .to_string()
        .into_bytes();
        let mut auth = Sha256::digest(rp_id.as_bytes()).to_vec();
        auth.extend_from_slice(&[0x05, 0, 0, 0, 1]);
        let mut signed = auth.clone();
        signed.extend_from_slice(&Sha256::digest(&client));
        c["client_data_json"] = codec::b64_encode(&client).into();
        c["authenticator_data"] = codec::b64_encode(&auth).into();
        c["assertion"] = codec::b64_encode(&sign_raw(passkey, &signed)).into();
    }
    c.to_string()
}

/// Enrols a new owner device with a passkey credential made by `make(passkey, nonce)`; returns the status.
async fn enrol(app: &Router, make: impl Fn(&SigningKey, &[u8]) -> String) -> StatusCode {
    let (device, key, passkey) = (DeviceId::from_u128(fresh()), random_key(), random_key());
    let n = nonce(app).await;
    let body = serde_json::to_string(&EnrolOwnerRequest {
        device_id: codec::id_to_hex(device.as_u128()),
        device_public_key: pub_b64(&key),
        passkey_credential: make(&passkey, &n),
        attestation: None,
    })
    .expect("json");
    call(app, "/v1/enrol/owner", &body).await.0
}

fn apk_origin(hash: &str) -> String {
    format!("android:apk-key-hash:{hash}")
}

/// Owns "an owner passkey assertion made in software with origin android:apk-key-hash:<h> enrols when h is in
/// MD_ANDROID_APK_HASHES and is refused otherwise": a listed hash enrols, an unlisted one, another relying party and a
/// credential with only one of the two WebAuthn parts are refused with 401.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn int_public_002() {
    let (listed, other) = (URL_SAFE_NO_PAD.encode([0x11u8; 32]), URL_SAFE_NO_PAD.encode([0x22u8; 32]));
    let env = HashMap::from([("MD_ANDROID_APK_HASHES", format!("{listed},{}", URL_SAFE_NO_PAD.encode([0x33u8; 32])))]);
    let app = boot(&env).await;

    assert_eq!(enrol(&app, |k, n| credential(k, n, Some(("mydriver.cc", &apk_origin(&listed))))).await, StatusCode::OK);
    assert_eq!(enrol(&app, |k, n| credential(k, n, Some(("mydriver.cc", &apk_origin(&other))))).await, StatusCode::UNAUTHORIZED);
    assert_eq!(enrol(&app, |k, n| credential(k, n, Some(("evil.example", &apk_origin(&listed))))).await, StatusCode::UNAUTHORIZED);
    let half = |k: &SigningKey, n: &[u8]| {
        let mut c: serde_json::Value = serde_json::from_str(&credential(k, n, Some(("mydriver.cc", &apk_origin(&listed))))).expect("json");
        c.as_object_mut().expect("object").remove("authenticator_data");
        c.to_string()
    };
    assert_eq!(enrol(&app, half).await, StatusCode::UNAUTHORIZED);

    // With the list empty (the default) no Android origin enrols.
    let closed = boot(&HashMap::new()).await;
    assert_eq!(enrol(&closed, |k, n| credential(k, n, Some(("mydriver.cc", &apk_origin(&listed))))).await, StatusCode::UNAUTHORIZED);
}

/// Owns "the existing https-origin enrolment still passes": the software passkey (no client data) and a WebAuthn assertion
/// for `https://mydriver.cc` both enrol on a server with no Android hash configured, and another https origin is refused.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn int_public_003() {
    let app = boot(&HashMap::new()).await;
    assert_eq!(enrol(&app, |k, n| credential(k, n, None)).await, StatusCode::OK);
    assert_eq!(enrol(&app, |k, n| credential(k, n, Some(("mydriver.cc", "https://mydriver.cc")))).await, StatusCode::OK);
    assert_eq!(enrol(&app, |k, n| credential(k, n, Some(("mydriver.cc", "https://evil.example")))).await, StatusCode::UNAUTHORIZED);

    // MD_PASSKEY_RP_ID moves the relying party: the default one is then refused.
    let other = boot(&HashMap::from([("MD_PASSKEY_RP_ID", "example.org".to_owned())])).await;
    assert_eq!(enrol(&other, |k, n| credential(k, n, Some(("example.org", "https://example.org")))).await, StatusCode::OK);
    assert_eq!(enrol(&other, |k, n| credential(k, n, Some(("mydriver.cc", "https://mydriver.cc")))).await, StatusCode::UNAUTHORIZED);
}
