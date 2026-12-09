//! Tests of `md-x-server-main`: the served app built from a configuration value (PostgreSQL tests need `MD_PG_URL` and run
//! with `-- --include-ignored`).

use std::{collections::HashMap, path::PathBuf};

use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use md_records::{
    chain::GENESIS,
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    tags::{Tag, TagOwner},
};
use md_server::{
    routes::{PgDirectory, app::{ConfigError, ServerConfig, build_server, check_app_role}},
    };
use md_store_pg::{pool::connect, store::PgStore};
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::{codec, dto::{PullResponse, UploadRequest}};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use tower::ServiceExt;

const NOW: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);

fn random_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("os random");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A key file of random hex under the temp dir; returns its path and its text.
fn key_file(tag: &str) -> (PathBuf, String) {
    let text = random_hex(32);
    let path = std::env::temp_dir().join(format!("md-main-{tag}-{}", random_hex(8)));
    std::fs::write(&path, &text).expect("write key");
    (path, text)
}

struct Env {
    vars: HashMap<&'static str, String>,
    signing: String,
    archive: String,
}

fn env(database_url: &str) -> Env {
    let (sp, signing) = key_file("sign");
    let (ap, archive) = key_file("arch");
    let vars = HashMap::from([
        ("MD_DATABASE_URL", database_url.to_owned()),
        ("MD_SIGNING_KEY_FILE", sp.to_string_lossy().into_owned()),
        ("MD_ARCHIVE_URL", "http://127.0.0.1:9".to_owned()),
        ("MD_ARCHIVE_KEY_FILE", ap.to_string_lossy().into_owned()),
        ("MD_LISTEN_ADDR", "127.0.0.1:0".to_owned()),
    ]);
    Env { vars, signing, archive }
}

fn load(vars: &HashMap<&'static str, String>) -> Result<ServerConfig, ConfigError> {
    ServerConfig::from_lookup(&|k| vars.get(k).cloned())
}

/// Loading the configuration with a required variable missing fails with an error that names the variable and holds no secret.
#[test]
fn server_main_inv_002() {
    let e = env("postgres://user:hunter2pw@localhost/db");
    assert!(load(&e.vars).is_ok());
    for name in ["MD_DATABASE_URL", "MD_SIGNING_KEY_FILE", "MD_ARCHIVE_URL", "MD_ARCHIVE_KEY_FILE", "MD_LISTEN_ADDR"] {
        let mut vars = e.vars.clone();
        vars.remove(name);
        let err = load(&vars).expect_err("missing setting refused").to_string();
        assert!(err.contains(name), "{err} names {name}");
        for secret in ["hunter2pw", e.signing.as_str(), e.archive.as_str()] {
            assert!(!err.contains(secret));
        }
    }
    // A bad key file is refused with its variable, not its content.
    let mut vars = e.vars.clone();
    let bad = std::env::temp_dir().join(format!("md-main-bad-{}", random_hex(8)));
    std::fs::write(&bad, "not hex hunter2pw").expect("write");
    vars.insert("MD_SIGNING_KEY_FILE", bad.to_string_lossy().into_owned());
    let err = load(&vars).expect_err("bad key").to_string();
    assert!(err.contains("MD_SIGNING_KEY_FILE") && !err.contains("hunter2pw"));
}

/// The configuration's Debug output never contains the database password or the key bytes.
#[test]
fn server_main_inv_003() {
    let e = env("postgres://user:hunter2pw@localhost/db");
    let cfg = load(&e.vars).expect("config");
    let shown = format!("{cfg:?} {cfg:#?}");
    assert!(!shown.contains("hunter2pw"));
    assert!(!shown.contains(&e.signing) && !shown.contains(&e.archive));
    let bytes = |h: &str| (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).expect("hex").to_string()).collect::<Vec<_>>().join(", ");
    assert!(!shown.contains(&bytes(&e.signing)) && !shown.contains(&bytes(&e.archive)));
}

fn url() -> String {
    std::env::var("MD_PG_URL").expect("MD_PG_URL is set when the ignored tests are run")
}

fn dev_key(device: DeviceId) -> SigningKey {
    let mut seed = [5u8; 32];
    seed[0] = u8::try_from(device.as_u128() & 0xFF).expect("low byte");
    SigningKey::from_slice(&seed).expect("seed")
}

fn fresh() -> u128 {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("os random");
    u128::from_be_bytes(b) | (1 << 127)
}

/// The app built by the configuration function over the test database serves an upload and a pull through the edge stack,
/// and the record is in PostgreSQL afterwards.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_main_inv_001() {
    let server = build_server(load(&env(&url()).vars).expect("config")).await.expect("server");
    let pool = connect(&url(), 4).expect("pool");
    let store = PgStore::new(pool);
    let (household, device) = (HouseholdId::from_u128(fresh()), DeviceId::from_u128(fresh()));
    let token = random_hex(32).into_bytes();
    store.enrol_device(household, device, "owner", &dev_key(device).verifying_key().to_sec1_bytes()).await.expect("enrol");
    PgDirectory::new(store.clone()).issue_token(household, device, &token).await.expect("token");

    let mut e = Envelope {
        id: RecordId::new(device, Seq::new(1)),
        lamport: 1,
        prev_hash: GENESIS,
        schema_version: 1,
        tag: Tag::new(TagOwner::Records, 0),
        household,
        author: AuthorId(1),
        key: KeyId(1),
        rule_version: 1,
        times: TimeFields { elapsed_realtime_ms: 1, boot_id: 1, wall: NOW, gnss: None, last_anchor: None },
        place: None,
        tree_head_seen: None,
        payload: vec![0x81, 0x01],
        signature: Vec::new(),
    };
    let sig: Signature = dev_key(device).sign(&e.signing_bytes().expect("bytes"));
    e.signature = sig.to_bytes().to_vec();
    let body = serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(device.as_u128()), first_seq: 1, records: vec![codec::record_to_wire(&e).expect("wire")], seen_head: None }).expect("json");
    let uri = format!("/v1/households/{}/records", codec::id_to_hex(household.as_u128()));
    let call = |method: Method, body: String| {
        let req = Request::builder()
            .method(method)
            .uri(&uri)
            .header("authorization", [b"Bearer ".as_slice(), &token].concat())
            .header("Idempotency-Key", "k-main-1")
            .body(Body::from(body))
            .expect("request");
        server.app.clone().oneshot(req)
    };
    let res = call(Method::POST, body).await.expect("upload");
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res.headers().contains_key("x-request-id"), "answered through the edge stack");
    let res = call(Method::GET, String::new()).await.expect("pull");
    assert_eq!(res.status(), StatusCode::OK);
    let page: PullResponse = serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.expect("body")).expect("pull");
    assert_eq!(page.records.len(), 1);
    // Straight from PostgreSQL, past the server.
    assert_eq!(store.list_after(household, 0, 10).await.expect("list").len(), 1);
    server.stop_jobs();
}

/// Startup is refused when the app role the queries run as is a superuser or has BYPASSRLS; the real app role passes.
#[tokio::test]
#[ignore = "needs MD_PG_URL"]
async fn server_main_inv_004() {
    let server = build_server(load(&env(&url()).vars).expect("config")).await.expect("the md_app role passes");
    let client = server.pool.get().await.expect("client");
    let row = client.query_one("SELECT current_user::text, (SELECT rolsuper OR rolbypassrls FROM pg_roles WHERE rolname = current_user)", &[]).await.expect("who");
    let (owner, owner_bypasses): (String, bool) = (row.get(0), row.get(1));
    drop(client);
    assert!(owner_bypasses, "the test database owner is a superuser, the case the guard exists for");
    let err = check_app_role(&server.pool, &owner).await.expect_err("refused").to_string();
    assert!(err.contains(&owner) && err.contains("superuser"), "{err}");
    assert!(check_app_role(&server.pool, "md_no_such_role").await.is_err(), "a missing role is refused");
    server.stop_jobs();
}
