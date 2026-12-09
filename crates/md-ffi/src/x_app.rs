//! Owner unit: md-x-int-ffi-app
//! Module `x_app` of md-ffi: the two objects the phone shell holds, `OwnerApp` and `DriverApp`. Each is built from the shell's
//! `NetTransportFfi` and `SecureKeyStoreFfi` (and, for the owner's sign-up, `PasskeyFfi`) and a data folder, and wraps md-client's
//! `Device` (the `/v1` protocol over those two ports, K8 envelopes) and, for the owner, md-owner's `Replica`, `query` and `handle`
//! (K1 and K2 of docs/plan/INTEGRATION-PLAN.md section 3.1). `query`, `handle` and `sync` return JSON text and never fail: a refusal
//! is an object, and a panic anywhere underneath (including in the shell's own callbacks) is contained and answered as an object.
//!
//! Threads. The shell calls these objects from any thread. Two locks, always taken in this order and never the other way round:
//! `device` (the network, the folder, `records.db`; held for a whole sync) and then `replica` (a pointer to the current read model,
//! held only to clone or swap it). A `query` takes `replica` alone, so a screen is never blocked by a sync that is waiting for the
//! network: it reads the last read model that was built.
//!
//! Untrusted input: the view id, the parameters and the command arrive from the WebView's JavaScript, the answers of the transport
//! from the network; all of it is size-checked here before it is parsed.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md_client::{ClientError, Device, Role};
use md_core::ports::SecureKeyStore;
use md_core::store::HouseholdStore;
use md_owner::cycle::{self, CycleDevice, CycleError, MemLog};
use md_owner::{CmdResult, CommandCtx, Replica};
use md_types::ids::{DeviceId, HouseholdId};
use md_types::time::Timestamp;
use p256::ecdsa::VerifyingKey;
use serde_json::{Value, json};
use uniffi::UnexpectedUniFFICallbackError;

use crate::bindings::{bad, core_err, lock};
use crate::bridge::{NetTransportBridge, NetTransportFfi, SecureKeyStoreBridge, SecureKeyStoreFfi};
use crate::errors::{FfiError, cap, guard};

/// The relying party the owner's passkey belongs to (md-server's `MD_PASSKEY_RP_ID` default).
pub const RP_ID: &str = "mydriver.cc";
/// The longest JSON text (parameters or command) accepted from the pages.
pub const MAX_JSON_BYTES: usize = 256 * 1024;
const MAX_VIEW_ID_BYTES: usize = 64;
const MAX_PATH_BYTES: usize = 1024;
const MAX_CREDENTIAL_ID: usize = 1024;
const MAX_PUBLIC_KEY: usize = 65;
const MAX_CLIENT_DATA: usize = 16 * 1024;
const RECOVERY_CODES: usize = 8;
const RECOVERY_CODE_CHARS: usize = 12;
/// Letters and digits without the look-alikes: 32 of them, so one random byte (low five bits) picks one uniformly.
const CODE_ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

const UNKNOWN_VIEW: &str = r#"{"error":"unknown_view"}"#;
const BAD_PARAMS: &str = r#"{"error":"bad_params"}"#;
const FAULT_VIEW: &str = r#"{"error":"fault"}"#;
const NOT_BUILT_VIEW: &str = r#"{"notBuilt":true}"#;
const FAULT_COMMAND: &str = r#"{"ok":false,"error":"fault","effects":[]}"#;
const FAULT_SYNC: &str = r#"{"ok":false,"error":"fault"}"#;

// ---- what the shell implements for the passkey -----------------------------------------------------------------------------

/// What the shell's passkey made: the credential and its signature over the challenge.
#[derive(uniffi::Record)]
pub struct FfiPasskeyAssertion {
    /// The credential id (1 to 1024 bytes).
    pub credential_id: Vec<u8>,
    /// The passkey's public key, SEC1 encoded (a P-256 point).
    pub public_key: Vec<u8>,
    /// The raw 64-byte `r || s` signature (not DER) over the challenge, or over `authenticator_data || SHA-256(client_data_json)`
    /// when those two are given.
    pub signature: Vec<u8>,
    /// The WebAuthn client data JSON, with `authenticator_data` (both or neither).
    pub client_data_json: Option<Vec<u8>>,
    pub authenticator_data: Option<Vec<u8>>,
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum PasskeyFfiError {
    #[error("the passkey is unavailable")]
    Unavailable,
    #[error("the passkey was refused: {reason}")]
    Refused { reason: String },
    #[error("the foreign side failed unexpectedly: {reason}")]
    Unexpected { reason: String },
}

impl From<UnexpectedUniFFICallbackError> for PasskeyFfiError {
    fn from(e: UnexpectedUniFFICallbackError) -> Self {
        Self::Unexpected { reason: e.reason }
    }
}

/// The shell's passkey: on Android, Credential Manager. `create` makes a passkey for `rp_id` that signs `challenge` (the server's
/// nonce) and returns the assertion with the signature as raw 64-byte `r || s` (the shell converts the DER signature).
#[uniffi::export(with_foreign)]
pub trait PasskeyFfi: Send + Sync {
    fn create(&self, rp_id: String, challenge: Vec<u8>) -> Result<FfiPasskeyAssertion, PasskeyFfiError>;
}

// ---- small shared helpers --------------------------------------------------------------------------------------------------

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).ok().and_then(|d| i64::try_from(d.as_millis()).ok()).unwrap_or(0)
}

/// Runs `f`; a panic becomes `fallback`, never an unwind into the shell.
fn contain(fallback: &str, f: impl FnOnce() -> String) -> String {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| fallback.to_owned())
}

/// The coarse code a page can act on, from what failed.
fn error_code(e: &ClientError) -> &'static str {
    match e {
        ClientError::Transport(_) => "offline",
        ClientError::Status(401 | 403) => "auth_needed",
        ClientError::Status(_) => "server_refused",
        ClientError::Refused(_) => "refused",
        _ => "failed",
    }
}

fn failure(e: &ClientError) -> Value {
    json!({ "ok": false, "error": error_code(e), "detail": cap(e.to_string()) })
}

fn refused(error: &str) -> Value {
    json!({ "ok": false, "error": error, "effects": [] })
}

fn parse_json(text: &str) -> Option<Value> {
    if text.len() > MAX_JSON_BYTES {
        return None;
    }
    serde_json::from_str(text).ok()
}

fn folder_of(data_dir: &str) -> Result<PathBuf, FfiError> {
    if data_dir.is_empty() || data_dir.len() > MAX_PATH_BYTES || data_dir.contains('\0') {
        return Err(bad("the data folder path is empty, too long or has a NUL"));
    }
    Ok(PathBuf::from(data_dir))
}

type Dev = Device<NetTransportBridge, SecureKeyStoreBridge>;

fn open_device(net: Arc<dyn NetTransportFfi>, keys: Arc<dyn SecureKeyStoreFfi>, data_dir: &str, role: Role) -> Result<Dev, FfiError> {
    let device = Device::open(folder_of(data_dir)?, NetTransportBridge::new(net), SecureKeyStoreBridge::new(keys)).map_err(core_err)?;
    match device.role() {
        Some(r) if r != role => Err(bad("this folder belongs to the other role")),
        _ => Ok(device),
    }
}

fn household_hex(h: HouseholdId) -> String {
    format!("{:032x}", h.as_u128())
}

/// The owner's replica from everything `records.db` holds (its own chain and every pulled one).
fn build_replica(device: &Dev, at_ms: i64) -> Result<Replica, String> {
    let owner = device.device_id().map_err(|e| e.to_string())?;
    let household = device.household().ok_or("this device is not enrolled")?;
    let mut records = Vec::new();
    for d in device.known_devices().map_err(|e| e.to_string())? {
        records.extend(device.records_of(d).map_err(|e| e.to_string())?);
    }
    Replica::from_records(owner, household, &records, Timestamp::from_unix_millis(at_ms)).map_err(|e| e.to_string())
}

// ---- the owner cycle's device -----------------------------------------------------------------------------------------------

/// md-client's `Device` as the owner cycle's device.
struct Link<'a>(&'a mut Dev);

fn dev_err(e: &ClientError) -> CycleError {
    CycleError::Device(cap(e.to_string()))
}

impl CycleDevice for Link<'_> {
    fn device_id(&self) -> Result<DeviceId, CycleError> {
        self.0.device_id().map_err(|e| dev_err(&e))
    }

    fn household(&self) -> Result<HouseholdId, CycleError> {
        self.0.household().ok_or_else(|| CycleError::Device("this device is not enrolled".to_owned()))
    }

    fn own_records(&self) -> Result<Vec<Vec<u8>>, CycleError> {
        let me = self.0.device_id().map_err(|e| dev_err(&e))?;
        self.0.records_of(me).map_err(|e| dev_err(&e))
    }

    fn append_record(&mut self, bytes: &[u8]) -> Result<(), CycleError> {
        self.0.append_record(bytes).map(drop).map_err(|e| dev_err(&e))
    }

    fn upload(&mut self) -> Result<usize, CycleError> {
        self.0.upload().map_err(|e| dev_err(&e))
    }

    /// md-x-int-own-home2: FIND-001, the server opens the find session and tells the driver's phone. The household's one car is
    /// named by the household id (R1 has one car per household).
    fn open_find(&mut self, _session: md_types::ids::EventId) -> Result<(), CycleError> {
        let household = self.0.household().ok_or_else(|| CycleError::Device("this device is not enrolled".to_owned()))?;
        let id = format!("{:032x}", household.as_u128());
        self.0.post_json(&format!("/v1/households/{id}/cars/{id}/find"), &serde_json::json!({})).map(drop).map_err(|e| dev_err(&e))
    }
}

/// Registers the owner's own key in the log the cycle builds, so md-core can check the records it writes.
fn register_owner_key(keys: &SecureKeyStoreBridge, log: &mut HouseholdStore<MemLog>, device: DeviceId) -> Result<(), CycleError> {
    let public = keys.public_key().map_err(|e| CycleError::Device(cap(e.to_string())))?;
    let key = VerifyingKey::from_sec1_bytes(&public).map_err(|_| CycleError::Device("the key store's public key is not a P-256 point".to_owned()))?;
    log.register_device(device, key);
    Ok(())
}

fn cycle_failure(e: &CycleError) -> Value {
    json!({ "ok": false, "error": "write_failed", "detail": cap(e.to_string()), "effects": [] })
}

// ---- the owner --------------------------------------------------------------------------------------------------------------

/// The owner's phone: sign-up, invite, the read model and the commands.
#[derive(uniffi::Object)]
pub struct OwnerApp {
    device: Mutex<Dev>,
    replica: Mutex<Arc<Replica>>,
    keys: Arc<dyn SecureKeyStoreFfi>,
}

impl OwnerApp {
    fn snapshot(&self) -> Arc<Replica> {
        lock(&self.replica).clone()
    }

    fn publish(&self, replica: Replica) {
        *lock(&self.replica) = Arc::new(replica);
    }

    /// Rebuilds the read model from the folder (the caller holds the device lock); the old one stays when it cannot be built.
    fn refresh(&self, device: &Dev) {
        if let Ok(replica) = build_replica(device, now_ms()) {
            self.publish(replica);
        }
    }

    fn query_inner(&self, view_id: &str, params_json: &str) -> String {
        if view_id.len() > MAX_VIEW_ID_BYTES {
            return UNKNOWN_VIEW.to_owned();
        }
        let params = if params_json.trim().is_empty() {
            json!({})
        } else {
            match parse_json(params_json) {
                Some(p) => p,
                None => return BAD_PARAMS.to_owned(),
            }
        };
        let replica = self.snapshot();
        md_owner::query(view_id, &params, &replica).map_or_else(|| UNKNOWN_VIEW.to_owned(), |v| v.to_string())
    }

    fn invite_command(&self) -> Value {
        let mut device = lock(&self.device);
        match device.invite() {
            Ok(code) => json!({ "ok": true, "effects": ["setup-invite", "setup", "home"], "id": code }),
            Err(e) => json!({ "ok": false, "error": error_code(&e), "detail": cap(e.to_string()), "effects": [] }),
        }
    }

    /// The write requests a command left are signed and uploaded by the owner cycle; the read model is rebuilt after it.
    fn handle_inner(&self, command_json: &str) -> String {
        let Some(command) = parse_json(command_json) else { return refused("bad_command").to_string() };
        let Some(name) = md_owner::command_name(&command) else { return refused("bad_command").to_string() };
        match name {
            // The passkey is made through `sign_up` (it needs the shell's Credential Manager); the page's command only asks.
            "sign_up" => {
                let enrolled = lock(&self.device).household().is_some();
                return if enrolled { CmdResult::ok(vec!["setup".to_owned(), "home".to_owned()]).to_json().to_string() } else { refused("auth_needed").to_string() };
            }
            "invite_driver" => return self.invite_command().to_string(),
            _ => {}
        }
        let at = now_ms();
        let mut ctx = CommandCtx { now_ms: at, writes: Vec::new() };
        let answer = md_owner::handle(name, &command, &self.snapshot(), &mut ctx).unwrap_or_else(CmdResult::not_built);
        if !answer.ok || ctx.writes.is_empty() {
            return answer.to_json().to_string();
        }
        let mut device = lock(&self.device);
        let keys = SecureKeyStoreBridge::new(self.keys.clone());
        let outcome = cycle::after_handle(&mut Link(&mut device), &keys, &|log, id| register_owner_key(&keys, log, id), &self.snapshot(), &ctx);
        self.refresh(&device);
        match outcome {
            Ok(_) => answer.to_json().to_string(),
            Err(e) => cycle_failure(&e).to_string(),
        }
    }

    fn sync_inner(&self) -> Value {
        let mut device = lock(&self.device);
        if device.household().is_none() {
            return json!({ "ok": false, "error": "auth_needed" });
        }
        let mut uploaded = match device.upload() {
            Ok(n) => n,
            Err(e) => return failure(&e),
        };
        let pulled = match device.pull() {
            Ok(n) => n,
            Err(e) => return failure(&e),
        };
        let at = now_ms();
        let replica = match build_replica(&device, at) {
            Ok(r) => r,
            Err(why) => return json!({ "ok": false, "error": "failed", "detail": cap(why) }),
        };
        let keys = SecureKeyStoreBridge::new(self.keys.clone());
        match cycle::after_sync(&mut Link(&mut device), &keys, &|log, id| register_owner_key(&keys, log, id), &replica, at) {
            Ok(report) if report.written > 0 => {
                uploaded += report.uploaded;
                self.refresh(&device);
            }
            Ok(_) => self.publish(replica),
            Err(e) => {
                self.publish(replica);
                return json!({ "ok": false, "error": "write_failed", "detail": cap(e.to_string()) });
            }
        }
        // The notices in the server's outbox are not drained here: nothing reads them yet, and acknowledging them would lose them.
        json!({ "ok": true, "uploaded": uploaded, "pulled": pulled, "notices": 0 })
    }
}

fn recovery_codes() -> Vec<String> {
    use p256::elliptic_curve::Generate;
    let mut codes: Vec<String> = Vec::new();
    while codes.len() < RECOVERY_CODES {
        // One random P-256 secret is 32 random bytes: the operating system's random source through the key generator.
        let bytes = p256::SecretKey::generate().to_bytes();
        for chunk in bytes.chunks_exact(RECOVERY_CODE_CHARS.min(16)) {
            let code: String = chunk.iter().filter_map(|b| CODE_ALPHABET.get(usize::from(b & 31)).copied()).map(char::from).collect();
            if code.len() == chunk.len() && !codes.contains(&code) && codes.len() < RECOVERY_CODES {
                codes.push(code);
            }
        }
    }
    codes
}

fn credential_json(nonce: &[u8], a: &FfiPasskeyAssertion, codes: &[String]) -> Result<Vec<u8>, FfiError> {
    if a.credential_id.is_empty() || a.credential_id.len() > MAX_CREDENTIAL_ID {
        return Err(bad("the passkey's credential id is not 1 to 1024 bytes"));
    }
    if a.public_key.len() > MAX_PUBLIC_KEY || a.public_key.is_empty() {
        return Err(bad("the passkey's public key is not a SEC1 P-256 point"));
    }
    if a.signature.len() != 64 {
        return Err(bad("the passkey's signature must be the raw 64 bytes r || s"));
    }
    let mut credential = json!({
        "credential_id": STANDARD.encode(&a.credential_id),
        "public_key": STANDARD.encode(&a.public_key),
        "recovery_codes": codes,
        "nonce": STANDARD.encode(nonce),
        "assertion": STANDARD.encode(&a.signature),
    });
    match (&a.client_data_json, &a.authenticator_data) {
        (None, None) => {}
        (Some(client), Some(auth)) if client.len() <= MAX_CLIENT_DATA && auth.len() <= MAX_PUBLIC_KEY.max(512) => {
            credential["client_data_json"] = json!(STANDARD.encode(client));
            credential["authenticator_data"] = json!(STANDARD.encode(auth));
        }
        _ => return Err(bad("the passkey's client data and authenticator data come together and are bounded")),
    }
    serde_json::to_vec(&credential).map_err(core_err)
}

#[uniffi::export]
impl OwnerApp {
    /// Opens (or starts) the owner's device folder. A folder that holds a driver's device is refused.
    #[uniffi::constructor]
    pub fn new(net: Arc<dyn NetTransportFfi>, keys: Arc<dyn SecureKeyStoreFfi>, data_dir: String) -> Result<Arc<Self>, FfiError> {
        guard(|| {
            let device = open_device(net, keys.clone(), &data_dir, Role::Owner)?;
            let replica = if device.household().is_some() { build_replica(&device, now_ms()).unwrap_or_default() } else { Replica::default() };
            Ok(Arc::new(Self { device: Mutex::new(device), replica: Mutex::new(Arc::new(replica)), keys }))
        })
    }

    /// Enrols this phone as the household's owner: asks the server for a nonce, has the shell's passkey sign it, and sends the
    /// credential with eight new recovery codes. Returns `{"household":"<hex32>","recovery_codes":[..]}`; the codes are shown once.
    pub fn sign_up(&self, passkey: Arc<dyn PasskeyFfi>) -> Result<String, FfiError> {
        guard(|| {
            let mut device = lock(&self.device);
            if device.household().is_some() {
                return Err(bad("this phone is already signed up"));
            }
            let nonce = device.begin_owner_enrolment().map_err(core_err)?;
            let assertion = passkey.create(RP_ID.to_owned(), nonce.clone()).map_err(|e| FfiError::Core(cap(e.to_string())))?;
            let codes = recovery_codes();
            let credential = credential_json(&nonce, &assertion, &codes)?;
            device.enrol_owner(&credential).map_err(core_err)?;
            self.refresh(&device);
            let household = device.household().ok_or_else(|| bad("the server did not enrol this phone"))?;
            Ok(json!({ "household": household_hex(household), "recovery_codes": codes }).to_string())
        })
    }

    /// A new driver invite code (`mdinv1.<household>.<code>`, the text of the QR code).
    pub fn invite(&self) -> Result<String, FfiError> {
        guard(|| lock(&self.device).invite().map_err(core_err))
    }

    /// K1: the view `view_id` as JSON; `{"notBuilt":true}` for a view outside the built slice, `{"error":"unknown_view"}` for an id
    /// the pages do not have, `{"error":"bad_params"}` for parameters that are not a JSON value.
    pub fn query(&self, view_id: String, params_json: String) -> String {
        contain(FAULT_VIEW, || self.query_inner(&view_id, &params_json))
    }

    /// K2: the answer of one command as JSON (`{"ok":bool,"error"?,"effects":[..],"id"?}`). A command outside the built slice and a
    /// name no page sends answer `not_built`.
    pub fn handle(&self, command_json: String) -> String {
        contain(FAULT_COMMAND, || self.handle_inner(&command_json))
    }

    /// K3: one round with the server: upload the own records, pull the others', rebuild the read model, write and upload the flags
    /// the owner's rule found. `{"ok":true,"uploaded":n,"pulled":n,"notices":0}` or `{"ok":false,"error":code}`.
    pub fn sync(&self) -> String {
        contain(FAULT_SYNC, || self.sync_inner().to_string())
    }
}

// ---- the driver -------------------------------------------------------------------------------------------------------------

// md-x-int-drv-ffi: everything from here to the end of the file is the DriverApp block.
use md_driver::{DriverReplica, Feeds};

use crate::x_driver_cycle::{self, FeedCache};

/// The longest file (an export of the driver's own records) the phone saves for a command.
const MAX_EXPORT_BYTES: usize = 4 * 1024 * 1024;
const MAX_EXPORT_NAME: usize = 128;
const JOIN_EFFECTS: [&str; 3] = ["shell", "join", "profile"];

/// The driver's read model from the phone's own chain and the feeds the last sync read.
fn build_driver_replica(device: &Dev, feeds: &Feeds, at_ms: i64) -> Result<DriverReplica, String> {
    let me = device.device_id().map_err(|e| e.to_string())?;
    let household = device.household().ok_or("this device is not enrolled")?;
    let own = device.records_of(me).map_err(|e| e.to_string())?;
    DriverReplica::from_feeds(me, household, &own, feeds, Timestamp::from_unix_millis(at_ms)).map_err(|e| e.to_string())
}

/// Why the page's `join` failed, as the codes the pairing page knows: a code that is not 8 digits (or a QR text) is `wrong_code`,
/// any refusal of the server is `code_dead` (the server answers expired, used, replaced, locked and wrong the same on purpose).
fn join_failure(e: &ClientError) -> Value {
    let error = match e {
        ClientError::Transport(_) => "offline",
        ClientError::Refused(_) => "wrong_code",
        ClientError::Status(_) => "code_dead",
        _ => "failed",
    };
    refused(error)
}

/// The driver's phone: pairing, the read model and the commands of md-driver. Its own records are signed on the phone and kept in
/// `records.db` until a round with the server sends them; the server's answers (pay book, workflow, notices, the driver feed) are
/// read in the same round and the read model is rebuilt from them and the own records.
///
/// Threads. Three locks, always taken in this order and never the other way round: `device` (the network, the folder, `records.db`;
/// held for a whole sync), then `feeds` (what the last sync read), then `replica` (a pointer to the current read model, held only to
/// clone or swap it). A `query` takes `replica` alone, so a screen is never blocked by a sync that is waiting for the network.
#[derive(uniffi::Object)]
pub struct DriverApp {
    device: Mutex<Dev>,
    feeds: Mutex<FeedCache>,
    replica: Mutex<Arc<DriverReplica>>,
    keys: Arc<dyn SecureKeyStoreFfi>,
    /// Where the files a command makes (the export of the driver's own records) are saved.
    exports: PathBuf,
    /// md-x-int-w3-driver: the trip fixes the shell sent and the speed summaries not yet uploaded. Taken after `device` when both are
    /// needed, and never held across a network call.
    traffic: Mutex<x_driver_cycle::TrafficBook>,
}

impl DriverApp {
    fn snapshot(&self) -> Arc<DriverReplica> {
        lock(&self.replica).clone()
    }

    fn publish(&self, replica: DriverReplica) {
        *lock(&self.replica) = Arc::new(replica);
    }

    /// Rebuilds the read model from the folder and the last feeds (the caller holds the device lock); the old one stays when it
    /// cannot be built.
    fn refresh(&self, device: &Dev) {
        let feeds = lock(&self.feeds);
        if let Ok(replica) = build_driver_replica(device, &feeds.feeds, now_ms()) {
            self.publish(replica);
        }
    }

    fn query_inner(&self, view_id: &str, params_json: &str) -> String {
        if view_id.len() > MAX_VIEW_ID_BYTES {
            return UNKNOWN_VIEW.to_owned();
        }
        let params = if params_json.trim().is_empty() {
            json!({})
        } else {
            match parse_json(params_json) {
                Some(p) => p,
                None => return BAD_PARAMS.to_owned(),
            }
        };
        let replica = self.snapshot();
        md_driver::query(view_id, &params, &replica).map_or_else(|| if md_owner::VIEW_IDS.contains(&view_id) { NOT_BUILT_VIEW.to_owned() } else { UNKNOWN_VIEW.to_owned() }, |v| v.to_string())
    }

    /// `find_record`, `parked_fix` and `integrity_signal` (the shell's own records, not page commands): signed on the phone as the next
    /// records of its chain and sent at once when the network is there (`queued` when it is not).
    fn device_command(&self, name: &str, command: &Value) -> Value {
        let mut device = lock(&self.device);
        if device.household().is_none() {
            return refused("auth_needed");
        }
        let trip = self.snapshot().duty.trip.as_ref().map_or(md_types::ids::EventId::from_u128(0), |t| md_driver::fold_duty::event_id_of(&t.id));
        let keys = SecureKeyStoreBridge::new(self.keys.clone());
        if let Err(e) = x_driver_cycle::device_record(&mut Link(&mut device), &keys, &|log, id| register_owner_key(&keys, log, id), name, command, trip, now_ms()) {
            return cycle_failure(&e);
        }
        self.refresh(&device);
        if device.upload().is_ok() { json!({ "ok": true, "effects": [] }) } else { json!({ "ok": true, "effects": [], "queued": true }) }
    }

    /// md-x-int-w3-driver, `traffic_fix {fix}` (the fix JSON of `parked_fix`): the fix of a trip goes into the speed summaries the next
    /// sync uploads. Nothing is written to the chain and nothing is sent now.
    fn traffic_command(&self, command: &Value) -> Value {
        match lock(&self.traffic).add_fix(command) {
            Ok(()) => json!({ "ok": true, "effects": [] }),
            Err(why) => json!({ "ok": false, "error": "write_failed", "detail": cap(why), "effects": [] }),
        }
    }

    /// md-x-int-w3-driver: matches the fixes kept so far to the road pack on the phone and posts the speed summaries (the caller
    /// holds the device lock). `Null` when nothing waited; a failed post is in the answer and the summaries stay for the next sync.
    fn traffic_upload(&self, device: &mut Dev, household: HouseholdId) -> Value {
        let store = md_client::packs::PackStore::new(device.folder());
        let at = {
            let mut book = lock(&self.traffic);
            book.summarise(&|key| store.tile_bytes(key).ok().flatten());
            if book.waiting() == 0 {
                return Value::Null;
            }
            book.last_at()
        };
        let city = at.and_then(|(lat, lon)| store.reverse(lat, lon).ok()).and_then(|r| r.place).map_or_else(String::new, |p| if p.name_en.is_empty() { p.name_ur } else { p.name_en });
        let city = x_driver_cycle::city_text(&city);
        x_driver_cycle::upload_traffic(&self.traffic, household, &city, &mut |path, body| device.post_json(path, body))
    }

    /// `join {code, invite?}`: enrols this phone with the typed 8-digit code (or the text of the owner's QR code); the server finds
    /// the household. A phone that is already enrolled answers ok, so a page that asks twice moves on.
    fn join_command(&self, command: &Value) -> Value {
        let text = ["invite", "code"].iter().find_map(|key| command.get(*key).and_then(Value::as_str).filter(|t| !t.trim().is_empty()));
        let Some(code) = text else { return refused("wrong_code") };
        let mut device = lock(&self.device);
        if device.household().is_none() {
            if let Err(e) = device.enrol_driver(code) {
                return join_failure(&e);
            }
            self.refresh(&device);
        }
        json!({ "ok": true, "effects": JOIN_EFFECTS })
    }

    /// Saves the file of an `export_file` write under the data folder's `exports`; only the last part of the name is used, and only
    /// letters, digits and `. - _` are allowed in it.
    fn save_export(&self, write: &Value) -> Result<(), String> {
        let name = write.get("path").and_then(Value::as_str).and_then(|p| p.rsplit(['/', '\\']).next()).unwrap_or_default();
        let plain = name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'));
        if name.is_empty() || name.len() > MAX_EXPORT_NAME || name.starts_with('.') || !plain {
            return Err("the export has no usable file name".to_owned());
        }
        let content = write.get("content").and_then(Value::as_str).ok_or("the export has no content")?;
        if content.len() > MAX_EXPORT_BYTES {
            return Err("the export is too large".to_owned());
        }
        std::fs::create_dir_all(&self.exports).map_err(|e| e.to_string())?;
        std::fs::write(self.exports.join(name), content).map_err(|e| e.to_string())
    }

    /// The command runs on the read model; the record writes it left are signed on the phone (the driver cycle) and the read
    /// model is rebuilt. They are sent at once when the network is there; when it is not the answer says `queued` and the next
    /// sync sends them.
    fn handle_inner(&self, command_json: &str) -> String {
        let Some(command) = parse_json(command_json) else { return refused("bad_command").to_string() };
        let Some(name) = md_driver::command_name(&command) else { return refused("bad_command").to_string() };
        if name == "join" {
            return self.join_command(&command).to_string();
        }
        if x_driver_cycle::is_device_command(name) {
            return self.device_command(name, &command).to_string();
        }
        if name == x_driver_cycle::TRAFFIC_COMMAND {
            return self.traffic_command(&command).to_string();
        }
        let mut ctx = md_driver::CommandCtx { now_ms: now_ms(), writes: Vec::new() };
        let mut answer = md_driver::handle(name, &command, &self.snapshot(), &mut ctx).unwrap_or_else(md_driver::CmdResult::not_built);
        if !answer.ok || ctx.writes.is_empty() {
            return answer.to_json().to_string();
        }
        let (files, records): (Vec<Value>, Vec<Value>) = std::mem::take(&mut ctx.writes).into_iter().partition(|w| w.get("kind").and_then(Value::as_str) == Some("export_file"));
        for file in &files {
            if let Err(why) = self.save_export(file) {
                return json!({ "ok": false, "error": "write_failed", "detail": cap(why), "effects": [] }).to_string();
            }
        }
        if records.is_empty() {
            return answer.to_json().to_string();
        }
        ctx.writes = records;
        let mut device = lock(&self.device);
        let keys = SecureKeyStoreBridge::new(self.keys.clone());
        let outcome = {
            let feeds = lock(&self.feeds);
            x_driver_cycle::after_handle(&mut Link(&mut device), &keys, &|log, id| register_owner_key(&keys, log, id), &feeds.feeds, &ctx)
        };
        self.refresh(&device);
        match outcome {
            Err(e) => cycle_failure(&e).to_string(),
            Ok(_) => {
                if device.upload().is_err() {
                    answer = answer.with_queued();
                }
                answer.to_json().to_string()
            }
        }
    }

    /// One round: upload the own records the server does not have, read the projections a driver reads, rebuild the read model.
    fn sync_inner(&self) -> Value {
        let mut device = lock(&self.device);
        let Some(household) = device.household() else { return json!({ "ok": false, "error": "auth_needed" }) };
        let uploaded = match device.upload() {
            Ok(n) => n,
            Err(e) => return failure(&e),
        };
        let mut feeds = lock(&self.feeds);
        let pulled = match x_driver_cycle::read_feeds(&mut |path: &str| device.get_json(path), household, &mut feeds) {
            Ok(n) => n,
            Err(e) => return failure(&e),
        };
        match build_driver_replica(&device, &feeds.feeds, now_ms()) {
            Ok(replica) => self.publish(replica),
            Err(why) => return json!({ "ok": false, "error": "failed", "detail": cap(why) }),
        }
        let notices = x_driver_cycle::sync_answer_notices(&feeds.feeds.outbox);
        drop(feeds);
        let mut answer = json!({ "ok": true, "uploaded": uploaded, "pulled": pulled, "notices": notices });
        // md-x-int-w3-driver: the trip speeds; a failure here never fails the round (the summaries wait for the next one).
        let traffic = self.traffic_upload(&mut device, household);
        if !traffic.is_null() {
            answer["traffic"] = traffic;
        }
        answer
    }
}

#[uniffi::export]
impl DriverApp {
    /// Opens (or starts) the driver's device folder. A folder that holds an owner's device is refused.
    #[uniffi::constructor]
    pub fn new(net: Arc<dyn NetTransportFfi>, keys: Arc<dyn SecureKeyStoreFfi>, data_dir: String) -> Result<Arc<Self>, FfiError> {
        guard(|| {
            let device = open_device(net, keys.clone(), &data_dir, Role::Driver)?;
            let feeds = FeedCache::default();
            let replica = if device.household().is_some() { build_driver_replica(&device, &feeds.feeds, now_ms()).unwrap_or_default() } else { DriverReplica::default() };
            let exports = folder_of(&data_dir)?.join("exports");
            Ok(Arc::new(Self { device: Mutex::new(device), feeds: Mutex::new(feeds), replica: Mutex::new(Arc::new(replica)), keys, exports, traffic: Mutex::new(x_driver_cycle::TrafficBook::default()) }))
        })
    }

    /// Enrols this phone with the owner's invite code; returns the household's id (32 hex digits).
    pub fn enrol(&self, code: String) -> Result<String, FfiError> {
        guard(|| {
            let mut device = lock(&self.device);
            device.enrol_driver(&code).map_err(core_err)?;
            self.refresh(&device);
            let household = device.household().ok_or_else(|| bad("the server did not enrol this phone"))?;
            Ok(household_hex(household))
        })
    }

    /// K1 for the driver: the view `view_id` as JSON (md-driver's views); `{"notBuilt":true}` before the phone is enrolled,
    /// `{"error":"unknown_view"}` for an id the pages do not have, `{"error":"bad_params"}` for parameters that are not a JSON value.
    pub fn query(&self, view_id: String, params_json: String) -> String {
        contain(FAULT_VIEW, || self.query_inner(&view_id, &params_json))
    }

    /// K2 for the driver: the answer of one command as JSON (`{"ok":bool,"error"?,"effects":[..],"id"?,"queued"?}`). `join` enrols
    /// the phone with the typed code; a name no page sends answers `not_built`.
    pub fn handle(&self, command_json: String) -> String {
        contain(FAULT_COMMAND, || self.handle_inner(&command_json))
    }

    /// K3 for the driver: uploads the own records the server does not have, reads the pay book, the workflow records, the notices and
    /// the driver feed, and rebuilds the read model. `{"ok":true,"uploaded":n,"pulled":n,"notices":n}` or `{"ok":false,"error":code}`.
    pub fn sync(&self) -> String {
        contain(FAULT_SYNC, || self.sync_inner().to_string())
    }
}
