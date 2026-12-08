//! Owner unit: md-x-int-client
//! `Device`: one phone's identity and its calls to the server, generic over md-core's two ports so the phone shell (OkHttp, Android
//! Keystore) and the test vehicle (reqwest, a key file) plug in the same code. Synchronous: the shell calls it off the main thread.
//! Every operation below is a skeleton stub that answers `ClientError::NotBuilt`.

use std::path::{Path, PathBuf};

use md_core::ports::{NetTransport, SecureKeyStore};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::ClientError;

/// One server notice waiting in the device's outbox.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub id: String,
    pub kind: String,
    pub body: Value,
}

pub struct Device<T: NetTransport, K: SecureKeyStore> {
    folder: PathBuf,
    transport: T,
    keys: K,
}

impl<T: NetTransport, K: SecureKeyStore> Device<T, K> {
    /// Opens (or starts) the device folder: tokens, ids and `records.db`.
    pub fn open(folder: impl Into<PathBuf>, transport: T, keys: K) -> Result<Self, ClientError> {
        Ok(Self { folder: folder.into(), transport, keys })
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    pub fn keys(&self) -> &K {
        &self.keys
    }

    /// Enrols this device as the household owner; `passkey_assertion` is made by the caller.
    pub fn enrol_owner(&mut self, _passkey_assertion: &[u8]) -> Result<(), ClientError> {
        Err(ClientError::NotBuilt)
    }

    /// Enrols this device as a driver with an invite code (`mdinv1....`).
    pub fn enrol_driver(&mut self, _invite_code: &str) -> Result<(), ClientError> {
        Err(ClientError::NotBuilt)
    }

    /// Uploads this device's own new records; returns how many.
    pub fn upload(&mut self) -> Result<usize, ClientError> {
        Err(ClientError::NotBuilt)
    }

    /// Pulls the other devices' records after the stored cursor; returns how many were stored.
    pub fn pull(&mut self) -> Result<usize, ClientError> {
        Err(ClientError::NotBuilt)
    }

    /// Fetches the notices waiting for this device and acknowledges them.
    pub fn outbox(&mut self) -> Result<Vec<Notice>, ClientError> {
        Err(ClientError::NotBuilt)
    }

    /// Asks the server for a driver invite code (owner only).
    pub fn invite(&mut self) -> Result<String, ClientError> {
        Err(ClientError::NotBuilt)
    }

    pub fn get_json(&mut self, _path: &str) -> Result<Value, ClientError> {
        Err(ClientError::NotBuilt)
    }

    pub fn post_json(&mut self, _path: &str, _body: &Value) -> Result<Value, ClientError> {
        Err(ClientError::NotBuilt)
    }
}
