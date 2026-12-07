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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewDeviceApproval {
    pub new_device: u128,
    pub old_device: Option<u128>,
    pub at: Timestamp,
}

record_kind!(NewDeviceApproval, owner: TagOwner::Identity, offset: 1, version: 1, requires_place: false,
    encode: |c: &NewDeviceApproval, w: &mut Writer| {
        w.array(3)?.u128(c.new_device)?;
        md_records::x_record_kinds::put_opt(w, c.old_device.as_ref(), |w, d| w.u128(*d).map(drop))?;
        w.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(3)?;
        let new_device = r.u128()?;
        let old_device = md_records::x_record_kinds::get_opt(r, |r| r.u128())?;
        if old_device == Some(new_device) {
            return Err(BAD("a device cannot replace itself"));
        }
        Ok(NewDeviceApproval { new_device, old_device, at: Timestamp::from_unix_millis(r.i64()?) })
    });
