//! Owner unit: md-sync
//! Module `message` of md-sync: upload messages (idempotent by `(device_id, seq)`), the outbox with stable action ids, and photo upload by hash.

use std::collections::BTreeMap;

use md_types::ids::{DeviceId, RecordId, Seq};
use sha2::{Digest, Sha256};

pub const MAX_PAYLOAD_BYTES: usize = 64 * 1024;
const HEADER: usize = 16 + 8 + 4;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MessageError {
    #[error("payload of {0} bytes is over the limit")]
    TooLarge(usize),
    #[error("message is truncated or its length is wrong")]
    Malformed,
    #[error("hash mismatch")]
    HashMismatch,
}

/// One record upload; the `Idempotency-Key` is the record id, so a repeat is a no-op on the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upload {
    pub id: RecordId,
    pub payload: Vec<u8>,
}

impl Upload {
    pub fn encode(&self) -> Result<Vec<u8>, MessageError> {
        let n = u32::try_from(self.payload.len()).map_err(|_| MessageError::TooLarge(usize::MAX))?;
        if self.payload.len() > MAX_PAYLOAD_BYTES {
            return Err(MessageError::TooLarge(self.payload.len()));
        }
        let mut v = Vec::with_capacity(HEADER + self.payload.len());
        v.extend_from_slice(&self.id.device().as_u128().to_be_bytes());
        v.extend_from_slice(&self.id.seq().get().to_be_bytes());
        v.extend_from_slice(&n.to_be_bytes());
        v.extend_from_slice(&self.payload);
        Ok(v)
    }

    pub fn decode(b: &[u8]) -> Result<Upload, MessageError> {
        let (head, payload) = b.split_at_checked(HEADER).ok_or(MessageError::Malformed)?;
        let device = u128::from_be_bytes(head[..16].try_into().map_err(|_| MessageError::Malformed)?);
        let seq = u64::from_be_bytes(head[16..24].try_into().map_err(|_| MessageError::Malformed)?);
        let n = u32::from_be_bytes(head[24..28].try_into().map_err(|_| MessageError::Malformed)?);
        if usize::try_from(n).ok() != Some(payload.len()) {
            return Err(MessageError::Malformed);
        }
        if payload.len() > MAX_PAYLOAD_BYTES {
            return Err(MessageError::TooLarge(payload.len()));
        }
        Ok(Upload { id: RecordId::new(DeviceId::from_u128(device), Seq::new(seq)), payload: payload.to_vec() })
    }
}

/// Pending uploads keyed by a stable action id: a repeated tap replaces, never adds (last write wins).
#[derive(Debug, Default)]
pub struct Outbox<K: Ord>(BTreeMap<K, Upload>);

impl<K: Ord> Outbox<K> {
    pub fn put(&mut self, action: K, up: Upload) {
        self.0.insert(action, up);
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn pending(&self) -> impl Iterator<Item = &Upload> {
        self.0.values()
    }

    /// Drops an entry once the server confirmed exactly that record id.
    pub fn confirm(&mut self, id: RecordId) {
        self.0.retain(|_, u| u.id != id);
    }
}

pub fn photo_hash(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// A photo is stored under its hash; the phone drops it only after the server echoes the same hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhotoUpload {
    pub hash: [u8; 32],
    pub bytes: Vec<u8>,
}

impl PhotoUpload {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { hash: photo_hash(&bytes), bytes }
    }

    pub fn verify_confirmation(&self, confirmed: &[u8; 32]) -> Result<(), MessageError> {
        if &self.hash == confirmed { Ok(()) } else { Err(MessageError::HashMismatch) }
    }
}

/// A photo fetched back must hash to the name it was asked for.
pub fn verify_photo(expected: &[u8; 32], bytes: &[u8]) -> Result<(), MessageError> {
    if &photo_hash(bytes) == expected { Ok(()) } else { Err(MessageError::HashMismatch) }
}
