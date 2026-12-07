//! Tests of `md-x-server-witness` (ADR-004 SRV-27): a tree head a device presents is accepted only with a consistency proof.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use futures_util::future::BoxFuture;
use md_identity::roles::Role;
use md_records::{
    chain::{GENESIS, Hash},
    envelope::{AuthorId, Envelope, KeyId, TimeFields},
    merkle::verify_consistency,
    ports::{Appended, ServerSigner, Store, StoreError},
    tags::{Tag, TagOwner},
};
use md_server::{
    auth::{Session, Sessions, ct_eq},
    routes::{Api, Caller, Directory, router},
    signing::{Ed25519Signer, verify_tree_head},
};
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId, Seq},
    time::Timestamp,
};
use md_wire::{codec, dto::*};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey, signature::Signer};
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const B: HouseholdId = HouseholdId::from_u128(0xb);
const OWNER_A: DeviceId = DeviceId::from_u128(0xd1);
const DRIVER_A: DeviceId = DeviceId::from_u128(0xd2);
const OWNER_A2: DeviceId = DeviceId::from_u128(0xd3);
const OWNER_B: DeviceId = DeviceId::from_u128(0xe1);
const NOW: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);
const T_OWNER_A: &[u8] = b"token-owner-a";
const T_DRIVER_A: &[u8] = b"token-driver-a";
const T_OWNER_A2: &[u8] = b"token-owner-a2";
const T_OWNER_B: &[u8] = b"token-owner-b";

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
    fn owns_car(&self, _household: HouseholdId, _car: u128) -> BoxFuture<'_, bool> {
        Box::pin(async { false })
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
    vk: ed25519_dalek::VerifyingKey,
    signer: Arc<Ed25519Signer>,
}

fn server() -> Server {
    let signer = Arc::new(Ed25519Signer::from_seed(&[9; 32]));
    let tokens = vec![
        (T_OWNER_A, Caller { household: A, device: OWNER_A, role: Role::Owner }),
        (T_DRIVER_A, Caller { household: A, device: DRIVER_A, role: Role::Driver }),
        (T_OWNER_A2, Caller { household: A, device: OWNER_A2, role: Role::Owner }),
        (T_OWNER_B, Caller { household: B, device: OWNER_B, role: Role::Owner }),
    ];
    let mut sessions = Sessions::default();
    for (t, c) in &tokens {
        sessions.insert(t, Session { household: c.household });
    }
    let api = Api::new(
        Arc::new(Dir(tokens)),
        Arc::new(MemStore::default()),
        signer.clone() as Arc<dyn ServerSigner + Send + Sync>,
        Arc::new(md_relay::channel::Relay::new()),
        Arc::new(|| NOW),
        "1.0.0",
    );
    Server { app: router(Arc::new(api), Arc::new(sessions)), vk: signer.verifying_key(), signer }
}

async fn call(app: &Router, method: Method, uri: &str, token: &[u8], key: &str, body: &str) -> (StatusCode, Vec<u8>) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", [b"Bearer ".as_slice(), token].concat())
        .header("Idempotency-Key", key)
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

/// Records `from..=to` of one device chain (the first starts at genesis, so a later batch must continue from `prev`).
fn batch(device: DeviceId, household: HouseholdId, from: u64, to: u64) -> Vec<Envelope> {
    let mut prev = GENESIS;
    let mut out = Vec::new();
    for seq in 1..=to {
        let e = record(device, seq, prev, household);
        prev = e.hash().expect("hash");
        if seq >= from {
            out.push(e);
        }
    }
    out
}

fn upload_body(device: DeviceId, household: HouseholdId, from: u64, to: u64, seen: Option<TreeHeadDto>) -> String {
    let records = batch(device, household, from, to).iter().map(|e| codec::record_to_wire(e).expect("wire")).collect();
    serde_json::to_string(&UploadRequest { device_id: codec::id_to_hex(device.as_u128()), first_seq: from, records, seen_head: seen }).expect("json")
}

fn uri(h: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(h.as_u128()))
}

fn pct(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}

async fn upload(s: &Server, token: &[u8], key: &str, h: HouseholdId, body: &str) -> (StatusCode, Vec<u8>) {
    call(&s.app, Method::POST, &uri(h, "records"), token, key, body).await
}

/// The server's signed head of household A as the owner reads it.
async fn head_of(s: &Server, token: &[u8], h: HouseholdId) -> TreeHeadDto {
    let (st, b) = call(&s.app, Method::GET, &uri(h, "tree-head"), token, "k", "").await;
    assert_eq!(st, StatusCode::OK);
    serde_json::from_slice(&b).expect("head")
}

async fn pull_seen(s: &Server, seen: &TreeHeadDto) -> (StatusCode, Vec<u8>) {
    let q = pct(&serde_json::to_string(seen).expect("json"));
    call(&s.app, Method::GET, &format!("{}?seen_head={q}", uri(A, "records")), T_OWNER_A, "k", "").await
}

async fn notices(s: &Server, token: &[u8]) -> usize {
    let (st, b) = call(&s.app, Method::GET, &uri(A, "outbox"), token, "k", "").await;
    assert_eq!(st, StatusCode::OK);
    serde_json::from_slice::<OutboxResponse>(&b).expect("outbox").notices.len()
}

/// A server with two records of the owner's chain stored; returns the head the owner saw after them.
async fn seeded() -> (Server, TreeHeadDto) {
    let s = server();
    let (st, b) = upload(&s, T_OWNER_A, "u1", A, &upload_body(OWNER_A, A, 1, 2, None)).await;
    assert_eq!(st, StatusCode::OK);
    let head = serde_json::from_slice::<UploadResponse>(&b).expect("response").tree_head;
    (s, head)
}

async fn forged(mutate: fn(&mut TreeHeadDto, &Ed25519Signer)) -> (Server, TreeHeadDto) {
    let (s, mut head) = seeded().await;
    mutate(&mut head, &s.signer);
    (s, head)
}

fn resign(signer: &Ed25519Signer, head: &TreeHeadDto) -> String {
    let (h, _) = codec::tree_head_from_wire(head).expect("head");
    codec::b64_encode(&signer.sign_tree_head(&h).expect("sign"))
}

/// Refused with 409 `witness-split-view`, nothing stored, and exactly one notice for each owner device.
async fn assert_refused(s: &Server, status: StatusCode, body: &[u8]) {
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(String::from_utf8_lossy(body).contains("witness-split-view"), "stable problem type");
    assert_eq!(head_of(s, T_OWNER_A, A).await.size, 2, "nothing from the refused request is stored");
    assert_eq!(notices(s, T_OWNER_A).await, 1);
    assert_eq!(notices(s, T_OWNER_A2).await, 1);
    assert_eq!(notices(s, T_DRIVER_A).await, 0, "only owner devices are told");
}

/// server_witness_inv_001: a pull presenting a head the server signed earlier gets a proof that `verify_consistency` accepts against the new signed head.
#[tokio::test]
async fn server_witness_inv_001() {
    let (s, seen) = seeded().await;
    let (st, _) = upload(&s, T_DRIVER_A, "u2", A, &upload_body(DRIVER_A, A, 1, 3, None)).await;
    assert_eq!(st, StatusCode::OK);
    let (st, b) = pull_seen(&s, &seen).await;
    assert_eq!(st, StatusCode::OK);
    let page: PullResponse = serde_json::from_slice(&b).expect("pull");
    let new = page.tree_head.expect("new head");
    let proof: Vec<Hash> = page.consistency_proof.expect("proof").iter().map(|h| codec::hash_from_hex(h).expect("hash")).collect();
    let (old_head, _) = codec::tree_head_from_wire(&seen).expect("old");
    let (new_head, new_sig) = codec::tree_head_from_wire(&new).expect("new");
    assert_eq!(new_head.size, 5);
    assert!(verify_tree_head(&s.vk, &new_head, &new_sig), "the new head is signed by the server");
    assert_eq!(verify_consistency(old_head, new_head, &proof), Ok(()));
    // An upload that presents the head gets the same kind of proof.
    let (st, b) = upload(&s, T_OWNER_A, "u3", A, &upload_body(OWNER_A, A, 3, 3, Some(seen.clone()))).await;
    assert_eq!(st, StatusCode::OK);
    let up: UploadResponse = serde_json::from_slice(&b).expect("upload");
    let (h2, _) = codec::tree_head_from_wire(&up.tree_head).expect("head");
    let proof: Vec<Hash> = up.consistency_proof.expect("proof").iter().map(|h| codec::hash_from_hex(h).expect("hash")).collect();
    assert_eq!(verify_consistency(old_head, h2, &proof), Ok(()));
}

/// server_witness_inv_002: a presented head with a changed root, a size beyond the log, or a bad signature is refused with 409, nothing from the request is stored, and each owner device gets exactly one notice.
#[tokio::test]
async fn server_witness_inv_002() {
    let cases: [fn(&mut TreeHeadDto, &Ed25519Signer); 3] = [
        // Changed root, correctly signed by the server key: signed but not a prefix.
        |h, sg| {
            h.root = codec::hash_to_hex(&[7; 32]);
            h.signature = resign(sg, h);
        },
        // Size beyond the log, correctly signed.
        |h, sg| {
            h.size = 99;
            h.signature = resign(sg, h);
        },
        // A true head with a bad signature.
        |h, _| h.signature = codec::b64_encode(&[1u8; 64]),
    ];
    for mutate in cases {
        let (s, bad) = forged(mutate).await;
        let (st, b) = upload(&s, T_OWNER_A, "u9", A, &upload_body(OWNER_A, A, 3, 3, Some(bad.clone()))).await;
        assert_refused(&s, st, &b).await;
        let (s, bad) = forged(mutate).await;
        let (st, b) = pull_seen(&s, &bad).await;
        assert_refused(&s, st, &b).await;
    }
}

/// server_witness_inv_003: an upload and a pull without `seen_head` give the same response as before this unit, with no `consistency_proof`.
#[tokio::test]
async fn server_witness_inv_003() {
    let s = server();
    let (st, b) = upload(&s, T_OWNER_A, "u1", A, &upload_body(OWNER_A, A, 1, 2, None)).await;
    assert_eq!(st, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&b).expect("json");
    let mut keys: Vec<_> = json.as_object().expect("object").keys().cloned().collect();
    keys.sort();
    assert_eq!(keys, ["accepted", "next_seq", "tree_head"]);
    let (st, b) = call(&s.app, Method::GET, &uri(A, "records"), T_OWNER_A, "k", "").await;
    assert_eq!(st, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&b).expect("json");
    let mut keys: Vec<_> = json.as_object().expect("object").keys().cloned().collect();
    keys.sort();
    assert_eq!(keys, ["more", "next_cursor", "records"]);
    assert_eq!(notices(&s, T_OWNER_A).await, 0);
}

/// server_witness_inv_004: a head signed for another household is refused.
#[tokio::test]
async fn server_witness_inv_004() {
    let (s, _) = seeded().await;
    // Household B has a different log, so its signed head (same server key) is not a prefix of A's.
    let (st, b) = upload(&s, T_OWNER_B, "b1", B, &upload_body(OWNER_B, B, 1, 3, None)).await;
    assert_eq!(st, StatusCode::OK);
    let other = serde_json::from_slice::<UploadResponse>(&b).expect("response").tree_head;
    let (st, b) = upload(&s, T_OWNER_A, "u9", A, &upload_body(OWNER_A, A, 3, 3, Some(other.clone()))).await;
    assert_refused(&s, st, &b).await;
    let (st, b) = pull_seen(&s, &other).await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert!(String::from_utf8_lossy(&b).contains("witness-split-view"));
}
