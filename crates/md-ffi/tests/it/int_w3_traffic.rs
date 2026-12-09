//! Owner unit: md-x-int-w3-driver. int_w3_traffic_002: the driver's phone (`DriverApp`) sends the fixes of a trip as `traffic_fix`
//! commands; they are matched to the road tile the phone holds, and a sync posts the edge speed summaries to md-server's own router
//! (`POST /v1/households/{h}/traffic-speeds`, in process, over its in-memory state; only `/v1/enrol/driver` is answered by the test,
//! as in int_drv_ffi). A post that fails leaves the summaries for the next sync.

use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md_client::envelope::{Method, NetRequest, NetResponse};
use md_ffi::bridge::{NetTransportFfi, SecureKeyStoreFfi};
use md_ffi::errors::{NetTransportFfiError, SecureKeyStoreFfiError};
use md_ffi::x_app::DriverApp;
use md_identity::roles::Role;
use md_records::chain::sha256;
use md_records::ports::{Appended, ServerSigner, Store, StoreError};
use md_server::auth::{Session, Sessions, ct_eq};
use md_server::routes::{Api, Caller, Directory, router};
use md_server::signing::Ed25519Signer;
use md_server::x_traffic::SpeedUpload;
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use serde_json::{Value, json};
use tower::ServiceExt;

const HOUSE: HouseholdId = HouseholdId::from_u128(0x1122_3344_5566_7788_99aa_bbcc_ddee_ff00);
const DRIVER_TOKEN: &[u8] = b"token-driver";
const CODE: &str = "12345678";
const ROAD_A: u64 = 1001;
const ROAD_B: u64 = 1002;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0))
}

fn json_of(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("not JSON ({e}): {text}"))
}

struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("md-ffi-w3-{name}-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
        let _ = std::fs::remove_dir_all(&dir);
        Self(dir)
    }

    fn path(&self, sub: &str) -> String {
        self.0.join(sub).to_string_lossy().into_owned()
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A real P-256 device key, signing raw 64-byte (r, s) as the Android Keystore adapter does.
struct TestKeys(SigningKey);

impl SecureKeyStoreFfi for TestKeys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
        Ok(self.0.verifying_key().to_sec1_point(false).as_bytes().to_vec())
    }

    fn sign(&self, message: Vec<u8>, _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
        let signature: Signature = self.0.sign(&message);
        Ok(signature.to_bytes().to_vec())
    }
}

type Fut<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Default)]
struct MemStore(Mutex<HashMap<RecordId, Vec<u8>>>);

impl Store for MemStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut map = lock(&self.0);
        match map.get(&id) {
            Some(old) if old == bytes => Ok(Appended::Duplicate),
            Some(_) => Err(StoreError::Conflict(id)),
            None => {
                map.insert(id, bytes.to_vec());
                Ok(Appended::New)
            }
        }
    }

    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(lock(&self.0).get(&id).cloned())
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(lock(&self.0).keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

/// The enrolled devices: the driver once it has joined.
struct Dir(Mutex<Vec<(DeviceId, Role, VerifyingKey)>>);

impl Directory for Dir {
    fn caller<'a>(&'a self, household: HouseholdId, token: &'a [u8]) -> Fut<'a, Option<Caller>> {
        Box::pin(async move {
            if !ct_eq(token, DRIVER_TOKEN) {
                return None;
            }
            lock(&self.0).iter().find(|(_, r, _)| *r == Role::Driver).map(|(device, _, _)| Caller { household, device: *device, role: Role::Driver })
        })
    }

    fn device_key(&self, _household: HouseholdId, device: DeviceId) -> Fut<'_, Option<VerifyingKey>> {
        Box::pin(async move { lock(&self.0).iter().find(|(d, _, _)| *d == device).map(|(_, _, k)| *k) })
    }

    fn owns_car(&self, household: HouseholdId, car: u128) -> Fut<'_, bool> {
        Box::pin(async move { household == HOUSE && car == HOUSE.as_u128() })
    }

    fn revoke(&self, _household: HouseholdId, _device: DeviceId) -> Fut<'_, bool> {
        Box::pin(async { false })
    }

    fn device_role(&self, _household: HouseholdId, device: DeviceId) -> Fut<'_, Option<Role>> {
        Box::pin(async move { lock(&self.0).iter().find(|(d, _, _)| *d == device).map(|(_, r, _)| *r) })
    }
}

/// What the traffic route was sent.
#[derive(Clone, Debug)]
struct Posted {
    path: String,
    idempotency_key: Option<String>,
    status: u16,
    upload: SpeedUpload,
}

struct Net {
    app: Router,
    rt: tokio::runtime::Runtime,
    dir: Arc<Dir>,
    /// While set, the traffic route answers 500 without reaching the server.
    traffic_down: AtomicBool,
    posted: Mutex<Vec<Posted>>,
}

impl Net {
    fn new() -> Arc<Self> {
        let dir = Arc::new(Dir(Mutex::new(Vec::new())));
        let mut sessions = Sessions::default();
        sessions.insert(DRIVER_TOKEN, Session { household: HOUSE });
        let clock: Arc<dyn Fn() -> Timestamp + Send + Sync> = Arc::new(|| Timestamp::from_unix_millis(now()));
        let api = Arc::new(Api::new(
            dir.clone(),
            Arc::new(MemStore::default()),
            Arc::new(Ed25519Signer::from_seed(&[9; 32])) as Arc<dyn ServerSigner + Send + Sync>,
            Arc::new(md_relay::channel::Relay::new()),
            clock,
            "1.0.0",
        ));
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("runtime");
        Arc::new(Self { app: router(api, Arc::new(sessions)), rt, dir, traffic_down: AtomicBool::new(false), posted: Mutex::new(Vec::new()) })
    }

    fn raw(&self, method: &str, path: &str, headers: &BTreeMap<String, String>, body: Vec<u8>) -> (u16, Vec<u8>) {
        let mut builder = Request::builder().method(method).uri(path);
        for (k, v) in headers {
            builder = builder.header(k.as_str(), v.as_str());
        }
        let request = builder.body(Body::from(body)).expect("request");
        self.rt.block_on(async {
            let response = self.app.clone().oneshot(request).await.expect("response");
            let status = response.status().as_u16();
            (status, to_bytes(response.into_body(), usize::MAX).await.expect("body").to_vec())
        })
    }

    fn enrol_driver(&self, request: &NetRequest) -> NetResponse {
        let body: Value = serde_json::from_slice(&request.body_bytes().expect("body")).expect("enrolment json");
        if body["invite_code"].as_str() != Some(CODE) {
            return NetResponse::new(403).with_body(br#"{"title":"refused"}"#);
        }
        let device = DeviceId::from_u128(u128::from_str_radix(body["device_id"].as_str().expect("device"), 16).expect("hex id"));
        let key = STANDARD.decode(body["device_public_key"].as_str().expect("key")).expect("base64 key");
        lock(&self.dir.0).push((device, Role::Driver, VerifyingKey::from_sec1_bytes(&key).expect("a P-256 point")));
        let tokens = json!({ "access_token": String::from_utf8_lossy(DRIVER_TOKEN), "refresh_token": "refresh-driver-0001", "expires_in_s": 3600, "household_id": format!("{:032x}", HOUSE.as_u128()) });
        NetResponse::new(200).with_body(tokens.to_string().as_bytes())
    }
}

struct Shell(Arc<Net>);

impl NetTransportFfi for Shell {
    fn send(&self, request: Vec<u8>) -> Result<Vec<u8>, NetTransportFfiError> {
        let request = NetRequest::from_bytes(&request).map_err(|e| NetTransportFfiError::Refused { reason: e.to_string() })?;
        let body = request.body_bytes().map_err(|e| NetTransportFfiError::Refused { reason: e.to_string() })?;
        let response = if request.path == "/v1/enrol/driver" {
            self.0.enrol_driver(&request)
        } else if request.path.ends_with("/traffic-speeds") && self.0.traffic_down.load(Ordering::SeqCst) {
            NetResponse::new(500).with_body(br#"{"title":"down"}"#)
        } else {
            let method = match request.method {
                Method::Get => "GET",
                Method::Post => "POST",
                Method::Put => "PUT",
                Method::Delete => "DELETE",
            };
            let (status, answer) = self.0.raw(method, &request.path, &request.headers, body.clone());
            if request.path.ends_with("/traffic-speeds") {
                let upload: SpeedUpload = serde_json::from_slice(&body).expect("the phone sends a body the server's own type reads");
                let key = request.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("idempotency-key")).map(|(_, v)| v.clone());
                lock(&self.0.posted).push(Posted { path: request.path.clone(), idempotency_key: key, status, upload });
            }
            NetResponse::new(status).with_body(&answer)
        };
        response.to_bytes().map_err(|e| NetTransportFfiError::Refused { reason: e.to_string() })
    }
}

/// A road tile file (level 2) the way md-mapbuild writes it: two roads end to end along 31.5 N, 1001 from 74.300 to 74.310 (limit
/// 60 km/h) and 1002 from 74.310 to 74.320 (limit 40 km/h).
fn tile_bytes() -> Vec<u8> {
    let roads = [(ROAD_A, 60, [(31.5, 74.300), (31.5, 74.310)]), (ROAD_B, 40, [(31.5, 74.310), (31.5, 74.320)])];
    let mut p = Vec::new();
    for (way, limit, pts) in roads {
        p.extend(way.to_le_bytes());
        p.extend([5u8, 0]);
        p.extend(u16::to_le_bytes(limit));
        p.push(2);
        p.extend(949u32.to_le_bytes());
        p.extend(0u16.to_le_bytes());
        p.extend(2u16.to_le_bytes());
        for (lat, lon) in pts {
            p.extend(((lat * 1e7_f64).round() as i32).to_le_bytes());
            p.extend(((lon * 1e7_f64).round() as i32).to_le_bytes());
        }
    }
    let mut out = b"MDRP".to_vec();
    out.extend(1u16.to_le_bytes());
    out.extend([2, 0]);
    out.extend(7u32.to_le_bytes());
    out.extend(2u32.to_le_bytes());
    out.extend(u32::try_from(p.len()).expect("small").to_le_bytes());
    out.extend(sha256(&p));
    out.extend(p);
    out
}

/// The command for the fix `i` of the drive along both roads: 0.0005 degrees of longitude (47 m) every 5 s, about 34 km/h; the last
/// fix is five seconds old.
fn traffic_fix(i: i64, base_ms: i64) -> String {
    let lon_e7 = 743_000_000 + 5_000 * i;
    json!({ "cmd": "traffic_fix", "fix": { "lat_e7": 315_000_000, "lon_e7": lon_e7, "accuracy_m": 5, "at_unix_ms": base_ms + i * 5_000, "provider": 3, "is_mock": false } }).to_string()
}

fn sync_of(app: &DriverApp) -> Value {
    let answer = json_of(&app.sync());
    assert_eq!(answer["ok"], true, "{answer}");
    answer
}

/// int_w3_traffic_002: fixes sent as `traffic_fix` are matched to the road tile and summarised; a sync uploads the summaries to the
/// server route with an idempotency key; a failed post leaves them for the next sync; a mock fix or a bad fix is not summarised.
#[test]
fn int_w3_traffic_002_fixes_sent_as_traffic_fix_are_summarised_and_a_sync_uploads_them() {
    let net = Net::new();
    let tmp = Tmp::new("traffic");
    let data = tmp.path("driver");
    let keys: Arc<dyn SecureKeyStoreFfi> = Arc::new(TestKeys(SigningKey::from_slice(&[1; 32]).expect("key")));
    let app = DriverApp::new(Arc::new(Shell(net.clone())), keys, data.clone()).expect("the app opens");
    app.enrol(CODE.to_owned()).expect("the driver joins");
    let tiles = PathBuf::from(&data).join("packs");
    std::fs::create_dir_all(&tiles).expect("packs folder");
    // Level 2 cell of 31.5 N, 74.3 E: row (315_000_000 + 900_000_000) / 2_500_000, column (743_000_000 + 1_800_000_000) / 2_500_000.
    std::fs::write(tiles.join("2_486_1017.mdrp"), tile_bytes()).expect("tile file");

    // Nothing to send yet: the answer has no traffic part.
    assert!(sync_of(&app).get("traffic").is_none());

    let base = now() - 200_000;
    for i in 0..20 {
        let answer = json_of(&app.handle(traffic_fix(i, base)));
        assert_eq!(answer["ok"], true, "{answer}");
    }
    let bad = json_of(&app.handle(json!({ "cmd": "traffic_fix", "fix": { "lat_e7": 2_000_000_000, "lon_e7": 0, "accuracy_m": 5, "at_unix_ms": base } }).to_string()));
    assert_eq!(bad["ok"], false, "a fix that is not on the globe is refused: {bad}");
    let mock = json_of(&app.handle(json!({ "cmd": "traffic_fix", "fix": { "lat_e7": 315_000_000, "lon_e7": 743_000_000, "accuracy_m": 5, "at_unix_ms": base + 400_000, "is_mock": true } }).to_string()));
    assert_eq!(mock["ok"], true, "a mock fix is taken and left out: {mock}");

    // The server's route is down for this round: the answer says so, the summaries wait.
    net.traffic_down.store(true, Ordering::SeqCst);
    let down = sync_of(&app);
    assert_eq!(down["traffic"]["sent"], 0, "{down}");
    assert!(down["traffic"]["error"].is_string(), "{down}");
    assert!(lock(&net.posted).is_empty());

    net.traffic_down.store(false, Ordering::SeqCst);
    let up = sync_of(&app);
    let sent = up["traffic"]["sent"].as_u64().expect("sent");
    assert!(sent >= 1, "{up}");
    assert_eq!(up["traffic"]["accepted"], sent, "{up}");
    assert_eq!(up["traffic"]["ignored"], 0, "{up}");
    let posted = lock(&net.posted).clone();
    assert_eq!(posted.len(), 1, "one body carries the summaries");
    let post = &posted[0];
    assert_eq!(post.path, format!("/v1/households/{:032x}/traffic-speeds", HOUSE.as_u128()));
    assert_eq!(post.status, 200);
    assert!(post.idempotency_key.as_deref().is_some_and(|k| !k.is_empty()), "the post carries an Idempotency-Key");
    assert!(!post.upload.city.is_empty());
    assert_eq!(post.upload.summaries.len() as u64, sent);
    for s in &post.upload.summaries {
        assert_eq!(s.edge_id, ROAD_A, "the first twenty fixes are on road {ROAD_A}");
        assert!(s.bucket < 96);
        assert!((30..=38).contains(&s.speed_kmh), "47 m in 5 s is 34 km/h, got {}", s.speed_kmh);
        assert_eq!(s.usual_kmh, 60, "the first report of an edge takes the road's limit as the usual speed");
        assert!(s.at_ms <= now());
    }

    // The next fixes carry on along road B; the summary names it, and what was sent is not sent again.
    for i in 20..40 {
        assert_eq!(json_of(&app.handle(traffic_fix(i, base)))["ok"], true);
    }
    let more = sync_of(&app);
    assert!(more["traffic"]["sent"].as_u64().is_some_and(|n| n >= 1), "{more}");
    let posted = lock(&net.posted).clone();
    assert_eq!(posted.len(), 2);
    // The stretch from the last fix of the first batch (kept for this) to the first of the second ends on a node: road A or B.
    let roads: Vec<u64> = posted[1].upload.summaries.iter().map(|s| s.edge_id).collect();
    assert!(roads.contains(&ROAD_B) && roads.iter().all(|r| [ROAD_A, ROAD_B].contains(r)), "{roads:?}");
    let b = posted[1].upload.summaries.iter().find(|s| s.edge_id == ROAD_B).expect("a summary of road B");
    assert_eq!(b.usual_kmh, 40, "the first report of road B takes its limit as the usual speed");
    assert!(sync_of(&app).get("traffic").is_none(), "nothing is left to send");
}
