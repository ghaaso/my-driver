//! Owner unit: md-x-int-host
//! `FileKeyStore`: md-core's `SecureKeyStore` over a P-256 key file (a software key, for the test vehicle only; the product keeps the
//! key in the Android Keystore). Skeleton: every call answers `Unavailable` until md-x-int-host fills it.

use std::path::{Path, PathBuf};

use md_core::ports::{SecureKeyStore, SecureKeyStoreError};

#[derive(Clone, Debug)]
pub struct FileKeyStore {
    path: PathBuf,
}

impl FileKeyStore {
    /// A key store over the key file at `path` (made on first use once built).
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl SecureKeyStore for FileKeyStore {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Err(SecureKeyStoreError::Unavailable)
    }

    fn sign(&self, _message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        Err(SecureKeyStoreError::Unavailable)
    }
}
