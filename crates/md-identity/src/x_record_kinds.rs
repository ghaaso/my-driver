//! Owner unit: md-x-record-kinds-2
//! Record kinds of md-identity (`TagOwner::Identity`, offsets 0-1, version 1). `TermsAccepted` follows DEFINITION.md:584
//! (PROF-002: the employer accepts a driver's submitted profile; here the signed acceptance of a terms version);
//! `NewDeviceApproval` follows DEFINITION.md:88 and :274 (UR-28, PROF-010: a new driver phone needs the owner's
//! in-person approval and the old key is revoked).

use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_types::time::Timestamp;

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

/// The signer accepted terms `version` whose text hashes to `text_hash`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TermsAccepted {
    pub version: u32,
    pub text_hash: [u8; 32],
    pub at: Timestamp,
}

record_kind!(TermsAccepted, owner: TagOwner::Identity, offset: 0, version: 1, requires_place: false,
    encode: |c: &TermsAccepted, w: &mut Writer| {
        w.array(3)?.u64(u64::from(c.version))?.bytes(&c.text_hash)?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(3)?;
        Ok(TermsAccepted { version: r.u32()?, text_hash: r.hash()?, at: Timestamp::from_unix_millis(r.i64()?) })
    });

/// The owner approved `new_device` in person; `old_device` (when it had one) is revoked by this approval.
/// `new_device_key` (the new phone's P-256 public key, SEC1, at most 65 bytes) is builder-designed: DEFINITION.md names no
/// field for it, and the server needs it to add the device (md-x-server-access).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewDeviceApproval {
    pub new_device: u128,
    pub new_device_key: Vec<u8>,
    pub old_device: Option<u128>,
    pub at: Timestamp,
}

record_kind!(NewDeviceApproval, owner: TagOwner::Identity, offset: 1, version: 1, requires_place: false,
    encode: |c: &NewDeviceApproval, w: &mut Writer| {
        w.array(4)?.u128(c.new_device)?.bytes(&c.new_device_key)?;
        md_records::x_record_kinds::put_opt(w, c.old_device.as_ref(), |w, d| w.u128(*d).map(drop))?;
        w.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(4)?;
        let new_device = r.u128()?;
        let new_device_key = r.bytes()?.to_vec();
        if new_device_key.is_empty() || new_device_key.len() > 65 {
            return Err(BAD("a device key is 1 to 65 bytes"));
        }
        let old_device = md_records::x_record_kinds::get_opt(r, |r| r.u128())?;
        if old_device == Some(new_device) {
            return Err(BAD("a device cannot replace itself"));
        }
        Ok(NewDeviceApproval { new_device, new_device_key, old_device, at: Timestamp::from_unix_millis(r.i64()?) })
    });
