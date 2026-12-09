//! Owner unit: md-x-record-kinds-2
//! Record kinds of md-location (`TagOwner::Location`, offsets 0-4, version 1). Fields follow LOCATION-PRESENCE.md:190
//! (MOV-001: fix, accuracy, isMock, BSSID, time), DEFINITION.md:641 (FIND-006, OA-5 parked fix and photo), :638 and :163
//! (FIND-003, D-46 one find record), :599 (DRIVE-001: trip, time, place, peak, duration), :166 (D-49 WATCH-009 emergency).

use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_list, get_opt, put_list, put_opt};
use md_types::geometry::{Latitude, Longitude};
use md_types::ids::EventId;
use md_types::time::Timestamp;

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

/// One position reading: time, degrees x 10^7, accuracy radius in metres, the mock flag and the provider code
/// (0 gps, 1 network, 2 fused, 3 other).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixData {
    pub at: Timestamp,
    pub lat_e7: i32,
    pub lon_e7: i32,
    pub accuracy_m: u32,
    pub is_mock: bool,
    pub provider: u8,
}

fn put_fix(w: &mut Writer, f: &FixData) -> Result<(), CborError> {
    w.array(6)?.i64(f.at.unix_millis())?.i64(i64::from(f.lat_e7))?.i64(i64::from(f.lon_e7))?;
    w.u64(u64::from(f.accuracy_m))?.bool(f.is_mock)?.u64(u64::from(f.provider))?;
    Ok(())
}

fn get_fix(r: &mut Reader<'_>) -> Result<FixData, CborError> {
    r.array(6)?;
    let at = Timestamp::from_unix_millis(r.i64()?);
    let lat_e7 = i32::try_from(r.i64()?).map_err(|_| CborError::Range("latitude"))?;
    let lon_e7 = i32::try_from(r.i64()?).map_err(|_| CborError::Range("longitude"))?;
    Latitude::from_e7(lat_e7).map_err(|_| BAD("latitude outside the globe"))?;
    Longitude::from_e7(lon_e7).map_err(|_| BAD("longitude outside the globe"))?;
    let accuracy_m = r.u32()?;
    let is_mock = r.bool()?;
    let provider = r.u64()?;
    if provider > 3 {
        return Err(BAD("unknown provider"));
    }
    Ok(FixData { at, lat_e7, lon_e7, accuracy_m, is_mock, provider: provider as u8 })
}

fn event(r: &mut Reader<'_>) -> Result<EventId, CborError> {
    r.u128().map(EventId::from_u128)
}

/// A code below `limit`, or an error naming `what`.
fn code(r: &mut Reader<'_>, limit: u64, what: &'static str) -> Result<u8, CborError> {
    let c = r.u64()?;
    if c < limit { Ok(c as u8) } else { Err(BAD(what)) }
}

/// MOV-001: the fix of a duty tap with the connected BSSID (six bytes) when there is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocationEvent {
    pub fix: FixData,
    pub bssid: Option<[u8; 6]>,
}

record_kind!(LocationEvent, owner: TagOwner::Location, offset: 0, version: 1, requires_place: false,
    encode: |c: &LocationEvent, w: &mut Writer| {
        w.array(2)?;
        put_fix(w, &c.fix)?;
        put_opt(w, c.bssid.as_ref(), |w, b| w.bytes(b).map(drop))
    },
    decode: |r: &mut Reader<'_>| {
        r.array(2)?;
        let fix = get_fix(r)?;
        let bssid = get_opt(r, |r| <[u8; 6]>::try_from(r.bytes()?).map_err(|_| BAD("BSSID is six bytes")))?;
        Ok(LocationEvent { fix, bssid })
    });

/// FIND-006: the best fix of the last stop's first minutes, and the optional content id of the sign photo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParkedFix {
    pub trip: EventId,
    pub fix: FixData,
    pub photo: Option<[u8; 32]>,
}

record_kind!(ParkedFix, owner: TagOwner::Location, offset: 1, version: 1, requires_place: false,
    encode: |c: &ParkedFix, w: &mut Writer| {
        w.array(3)?.u128(c.trip.as_u128())?;
        put_fix(w, &c.fix)?;
        put_opt(w, c.photo.as_ref(), |w, h| w.bytes(h).map(drop))
    },
    decode: |r: &mut Reader<'_>| {
        r.array(3)?;
        let trip = event(r)?;
        let fix = get_fix(r)?;
        let photo = get_opt(r, |r| r.hash())?;
        Ok(ParkedFix { trip, fix, photo })
    });

/// FIND-003, D-46: the fixes of one find session, stored as one record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindRecord {
    pub session: EventId,
    pub fixes: Vec<FixData>,
}

record_kind!(FindRecord, owner: TagOwner::Location, offset: 2, version: 1, requires_place: false,
    encode: |c: &FindRecord, w: &mut Writer| {
        w.array(2)?.u128(c.session.as_u128())?;
        put_list(w, &c.fixes, put_fix)
    },
    decode: |r: &mut Reader<'_>| {
        r.array(2)?;
        Ok(FindRecord { session: event(r)?, fixes: get_list(r, get_fix)? })
    });

/// DRIVE-001: kind 0 harsh acceleration, 1 braking, 2 cornering; the peak in milli-g and the duration in ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HarshDriving {
    pub trip: EventId,
    pub kind: u8,
    pub fix: FixData,
    pub peak_milli_g: u32,
    pub duration_ms: u32,
}

record_kind!(HarshDriving, owner: TagOwner::Location, offset: 3, version: 1, requires_place: false,
    encode: |c: &HarshDriving, w: &mut Writer| {
        w.array(5)?.u128(c.trip.as_u128())?.u64(u64::from(c.kind))?;
        put_fix(w, &c.fix)?;
        w.u64(u64::from(c.peak_milli_g))?.u64(u64::from(c.duration_ms))?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(5)?;
        let trip = event(r)?;
        let kind = code(r, 3, "unknown harsh-driving kind")?;
        let fix = get_fix(r)?;
        Ok(HarshDriving { trip, kind, fix, peak_milli_g: r.u32()?, duration_ms: r.u32()? })
    });

/// WATCH-009: kind 0 accident, 1 breakdown, 2 other, no text, with the latest fix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmergencyEvent {
    pub kind: u8,
    pub fix: FixData,
}

record_kind!(EmergencyEvent, owner: TagOwner::Location, offset: 4, version: 1, requires_place: false,
    encode: |c: &EmergencyEvent, w: &mut Writer| {
        w.array(2)?.u64(u64::from(c.kind))?;
        put_fix(w, &c.fix)
    },
    decode: |r: &mut Reader<'_>| {
        r.array(2)?;
        let kind = code(r, 3, "unknown emergency kind")?;
        Ok(EmergencyEvent { kind, fix: get_fix(r)? })
    });
