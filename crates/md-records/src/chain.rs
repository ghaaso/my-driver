//! Owner unit: md-c-records
//! The per-device chain: each record holds the SHA-256 of the previous record's full canonical
//! encoding (signature included); the first record of a device holds the genesis value, 64 zero hex digits.

use md_types::ids::{DeviceId, Seq};
use sha2::{Digest, Sha256};

use crate::envelope::Envelope;

pub type Hash = [u8; 32];

/// The `prev_hash` of a device's first record.
pub const GENESIS: Hash = [0; 32];

pub fn sha256(data: &[u8]) -> Hash {
    Sha256::digest(data).into()
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ChainError {
    #[error("record {index} belongs to another device")]
    WrongDevice { index: usize },
    #[error("record {index} has seq {found}, expected {expected}")]
    SeqGap {
        index: usize,
        expected: u64,
        found: u64,
    },
    #[error("record {index} does not hold the previous record's hash")]
    BrokenLink { index: usize },
    #[error("the record could not be encoded: {0}")]
    Encode(#[from] crate::cbor::CborError),
}

/// Checks `records` are one device's gapless run starting at `first_seq`, each holding the hash of
/// its predecessor; the first holds `prev` (`GENESIS` for a device's first record).
pub fn verify_run(
    device: DeviceId,
    first_seq: Seq,
    prev: Hash,
    records: &[Envelope],
) -> Result<(), ChainError> {
    let (mut want_seq, mut want_prev) = (Some(first_seq), prev);
    for (index, rec) in records.iter().enumerate() {
        if rec.id.device() != device {
            return Err(ChainError::WrongDevice { index });
        }
        let expected = want_seq.map_or(u64::MAX, Seq::get);
        if want_seq != Some(rec.id.seq()) {
            return Err(ChainError::SeqGap {
                index,
                expected,
                found: rec.id.seq().get(),
            });
        }
        if rec.prev_hash != want_prev {
            return Err(ChainError::BrokenLink { index });
        }
        want_prev = rec.hash()?;
        want_seq = rec.id.seq().next();
    }
    Ok(())
}

/// `verify_run` from a device's very first record.
pub fn verify_from_genesis(device: DeviceId, records: &[Envelope]) -> Result<(), ChainError> {
    verify_run(device, Seq::FIRST, GENESIS, records)
}
