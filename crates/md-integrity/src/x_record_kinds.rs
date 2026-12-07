//! Owner unit: md-x-record-kinds-2
//! Record kinds of md-integrity (`TagOwner::Integrity`, offsets 0-2, version 1). Fields follow DEFINITION.md:279
//! (INT-10: reboot and GNSS clock discontinuity as a time-gap event, unanchored time marked device-claimed),
//! INTEGRITY.md:196 (INT-16: new chain linked to the old chain's last witnessed head) and INTEGRITY.md:195 plus
//! FACE-CHECKS.md:238 (INT-15, FACE-13: root, hook, emulator, virtual camera as soft signals only).

use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_types::time::Timestamp;

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

/// Kind 0 reboot, 1 GNSS clock discontinuity; `gap_ms` is the span with no trusted time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeGap {
    pub at: Timestamp,
    pub kind: u8,
    pub gap_ms: u64,
    pub device_claimed: bool,
}

record_kind!(TimeGap, owner: TagOwner::Integrity, offset: 0, version: 1, requires_place: false,
    encode: |c: &TimeGap, w: &mut Writer| {
        w.array(4)?.i64(c.at.unix_millis())?.u64(u64::from(c.kind))?.u64(c.gap_ms)?.bool(c.device_claimed)?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(4)?;
        let at = Timestamp::from_unix_millis(r.i64()?);
        let kind = r.u64()?;
        if kind > 1 {
            return Err(BAD("unknown time-gap kind"));
        }
        Ok(TimeGap { at, kind: kind as u8, gap_ms: r.u64()?, device_claimed: r.bool()? })
    });

/// INT-16: the new device's chain starts at `old_head`, the last witnessed head of the old chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewDeviceChain {
    pub at: Timestamp,
    pub old_device: u128,
    pub new_device: u128,
    pub old_head: [u8; 32],
}

record_kind!(NewDeviceChain, owner: TagOwner::Integrity, offset: 1, version: 1, requires_place: false,
    encode: |c: &NewDeviceChain, w: &mut Writer| {
        w.array(4)?.i64(c.at.unix_millis())?.u128(c.old_device)?.u128(c.new_device)?.bytes(&c.old_head)?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(4)?;
        Ok(NewDeviceChain {
            at: Timestamp::from_unix_millis(r.i64()?),
            old_device: r.u128()?,
            new_device: r.u128()?,
            old_head: r.hash()?,
        })
    });

/// Kind 0 root, 1 hook, 2 emulator, 3 virtual camera; layer 0 Java, 1 native, 2 Rust. Always soft (INT-15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceIntegritySignal {
    pub at: Timestamp,
    pub kind: u8,
    pub layer: u8,
}

record_kind!(DeviceIntegritySignal, owner: TagOwner::Integrity, offset: 2, version: 1, requires_place: false,
    encode: |c: &DeviceIntegritySignal, w: &mut Writer| {
        w.array(3)?.i64(c.at.unix_millis())?.u64(u64::from(c.kind))?.u64(u64::from(c.layer))?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(3)?;
        let at = Timestamp::from_unix_millis(r.i64()?);
        let (kind, layer) = (r.u64()?, r.u64()?);
        if kind > 3 || layer > 2 {
            return Err(BAD("unknown integrity signal"));
        }
        Ok(DeviceIntegritySignal { at, kind: kind as u8, layer: layer as u8 })
    });
