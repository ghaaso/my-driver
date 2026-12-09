//! Owner unit: md-x-int-client
//! `Device`: one phone's identity and its calls to the server, generic over md-core's two ports so the phone shell (OkHttp, Android
//! Keystore) and the test vehicle (reqwest, a key file) plug in the same code. Synchronous: the shell calls it off the main thread.
//! A `Device` is not shared between threads: the caller serialises calls (every operation takes `&mut self` or reads one folder).
//!
//! Everything the server or the transport hands back is untrusted: sizes are bounded before decoding, every id, token and cursor
//! is checked before it is stored or put into a path, and a bad answer is a `ClientError`, never a panic.
//!
//! Identity. The device id is the first 16 bytes of SHA-256 of the public key the key store reports, so a key (and a folder that
//! kept its state) always gives the same id and no random source is needed here. Mutating requests carry the id and a counter kept
//! in `device.json` as their `Idempotency-Key`, so a key is never reused by a different request, also across restarts.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md_core::ports::{NetTransport, SecureKeyStore, SecureKeyStoreError};
use md_identity::invite::{Presented, parse_presented, parse_qr};
use md_records::chain::sha256;
use md_records::envelope::Envelope;
use md_records::ports::{Appended, Store, StoreError};
use md_store_sqlite::store::SqliteStore;
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_wire::codec;
use md_wire::dto::{
    AckRequest, EnrolDriverRequest, EnrolOwnerRequest, InviteResponse, NonceResponse, OutboxResponse, PullResponse, RefreshRequest,
    SessionTokens, UploadRequest, UploadResponse,
};
use md_wire::routes::{APP_VERSION_HEADER, IDEMPOTENCY_KEY_HEADER};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::envelope::{Method, NetRequest, NetResponse};
use crate::error::ClientError;
use crate::folder::{FolderState, MAX_DEVICES, RECORDS_FILE, Role, cursor_is_sane, token_is_sane};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
/// The longest answer envelope (bytes of JSON) the transport may hand back.
const MAX_ENVELOPE_BYTES: usize = 24 * 1024 * 1024;
/// The longest answer body, decoded.
const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;
const MAX_PATH_BYTES: usize = 2048;
const MAX_INVITE_CHARS: usize = 256;
const MAX_CREDENTIAL_BYTES: usize = 16 * 1024;
const UPLOAD_BATCH: u64 = 200;
const UPLOAD_BATCH_BYTES: usize = 2 * 1024 * 1024;
const MAX_PULL_PAGES: usize = 10_000;
const MAX_NOTICES: usize = 10_000;
const MAX_OWN_RECORDS: u64 = 10_000_000;

/// One server notice waiting in the device's outbox.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub id: String,
    pub kind: String,
    pub body: Value,
}

struct Reply {
    status: u16,
    body: Vec<u8>,
}

enum Auth {
    /// No `Authorization` header.
    No,
    /// The current access token; one refresh and one retry on a 401.
    Access,
    /// This token as the bearer (the refresh token, for `/v1/auth/refresh`).
    Token(String),
}

pub struct Device<T: NetTransport, K: SecureKeyStore> {
    folder: PathBuf,
    transport: T,
    keys: K,
    state: FolderState,
    store: SqliteStore,
}

fn store_err(e: StoreError) -> ClientError {
    ClientError::Folder(format!("records.db: {e}"))
}

fn wire_err(what: &str, e: impl std::fmt::Display) -> ClientError {
    ClientError::Malformed(format!("{what}: {e}"))
}

fn is_loopback_authority(after_scheme: &str) -> bool {
    let end = after_scheme.find(['/', '?', '#']).unwrap_or(after_scheme.len());
    let authority = after_scheme.get(..end).unwrap_or_default();
    if authority.contains('@') {
        return false;
    }
    let host = match authority.strip_prefix('[') {
        Some(rest) => rest.split(']').next().unwrap_or_default(),
        None => authority.split(':').next().unwrap_or_default(),
    };
    host == "localhost" || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Checks a request path before anything is sent. The path is always relative (`/v1/...`): the base address belongs to the shell
/// (K8), so an absolute URL is refused, plain `http` to a non-loopback address with a message of its own. A path with a dot
/// segment, a backslash, a fragment, a control character or an encoded slash or dot is refused as well.
pub fn check_path(path: &str) -> Result<(), ClientError> {
    let lower = path.to_ascii_lowercase();
    if lower.contains("://") || lower.starts_with("//") {
        if let Some(rest) = lower.strip_prefix("http://")
            && !is_loopback_authority(rest)
        {
            return Err(ClientError::Refused("plain http to a non-loopback address is refused".to_owned()));
        }
        return Err(ClientError::Refused("a request path must be relative (/v1/...); the server address belongs to the shell".to_owned()));
    }
    if path.len() > MAX_PATH_BYTES || !path.starts_with("/v1/") || !path.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(ClientError::Refused("a request path must be /v1/... in printable ASCII".to_owned()));
    }
    if path.contains(['\\', '#']) || ["%2e", "%2f", "%5c", "%00"].iter().any(|p| lower.contains(p)) {
        return Err(ClientError::Refused("a request path holds a forbidden character".to_owned()));
    }
    let route = path.split('?').next().unwrap_or_default();
    if route.split('/').skip(1).any(|seg| seg.is_empty() || seg == "." || seg == "..") {
        return Err(ClientError::Refused("a request path holds an empty or dot segment".to_owned()));
    }
    Ok(())
}

fn require_success(reply: &Reply) -> Result<(), ClientError> {
    if (200..300).contains(&reply.status) { Ok(()) } else { Err(ClientError::Status(reply.status)) }
}

fn parse_body<D: DeserializeOwned>(reply: &Reply, what: &str) -> Result<D, ClientError> {
    require_success(reply)?;
    codec::parse_json(&reply.body).map_err(|e| wire_err(what, e))
}

fn json_bytes<B: Serialize>(body: &B) -> Result<Vec<u8>, ClientError> {
    serde_json::to_vec(body).map_err(|e| wire_err("request body", e))
}

/// The credential the caller's passkey made: a JSON object `{"credential_id","public_key","recovery_codes":[..],"nonce","assertion"}`
/// (the shape md-wire documents for `EnrolOwnerRequest.passkey_credential`). Only its shape is checked here; the server verifies it.
fn check_credential(bytes: &[u8]) -> Result<&str, ClientError> {
    let refuse = |why: &str| ClientError::Refused(format!("the passkey assertion {why}"));
    if bytes.len() > MAX_CREDENTIAL_BYTES {
        return Err(refuse("is too large"));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| refuse("is not UTF-8"))?;
    let value: Value = serde_json::from_str(text).map_err(|_| refuse("is not JSON"))?;
    let strings_ok = ["credential_id", "public_key", "nonce", "assertion"].iter().all(|k| value.get(k).is_some_and(Value::is_string));
    let codes_ok = value.get("recovery_codes").and_then(Value::as_array).is_some_and(|a| a.iter().all(Value::is_string));
    if strings_ok && codes_ok { Ok(text) } else { Err(refuse("is not a credential object")) }
}

impl<T: NetTransport, K: SecureKeyStore> Device<T, K> {
    /// Opens (or starts) the device folder: tokens, ids and `records.db`. A state file that cannot be read or does not pass its
    /// checks, and a `records.db` that is not a database, are `ClientError::Folder`; nothing is overwritten.
    pub fn open(folder: impl Into<PathBuf>, transport: T, keys: K) -> Result<Self, ClientError> {
        let folder = folder.into();
        fs::create_dir_all(&folder).map_err(|e| ClientError::Folder(format!("{}: {e}", folder.display())))?;
        let state = FolderState::load(&folder)?;
        let store = SqliteStore::open(&folder.join(RECORDS_FILE)).map_err(|e| ClientError::Folder(format!("{RECORDS_FILE}: {e}")))?;
        Ok(Self { folder, transport, keys, state, store })
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Where the records live: another writer (md-core's session over `SqliteStore`) may open the same file.
    pub fn records_path(&self) -> PathBuf {
        self.folder.join(RECORDS_FILE)
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    pub fn keys(&self) -> &K {
        &self.keys
    }

    /// The household once enrolled.
    pub fn household(&self) -> Option<HouseholdId> {
        self.state.household.as_deref().and_then(|h| codec::household_id_from_hex(h).ok())
    }

    pub fn role(&self) -> Option<Role> {
        self.state.role
    }

    /// The pull cursor as the server gave it (empty before the first pull).
    pub fn cursor(&self) -> &str {
        &self.state.cursor
    }

    /// The highest own sequence number the server has accepted.
    pub fn uploaded_seq(&self) -> u64 {
        self.state.uploaded_seq
    }

    fn public_key_bytes(&self) -> Result<Vec<u8>, ClientError> {
        let key = self.keys.public_key().map_err(ClientError::Key)?;
        let shaped = matches!((key.len(), key.first()), (65, Some(0x04)) | (33, Some(0x02 | 0x03)));
        if shaped {
            Ok(key)
        } else {
            Err(ClientError::Key(SecureKeyStoreError::Refused("the public key is not a SEC1 P-256 point".to_owned())))
        }
    }

    /// This device's id: the first 16 bytes of SHA-256 of its public key.
    pub fn device_id(&self) -> Result<DeviceId, ClientError> {
        let hash = sha256(&self.public_key_bytes()?);
        let (head, _) = hash.split_at(16);
        let id = <[u8; 16]>::try_from(head).map_err(|_| ClientError::Malformed("hash is shorter than an id".to_owned()))?;
        Ok(DeviceId::from_u128(u128::from_be_bytes(id)))
    }

    fn session(&self) -> Result<(HouseholdId, Role), ClientError> {
        match (self.household(), self.state.role) {
            (Some(h), Some(r)) if self.state.access_token.is_some() => Ok((h, r)),
            _ => Err(ClientError::Refused("this device is not enrolled".to_owned())),
        }
    }

    fn commit(&mut self, next: FolderState) -> Result<(), ClientError> {
        next.save(&self.folder)?;
        self.state = next;
        Ok(())
    }

    fn next_idempotency_key(&mut self) -> Result<String, ClientError> {
        let mut next = self.state.clone();
        next.idem_counter = next.idem_counter.checked_add(1).ok_or_else(|| ClientError::Folder("idempotency counter is exhausted".to_owned()))?;
        let key = format!("{}-{}", codec::id_to_hex(self.device_id()?.as_u128()), next.idem_counter);
        self.commit(next)?;
        Ok(key)
    }

    /// One exchange through the transport: the K8 envelope out, the K8 envelope back, sizes bounded.
    fn raw_call(&self, method: Method, path: &str, body: Option<&[u8]>, bearer: Option<&str>, idem: Option<&str>) -> Result<Reply, ClientError> {
        check_path(path)?;
        let mut request = NetRequest::new(method, path);
        request.headers.insert(APP_VERSION_HEADER.to_owned(), APP_VERSION.to_owned());
        if let Some(b) = body {
            request = request.with_body(b);
            request.headers.insert("Content-Type".to_owned(), "application/json".to_owned());
        }
        if let Some(t) = bearer {
            request.headers.insert("Authorization".to_owned(), format!("Bearer {t}"));
        }
        if let Some(k) = idem {
            request.headers.insert(IDEMPOTENCY_KEY_HEADER.to_owned(), k.to_owned());
        }
        let answer = self.transport.send(&request.to_bytes()?).map_err(ClientError::Transport)?;
        if answer.len() > MAX_ENVELOPE_BYTES {
            return Err(ClientError::Malformed("the answer is larger than any this client accepts".to_owned()));
        }
        let response = NetResponse::from_bytes(&answer)?;
        if !(100..=599).contains(&response.status) {
            return Err(ClientError::Malformed(format!("status {} is not an HTTP status", response.status)));
        }
        if response.body.len() > MAX_BODY_BYTES.div_ceil(3).saturating_mul(4) {
            return Err(ClientError::Malformed("the answer body is larger than any this client accepts".to_owned()));
        }
        let body = response.body_bytes()?;
        Ok(Reply { status: response.status, body })
    }

    /// An exchange with the idempotency key and bearer token; on a 401 for the access token, one refresh and one retry
    /// (same key, so a request that did reach the server is not done twice).
    fn call(&mut self, method: Method, path: &str, body: Option<&[u8]>, auth: Auth) -> Result<Reply, ClientError> {
        check_path(path)?;
        let idem = if method == Method::Get { None } else { Some(self.next_idempotency_key()?) };
        let bearer = match &auth {
            Auth::No => None,
            Auth::Access => self.state.access_token.clone(),
            Auth::Token(t) => Some(t.clone()),
        };
        let reply = self.raw_call(method, path, body, bearer.as_deref(), idem.as_deref())?;
        if reply.status == 401 && matches!(auth, Auth::Access) && self.state.refresh_token.is_some() {
            self.refresh()?;
            let bearer = self.state.access_token.clone();
            return self.raw_call(method, path, body, bearer.as_deref(), idem.as_deref());
        }
        Ok(reply)
    }

    /// `POST /v1/auth/nonce`: a fresh server nonce (raw bytes). The signer of a refresh or of a passkey assertion signs these bytes.
    fn fetch_nonce(&mut self) -> Result<Vec<u8>, ClientError> {
        let reply = self.call(Method::Post, "/v1/auth/nonce", Some(b"{}"), Auth::No)?;
        let n: NonceResponse = parse_body(&reply, "nonce answer")?;
        let nonce = codec::b64_decode(&n.nonce, "nonce", 64).map_err(|e| wire_err("nonce", e))?;
        if nonce.len() < 16 {
            return Err(ClientError::Malformed("the server nonce is shorter than 16 bytes".to_owned()));
        }
        Ok(nonce)
    }

    /// First step of owner enrolment: asks the server for the nonce the owner's passkey must sign. The caller makes the
    /// assertion (a signature over exactly these bytes), builds the credential JSON and passes it to `enrol_owner`.
    pub fn begin_owner_enrolment(&mut self) -> Result<Vec<u8>, ClientError> {
        self.fetch_nonce()
    }

    fn adopt_tokens(&mut self, tokens: &SessionTokens, role: Role) -> Result<HouseholdId, ClientError> {
        let household = codec::household_id_from_hex(&tokens.household_id).map_err(|e| wire_err("household id", e))?;
        if !token_is_sane(&tokens.access_token) || !token_is_sane(&tokens.refresh_token) {
            return Err(ClientError::Malformed("the server sent a token that cannot be used".to_owned()));
        }
        if self.household().is_some_and(|h| h != household) {
            return Err(ClientError::Malformed("the server moved this device to another household".to_owned()));
        }
        let mut next = self.state.clone();
        next.household = Some(codec::id_to_hex(household.as_u128()));
        next.role = Some(role);
        next.access_token = Some(tokens.access_token.clone());
        next.refresh_token = Some(tokens.refresh_token.clone());
        self.commit(next)?;
        Ok(household)
    }

    /// Refresh by a device-key signature over a fresh nonce, with the refresh token as the bearer (the tokens are single use).
    fn refresh(&mut self) -> Result<(), ClientError> {
        let (_, role) = self.session()?;
        let refresh_token = self.state.refresh_token.clone().ok_or_else(|| ClientError::Refused("this device has no refresh token".to_owned()))?;
        let nonce = self.fetch_nonce()?;
        let signature = self.keys.sign(&nonce, false).map_err(ClientError::Key)?;
        let body = json_bytes(&RefreshRequest {
            device_id: codec::id_to_hex(self.device_id()?.as_u128()),
            nonce: codec::b64_encode(&nonce),
            signature: codec::b64_encode(&signature),
        })?;
        let reply = self.call(Method::Post, "/v1/auth/refresh", Some(&body), Auth::Token(refresh_token))?;
        let tokens: SessionTokens = parse_body(&reply, "refresh answer")?;
        self.adopt_tokens(&tokens, role).map(drop)
    }

    /// Enrols this device as the household owner. `passkey_assertion` is the UTF-8 JSON credential the caller's passkey made over
    /// the nonce from `begin_owner_enrolment`: `{"credential_id","public_key","recovery_codes":[..],"nonce","assertion"}`, binary
    /// values in base64.
    pub fn enrol_owner(&mut self, passkey_assertion: &[u8]) -> Result<(), ClientError> {
        if self.state.household.is_some() {
            return Err(ClientError::Refused("this device is already enrolled".to_owned()));
        }
        let credential = check_credential(passkey_assertion)?;
        let body = json_bytes(&EnrolOwnerRequest {
            device_id: codec::id_to_hex(self.device_id()?.as_u128()),
            device_public_key: codec::b64_encode(&self.public_key_bytes()?),
            passkey_credential: credential.to_owned(),
            attestation: None,
        })?;
        let reply = self.call(Method::Post, "/v1/enrol/owner", Some(&body), Auth::No)?;
        let tokens: SessionTokens = parse_body(&reply, "enrol answer")?;
        self.adopt_tokens(&tokens, Role::Owner).map(drop)
    }

    /// Enrols this device as a driver with an invite code: the text of the owner's QR code (`mdinv1....`, it names the household)
    /// or the bare 8 digits a person typed (spaces and hyphens allowed; the server finds the household from the code).
    pub fn enrol_driver(&mut self, invite_code: &str) -> Result<(), ClientError> {
        if self.state.household.is_some() {
            return Err(ClientError::Refused("this device is already enrolled".to_owned()));
        }
        if invite_code.len() > MAX_INVITE_CHARS {
            return Err(ClientError::Refused("the invite code is too long".to_owned()));
        }
        let (invited, sent) = match parse_presented(invite_code).map_err(|e| ClientError::Refused(format!("the invite code: {e}")))? {
            Presented::Qr(household, _) => (Some(household), invite_code.to_owned()),
            Presented::Bare(code) => (None, code),
        };
        let body = json_bytes(&EnrolDriverRequest {
            device_id: codec::id_to_hex(self.device_id()?.as_u128()),
            device_public_key: codec::b64_encode(&self.public_key_bytes()?),
            invite_code: sent,
            attestation: None,
        })?;
        let reply = self.call(Method::Post, "/v1/enrol/driver", Some(&body), Auth::No)?;
        let tokens: SessionTokens = parse_body(&reply, "enrol answer")?;
        let got = codec::household_id_from_hex(&tokens.household_id).map_err(|e| wire_err("household id", e))?;
        if invited.is_some_and(|named| named != got) {
            return Err(ClientError::Malformed("the server enrolled this device in another household than the invite names".to_owned()));
        }
        self.adopt_tokens(&tokens, Role::Driver).map(drop)
    }

    fn household_path(household: HouseholdId, tail: &str) -> String {
        format!("/v1/households/{}/{tail}", codec::id_to_hex(household.as_u128()))
    }

    /// Adds one signed record of this device's own chain to `records.db` (it is sent by the next `upload`). The record must be
    /// the next in the chain; md-core's writers may instead write to the same file through `records_path`.
    pub fn append_record(&self, bytes: &[u8]) -> Result<RecordId, ClientError> {
        let env = Envelope::decode(bytes).map_err(|e| wire_err("record", e))?;
        let me = self.device_id()?;
        if env.id.device() != me {
            return Err(ClientError::Refused("a device stores only its own chain with append_record".to_owned()));
        }
        let want = self.store.last_seq(me).map_err(store_err)?.map_or(0, Seq::get).saturating_add(1);
        if env.id.seq().get() != want {
            return Err(ClientError::Refused(format!("the next record of this chain is {want}, not {}", env.id.seq().get())));
        }
        self.store.append(env.id, bytes).map_err(store_err)?;
        Ok(env.id)
    }

    /// Uploads this device's own new records; returns how many the server accepted.
    pub fn upload(&mut self) -> Result<usize, ClientError> {
        let (household, _) = self.session()?;
        let me = self.device_id()?;
        let last = self.store.last_seq(me).map_err(store_err)?.map_or(0, Seq::get);
        if last > MAX_OWN_RECORDS {
            return Err(ClientError::Folder("the own chain is longer than this client handles".to_owned()));
        }
        let path = Self::household_path(household, "records");
        let mut sent = self.state.uploaded_seq;
        let mut accepted_total = 0usize;
        while sent < last {
            let first = sent.saturating_add(1);
            let mut records = Vec::new();
            let mut bytes_total = 0usize;
            let mut seq = first;
            while seq <= last && seq - first < UPLOAD_BATCH && bytes_total < UPLOAD_BATCH_BYTES {
                let got = self.store.get(RecordId::new(me, Seq::new(seq))).map_err(store_err)?;
                let bytes = got.ok_or_else(|| ClientError::Folder(format!("the own chain has a gap at record {seq}")))?;
                bytes_total = bytes_total.saturating_add(bytes.len());
                records.push(STANDARD.encode(&bytes));
                seq += 1;
            }
            let body = json_bytes(&UploadRequest { device_id: codec::id_to_hex(me.as_u128()), first_seq: first, records, seen_head: None })?;
            let reply = self.call(Method::Post, &path, Some(&body), Auth::Access)?;
            let answer: UploadResponse = parse_body(&reply, "upload answer")?;
            let confirmed = answer.next_seq.saturating_sub(1);
            if confirmed < first || confirmed > last {
                return Err(ClientError::Malformed(format!("the server confirmed records up to {confirmed} of {first}..{last}")));
            }
            accepted_total = accepted_total.saturating_add(usize::try_from(answer.accepted).unwrap_or(usize::MAX));
            let mut next = self.state.clone();
            next.uploaded_seq = confirmed;
            self.commit(next)?;
            sent = confirmed;
        }
        Ok(accepted_total)
    }

    /// Pulls the other devices' records after the stored cursor (owner only); returns how many were new in `records.db`.
    /// A page is checked as a whole (canonical records of this household) before any of it is stored, and the cursor moves only
    /// after its page is stored, so a bad page changes nothing and a crash re-reads at most one page.
    pub fn pull(&mut self) -> Result<usize, ClientError> {
        let (household, role) = self.session()?;
        if role != Role::Owner {
            return Err(ClientError::Refused("only the owner pulls the household's records".to_owned()));
        }
        let mut stored = 0usize;
        for _ in 0..MAX_PULL_PAGES {
            let cursor = self.state.cursor.clone();
            let mut path = Self::household_path(household, "records");
            if !cursor.is_empty() {
                path.push_str("?cursor=");
                path.push_str(&cursor);
            }
            let reply = self.call(Method::Get, &path, None, Auth::Access)?;
            let page: PullResponse = parse_body(&reply, "pull answer")?;
            if page.next_cursor.is_empty() || !cursor_is_sane(&page.next_cursor) {
                return Err(ClientError::Malformed("the server's cursor is not a number".to_owned()));
            }
            let before: u64 = cursor.parse().unwrap_or(0);
            let after: u64 = page.next_cursor.parse().map_err(|_| ClientError::Malformed("the server's cursor is not a number".to_owned()))?;
            if after < before || (page.more && after == before) {
                return Err(ClientError::Malformed("the server's cursor does not move forward".to_owned()));
            }
            let mut decoded = Vec::with_capacity(page.records.len());
            for text in &page.records {
                let env = codec::record_from_wire(text).map_err(|e| wire_err("a pulled record", e))?;
                if env.household != household {
                    return Err(ClientError::Malformed("a pulled record belongs to another household".to_owned()));
                }
                let bytes = env.encode().map_err(|e| wire_err("a pulled record", e))?;
                decoded.push((env.id, bytes));
            }
            let mut devices: BTreeSet<String> = self.state.devices.clone();
            devices.extend(decoded.iter().map(|(id, _)| codec::id_to_hex(id.device().as_u128())));
            if devices.len() > MAX_DEVICES {
                return Err(ClientError::Malformed("the pulled records name more devices than any household has".to_owned()));
            }
            for (id, bytes) in &decoded {
                if matches!(self.store.append(*id, bytes).map_err(store_err)?, Appended::New) {
                    stored += 1;
                }
            }
            let mut next = self.state.clone();
            next.cursor = page.next_cursor;
            next.devices = devices;
            self.commit(next)?;
            if !page.more {
                break;
            }
        }
        Ok(stored)
    }

    /// The devices whose records `records.db` holds: this device (when it has any) and those seen in a pull.
    pub fn known_devices(&self) -> Result<Vec<DeviceId>, ClientError> {
        let mut out: BTreeSet<DeviceId> = self.state.devices.iter().filter_map(|d| codec::device_id_from_hex(d).ok()).collect();
        let me = self.device_id()?;
        if self.store.last_seq(me).map_err(store_err)?.is_some() {
            out.insert(me);
        }
        Ok(out.into_iter().collect())
    }

    /// The stored records of one device in sequence order (a gap, which a pull in progress can leave, is skipped).
    pub fn records_of(&self, device: DeviceId) -> Result<Vec<Vec<u8>>, ClientError> {
        let last = self.store.last_seq(device).map_err(store_err)?.map_or(0, Seq::get);
        if last > MAX_OWN_RECORDS {
            return Err(ClientError::Folder("a chain is longer than this client handles".to_owned()));
        }
        let mut out = Vec::new();
        for seq in 1..=last {
            if let Some(bytes) = self.store.get(RecordId::new(device, Seq::new(seq))).map_err(store_err)? {
                out.push(bytes);
            }
        }
        Ok(out)
    }

    /// Fetches the notices waiting for this device and acknowledges them. When the acknowledgement fails the error is returned and
    /// the notices come again next time.
    pub fn outbox(&mut self) -> Result<Vec<Notice>, ClientError> {
        let (household, _) = self.session()?;
        let reply = self.call(Method::Get, &Self::household_path(household, "outbox"), None, Auth::Access)?;
        let answer: OutboxResponse = parse_body(&reply, "outbox answer")?;
        if answer.notices.len() > MAX_NOTICES {
            return Err(ClientError::Malformed("the outbox holds more notices than this client accepts".to_owned()));
        }
        let Some(top) = answer.notices.iter().map(|n| n.seq).max() else {
            return Ok(Vec::new());
        };
        let notices: Vec<Notice> = answer
            .notices
            .into_iter()
            .map(|n| Notice { id: n.seq.to_string(), kind: n.tier, body: serde_json::from_str(&n.body).unwrap_or(Value::String(n.body)) })
            .collect();
        let ack = json_bytes(&AckRequest { up_to_seq: top })?;
        let reply = self.call(Method::Post, &Self::household_path(household, "outbox/ack"), Some(&ack), Auth::Access)?;
        require_success(&reply)?;
        Ok(notices)
    }

    /// Asks the server for a driver invite code (owner only); returns the text of its QR code (`mdinv1.<household>.<code>`).
    pub fn invite(&mut self) -> Result<String, ClientError> {
        let (household, role) = self.session()?;
        if role != Role::Owner {
            return Err(ClientError::Refused("only the owner invites a driver".to_owned()));
        }
        let reply = self.call(Method::Post, &Self::household_path(household, "invites"), Some(b"{}"), Auth::Access)?;
        let answer: InviteResponse = parse_body(&reply, "invite answer")?;
        let (named, _) = parse_qr(&answer.qr_payload).map_err(|e| wire_err("invite code", e))?;
        if named != household || answer.qr_payload.len() > MAX_INVITE_CHARS {
            return Err(ClientError::Malformed("the invite does not name this household".to_owned()));
        }
        Ok(answer.qr_payload)
    }

    fn json_auth(&self) -> Auth {
        if self.state.access_token.is_some() { Auth::Access } else { Auth::No }
    }

    fn json_answer(reply: &Reply) -> Result<Value, ClientError> {
        require_success(reply)?;
        if reply.body.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_slice(&reply.body).map_err(|e| wire_err("answer", e))
    }

    /// `GET path` (a relative `/v1/...` path) with the access token when enrolled; the answer as JSON (`null` for no body).
    pub fn get_json(&mut self, path: &str) -> Result<Value, ClientError> {
        let auth = self.json_auth();
        let reply = self.call(Method::Get, path, None, auth)?;
        Self::json_answer(&reply)
    }

    /// `POST path` with a JSON body, as `get_json`.
    pub fn post_json(&mut self, path: &str, body: &Value) -> Result<Value, ClientError> {
        let bytes = json_bytes(body)?;
        let auth = self.json_auth();
        let reply = self.call(Method::Post, path, Some(&bytes), auth)?;
        Self::json_answer(&reply)
    }
}
