//! Owner unit: md-wire-codec
//! Module `codec` of md-wire: hand conversions between DTOs and domain types. Wire input is untrusted:
//! every function bounds size, depth, length and range, and returns a typed `WireError`, never a panic.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md_records::cbor::CborError;
use md_records::chain::Hash;
use md_records::envelope::{Envelope, EnvelopeError, Fix};
use md_records::merkle::TreeHead;
use md_types::geometry::{GeoError, LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, HouseholdId, Seq};
use md_types::money::Money;
use md_types::time::Timestamp;
use serde::de::DeserializeOwned;

use crate::dto::{FixDto, PullResponse, TreeHeadDto, UploadRequest};

/// Largest JSON body accepted.
pub const MAX_BODY_BYTES: usize = 8 * 1024 * 1024;
/// Deepest JSON nesting accepted (the DTOs nest three levels).
pub const MAX_JSON_DEPTH: usize = 32;
/// Largest canonical record, decoded.
pub const MAX_RECORD_BYTES: usize = 64 * 1024;
/// Most records in one upload or pull page.
pub const MAX_BATCH_RECORDS: usize = 1000;
/// Longest signature, decoded (P-256 raw is 64 bytes, DER at most 72).
pub const MAX_SIGNATURE_BYTES: usize = 128;

/// Why a wire value was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WireError {
    #[error("{what} is larger than {max}")]
    TooLarge { what: &'static str, max: usize },
    #[error("JSON nests deeper than {MAX_JSON_DEPTH}")]
    TooDeep,
    #[error("malformed JSON: {0}")]
    BadJson(String),
    #[error("{0} is not lower-case hex of the right length")]
    BadHex(&'static str),
    #[error("{0} is not canonical standard base64")]
    BadBase64(&'static str),
    #[error("money is not an integer count of minor units")]
    MoneyNotInteger,
    #[error("money is outside the 64-bit range")]
    MoneyOutOfRange,
    #[error("{0} is out of range")]
    OutOfRange(&'static str),
    #[error("record sequence or device does not follow the upload header")]
    BadSequence,
    #[error("record is not in canonical form")]
    NonCanonical,
    #[error(transparent)]
    Record(#[from] EnvelopeError),
    #[error(transparent)]
    Cbor(#[from] CborError),
    #[error(transparent)]
    Geo(#[from] GeoError),
}

/// Refuses nesting deeper than `MAX_JSON_DEPTH` before a parser sees it.
fn check_depth(bytes: &[u8]) -> Result<(), WireError> {
    let (mut depth, mut in_str, mut esc) = (0usize, false, false);
    for &b in bytes {
        if in_str {
            match (esc, b) {
                (true, _) => esc = false,
                (false, b'\\') => esc = true,
                (false, b'"') => in_str = false,
                _ => {}
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'[' | b'{' => {
                depth += 1;
                if depth > MAX_JSON_DEPTH {
                    return Err(WireError::TooDeep);
                }
            }
            b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    Ok(())
}

/// Parses a JSON body of any DTO after the size and depth checks.
pub fn parse_json<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, WireError> {
    if bytes.len() > MAX_BODY_BYTES {
        return Err(WireError::TooLarge {
            what: "body",
            max: MAX_BODY_BYTES,
        });
    }
    check_depth(bytes)?;
    serde_json::from_slice(bytes).map_err(|e| WireError::BadJson(e.to_string()))
}

/// A 128-bit id as 32 lower-case hex digits.
pub fn id_to_hex(id: u128) -> String {
    format!("{id:032x}")
}

fn is_lower_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Strict inverse of `id_to_hex`: exactly 32 lower-case hex digits (no sign, no prefix).
pub fn id_from_hex(s: &str) -> Result<u128, WireError> {
    if !is_lower_hex(s, 32) {
        return Err(WireError::BadHex("id"));
    }
    u128::from_str_radix(s, 16).map_err(|_| WireError::BadHex("id"))
}

pub fn device_id_from_hex(s: &str) -> Result<DeviceId, WireError> {
    id_from_hex(s).map(DeviceId::from_u128)
}

pub fn household_id_from_hex(s: &str) -> Result<HouseholdId, WireError> {
    id_from_hex(s).map(HouseholdId::from_u128)
}

/// A 32-byte hash as 64 lower-case hex digits.
pub fn hash_to_hex(h: &Hash) -> String {
    hex::encode(h)
}

pub fn hash_from_hex(s: &str) -> Result<Hash, WireError> {
    if !is_lower_hex(s, 64) {
        return Err(WireError::BadHex("hash"));
    }
    let mut out = [0u8; 32];
    hex::decode_to_slice(s, &mut out).map_err(|_| WireError::BadHex("hash"))?;
    Ok(out)
}

/// Standard padded base64; the length is checked before anything is decoded.
pub fn b64_decode(s: &str, what: &'static str, max_decoded: usize) -> Result<Vec<u8>, WireError> {
    if s.len() > max_decoded.div_ceil(3).saturating_mul(4) {
        return Err(WireError::TooLarge {
            what,
            max: max_decoded,
        });
    }
    let bytes = STANDARD.decode(s).map_err(|_| WireError::BadBase64(what))?;
    if bytes.len() > max_decoded {
        return Err(WireError::TooLarge {
            what,
            max: max_decoded,
        });
    }
    Ok(bytes)
}

pub fn b64_encode(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

/// Money from a JSON value: an integer of minor units that fits `i64`. A float (even `1.0`) is refused.
pub fn money_from_json(v: &serde_json::Value) -> Result<Money, WireError> {
    let n = v.as_number().ok_or(WireError::MoneyNotInteger)?;
    if let Some(minor) = n.as_i64() {
        Ok(Money::from_minor(minor))
    } else if n.is_u64() {
        Err(WireError::MoneyOutOfRange)
    } else {
        Err(WireError::MoneyNotInteger)
    }
}

pub fn money_to_json(m: Money) -> serde_json::Value {
    serde_json::Value::from(m.minor())
}

/// One record: canonical CBOR in base64. Re-encoding must reproduce the bytes, so a non-canonical
/// form is refused and the hash never changes in transit.
pub fn record_from_wire(s: &str) -> Result<Envelope, WireError> {
    let bytes = b64_decode(s, "record", MAX_RECORD_BYTES)?;
    let env = Envelope::decode(&bytes)?;
    if env.encode()? != bytes {
        return Err(WireError::NonCanonical);
    }
    Ok(env)
}

pub fn record_to_wire(env: &Envelope) -> Result<String, WireError> {
    Ok(b64_encode(&env.encode()?))
}

fn records_from_wire(items: &[String]) -> Result<Vec<Envelope>, WireError> {
    if items.len() > MAX_BATCH_RECORDS {
        return Err(WireError::TooLarge {
            what: "record batch",
            max: MAX_BATCH_RECORDS,
        });
    }
    items.iter().map(|s| record_from_wire(s)).collect()
}

/// An upload after validation: records are contiguous from `first_seq` and all of `device`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upload {
    pub device: DeviceId,
    pub first_seq: Seq,
    pub records: Vec<Envelope>,
}

pub fn upload_from_wire(req: &UploadRequest) -> Result<Upload, WireError> {
    let device = device_id_from_hex(&req.device_id)?;
    if req.first_seq == 0 {
        return Err(WireError::OutOfRange("first_seq"));
    }
    let records = records_from_wire(&req.records)?;
    let mut expect = Some(Seq::new(req.first_seq));
    for r in &records {
        match expect {
            Some(s) if r.id.device() == device && r.id.seq() == s => expect = s.next(),
            _ => return Err(WireError::BadSequence),
        }
    }
    Ok(Upload {
        device,
        first_seq: Seq::new(req.first_seq),
        records,
    })
}

pub fn upload_to_wire(up: &Upload) -> Result<UploadRequest, WireError> {
    Ok(UploadRequest {
        device_id: id_to_hex(up.device.as_u128()),
        first_seq: up.first_seq.get(),
        records: up
            .records
            .iter()
            .map(record_to_wire)
            .collect::<Result<_, _>>()?,
        seen_head: None,
    })
}

/// The records of a pull page.
pub fn pull_records(resp: &PullResponse) -> Result<Vec<Envelope>, WireError> {
    records_from_wire(&resp.records)
}

/// A tree head and the server signature over it.
pub fn tree_head_from_wire(dto: &TreeHeadDto) -> Result<(TreeHead, Vec<u8>), WireError> {
    let root = hash_from_hex(&dto.root)?;
    let sig = b64_decode(&dto.signature, "signature", MAX_SIGNATURE_BYTES)?;
    Ok((
        TreeHead {
            size: dto.size,
            root,
        },
        sig,
    ))
}

pub fn tree_head_to_wire(head: &TreeHead, signature: &[u8]) -> TreeHeadDto {
    TreeHeadDto {
        size: head.size,
        root: hash_to_hex(&head.root),
        signature: b64_encode(signature),
    }
}

const MICRO_TO_E7: i32 = 10;

/// A relayed fix: micro-degrees widen to the domain's 1e-7 degrees with range checks.
pub fn fix_from_wire(dto: &FixDto) -> Result<(Fix, Timestamp), WireError> {
    let e7 = |v: i32| {
        v.checked_mul(MICRO_TO_E7)
            .ok_or(WireError::OutOfRange("coordinate"))
    };
    let lat = Latitude::from_e7(e7(dto.lat_microdeg)?)?;
    let lon = Longitude::from_e7(e7(dto.lon_microdeg)?)?;
    let fix = Fix {
        position: LatLon::new(lat, lon),
        accuracy: Metres::new(dto.accuracy_m),
    };
    Ok((fix, Timestamp::from_unix_millis(dto.at_ms)))
}

/// Micro-degrees truncate toward zero; the 1e-7 digit is below the wire's precision.
pub fn fix_to_wire(fix: &Fix, at: Timestamp) -> FixDto {
    FixDto {
        lat_microdeg: fix.position.lat().e7() / MICRO_TO_E7,
        lon_microdeg: fix.position.lon().e7() / MICRO_TO_E7,
        accuracy_m: fix.accuracy.get(),
        at_ms: at.unix_millis(),
    }
}
