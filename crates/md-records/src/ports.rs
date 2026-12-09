//! Owner unit: md-c-ports
//! Module `ports` of md-records: the `Store`, `MediaStore` and `ServerSigner` ports. Every method returns `Result` with the port's own error enum; no `From` impl from a foreign error.

use md_types::ids::{DeviceId, RecordId, Seq};

use crate::chain::Hash;
use crate::merkle::TreeHead;

/// What an append did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appended {
    New,
    /// The same `(device_id, seq)` with the same bytes was already there (idempotent apply).
    Duplicate,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    #[error("the store is unavailable")]
    Unavailable,
    /// Same `(device_id, seq)`, different bytes: a fork or a fault, never silently accepted.
    #[error("record {0:?} already exists with different bytes")]
    Conflict(RecordId),
    #[error("refused: {0}")]
    Refused(String),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MediaStoreError {
    #[error("the media store is unavailable")]
    Unavailable,
    #[error("refused: {0}")]
    Refused(String),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ServerSignerError {
    #[error("the server signing key is unavailable")]
    Unavailable,
    #[error("refused: {0}")]
    Refused(String),
}

/// The record store: append-only, idempotent on `(device_id, seq)`. Bytes are the canonical encoded envelope.
pub trait Store {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError>;
    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError>;
    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError>;
}

/// Content-addressed blob storage outside the log (selfies, documents): the id is the SHA-256 of the bytes.
pub trait MediaStore {
    fn put(&self, bytes: &[u8]) -> Result<Hash, MediaStoreError>;
    fn get(&self, id: &Hash) -> Result<Option<Vec<u8>>, MediaStoreError>;
}

/// Signs Merkle tree heads for the server (OR-8); the key never leaves the implementation.
pub trait ServerSigner {
    fn sign_tree_head(&self, head: &TreeHead) -> Result<Vec<u8>, ServerSignerError>;
}

// The fakes also run their contract tests in a plain `cargo test` (without feature `testkit`).
#[cfg(all(test, not(feature = "testkit")))]
#[path = "testkit.rs"]
#[allow(dead_code)]
mod testkit_for_tests;
