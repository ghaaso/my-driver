//! Owner unit: md-location
//! Module `chunks`: sealed chunks, the wire unit. A chunk seals after about 5 minutes or 300 samples and cannot change afterwards.

use crate::clean::Fix;
use crate::compress::{self, CompressError};

/// Samples after which a chunk seals.
pub const CHUNK_MAX_SAMPLES: usize = 300;
/// Monotonic span after which a chunk seals (5 minutes).
pub const CHUNK_MAX_SPAN_MS: u64 = 300_000;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ChunkError {
    #[error("fix at elapsed {got} ms is not after the chunk's last fix at {last} ms")]
    OutOfOrder { got: u64, last: u64 },
    #[error("chunk payload: {0}")]
    Payload(#[from] CompressError),
}

/// An immutable, compressed run of cleaned fixes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealedChunk {
    first_elapsed_ms: u64,
    last_elapsed_ms: u64,
    count: usize,
    payload: Vec<u8>,
}

impl SealedChunk {
    pub fn first_elapsed_ms(&self) -> u64 {
        self.first_elapsed_ms
    }

    pub fn last_elapsed_ms(&self) -> u64 {
        self.last_elapsed_ms
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// The compact bytes, for storage or upload.
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    pub fn fixes(&self) -> Result<Vec<Fix>, ChunkError> {
        Ok(compress::decode(&self.payload)?)
    }
}

/// Collects fixes in monotonic order and seals them.
#[derive(Debug, Default)]
pub struct ChunkBuilder {
    open: Vec<Fix>,
}

impl ChunkBuilder {
    /// Adds a fix. Returns the chunk it sealed, if this fix filled it.
    pub fn push(&mut self, fix: Fix) -> Result<Option<SealedChunk>, ChunkError> {
        if let Some(last) = self.open.last().filter(|l| l.elapsed_ms >= fix.elapsed_ms) {
            return Err(ChunkError::OutOfOrder { got: fix.elapsed_ms, last: last.elapsed_ms });
        }
        let first = self.open.first().map_or(fix.elapsed_ms, |f| f.elapsed_ms);
        self.open.push(fix);
        let full = self.open.len() >= CHUNK_MAX_SAMPLES || fix.elapsed_ms - first >= CHUNK_MAX_SPAN_MS;
        Ok(if full { self.seal() } else { None })
    }

    /// Seals what is open (shift end); `None` when nothing is open.
    pub fn seal(&mut self) -> Option<SealedChunk> {
        let (first, last) = (self.open.first()?, self.open.last()?);
        let chunk = SealedChunk {
            first_elapsed_ms: first.elapsed_ms,
            last_elapsed_ms: last.elapsed_ms,
            count: self.open.len(),
            payload: compress::encode(&self.open),
        };
        self.open.clear();
        Some(chunk)
    }
}
