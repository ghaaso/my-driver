//! Owner unit: md-x-int-archive-client
//! RWD-18 and PRV-027: the phone keeps a record 90 days, then moves it to the household archive; the household's roles read it back.
//!
//! The archive is reached through the server's media route (`POST` and `GET /v1/households/{h}/media`, kind `document`): the
//! server seals the bytes and names them by the SHA-256 of the plain bytes, so the id a phone computes is the id it reads by.
//! A record leaves the phone only after the server named exactly that id back (`MoveReport::moved`); the caller drops those and
//! no others. A failed upload changes nothing on the phone, and the next run offers the record again (the same bytes are the same
//! object, so a repeat is harmless). The server decides who may read: a device of another household is refused there, and this
//! client only ever builds paths of its own household.

use md_core::ports::{NetTransport, SecureKeyStore};
use md_records::chain::{Hash, sha256};
use md_wire::codec;
use md_wire::dto::{MediaResponse, MediaUploadRequest, MediaUploadResponse};

use crate::device::Device;
use crate::error::ClientError;

/// How long a record stays on the phone.
pub const PHONE_DAYS: i64 = 90;
const PHONE_MS: i64 = PHONE_DAYS * 24 * 60 * 60 * 1000;
/// The server's cap for one object (decoded).
pub const MAX_OBJECT_BYTES: usize = 5 * 1024 * 1024;
/// The most uploads one run starts; the rest wait for the next run (a phone never sits in one long loop).
pub const MAX_PER_RUN: usize = 200;
const ARCHIVE_KIND: &str = "document";

/// One record the phone holds: when it was made (unix milliseconds) and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub created_ms: i64,
    pub bytes: Vec<u8>,
}

/// What one run did. `moved` holds the ids (SHA-256 of the bytes) the server confirmed: the caller drops those records. `kept`
/// counts records not moved and not failed (not yet due, or past this run's cap, or not reached because the run stopped).
#[derive(Debug, Default)]
pub struct MoveReport {
    pub moved: Vec<Hash>,
    pub kept: usize,
    pub failed: usize,
    /// Why the run ended early (offline, signed out, a server fault); the next run retries what was not moved.
    pub stopped: Option<ClientError>,
}

/// The two archive calls a phone needs. `Device` implements them; tests may use another link.
pub trait ArchiveLink {
    /// Stores `bytes`; answers the content id the server confirmed.
    fn put(&mut self, bytes: &[u8]) -> Result<Hash, ClientError>;
    /// Reads one object of this device's own household; `None` when the household holds none by that id.
    fn get(&mut self, id: &Hash) -> Result<Option<Vec<u8>>, ClientError>;
}

/// A record is due when it is more than 90 days old (exactly 90 days still stays). A time that overflows is never due.
pub fn is_due(created_ms: i64, now_ms: i64) -> bool {
    created_ms.checked_add(PHONE_MS).is_some_and(|keep_until| now_ms > keep_until)
}

fn media_path<T: NetTransport, K: SecureKeyStore>(device: &Device<T, K>, tail: &str) -> Result<String, ClientError> {
    match (device.household(), device.role()) {
        (Some(h), Some(_)) => Ok(format!("/v1/households/{}/media{tail}", codec::id_to_hex(h.as_u128()))),
        _ => Err(ClientError::Refused("this device is not enrolled".to_owned())),
    }
}

impl<T: NetTransport, K: SecureKeyStore> ArchiveLink for Device<T, K> {
    fn put(&mut self, bytes: &[u8]) -> Result<Hash, ClientError> {
        let path = media_path(self, "")?;
        let request = MediaUploadRequest { kind: ARCHIVE_KIND.to_owned(), bytes: codec::b64_encode(bytes), record_device_id: None, record_seq: None };
        let body = serde_json::to_value(&request).map_err(|e| ClientError::Malformed(format!("archive request: {e}")))?;
        let answer = self.post_json(&path, &body)?;
        let answer: MediaUploadResponse = serde_json::from_value(answer).map_err(|e| ClientError::Malformed(format!("archive answer: {e}")))?;
        codec::hash_from_hex(&answer.content_id).map_err(|e| ClientError::Malformed(format!("archive content id: {e}")))
    }

    fn get(&mut self, id: &Hash) -> Result<Option<Vec<u8>>, ClientError> {
        let path = media_path(self, &format!("/{}", codec::hash_to_hex(id)))?;
        let answer = match self.get_json(&path) {
            Ok(v) => v,
            Err(ClientError::Status(404)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let answer: MediaResponse = serde_json::from_value(answer).map_err(|e| ClientError::Malformed(format!("archive answer: {e}")))?;
        if answer.kind != ARCHIVE_KIND {
            return Err(ClientError::Malformed("the archive object is not a record".to_owned()));
        }
        let bytes = codec::b64_decode(&answer.bytes, "bytes", MAX_OBJECT_BYTES).map_err(|e| ClientError::Malformed(format!("archive bytes: {e}")))?;
        Ok(Some(bytes))
    }
}

/// Offers every due record to the archive. A record is `moved` only when the server answered the id of exactly its bytes. A record
/// the server refuses as such (too large, malformed) counts as failed and the run goes on; any other failure (offline, signed
/// out, a server fault) ends the run, and everything not yet moved stays on the phone for the next run.
pub fn move_old<L: ArchiveLink>(link: &mut L, held: &[Held], now_ms: i64) -> MoveReport {
    let mut report = MoveReport::default();
    let mut tried = 0usize;
    for item in held {
        if tried >= MAX_PER_RUN {
            break;
        }
        if !is_due(item.created_ms, now_ms) {
            continue;
        }
        if item.bytes.is_empty() || item.bytes.len() > MAX_OBJECT_BYTES {
            report.failed += 1;
            continue;
        }
        tried += 1;
        let id = sha256(&item.bytes);
        match link.put(&item.bytes) {
            Ok(confirmed) if confirmed == id => report.moved.push(id),
            Ok(_) => report.failed += 1,
            Err(ClientError::Status(413 | 422)) => report.failed += 1,
            Err(e) => {
                report.failed += 1;
                report.stopped = Some(e);
                break;
            }
        }
    }
    report.kept = held.len().saturating_sub(report.moved.len()).saturating_sub(report.failed);
    report
}

/// Reads one archived record back by its id. The bytes must hash to the id asked for (what `Archive::get` also proves on the
/// server); other bytes are an error, never a silent substitute.
pub fn read_back<L: ArchiveLink>(link: &mut L, id: &Hash) -> Result<Option<Vec<u8>>, ClientError> {
    let Some(bytes) = link.get(id)? else { return Ok(None) };
    if sha256(&bytes) != *id {
        return Err(ClientError::Malformed("the archive answered other bytes than the id names".to_owned()));
    }
    Ok(Some(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY_MS: i64 = 24 * 60 * 60 * 1000;

    #[test]
    fn exactly_ninety_days_stays_and_a_millisecond_more_moves() {
        let now = 1_000 * DAY_MS;
        assert!(!is_due(now - 90 * DAY_MS, now));
        assert!(is_due(now - 90 * DAY_MS - 1, now));
        assert!(!is_due(i64::MAX, i64::MAX), "an overflowing time is never due");
    }
}
