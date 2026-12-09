//! Owner unit: md-x-int-archive-client. Tests int_archive_client_001 to 004 (RWD-18, PRV-027).
//!
//! The server side is `FakeArchiveServer`, an in-process stand-in for md-server's media route as md-server's `media` module
//! answers it (bearer token, owner and driver devices of the household only, kind `document`, objects named by the SHA-256 of the
//! plain bytes and kept per household, another household's path refused). Every call goes through the real `Device` and its
//! `ArchiveLink`, enrolled by a pre-written `device.json`. The run against md-server itself belongs to md-x-int-host.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use md_client::archive_move::{self, Held, MAX_OBJECT_BYTES, MoveReport};
use md_client::envelope::{Method, NetRequest, NetResponse};
use md_client::folder::FolderState;
use md_client::{ClientError, Device, Role};
use md_core::ports::{NetTransport, NetTransportError, SecureKeyStore, SecureKeyStoreError};
use md_records::chain::{Hash, sha256};
use md_wire::codec;
use serde_json::{Value, json};

const HOUSEHOLD_A: u128 = 0xa1a1_a1a1_a1a1_a1a1_a1a1_a1a1_a1a1_a1a1;
const HOUSEHOLD_B: u128 = 0xb2b2_b2b2_b2b2_b2b2_b2b2_b2b2_b2b2_b2b2;
const DAY_MS: i64 = 24 * 60 * 60 * 1000;
const NOW_MS: i64 = 1_800_000_000_000;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---------------------------------------------------------------------------------------------------------------- key store

struct TestKeys(Vec<u8>);

impl TestKeys {
    fn new(seed: u8) -> Self {
        let mut key = vec![0x04];
        key.extend((0..64u8).map(|i| seed.wrapping_add(i)));
        Self(key)
    }
}

impl SecureKeyStore for TestKeys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(self.0.clone())
    }

    fn sign(&self, _message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(vec![0; 64])
    }
}

// ------------------------------------------------------------------------------------------------------------------ fake server

#[derive(Default)]
struct ServerState {
    /// token -> (household, role)
    tokens: BTreeMap<String, (u128, &'static str)>,
    /// (household, content id) -> bytes
    objects: BTreeMap<(u128, Hash), Vec<u8>>,
    /// When set, every request is answered with this status.
    fail_with: Option<u16>,
    /// When set, the transport itself fails.
    offline: bool,
    /// When set, an upload is answered with the id of other bytes.
    wrong_id: bool,
    uploads: u32,
}

struct FakeArchiveServer(Mutex<ServerState>);

fn answer(status: u16, body: &Value) -> Vec<u8> {
    NetResponse::new(status).with_body(body.to_string().as_bytes()).to_bytes().expect("answer serialises")
}

impl FakeArchiveServer {
    fn new() -> Arc<Self> {
        let mut s = ServerState::default();
        s.tokens.insert("tok-a-owner".to_owned(), (HOUSEHOLD_A, "owner"));
        s.tokens.insert("tok-a-driver".to_owned(), (HOUSEHOLD_A, "driver"));
        s.tokens.insert("tok-b-owner".to_owned(), (HOUSEHOLD_B, "owner"));
        Arc::new(Self(Mutex::new(s)))
    }

    fn set(&self, f: impl FnOnce(&mut ServerState)) {
        f(&mut lock(&self.0));
    }

    fn stored(&self, household: u128) -> Vec<Hash> {
        lock(&self.0).objects.keys().filter(|(h, _)| *h == household).map(|(_, id)| *id).collect()
    }

    fn uploads(&self) -> u32 {
        lock(&self.0).uploads
    }

    fn handle(&self, request: &NetRequest) -> Result<Vec<u8>, NetTransportError> {
        let mut s = lock(&self.0);
        if s.offline {
            return Err(NetTransportError::Unavailable);
        }
        if let Some(status) = s.fail_with {
            return Ok(answer(status, &json!({"code": "down"})));
        }
        let Some((caller_household, role)) = request.headers.get("Authorization").and_then(|v| v.strip_prefix("Bearer ")).and_then(|t| s.tokens.get(t).copied()) else {
            return Ok(answer(401, &json!({"code": "unauthorised"})));
        };
        if request.method != Method::Get && request.headers.get("Idempotency-Key").is_none_or(|k| k.is_empty()) {
            return Ok(answer(400, &json!({"code": "idempotency-key"})));
        }
        let parts: Vec<&str> = request.path.split('/').collect();
        // ["", "v1", "households", <hex>, "media"] or [.., "media", <content id>]
        let (path_household, id_part) = match parts.as_slice() {
            ["", "v1", "households", h, "media"] => (*h, None),
            ["", "v1", "households", h, "media", id] => (*h, Some(*id)),
            _ => return Ok(answer(404, &json!({"code": "no-route"}))),
        };
        // md-server's `own_household`: another household's path is refused (403 today; md-x-int-srv-404 makes it 404).
        if path_household != codec::id_to_hex(caller_household) {
            return Ok(answer(403, &json!({"code": "forbidden"})));
        }
        if !matches!(role, "owner" | "driver") {
            return Ok(answer(403, &json!({"code": "forbidden"})));
        }
        match (request.method, id_part) {
            (Method::Post, None) => {
                let body: Value = serde_json::from_slice(&request.body_bytes().unwrap_or_default()).unwrap_or(Value::Null);
                if body.get("kind").and_then(Value::as_str) != Some("document") {
                    return Ok(answer(422, &json!({"code": "bad-media-kind"})));
                }
                let Ok(bytes) = codec::b64_decode(body.get("bytes").and_then(Value::as_str).unwrap_or_default(), "bytes", MAX_OBJECT_BYTES) else {
                    return Ok(answer(422, &json!({"code": "bad-media"})));
                };
                let id = sha256(&bytes);
                s.objects.insert((caller_household, id), bytes.clone());
                s.uploads += 1;
                let told = if s.wrong_id { sha256(b"some other bytes") } else { id };
                Ok(answer(200, &json!({"content_id": codec::hash_to_hex(&told)})))
            }
            (Method::Get, Some(id)) => {
                let Ok(id) = codec::hash_from_hex(id) else { return Ok(answer(422, &json!({"code": "bad-id"}))) };
                match s.objects.get(&(caller_household, id)) {
                    Some(bytes) => Ok(answer(200, &json!({"kind": "document", "bytes": codec::b64_encode(bytes)}))),
                    None => Ok(answer(404, &json!({"code": "not-found"}))),
                }
            }
            _ => Ok(answer(404, &json!({"code": "no-route"}))),
        }
    }
}

struct Net(Arc<FakeArchiveServer>);

impl NetTransport for Net {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        let request = NetRequest::from_bytes(request).map_err(|_| NetTransportError::Unavailable)?;
        self.0.handle(&request)
    }
}

// ------------------------------------------------------------------------------------------------------------------- devices

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A device enrolled by a pre-written state file: `household`, `role` and the access token the fake server knows.
fn device(server: &Arc<FakeArchiveServer>, name: &str, household: u128, role: Role, token: &str) -> (Device<Net, TestKeys>, Folder) {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("md-archive-client-{name}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("folder");
    let state = FolderState {
        household: Some(codec::id_to_hex(household)),
        role: Some(role),
        access_token: Some(token.to_owned()),
        refresh_token: Some(format!("refresh-{token}")),
        ..FolderState::default()
    };
    state.save(&dir).expect("state file");
    let device = Device::open(&dir, Net(server.clone()), TestKeys::new(7)).expect("device opens");
    (device, Folder(dir))
}

fn held(age_days: i64, text: &str) -> Held {
    Held { created_ms: NOW_MS - age_days * DAY_MS, bytes: text.as_bytes().to_vec() }
}

/// What the shell does with a report: drops exactly the confirmed ids.
fn drop_moved(records: &mut Vec<Held>, report: &MoveReport) {
    records.retain(|r| !report.moved.contains(&sha256(&r.bytes)));
}

// ------------------------------------------------------------------------------------------------------------------------ tests

/// RWD-18: records older than 90 days are moved to the archive; records of 90 days or less stay.
#[test]
fn int_archive_client_001() {
    let server = FakeArchiveServer::new();
    let (mut owner, _f) = device(&server, "001", HOUSEHOLD_A, Role::Owner, "tok-a-owner");
    let mut records = vec![held(200, "old reward"), held(91, "just past 90 days"), held(90, "exactly 90 days"), held(10, "recent"), held(0, "today")];
    let report = archive_move::move_old(&mut owner, &records, NOW_MS);
    assert!(report.stopped.is_none() && report.failed == 0, "{report:?}");
    let want = [sha256(b"old reward"), sha256(b"just past 90 days")];
    assert_eq!(report.moved, want);
    assert_eq!(report.kept, 3);
    assert_eq!(lock(&server.0).objects.len(), 2, "only the two old records reached the archive");
    for id in want {
        assert!(server.stored(HOUSEHOLD_A).contains(&id));
    }
    drop_moved(&mut records, &report);
    let left: Vec<&[u8]> = records.iter().map(|r| r.bytes.as_slice()).collect();
    assert_eq!(left, [b"exactly 90 days".as_slice(), b"recent", b"today"], "the phone keeps what was not moved");
}

/// PRV-027: a moved record is readable by the owner and by the driver of the same household, byte for byte.
#[test]
fn int_archive_client_002() {
    let server = FakeArchiveServer::new();
    let (mut owner, _f1) = device(&server, "002o", HOUSEHOLD_A, Role::Owner, "tok-a-owner");
    let (mut driver, _f2) = device(&server, "002d", HOUSEHOLD_A, Role::Driver, "tok-a-driver");
    let text = "a reward record, 120 days old";
    let report = archive_move::move_old(&mut driver, &[held(120, text)], NOW_MS);
    let id = sha256(text.as_bytes());
    assert_eq!(report.moved, [id], "the driver's own phone moves it");
    assert_eq!(archive_move::read_back(&mut owner, &id).expect("owner reads"), Some(text.as_bytes().to_vec()));
    assert_eq!(archive_move::read_back(&mut driver, &id).expect("driver reads"), Some(text.as_bytes().to_vec()));
    assert_eq!(archive_move::read_back(&mut owner, &sha256(b"never archived")).expect("answers"), None, "an unknown id is absent, not an error");
    // The server hands back other bytes than the id names: an error, never a silent substitute.
    lock(&server.0).objects.insert((HOUSEHOLD_A, id), b"tampered".to_vec());
    assert!(matches!(archive_move::read_back(&mut owner, &id), Err(ClientError::Malformed(_))));
}

/// PRV-027: a caller of another household cannot read the archive.
#[test]
fn int_archive_client_003() {
    let server = FakeArchiveServer::new();
    let (mut owner_a, _f1) = device(&server, "003a", HOUSEHOLD_A, Role::Owner, "tok-a-owner");
    let (mut owner_b, _f2) = device(&server, "003b", HOUSEHOLD_B, Role::Owner, "tok-b-owner");
    let text = "household A's private record";
    let id = sha256(text.as_bytes());
    assert_eq!(archive_move::move_old(&mut owner_a, &[held(100, text)], NOW_MS).moved, [id]);
    // B asks for A's id: B's own archive holds none.
    assert_eq!(archive_move::read_back(&mut owner_b, &id).expect("answers"), None);
    // B reaches for A's path directly: refused by the server (403 today, 404 once md-x-int-srv-404 lands), and no bytes come back.
    let a_path = format!("/v1/households/{}/media/{}", codec::id_to_hex(HOUSEHOLD_A), codec::hash_to_hex(&id));
    assert!(matches!(owner_b.get_json(&a_path), Err(ClientError::Status(403 | 404))));
    // B's upload lands in B's household only.
    assert_eq!(archive_move::move_old(&mut owner_b, &[held(100, "b record")], NOW_MS).moved.len(), 1);
    assert_eq!(server.stored(HOUSEHOLD_A), [id]);
    assert_eq!(server.stored(HOUSEHOLD_B), [sha256(b"b record")]);
    // A phone that is not enrolled sends nothing.
    let dir = std::env::temp_dir().join(format!("md-archive-client-003-fresh-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let _cleanup = Folder(dir.clone());
    let mut fresh = Device::open(&dir, Net(server.clone()), TestKeys::new(9)).expect("device opens");
    let before = server.uploads();
    let report = archive_move::move_old(&mut fresh, &[held(100, "x")], NOW_MS);
    assert!(report.moved.is_empty() && matches!(report.stopped, Some(ClientError::Refused(_))), "{report:?}");
    assert_eq!(server.uploads(), before);
}

/// RWD-18: a failed upload leaves the record in place and the next run retries it.
#[test]
fn int_archive_client_004() {
    let server = FakeArchiveServer::new();
    let (mut owner, _f) = device(&server, "004", HOUSEHOLD_A, Role::Owner, "tok-a-owner");
    let mut records = vec![held(100, "first"), held(100, "second")];

    // The server is down: nothing moves, nothing is dropped, the run says why.
    server.set(|s| s.fail_with = Some(503));
    let report = archive_move::move_old(&mut owner, &records, NOW_MS);
    assert!(report.moved.is_empty() && matches!(report.stopped, Some(ClientError::Status(503))), "{report:?}");
    drop_moved(&mut records, &report);
    assert_eq!(records.len(), 2);

    // Offline: the same.
    server.set(|s| {
        s.fail_with = None;
        s.offline = true;
    });
    let report = archive_move::move_old(&mut owner, &records, NOW_MS);
    assert!(report.moved.is_empty() && matches!(report.stopped, Some(ClientError::Transport(_))), "{report:?}");

    // The server answers the id of other bytes: not a confirmation, so the record stays.
    server.set(|s| {
        s.offline = false;
        s.wrong_id = true;
    });
    let report = archive_move::move_old(&mut owner, &records, NOW_MS);
    assert!(report.moved.is_empty() && report.failed == 2, "{report:?}");
    drop_moved(&mut records, &report);
    assert_eq!(records.len(), 2);

    // Back up: the next run moves both and the phone drops them.
    server.set(|s| s.wrong_id = false);
    let report = archive_move::move_old(&mut owner, &records, NOW_MS);
    assert_eq!(report.moved, [sha256(b"first"), sha256(b"second")]);
    drop_moved(&mut records, &report);
    assert!(records.is_empty());

    // A record the server refuses as such (here: too large) fails alone; the others still move.
    let mut mixed = vec![Held { created_ms: NOW_MS - 100 * DAY_MS, bytes: vec![1; MAX_OBJECT_BYTES + 1] }, held(100, "fine")];
    let report = archive_move::move_old(&mut owner, &mixed, NOW_MS);
    assert_eq!((report.moved.len(), report.failed, report.kept), (1, 1, 0), "{report:?}");
    drop_moved(&mut mixed, &report);
    assert_eq!(mixed.len(), 1, "the oversize record stays on the phone");
}
