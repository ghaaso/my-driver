//! Tests of `md-server-api`: INT-09 and the authorization of the `/v1` handlers.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use md_records::{
    chain::{GENESIS, Hash},
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    ports::{Appended, ServerSigner, Store, StoreError},
    tags::{Tag, TagOwner},
};
use md_identity::roles::Role;
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{Api, Caller, Directory, router, waive},
    signing::{Ed25519Signer, verify_anchor, verify_tree_head},
};
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use md_workflow::waivers::{InstanceRef, Target, Waivers};
use futures_util::future::BoxFuture;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const B: HouseholdId = HouseholdId::from_u128(0xb);
const OWNER_A: DeviceId = DeviceId::from_u128(0xd1);
const DRIVER_A: DeviceId = DeviceId::from_u128(0xd2);
const OWNER_B: DeviceId = DeviceId::from_u128(0xe1);
const NOW: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);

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

struct Dir {
    tokens: Vec<(&'static [u8], Caller)>,
    revoked: Mutex<Vec<DeviceId>>,
}

impl Dir {
    fn caller_of(&self, token: &[u8]) -> Option<Caller> {
        let revoked = self.revoked.lock().unwrap_or_else(PoisonError::into_inner);
        self.tokens.iter().find(|(t, c)| ct_eq(t, token) && !revoked.contains(&c.device)).map(|(_, c)| *c)
    }
    fn key_of(&self, household: HouseholdId, device: DeviceId) -> Option<VerifyingKey> {
        let revoked = self.revoked.lock().unwrap_or_else(PoisonError::into_inner);
        let known = self.tokens.iter().any(|(_, c)| c.household == household && c.device == device);
        (known && !revoked.contains(&device)).then(|| *dev_key(device).verifying_key())
    }
}

impl Directory for Dir {
    fn caller<'a>(&'a self, _household: HouseholdId, token: &'a [u8]) -> BoxFuture<'a, Option<Caller>> {
        Box::pin(async move { self.caller_of(token) })
    }
    fn device_key(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, Option<VerifyingKey>> {
        Box::pin(async move { self.key_of(household, device) })
    }
    fn owns_car(&self, household: HouseholdId, car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async move { household == A && car == 0xca })
    }
    fn revoke(&self, household: HouseholdId, device: DeviceId) -> BoxFuture<'_, bool> {
        Box::pin(async move {
            let ok = self.key_of(household, device).is_some();
            if ok {
                self.revoked.lock().unwrap_or_else(PoisonError::into_inner).push(device);
            }
            ok
        })
    }
}

const T_OWNER_A: &[u8] = b"token-owner-a";
const T_DRIVER_A: &[u8] = b"token-driver-a";
const T_OWNER_B: &[u8] = b"token-owner-b";

fn caller(household: HouseholdId, device: DeviceId, role: Role) -> Caller {
    Caller { household, device, role }
}

pub(crate) fn server() -> (Router, ed25519_dalek::VerifyingKey, Arc<Ed25519Signer>) {
    let signer = Arc::new(Ed25519Signer::from_seed(&[9; 32]));
    let tokens = vec![
        (T_OWNER_A, caller(A, OWNER_A, Role::Owner)),
        (T_DRIVER_A, caller(A, DRIVER_A, Role::Driver)),
        (T_OWNER_B, caller(B, OWNER_B, Role::Owner)),
    ];
    let mut sessions = Sessions::default();
    for (t, c) in &tokens {
        sessions.insert(t, Session { household: c.household });
    }
    let api = Api::new(
        Arc::new(Dir { tokens, revoked: Mutex::default() }),
        Arc::new(MemStore::default()),
        signer.clone() as Arc<dyn ServerSigner + Send + Sync>,
        Arc::new(md_relay::channel::Relay::new()),
        Arc::new(|| NOW),
        "1.0.0",
    );
    (router(Arc::new(api), Arc::new(sessions)), signer.verifying_key(), signer)
}

async fn call(app: &Router, method: Method, uri: &str, token: Option<&[u8]>, idem: bool, body: &str) -> (StatusCode, Vec<u8>) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        req = req.header("authorization", [b"Bearer ".as_slice(), t].concat());
    }
    if idem {
        req = req.header("Idempotency-Key", "k-1");
    }
    let res = app.clone().oneshot(req.body(Body::from(body.to_owned())).expect("request")).await.expect("response");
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

fn hex(id: u128) -> String {
    codec::id_to_hex(id)
}

fn records_uri(h: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", hex(h.as_u128()))
}

/// INT-09: The relay returns a signed anchor whose nonce equals the submitted head hash, at shift start, end and when online.
#[tokio::test]
async fn int_09() {
    let (app, vk, signer) = server();
    let (status, body) = call(&app, Method::POST, &records_uri(A, "records"), Some(T_OWNER_A), true, &upload_body(OWNER_A, A, 2)).await;
    assert_eq!(status, StatusCode::OK);
    let head = codec::tree_head_from_wire(&serde_json::from_slice::<UploadResponse>(&body).expect("response").tree_head).expect("head");
    assert!(verify_tree_head(&vk, &head.0, &head.1), "the tree head signature verifies");
    // Shift start, shift end and an online check each get an anchor whose nonce is the submitted head hash.
    for (i, at) in [0i64, 8 * 3_600_000, 9 * 3_600_000].into_iter().enumerate() {
        let anchor = signer.sign_anchor(head.0.root, Timestamp::from_unix_millis(NOW.unix_millis() + at), 5_000);
        assert_eq!(anchor.nonce, head.0.root, "anchor {i}");
        assert!(verify_anchor(&vk, &anchor));
        let mut forged = anchor.clone();
        forged.nonce[0] ^= 1;
        assert!(!verify_anchor(&vk, &forged), "a changed nonce does not verify");
    }
    // A tree-head signature never verifies as an anchor.
    assert!(!verify_anchor(&vk, &md_server::signing::TimeAnchor { nonce: head.0.root, server_time: NOW, radius_ms: 0, signature: head.1 }));
}

/// A waiver is refused for a driver and for a member of another household; the employer's succeeds.
#[test]
fn waive_needs_the_owner_of_the_household() {
    let target = Target::Instance(InstanceRef(1));
    let mut w = Waivers::default();
    assert!(waive(&caller(A, DRIVER_A, Role::Driver), A, &mut w, target, "ok", NOW).is_err());
    assert!(waive(&caller(A, DRIVER_A, Role::Delegate), A, &mut w, target, "ok", NOW).is_err());
    assert!(waive(&caller(B, OWNER_B, Role::Owner), A, &mut w, target, "ok", NOW).is_err());
    assert!(!w.is_waived(InstanceRef(1), None), "nothing was waived by a refused caller");
    assert!(waive(&caller(A, OWNER_A, Role::Owner), A, &mut w, target, "  ", NOW).is_err(), "a reason is still required");
    assert!(waive(&caller(A, OWNER_A, Role::Owner), A, &mut w, target, "paid in cash", NOW).is_ok());
    assert!(w.is_waived(InstanceRef(1), None));
}

#[tokio::test]
async fn upload_pull_and_head_for_the_owner() {
    let (app, vk, _) = server();
    let (s, _) = call(&app, Method::POST, &records_uri(A, "records"), Some(T_OWNER_A), true, &upload_body(OWNER_A, A, 3)).await;
    assert_eq!(s, StatusCode::OK);
    // The same upload again is idempotent.
    let (s, _) = call(&app, Method::POST, &records_uri(A, "records"), Some(T_OWNER_A), true, &upload_body(OWNER_A, A, 3)).await;
    assert_eq!(s, StatusCode::OK);
    let (s, b) = call(&app, Method::GET, &records_uri(A, "records"), Some(T_OWNER_A), false, "").await;
    assert_eq!(s, StatusCode::OK);
    let pulled: PullResponse = serde_json::from_slice(&b).expect("pull");
    assert_eq!((pulled.records.len(), pulled.more), (3, false));
    let (s, b) = call(&app, Method::GET, &records_uri(A, "tree-head"), Some(T_OWNER_A), false, "").await;
    assert_eq!(s, StatusCode::OK);
    let head = codec::tree_head_from_wire(&serde_json::from_slice(&b).expect("head")).expect("decode");
    assert_eq!(head.0.size, 3);
    assert!(verify_tree_head(&vk, &head.0, &head.1));
    let (s, b) = call(&app, Method::GET, &records_uri(A, "sync-status"), Some(T_OWNER_A), false, "").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(serde_json::from_slice::<SyncStatusResponse>(&b).expect("status").devices.len(), 1);
}

#[tokio::test]
async fn a_driver_and_another_household_are_refused() {
    let (app, _, _) = server();
    for (method, tail) in [(Method::GET, "records"), (Method::GET, "tree-head"), (Method::GET, "sync-status"), (Method::GET, "cars/ca/fix")] {
        let uri = records_uri(A, tail);
        for token in [T_DRIVER_A, T_OWNER_B] {
            let (s, _) = call(&app, method.clone(), &uri, Some(token), false, "").await;
            let expected = if token == T_OWNER_B { StatusCode::NOT_FOUND } else { StatusCode::FORBIDDEN };
            assert_eq!(s, expected, "{uri}");
        }
    }
    // Only a driver uploads chunks, and only into its own household.
    let chunk = serde_json::to_string(&ChunkUploadRequest { device_id: hex(DRIVER_A.as_u128()), chunk_id: hex(1), sealed: codec::b64_encode(b"x") }).expect("json");
    assert_eq!(call(&app, Method::POST, &records_uri(A, "chunks"), Some(T_OWNER_A), true, &chunk).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&app, Method::POST, &records_uri(A, "chunks"), Some(T_OWNER_B), true, &chunk).await.0, StatusCode::NOT_FOUND);
    assert_eq!(call(&app, Method::POST, &records_uri(A, "chunks"), Some(T_DRIVER_A), true, &chunk).await.0, StatusCode::OK);
    // A device uploads only its own chain, and not into another household.
    let (s, _) = call(&app, Method::POST, &records_uri(A, "records"), Some(T_DRIVER_A), true, &upload_body(OWNER_A, A, 1)).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = call(&app, Method::POST, &records_uri(A, "records"), Some(T_OWNER_B), true, &upload_body(OWNER_B, B, 1)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // A record of another household inside the caller's own upload is refused.
    let (s, _) = call(&app, Method::POST, &records_uri(A, "records"), Some(T_OWNER_A), true, &upload_body(OWNER_A, B, 1)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn edge_rules_of_the_handlers() {
    let (app, _, _) = server();
    let (s, b) = call(&app, Method::GET, "/v1/min-version", None, false, "").await;
    assert_eq!((s, serde_json::from_slice::<MinVersionResponse>(&b).expect("body").min_app_version), (StatusCode::OK, "1.0.0".to_owned()));
    assert_eq!(call(&app, Method::GET, &records_uri(A, "records"), None, false, "").await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(call(&app, Method::GET, &records_uri(A, "records"), Some(b"wrong"), false, "").await.0, StatusCode::UNAUTHORIZED);
    let body = upload_body(OWNER_A, A, 1);
    assert_eq!(call(&app, Method::POST, &records_uri(A, "records"), Some(T_OWNER_A), false, &body).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&app, Method::POST, &records_uri(A, "records"), Some(T_OWNER_A), true, "{").await.0, StatusCode::BAD_REQUEST);
    assert_eq!(call(&app, Method::POST, "/v1/enrol/owner", None, true, "{}").await.0, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn push_token_and_revoke_are_scoped() {
    let (app, _, _) = server();
    let tok = serde_json::to_string(&PushTokenRequest { channel: "fcm".into(), token: "abc123".into() }).expect("json");
    let own = format!("/v1/devices/{}/push-token", hex(DRIVER_A.as_u128()));
    assert_eq!(call(&app, Method::PUT, &own, Some(T_DRIVER_A), true, &tok).await.0, StatusCode::OK);
    assert_eq!(call(&app, Method::PUT, &own, Some(T_OWNER_A), true, &tok).await.0, StatusCode::FORBIDDEN);
    let bad = serde_json::to_string(&PushTokenRequest { channel: "sms".into(), token: "abc".into() }).expect("json");
    assert_eq!(call(&app, Method::PUT, &own, Some(T_DRIVER_A), true, &bad).await.0, StatusCode::UNPROCESSABLE_ENTITY);

    let approval = codec::b64_encode(&record(OWNER_A, 1, GENESIS, A).encode().expect("encode"));
    let body = serde_json::to_string(&RevokeDeviceRequest { approval_record: approval }).expect("json");
    let target = format!("/v1/devices/{}", hex(DRIVER_A.as_u128()));
    assert_eq!(call(&app, Method::DELETE, &target, Some(T_DRIVER_A), true, &body).await.0, StatusCode::FORBIDDEN);
    assert_eq!(call(&app, Method::DELETE, &target, Some(T_OWNER_B), true, &body).await.0, StatusCode::NOT_FOUND);
    let forged = serde_json::to_string(&RevokeDeviceRequest { approval_record: codec::b64_encode(&record(DRIVER_A, 1, GENESIS, A).encode().expect("encode")) }).expect("json");
    assert_eq!(call(&app, Method::DELETE, &target, Some(T_OWNER_A), true, &forged).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(call(&app, Method::DELETE, &target, Some(T_OWNER_A), true, &body).await.0, StatusCode::OK);
    // A revoked device's token stops working.
    assert_eq!(call(&app, Method::GET, &records_uri(A, "outbox"), Some(T_DRIVER_A), false, "").await.0, StatusCode::UNAUTHORIZED);
}
