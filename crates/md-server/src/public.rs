//! Owner unit: md-x-int-public
//! Module `public` of md-server: the public files of the server and the owner passkey's origin rules for the Android app.
//!
//! * With `MD_PUBLIC_DIR` set, `GET /.well-known/assetlinks.json` (Digital Asset Links, which Android needs on the
//!   relying-party domain before Credential Manager creates a passkey for it), `GET /app/` and `GET /app/index.html` (the
//!   download page) and `GET /app/<name>.apk` (the release APK) are served from that folder. The folder is flat and the
//!   names are fixed: `assetlinks.json`, `index.html` and `<name>.apk`. There is no listing and no other file is served; a
//!   name that is not a plain `<letters, digits, . - _>.apk` is refused before the disk is touched, and a symlink is never
//!   followed. Without `MD_PUBLIC_DIR` none of these routes exists (404).
//! * [`PasskeyPolicy`] is what an owner passkey assertion made through Credential Manager (a WebAuthn assertion) must say:
//!   the relying party id (`MD_PASSKEY_RP_ID`, default `mydriver.cc`) and the origin, which is `https://<rp id>` or an
//!   Android app origin `android:apk-key-hash:<base64url sha256 of the signing certificate>` whose hash is listed in
//!   `MD_ANDROID_APK_HASHES` (comma list).

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use axum::{
    Router,
    body::{Body, Bytes},
    extract::{Path as UrlPath, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use md_identity::passkey::OwnerAccount;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;

use crate::edge::problem;

/// The relying party id when `MD_PASSKEY_RP_ID` is not set.
pub const DEFAULT_RP_ID: &str = "mydriver.cc";
const ANDROID_ORIGIN_PREFIX: &str = "android:apk-key-hash:";
const MAX_RP_ID_LEN: usize = 253;
const MAX_FILE_NAME_LEN: usize = 100;
const CHUNK_BYTES: usize = 64 * 1024;
/// User-present bit of the authenticator data flags.
const FLAG_USER_PRESENT: u8 = 0x01;
/// rpIdHash (32), flags (1), signature counter (4).
const MIN_AUTH_DATA: usize = 37;

/// A setting that cannot be used; it names the setting and never its value.
#[derive(Debug, thiserror::Error)]
#[error("setting {name} is invalid: {why}")]
pub struct PublicConfigError {
    pub name: &'static str,
    pub why: &'static str,
}

/// Why a WebAuthn assertion was refused. The client only ever sees "credential refused"; the reason goes to the debug log.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("the client data or authenticator data is malformed")]
    Malformed,
    #[error("the client data type is not webauthn.get")]
    Type,
    #[error("the challenge is not the server nonce")]
    Challenge,
    #[error("the origin is not allowed")]
    Origin,
    #[error("the relying party id hash does not match")]
    RpIdHash,
    #[error("the user was not present")]
    UserPresence,
    #[error("the signature does not verify")]
    Signature,
}

#[derive(Deserialize)]
struct ClientData {
    #[serde(rename = "type")]
    kind: String,
    challenge: String,
    origin: String,
}

/// The relying party id and the origins an owner passkey assertion may come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PasskeyPolicy {
    rp_id: String,
    https_origin: String,
    apk_hashes: Vec<String>,
}

impl Default for PasskeyPolicy {
    fn default() -> Self {
        Self { rp_id: DEFAULT_RP_ID.to_owned(), https_origin: format!("https://{DEFAULT_RP_ID}"), apk_hashes: Vec::new() }
    }
}

impl PasskeyPolicy {
    /// `rp_id` is a lower-case host name; each of `apk_hashes` is the base64url (no padding) SHA-256 of an app signing
    /// certificate.
    pub fn new(rp_id: &str, apk_hashes: &[String]) -> Result<Self, PublicConfigError> {
        let bad_rp = |why| PublicConfigError { name: "MD_PASSKEY_RP_ID", why };
        let host_ok = rp_id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-'));
        if rp_id.is_empty() || rp_id.len() > MAX_RP_ID_LEN || !host_ok || rp_id.starts_with(['.', '-']) {
            return Err(bad_rp("must be a lower-case host name"));
        }
        let mut hashes = Vec::with_capacity(apk_hashes.len());
        for h in apk_hashes {
            let raw = URL_SAFE_NO_PAD
                .decode(h)
                .ok()
                .filter(|r| r.len() == 32)
                .ok_or(PublicConfigError { name: "MD_ANDROID_APK_HASHES", why: "each entry must be a base64url SHA-256 (43 characters, no padding)" })?;
            let canonical = URL_SAFE_NO_PAD.encode(raw);
            if !hashes.contains(&canonical) {
                hashes.push(canonical);
            }
        }
        Ok(Self { rp_id: rp_id.to_owned(), https_origin: format!("https://{rp_id}"), apk_hashes: hashes })
    }

    pub fn rp_id(&self) -> &str {
        &self.rp_id
    }

    fn origin_allowed(&self, origin: &str) -> bool {
        origin == self.https_origin || origin.strip_prefix(ANDROID_ORIGIN_PREFIX).is_some_and(|h| self.apk_hashes.iter().any(|a| a == h))
    }

    /// Checks a WebAuthn assertion for `account`: `client_data` and `auth_data` are the bytes the authenticator and the
    /// platform produced, `signature` is the raw 64-byte (r, s) ES256 signature, and `nonce` is the server nonce that was just
    /// spent. The signature covers `auth_data || SHA-256(client_data)`.
    pub fn verify(&self, account: &OwnerAccount, nonce: &[u8], client_data: &[u8], auth_data: &[u8], signature: &[u8]) -> Result<(), Refusal> {
        let cd: ClientData = serde_json::from_slice(client_data).map_err(|_| Refusal::Malformed)?;
        if cd.kind != "webauthn.get" {
            return Err(Refusal::Type);
        }
        if cd.challenge != URL_SAFE_NO_PAD.encode(nonce) {
            return Err(Refusal::Challenge);
        }
        if !self.origin_allowed(&cd.origin) {
            return Err(Refusal::Origin);
        }
        if auth_data.len() < MIN_AUTH_DATA {
            return Err(Refusal::Malformed);
        }
        let (rp_hash, rest) = auth_data.split_first_chunk::<32>().ok_or(Refusal::Malformed)?;
        let flags = rest.first().copied().ok_or(Refusal::Malformed)?;
        let expected: [u8; 32] = Sha256::digest(self.rp_id.as_bytes()).into();
        if *rp_hash != expected {
            return Err(Refusal::RpIdHash);
        }
        if flags & FLAG_USER_PRESENT == 0 {
            return Err(Refusal::UserPresence);
        }
        let client_hash: [u8; 32] = Sha256::digest(client_data).into();
        let mut signed = Vec::with_capacity(auth_data.len() + client_hash.len());
        signed.extend_from_slice(auth_data);
        signed.extend_from_slice(&client_hash);
        account.verify_assertion(&signed, signature).map_err(|_| Refusal::Signature)
    }
}

/// What this module reads from the environment: `MD_PUBLIC_DIR` (optional), `MD_PASSKEY_RP_ID` (default `mydriver.cc`) and
/// `MD_ANDROID_APK_HASHES` (comma list, optional).
#[derive(Clone, Debug, Default)]
pub struct PublicConfig {
    dir: Option<PathBuf>,
    pub passkey: PasskeyPolicy,
}

impl PublicConfig {
    pub fn from_lookup(get: &dyn Fn(&str) -> Option<String>) -> Result<Self, PublicConfigError> {
        let opt = |name: &str| get(name).map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
        let dir = match opt("MD_PUBLIC_DIR") {
            None => None,
            Some(d) => {
                let path = PathBuf::from(d);
                if !path.is_dir() {
                    return Err(PublicConfigError { name: "MD_PUBLIC_DIR", why: "not a folder" });
                }
                Some(path)
            }
        };
        let rp_id = opt("MD_PASSKEY_RP_ID").unwrap_or_else(|| DEFAULT_RP_ID.to_owned());
        let hashes: Vec<String> = opt("MD_ANDROID_APK_HASHES")
            .map(|v| v.split(',').map(str::trim).filter(|h| !h.is_empty()).map(str::to_owned).collect())
            .unwrap_or_default();
        Ok(Self { dir, passkey: PasskeyPolicy::new(&rp_id, &hashes)? })
    }

    /// The public routes: empty (every path answers 404) unless `MD_PUBLIC_DIR` is set.
    pub fn routes(&self) -> Router {
        let Some(dir) = &self.dir else { return Router::new() };
        Router::new()
            .route("/.well-known/assetlinks.json", get(assetlinks))
            .route("/app/", get(index))
            .route("/app/{file}", get(app_file))
            .with_state(Arc::new(dir.clone()))
    }
}

fn not_found() -> Response {
    problem(StatusCode::NOT_FOUND, "not-found", "Not found")
}

/// A name the `/app/` route may serve as an APK: a plain file name ending in `.apk`.
fn apk_name_ok(name: &str) -> bool {
    name.len() > ".apk".len()
        && name.len() <= MAX_FILE_NAME_LEN
        && name.ends_with(".apk")
        && !name.starts_with('.')
        && !name.contains("..")
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

/// Streams the regular file `dir/name` (never a symlink) with the given content type.
async fn send_file(dir: &Path, name: &str, content_type: &'static str, attachment: bool) -> Response {
    let path = dir.join(name);
    let Ok(meta) = tokio::fs::symlink_metadata(&path).await else { return not_found() };
    if !meta.file_type().is_file() {
        return not_found();
    }
    let Ok(file) = tokio::fs::File::open(&path).await else { return not_found() };
    let stream = futures_util::stream::unfold(Some(file), |state| async move {
        let mut file = state?;
        let mut buf = vec![0u8; CHUNK_BYTES];
        match file.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok::<Bytes, std::io::Error>(Bytes::from(buf)), Some(file)))
            }
            Err(e) => Some((Err(e), None)),
        }
    });
    let mut res = Body::from_stream(stream).into_response();
    let headers = res.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(header::CONTENT_LENGTH, HeaderValue::from(meta.len()));
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    if attachment && let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{name}\"")) {
        headers.insert(header::CONTENT_DISPOSITION, v);
    }
    res
}

async fn assetlinks(State(dir): State<Arc<PathBuf>>) -> Response {
    send_file(&dir, "assetlinks.json", "application/json", false).await
}

async fn index(State(dir): State<Arc<PathBuf>>) -> Response {
    send_file(&dir, "index.html", "text/html; charset=utf-8", false).await
}

async fn app_file(State(dir): State<Arc<PathBuf>>, UrlPath(file): UrlPath<String>) -> Response {
    if file == "index.html" {
        return send_file(&dir, "index.html", "text/html; charset=utf-8", false).await;
    }
    if !apk_name_ok(&file) {
        return not_found();
    }
    send_file(&dir, &file, "application/vnd.android.package-archive", true).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::{Signature, SigningKey, signature::Signer};

    const NONCE: [u8; 32] = [5; 32];

    fn key() -> SigningKey {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).expect("os random");
        SigningKey::from_slice(&seed).expect("seed")
    }

    fn account(k: &SigningKey) -> OwnerAccount {
        OwnerAccount::sign_up(b"credential-1", &k.verifying_key().to_sec1_bytes(), &["RECOVER0001".to_owned()]).expect("account")
    }

    fn hash_of(seed: u8) -> String {
        URL_SAFE_NO_PAD.encode([seed; 32])
    }

    /// A signed assertion: (client data, authenticator data, signature).
    fn assertion(k: &SigningKey, rp_id: &str, origin: &str, flags: u8) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let client = serde_json::json!({ "type": "webauthn.get", "challenge": URL_SAFE_NO_PAD.encode(NONCE), "origin": origin }).to_string().into_bytes();
        let mut auth = Sha256::digest(rp_id.as_bytes()).to_vec();
        auth.push(flags);
        auth.extend_from_slice(&[0, 0, 0, 1]);
        let mut signed = auth.clone();
        signed.extend_from_slice(&Sha256::digest(&client));
        let sig: Signature = k.sign(&signed);
        (client, auth, sig.to_bytes().to_vec())
    }

    fn policy(listed: &[u8]) -> PasskeyPolicy {
        PasskeyPolicy::new("mydriver.cc", &listed.iter().map(|s| hash_of(*s)).collect::<Vec<_>>()).expect("policy")
    }

    fn check(p: &PasskeyPolicy, k: &SigningKey, a: &(Vec<u8>, Vec<u8>, Vec<u8>)) -> Result<(), Refusal> {
        p.verify(&account(k), &NONCE, &a.0, &a.1, &a.2)
    }

    #[test]
    fn android_origin_is_accepted_only_when_listed() {
        let k = key();
        let listed = assertion(&k, "mydriver.cc", &format!("{ANDROID_ORIGIN_PREFIX}{}", hash_of(7)), 0x05);
        assert_eq!(check(&policy(&[7]), &k, &listed), Ok(()));
        assert_eq!(check(&policy(&[8]), &k, &listed), Err(Refusal::Origin));
        assert_eq!(check(&policy(&[]), &k, &listed), Err(Refusal::Origin));
    }

    #[test]
    fn https_origin_of_the_relying_party_is_accepted() {
        let k = key();
        assert_eq!(check(&policy(&[]), &k, &assertion(&k, "mydriver.cc", "https://mydriver.cc", 0x05)), Ok(()));
        assert_eq!(check(&policy(&[]), &k, &assertion(&k, "mydriver.cc", "https://evil.example", 0x05)), Err(Refusal::Origin));
        assert_eq!(check(&policy(&[]), &k, &assertion(&k, "mydriver.cc", "http://mydriver.cc", 0x05)), Err(Refusal::Origin));
    }

    #[test]
    fn rp_id_flags_challenge_and_signature_are_checked() {
        let k = key();
        let p = policy(&[]);
        let https = "https://mydriver.cc";
        assert_eq!(check(&p, &k, &assertion(&k, "other.example", https, 0x05)), Err(Refusal::RpIdHash));
        assert_eq!(check(&p, &k, &assertion(&k, "mydriver.cc", https, 0x04)), Err(Refusal::UserPresence));
        let other = key();
        assert_eq!(check(&p, &other, &assertion(&k, "mydriver.cc", https, 0x05)), Err(Refusal::Signature));
        let mut tampered = assertion(&k, "mydriver.cc", https, 0x05);
        tampered.0 = String::from_utf8(tampered.0).expect("utf8").replace("mydriver.cc", "mydriver.co").into_bytes();
        assert_eq!(check(&p, &k, &tampered), Err(Refusal::Origin));
        let a = assertion(&k, "mydriver.cc", https, 0x05);
        assert_eq!(p.verify(&account(&k), &[6; 32], &a.0, &a.1, &a.2), Err(Refusal::Challenge));
        assert_eq!(p.verify(&account(&k), &NONCE, b"not json", &a.1, &a.2), Err(Refusal::Malformed));
        assert_eq!(p.verify(&account(&k), &NONCE, &a.0, &a.1[..10], &a.2), Err(Refusal::Malformed));
    }

    #[test]
    fn config_reads_the_three_settings() {
        let get = |k: &str| match k {
            "MD_ANDROID_APK_HASHES" => Some(format!(" {} , {},", hash_of(1), hash_of(2))),
            "MD_PASSKEY_RP_ID" => Some("example.org".to_owned()),
            _ => None,
        };
        let c = PublicConfig::from_lookup(&get).expect("config");
        assert_eq!(c.passkey.rp_id(), "example.org");
        assert!(c.passkey.origin_allowed(&format!("{ANDROID_ORIGIN_PREFIX}{}", hash_of(2))));
        assert!(!c.passkey.origin_allowed(&format!("{ANDROID_ORIGIN_PREFIX}{}", hash_of(3))));
        let d = PublicConfig::from_lookup(&|_| None).expect("defaults");
        assert_eq!(d.passkey, PasskeyPolicy::default());
        assert!(d.dir.is_none());
    }

    #[test]
    fn bad_settings_are_named_not_echoed() {
        let hashes = |v: &'static str| move |k: &str| (k == "MD_ANDROID_APK_HASHES").then(|| v.to_owned());
        for bad in ["not-base64!", "AAAA", "AA:BB"] {
            let e = PublicConfig::from_lookup(&hashes(bad)).expect_err("refused");
            assert_eq!(e.name, "MD_ANDROID_APK_HASHES");
            assert!(!e.to_string().contains(bad));
        }
        let e = PublicConfig::from_lookup(&|k: &str| (k == "MD_PASSKEY_RP_ID").then(|| "Bad Host".to_owned())).expect_err("refused");
        assert_eq!(e.name, "MD_PASSKEY_RP_ID");
        let e = PublicConfig::from_lookup(&|k: &str| (k == "MD_PUBLIC_DIR").then(|| "C:/no/such/folder/md-public".to_owned())).expect_err("refused");
        assert_eq!(e.name, "MD_PUBLIC_DIR");
    }

    #[test]
    fn only_plain_apk_names_pass() {
        for ok in ["mydriver.apk", "my-driver_1.2.apk", "A.apk"] {
            assert!(apk_name_ok(ok), "{ok}");
        }
        for bad in [".apk", "x", "a.txt", "../a.apk", "a/b.apk", "a\\b.apk", "a..b.apk", ".hidden.apk", "a b.apk", "a:b.apk", "index.html"] {
            assert!(!apk_name_ok(bad), "{bad}");
        }
    }
}
