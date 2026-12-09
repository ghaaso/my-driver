//! Owner unit: md-x-int-host
//! What the simulated owner and drivers share: the error type, small helpers, and the readers of the server's own answers (media,
//! pay book, workflow) that the checks compare with what the devices wrote.

use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md_client::{ClientError, Device};
use md_core::ports::{NetTransport, SecureKeyStore};
use md_ledger::x_record_kinds_2::PayBookTransaction;
use md_owner::cycle::CycleError;
use md_records::chain::sha256;
use md_records::envelope::Envelope;
use md_records::kind::RecordKind;
use md_types::ids::{EventId, HouseholdId};
use md_wire::codec;
use serde_json::{Value, json};

/// Why a simulated device could not do what it was asked. Binaries map `Usage` to exit status 2 and everything else to 1.
#[derive(Debug, thiserror::Error)]
pub enum SimError {
    #[error("usage: {0}")]
    Usage(String),
    #[error("the client: {0}")]
    Client(ClientError),
    #[error("the owner cycle: {0}")]
    Cycle(CycleError),
    #[error("refused: {0}")]
    Refused(String),
    #[error("scenario: {0}")]
    Scenario(String),
    #[error("write {writer}: {why}")]
    Write { writer: String, why: String },
    #[error("files: {0}")]
    Io(String),
}

impl SimError {
    /// The process exit status for this error (K4): 2 for a usage error, 1 for a refusal or a failure.
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Usage(_) => 2,
            _ => 1,
        }
    }

    pub fn client(e: ClientError) -> Self {
        Self::Client(e)
    }

    pub fn cycle(e: CycleError) -> Self {
        Self::Cycle(e)
    }

    /// True when the failure is the network (the server is away or answered 5xx): the caller may try again later.
    pub fn is_unavailable(&self) -> bool {
        matches!(self, Self::Client(ClientError::Transport(_)) | Self::Client(ClientError::Status(500..=599)))
            || matches!(self, Self::Cycle(CycleError::Device(why)) if why.contains("transport") || why.contains("status 5"))
    }
}

/// Unix milliseconds now.
pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).ok().and_then(|d| i64::try_from(d.as_millis()).ok()).unwrap_or(0)
}

pub fn hex_of(id: u128) -> String {
    codec::id_to_hex(id)
}

/// A stable id for a name used in a scenario (`"checklist"`, `"trip-1"`): the first 16 bytes of the name's SHA-256.
pub fn id_of_name(name: &str) -> EventId {
    let digest = sha256(name.as_bytes());
    let mut id = [0u8; 16];
    for (slot, byte) in id.iter_mut().zip(digest.iter()) {
        *slot = *byte;
    }
    EventId::from_u128(u128::from_be_bytes(id))
}

pub fn household_path(household: HouseholdId, tail: &str) -> String {
    format!("/v1/households/{}/{tail}", hex_of(household.as_u128()))
}

/// `POST .../media`: stores `bytes` as a media object of `kind` (`selfie`, `document`, `fuel_photo`, `face_check_photo`); returns the
/// content id the server names it by.
pub fn media_put<T: NetTransport, K: SecureKeyStore>(device: &mut Device<T, K>, kind: &str, bytes: &[u8]) -> Result<String, SimError> {
    let household = device.household().ok_or_else(|| SimError::Refused("this device is not enrolled".to_owned()))?;
    let answer = device
        .post_json(&household_path(household, "media"), &json!({ "kind": kind, "bytes": STANDARD.encode(bytes) }))
        .map_err(SimError::client)?;
    answer.get("content_id").and_then(Value::as_str).map(str::to_owned).ok_or_else(|| SimError::Refused("the media answer has no content_id".to_owned()))
}

/// `GET .../media/{id}`: the kind and the bytes of a media object.
pub fn media_get<T: NetTransport, K: SecureKeyStore>(device: &mut Device<T, K>, content_id: &str) -> Result<(String, Vec<u8>), SimError> {
    let household = device.household().ok_or_else(|| SimError::Refused("this device is not enrolled".to_owned()))?;
    let answer = device.get_json(&household_path(household, &format!("media/{content_id}"))).map_err(SimError::client)?;
    let kind = answer.get("kind").and_then(Value::as_str).ok_or_else(|| SimError::Refused("the media answer has no kind".to_owned()))?.to_owned();
    let text = answer.get("bytes").and_then(Value::as_str).ok_or_else(|| SimError::Refused("the media answer has no bytes".to_owned()))?;
    let bytes = STANDARD.decode(text).map_err(|e| SimError::Refused(format!("the media bytes are not base64: {e}")))?;
    Ok((kind, bytes))
}

/// The records a server answer lists under `"records"` (base64 envelopes), decoded.
pub fn envelopes_of(answer: &Value) -> Result<Vec<Envelope>, SimError> {
    let list = answer.get("records").and_then(Value::as_array).ok_or_else(|| SimError::Refused("the answer has no records list".to_owned()))?;
    list.iter()
        .map(|item| {
            let text = item.as_str().ok_or_else(|| SimError::Refused("a record in the answer is not text".to_owned()))?;
            codec::record_from_wire(text).map_err(|e| SimError::Refused(format!("a record in the answer does not decode: {e}")))
        })
        .collect()
}

/// One pay-book transaction: its id and its `(account, side, minor)` entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayRow {
    pub id: EventId,
    pub entries: Vec<(u8, u8, i64)>,
}

impl PayRow {
    /// Debits minus credits (side 0 is a debit, 1 a credit): zero for a balanced transaction.
    pub fn imbalance(&self) -> i64 {
        self.entries.iter().fold(0i64, |sum, (_, side, minor)| if *side == 0 { sum.saturating_add(*minor) } else { sum.saturating_sub(*minor) })
    }
}

/// The pay-book transactions among `envs`, in the order given.
pub fn pay_rows(envs: &[Envelope]) -> Vec<PayRow> {
    envs.iter()
        .filter(|e| e.tag == PayBookTransaction::TAG)
        .filter_map(|e| e.payload_as::<PayBookTransaction>().ok())
        .map(|t| PayRow { id: t.id, entries: t.entries.iter().map(|(account, side, money)| (*account, *side, money.minor())).collect() })
        .collect()
}

/// Every run of 32 hex digits in `text` (ids on the wire), lower-cased.
pub fn hex32_runs(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0usize;
    while start < bytes.len() {
        if bytes.get(start).is_some_and(u8::is_ascii_hexdigit) {
            let mut end = start;
            while bytes.get(end).is_some_and(u8::is_ascii_hexdigit) {
                end += 1;
            }
            if end - start == 32 {
                out.push(text.get(start..end).unwrap_or_default().to_ascii_lowercase());
            }
            start = end;
        } else {
            start += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex32_runs_finds_exactly_32_digit_runs() {
        let a = "0123456789abcdef0123456789abcdef";
        let text = format!("x{a}y {a}0 \"{}\" {}", a.to_ascii_uppercase(), "ab".repeat(8));
        // The 33-digit run and the 16-digit run are not ids.
        assert_eq!(hex32_runs(&text), vec![a.to_owned(), a.to_owned()]);
    }

    #[test]
    fn names_give_stable_distinct_ids() {
        assert_eq!(id_of_name("checklist"), id_of_name("checklist"));
        assert_ne!(id_of_name("checklist"), id_of_name("trip-1"));
    }

    #[test]
    fn unavailable_is_the_network_only() {
        assert!(SimError::Client(ClientError::Status(503)).is_unavailable());
        assert!(!SimError::Client(ClientError::Status(403)).is_unavailable());
        assert!(!SimError::Usage("x".to_owned()).is_unavailable());
    }
}
