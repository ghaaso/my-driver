//! Owner unit: md-x-int-host
//! `FileKeyStore`: md-core's `SecureKeyStore` over a P-256 key file (a software key, for the test vehicle only; the product keeps the
//! key in the Android Keystore, so a flag raised on a file key is always soft).
//!
//! The file holds the 32-byte secret scalar as 64 lower-case hex digits and a newline. It is made on first use, at most once: the
//! bytes are written to a scratch file next to it (mode 0600 on unix) and linked into place, so two threads or processes that start
//! together end with the same key and a reader never sees half a file. A file that exists but is not a valid key is refused and
//! left as it is: a damaged key is never replaced by a new one (that would silently change the device's identity).
//! `sign` answers the raw 64-byte `r || s` signature that md-server checks (not DER). The secret is never printed or logged.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::elliptic_curve::Generate;

/// The longest key file this store reads: 64 digits and some white space; anything larger is not a key file.
const MAX_KEY_FILE_BYTES: u64 = 256;

#[derive(Clone)]
pub struct FileKeyStore {
    path: PathBuf,
    /// The loaded key, shared by the clones of one store.
    key: Arc<Mutex<Option<SigningKey>>>,
}

impl std::fmt::Debug for FileKeyStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileKeyStore").field("path", &self.path).finish_non_exhaustive()
    }
}

fn refused(what: impl std::fmt::Display) -> SecureKeyStoreError {
    SecureKeyStoreError::Refused(what.to_string())
}

/// Reads the key file: exactly 64 hex digits (surrounding white space allowed) that are a valid P-256 scalar.
fn read_key(path: &Path) -> Result<SigningKey, SecureKeyStoreError> {
    let meta = fs::metadata(path).map_err(|e| refused(format!("key file {}: {e}", path.display())))?;
    if !meta.is_file() || meta.len() > MAX_KEY_FILE_BYTES {
        return Err(refused(format!("key file {} is not a key file", path.display())));
    }
    let text = fs::read_to_string(path).map_err(|e| refused(format!("key file {}: {e}", path.display())))?;
    let bytes = hex::decode(text.trim()).map_err(|_| refused(format!("key file {} is not 64 hex digits", path.display())))?;
    SigningKey::from_slice(&bytes).map_err(|_| refused(format!("key file {} does not hold a P-256 key", path.display())))
}

#[cfg(unix)]
fn private_options(options: &mut fs::OpenOptions) {
    use std::os::unix::fs::OpenOptionsExt;
    options.mode(0o600);
}

#[cfg(not(unix))]
fn private_options(_options: &mut fs::OpenOptions) {}

/// Writes `text` to a new file at `path` (it must not exist yet), synced.
fn write_new(path: &Path, text: &str) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    private_options(&mut options);
    let mut file = options.open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// Makes a key file at `path` unless one exists. `Ok(())` also when another writer got there first.
fn create_key_file(path: &Path) -> Result<(), SecureKeyStoreError> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| refused(format!("key folder {}: {e}", parent.display())))?;
    }
    let secret = p256::SecretKey::generate();
    let text = format!("{}\n", hex::encode(secret.to_bytes()));
    let scratch = {
        let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
        name.push(format!(".{}.{}.tmp", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed)));
        path.with_file_name(name)
    };
    write_new(&scratch, &text).map_err(|e| refused(format!("key file {}: {e}", scratch.display())))?;
    // A hard link is created only when the target is absent, so the first writer wins and the others read its key.
    let linked = fs::hard_link(&scratch, path);
    let _ = fs::remove_file(&scratch);
    match linked {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        // A file system without hard links: fall back to create-new, which is also exclusive.
        Err(_) => match write_new(path, &text) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            Err(e) => Err(refused(format!("key file {}: {e}", path.display()))),
        },
    }
}

impl FileKeyStore {
    /// A key store over the key file at `path` (made on first use).
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into(), key: Arc::new(Mutex::new(None)) }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Runs `f` with the key, loading it (and making the file when it is absent) the first time.
    fn with_key<R>(&self, f: impl FnOnce(&SigningKey) -> R) -> Result<R, SecureKeyStoreError> {
        let mut slot = self.key.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            if !self.path.exists() {
                create_key_file(&self.path)?;
            }
            *slot = Some(read_key(&self.path)?);
        }
        slot.as_ref().map(f).ok_or(SecureKeyStoreError::Unavailable)
    }
}

impl SecureKeyStore for FileKeyStore {
    /// The SEC1 uncompressed public key (65 bytes, first byte 0x04).
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        self.with_key(|key| key.verifying_key().to_sec1_point(false).as_bytes().to_vec())
    }

    /// The raw 64-byte `r || s` signature over `message`. A software key has no user-authentication step, so `require_user_auth` is
    /// accepted and not enforced (a flag closure signed with it is "soft" for the same reason).
    fn sign(&self, message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        self.with_key(|key| {
            let signature: Signature = key.sign(message);
            signature.to_bytes().to_vec()
        })
    }
}
