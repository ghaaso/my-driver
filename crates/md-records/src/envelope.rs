//! Owner unit: md-c-records
//! The one record envelope (ARCHITECTURE section 6): identity, chain link, versions, authorship,
//! the four time fields (INT-08), the place fix (WF-03), the latest tree head seen, the canonical
//! CBOR payload with its hash, and the device's P-256 signature over everything else.

use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};

use crate::cbor::{CborError, Reader, Writer};
use crate::chain::{Hash, sha256};
use crate::kind::RecordKind;
use crate::merkle::TreeHead;
use crate::tags::Tag;

/// Domain prefix of the signed bytes, so a record signature is never valid for another purpose.
const SIGN_DOMAIN: &[u8] = b"md-record-v1";

/// The person who authored the record (distinct from the device that carries it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AuthorId(pub u128);

/// Which of the device's keys signed the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyId(pub u32);

/// INT-08: the four time fields every record carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeFields {
    /// Monotonic milliseconds since boot (Android `elapsedRealtime`).
    pub elapsed_realtime_ms: u64,
    pub boot_id: u128,
    /// Wall time as data: a claim, not proof.
    pub wall: Timestamp,
    /// GNSS time when the chipset supplies it.
    pub gnss: Option<Timestamp>,
    /// The time anchor this record was last tied to.
    pub last_anchor: Option<EventId>,
}

/// WF-03: a location fix with its accuracy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fix {
    pub position: LatLon,
    pub accuracy: Metres,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EnvelopeError {
    #[error(transparent)]
    Cbor(#[from] CborError),
    #[error("record kind requires a location fix and none was given")]
    PlaceRequired,
    #[error("unknown record tag {0}")]
    UnknownTag(u16),
    #[error("record tag {found} where kind tag {expected} was required")]
    WrongKind { expected: u16, found: u16 },
    #[error("payload hash does not match the payload")]
    PayloadHash,
    #[error("signature is malformed or does not verify")]
    Signature,
    #[error("a coordinate is out of range")]
    Geo,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    pub id: RecordId,
    pub lamport: u64,
    pub prev_hash: Hash,
    pub schema_version: u16,
    pub tag: Tag,
    pub household: HouseholdId,
    pub author: AuthorId,
    pub key: KeyId,
    /// Version of the rule set or template the event was made under (WF-03).
    pub rule_version: u32,
    pub times: TimeFields,
    pub place: Option<Fix>,
    /// The latest Merkle tree head the author has seen.
    pub tree_head_seen: Option<TreeHead>,
    /// Canonical CBOR of the kind's payload.
    pub payload: Vec<u8>,
    /// P-256 ECDSA signature (64 bytes) over `signing_bytes`; empty until signed.
    pub signature: Vec<u8>,
}

impl Envelope {
    /// Builds an unsigned envelope around `kind`, refusing a place-requiring kind with no fix (WF-03).
    #[allow(clippy::too_many_arguments)]
    pub fn new<K: RecordKind>(
        id: RecordId,
        lamport: u64,
        prev_hash: Hash,
        household: HouseholdId,
        author: AuthorId,
        key: KeyId,
        rule_version: u32,
        times: TimeFields,
        place: Option<Fix>,
        tree_head_seen: Option<TreeHead>,
        kind: &K,
    ) -> Result<Self, EnvelopeError> {
        if K::REQUIRES_PLACE && place.is_none() {
            return Err(EnvelopeError::PlaceRequired);
        }
        let mut w = Writer::new();
        kind.encode(&mut w)?;
        Ok(Self {
            id,
            lamport,
            prev_hash,
            schema_version: K::SCHEMA_VERSION,
            tag: K::TAG,
            household,
            author,
            key,
            rule_version,
            times,
            place,
            tree_head_seen,
            payload: w.finish(),
            signature: Vec::new(),
        })
    }

    /// Decodes the payload as kind `K`, checking the tag and that every byte is used.
    pub fn payload_as<K: RecordKind>(&self) -> Result<K, EnvelopeError> {
        if self.tag != K::TAG {
            return Err(EnvelopeError::WrongKind {
                expected: K::TAG.get(),
                found: self.tag.get(),
            });
        }
        let mut r = Reader::new(&self.payload);
        let kind = K::decode(&mut r)?;
        r.finish()?;
        Ok(kind)
    }

    fn body(&self) -> Result<Vec<u8>, CborError> {
        let mut w = Writer::new();
        w.array(18)?
            .u128(self.id.device().as_u128())?
            .u64(self.id.seq().get())?
            .u64(self.lamport)?
            .bytes(&self.prev_hash)?
            .u64(self.schema_version.into())?
            .u64(self.tag.get().into())?
            .u128(self.household.as_u128())?
            .u128(self.author.0)?
            .u64(self.key.0.into())?
            .u64(self.rule_version.into())?
            .u64(self.times.elapsed_realtime_ms)?
            .u128(self.times.boot_id)?
            .i64(self.times.wall.unix_millis())?;
        opt(&mut w, self.times.gnss, |w, t| {
            w.i64(t.unix_millis()).map(drop)
        })?;
        opt(&mut w, self.times.last_anchor, |w, a| {
            w.u128(a.as_u128()).map(drop)
        })?;
        opt(&mut w, self.place, |w, f| {
            w.array(3)?
                .i64(f.position.lat().e7().into())?
                .i64(f.position.lon().e7().into())?
                .u64(f.accuracy.get().into())
                .map(drop)
        })?;
        opt(&mut w, self.tree_head_seen, |w, h| {
            w.array(2)?.u64(h.size)?.bytes(&h.root).map(drop)
        })?;
        w.bytes(&sha256(&self.payload))?.bytes(&self.payload)?;
        Ok(w.finish())
    }

    /// What the device signs: a domain prefix and the body, which includes the previous hash.
    pub fn signing_bytes(&self) -> Result<Vec<u8>, CborError> {
        let mut out = SIGN_DOMAIN.to_vec();
        out.extend(self.body()?);
        Ok(out)
    }

    /// The full canonical encoding: `[body, signature]`.
    pub fn encode(&self) -> Result<Vec<u8>, CborError> {
        let mut w = Writer::new();
        w.array(2)?.bytes(&self.body()?)?.bytes(&self.signature)?;
        Ok(w.finish())
    }

    /// The record hash the next record of the chain holds as `prev_hash`.
    pub fn hash(&self) -> Result<Hash, CborError> {
        Ok(sha256(&self.encode()?))
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, EnvelopeError> {
        let mut outer = Reader::new(bytes);
        outer.array(2)?;
        let body = outer.bytes()?;
        let signature = outer.bytes()?.to_vec();
        outer.finish()?;

        let mut r = Reader::new(body);
        r.array(18)?;
        let device = DeviceId::from_u128(r.u128()?);
        let seq = Seq::new(r.u64()?);
        let lamport = r.u64()?;
        let prev_hash = r.hash()?;
        let schema_version = r.u16()?;
        let wire_tag = r.u16()?;
        let tag = Tag::from_wire(wire_tag).ok_or(EnvelopeError::UnknownTag(wire_tag))?;
        let household = HouseholdId::from_u128(r.u128()?);
        let author = AuthorId(r.u128()?);
        let key = KeyId(r.u32()?);
        let rule_version = r.u32()?;
        let elapsed_realtime_ms = r.u64()?;
        let boot_id = r.u128()?;
        let wall = Timestamp::from_unix_millis(r.i64()?);
        let gnss = if r.optional()? {
            Some(Timestamp::from_unix_millis(r.i64()?))
        } else {
            None
        };
        let last_anchor = if r.optional()? {
            Some(EventId::from_u128(r.u128()?))
        } else {
            None
        };
        let place = if r.optional()? {
            r.array(3)?;
            let lat = Latitude::from_e7(r.i32()?).map_err(|_| EnvelopeError::Geo)?;
            let lon = Longitude::from_e7(r.i32()?).map_err(|_| EnvelopeError::Geo)?;
            Some(Fix {
                position: LatLon::new(lat, lon),
                accuracy: Metres::new(r.u32()?),
            })
        } else {
            None
        };
        let tree_head_seen = if r.optional()? {
            r.array(2)?;
            Some(TreeHead {
                size: r.u64()?,
                root: r.hash()?,
            })
        } else {
            None
        };
        let payload_hash = r.hash()?;
        let payload = r.bytes()?.to_vec();
        r.finish()?;
        if sha256(&payload) != payload_hash {
            return Err(EnvelopeError::PayloadHash);
        }
        Ok(Self {
            id: RecordId::new(device, seq),
            lamport,
            prev_hash,
            schema_version,
            tag,
            household,
            author,
            key,
            rule_version,
            times: TimeFields {
                elapsed_realtime_ms,
                boot_id,
                wall,
                gnss,
                last_anchor,
            },
            place,
            tree_head_seen,
            payload,
            signature,
        })
    }

    /// Checks the signature over `signing_bytes` against the device's public key.
    pub fn verify(&self, key: &VerifyingKey) -> Result<(), EnvelopeError> {
        let sig = Signature::from_slice(&self.signature).map_err(|_| EnvelopeError::Signature)?;
        key.verify(&self.signing_bytes()?, &sig)
            .map_err(|_| EnvelopeError::Signature)
    }
}

/// Writes `None` as an empty array and `Some(x)` as a one-item array.
fn opt<T>(
    w: &mut Writer,
    value: Option<T>,
    f: impl FnOnce(&mut Writer, T) -> Result<(), CborError>,
) -> Result<(), CborError> {
    match value {
        None => w.array(0).map(drop),
        Some(x) => {
            w.array(1)?;
            f(w, x)
        }
    }
}
