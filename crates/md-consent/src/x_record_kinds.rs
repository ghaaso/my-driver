//! Owner unit: md-x-record-kinds-2
//! Record kinds of md-consent (`TagOwner::Consent`, offsets 0-2, version 1). `ConsentEntryRecord` follows `ConsentEntry`
//! (log.rs, PRV-005, PRV-029: purpose, decision, time, event number, chain links); `MonitoringContractSigned` follows
//! DEFINITION.md:509 and PRIVACY.md:279 (PRV-006, PRV-024: the written contract carries the monitoring clause);
//! `ConsentWithdrawal` follows DEFINITION.md:509 (a withdrawal is logged, flagged to the employer and takes effect at the
//! next duty end).

use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_opt, put_opt};
use md_types::time::Timestamp;

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

fn purpose(r: &mut Reader<'_>) -> Result<u8, CborError> {
    // `Purpose` in notices.rs, in declaration order: location, motion, camera, face check, notifications, phone, monitoring.
    let p = r.u64()?;
    if p > 6 { Err(BAD("unknown purpose")) } else { Ok(p as u8) }
}

/// Purpose code as in `Purpose` (0 location .. 6 monitoring); decision 0 given, 1 withdrawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConsentEntryRecord {
    pub purpose: u8,
    pub decision: u8,
    pub at: Timestamp,
    pub event_no: u64,
    pub prev: [u8; 32],
    pub hash: [u8; 32],
}

record_kind!(ConsentEntryRecord, owner: TagOwner::Consent, offset: 0, version: 1, requires_place: false,
    encode: |c: &ConsentEntryRecord, w: &mut Writer| {
        w.array(6)?.u64(u64::from(c.purpose))?.u64(u64::from(c.decision))?.i64(c.at.unix_millis())?;
        w.u64(c.event_no)?.bytes(&c.prev)?.bytes(&c.hash)?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(6)?;
        let p = purpose(r)?;
        let decision = r.u64()?;
        if decision > 1 {
            return Err(BAD("unknown decision"));
        }
        Ok(ConsentEntryRecord {
            purpose: p,
            decision: decision as u8,
            at: Timestamp::from_unix_millis(r.i64()?),
            event_no: r.u64()?,
            prev: r.hash()?,
            hash: r.hash()?,
        })
    });

/// The driver signed contract `version` whose text hashes to `text_hash`; it carries the monitoring clause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonitoringContractSigned {
    pub version: u32,
    pub text_hash: [u8; 32],
    pub at: Timestamp,
}

record_kind!(MonitoringContractSigned, owner: TagOwner::Consent, offset: 1, version: 1, requires_place: false,
    encode: |c: &MonitoringContractSigned, w: &mut Writer| {
        w.array(3)?.u64(u64::from(c.version))?.bytes(&c.text_hash)?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(3)?;
        Ok(MonitoringContractSigned {
            version: r.u32()?,
            text_hash: r.hash()?,
            at: Timestamp::from_unix_millis(r.i64()?),
        })
    });

/// A withdrawal for one purpose; `effective_at` is the next duty end when the purpose is monitoring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConsentWithdrawal {
    pub purpose: u8,
    pub at: Timestamp,
    pub effective_at: Option<Timestamp>,
}

record_kind!(ConsentWithdrawal, owner: TagOwner::Consent, offset: 2, version: 1, requires_place: false,
    encode: |c: &ConsentWithdrawal, w: &mut Writer| {
        w.array(3)?.u64(u64::from(c.purpose))?.i64(c.at.unix_millis())?;
        put_opt(w, c.effective_at.as_ref(), |w, t| w.i64(t.unix_millis()).map(drop))
    },
    decode: |r: &mut Reader<'_>| {
        r.array(3)?;
        let p = purpose(r)?;
        let at = Timestamp::from_unix_millis(r.i64()?);
        let effective_at = get_opt(r, |r| r.i64().map(Timestamp::from_unix_millis))?;
        Ok(ConsentWithdrawal { purpose: p, at, effective_at })
    });
