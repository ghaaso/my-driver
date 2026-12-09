//! Owner unit: md-x-int-own-home2
//! What the owner's home and day wiring adds to md-flags: the driving flag rule (DRIVE-004), and two owner record kinds in the
//! Flags block (`TagOwner::Flags`, tags 3 and 4, version 1): the approval of a pay period's hours (WF-14) and the owner's
//! correction of one day (WF-04). A correction is a new event with a reason that names the punches it supersedes; the
//! originals stay. Pure and sans-IO.

use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_list, put_list};
use md_types::ids::{DeviceId, RecordId, Seq};
use md_types::time::Timestamp;

use crate::engine::{FlagKind, IntegrityLevel, Observation};

/// DRIVE-004: the employer's flag margin over the limit when none is set, in km/h.
pub const DEFAULT_FLAG_MARGIN_KMH: u32 = 20;

/// The longest reason a correction carries, in bytes (the same bound as `md_records::log::Correction`).
pub const MAX_REASON_BYTES: usize = 1024;

const DAY_MS: i64 = 86_400_000;

/// The severe level of a harsh event in milli-g, by kind code of `md_location::x_record_kinds::HarshDriving` (0 acceleration,
/// 1 braking, 2 cornering): Geotab's passenger-car defaults of ADR-008, 0.61, 0.43 and 0.47 g.
pub const SEVERE_MILLI_G: [u32; 3] = [610, 430, 470];

/// Whether a harsh event of `kind` with this peak reaches the severe level; an unknown kind code is never severe.
pub fn harsh_is_severe(kind: u8, peak_milli_g: u32) -> bool {
    SEVERE_MILLI_G.get(usize::from(kind)).is_some_and(|level| peak_milli_g >= *level)
}

/// One driving event of a trip, as the phone recorded it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrivingEvent {
    /// A speeding episode: how far over the applicable limit it ran, and whether that limit was inferred (OA-11).
    Speeding { over_limit_kmh: u32, inferred_limit: bool },
    /// A harsh acceleration, braking or cornering event; `severe` is the level P38 sets.
    Harsh { severe: bool },
}

/// A driving event with its time and the records of the trip that show it (the trace and the sensor summary).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TripEvent {
    pub at: Timestamp,
    pub event: DrivingEvent,
    pub trip_records: Vec<RecordId>,
}

/// Whether the event is a flag: a speeding episode strictly more than `margin_kmh` over the limit, or a severe harsh event.
/// Every other driving event is a metric only (DRIVE-004).
pub const fn raises_flag(event: DrivingEvent, margin_kmh: u32) -> bool {
    match event {
        DrivingEvent::Speeding { over_limit_kmh, .. } => over_limit_kmh > margin_kmh,
        DrivingEvent::Harsh { severe } => severe,
    }
}

/// The observations the flag engine turns into driving flags: one per flagging event, citing its trip's records. An event whose
/// trip has no record to cite raises nothing, because a flag always carries evidence (PRV-012).
pub fn driving_observations(events: &[TripEvent], margin_kmh: u32, level: IntegrityLevel) -> Vec<Observation> {
    events
        .iter()
        .filter(|e| raises_flag(e.event, margin_kmh) && !e.trip_records.is_empty())
        .map(|e| Observation::new(FlagKind::Driving, e.at, level, e.trip_records.clone()))
        .collect()
}

/// Why a record of this file could not be made.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum OwnerHomeError {
    #[error("a correction needs a reason of 1 to {MAX_REASON_BYTES} bytes")]
    Reason,
    #[error("the corrected day must end after it starts and last no more than 24 hours")]
    Span,
    #[error("the pay period must end after it starts")]
    Period,
    #[error("a revision is numbered from 1")]
    Revision,
}

/// WF-14: the owner approved the hours of a pay period. Revision 1 is the approval; a later revision replaces it and the
/// earlier ones stay in the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoursApproved {
    period_start: Timestamp,
    period_end: Timestamp,
    revision: u32,
    worked_minutes: u32,
    at: Timestamp,
}

impl HoursApproved {
    pub fn new(period_start: Timestamp, period_end: Timestamp, revision: u32, worked_minutes: u32, at: Timestamp) -> Result<Self, OwnerHomeError> {
        if period_end <= period_start {
            return Err(OwnerHomeError::Period);
        }
        if revision == 0 {
            return Err(OwnerHomeError::Revision);
        }
        Ok(Self { period_start, period_end, revision, worked_minutes, at })
    }

    /// The start of the period (inclusive).
    pub const fn period_start(&self) -> Timestamp {
        self.period_start
    }

    /// The end of the period (exclusive).
    pub const fn period_end(&self) -> Timestamp {
        self.period_end
    }

    pub const fn revision(&self) -> u32 {
        self.revision
    }

    /// The worked minutes of the period as approved.
    pub const fn worked_minutes(&self) -> u32 {
        self.worked_minutes
    }

    pub const fn at(&self) -> Timestamp {
        self.at
    }
}

record_kind!(HoursApproved, owner: TagOwner::Flags, offset: 3, version: 1, requires_place: false,
    encode: |c: &HoursApproved, w: &mut Writer| {
        w.array(5)?
            .i64(c.period_start.unix_millis())?
            .i64(c.period_end.unix_millis())?
            .u64(u64::from(c.revision))?
            .u64(u64::from(c.worked_minutes))?
            .i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(5)?;
        let (start, end) = (Timestamp::from_unix_millis(r.i64()?), Timestamp::from_unix_millis(r.i64()?));
        let (revision, minutes) = (r.u32()?, r.u32()?);
        HoursApproved::new(start, end, revision, minutes, Timestamp::from_unix_millis(r.i64()?)).map_err(|e| invalid(&e))
    });

/// WF-04: the owner's correction of one day. The day's duty is now `start` to `end`; `supersedes` names the driver's punches
/// it replaces (none when the driver wrote none); the reason is required.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayCorrected {
    day_start: Timestamp,
    start: Timestamp,
    end: Timestamp,
    supersedes: Vec<RecordId>,
    reason: String,
    at: Timestamp,
}

impl DayCorrected {
    pub fn new(day_start: Timestamp, start: Timestamp, end: Timestamp, supersedes: Vec<RecordId>, reason: &str, at: Timestamp) -> Result<Self, OwnerHomeError> {
        let reason = reason.trim();
        if reason.is_empty() || reason.len() > MAX_REASON_BYTES {
            return Err(OwnerHomeError::Reason);
        }
        if end <= start || end.unix_millis() - start.unix_millis() > DAY_MS {
            return Err(OwnerHomeError::Span);
        }
        Ok(Self { day_start, start, end, supersedes, reason: reason.to_owned(), at })
    }

    /// The local midnight that starts the corrected day.
    pub const fn day_start(&self) -> Timestamp {
        self.day_start
    }

    pub const fn start(&self) -> Timestamp {
        self.start
    }

    pub const fn end(&self) -> Timestamp {
        self.end
    }

    pub fn supersedes(&self) -> &[RecordId] {
        &self.supersedes
    }

    pub fn reason(&self) -> &str {
        &self.reason
    }

    pub const fn at(&self) -> Timestamp {
        self.at
    }
}

fn invalid(e: &OwnerHomeError) -> CborError {
    match e {
        OwnerHomeError::Reason => CborError::Invalid("a correction needs a reason"),
        OwnerHomeError::Span => CborError::Invalid("the corrected day has a bad span"),
        OwnerHomeError::Period => CborError::Invalid("the pay period has a bad span"),
        OwnerHomeError::Revision => CborError::Invalid("a revision is numbered from 1"),
    }
}

fn put_record_id(w: &mut Writer, id: &RecordId) -> Result<(), CborError> {
    w.u128(id.device().as_u128())?.u64(id.seq().get())?;
    Ok(())
}

fn get_record_id(r: &mut Reader<'_>) -> Result<RecordId, CborError> {
    Ok(RecordId::new(DeviceId::from_u128(r.u128()?), Seq::new(r.u64()?)))
}

record_kind!(DayCorrected, owner: TagOwner::Flags, offset: 4, version: 1, requires_place: false,
    encode: |c: &DayCorrected, w: &mut Writer| {
        w.array(6)?.i64(c.day_start.unix_millis())?.i64(c.start.unix_millis())?.i64(c.end.unix_millis())?;
        put_list(w, &c.supersedes, put_record_id)?;
        w.text(&c.reason)?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(6)?;
        let (day, start, end) = (Timestamp::from_unix_millis(r.i64()?), Timestamp::from_unix_millis(r.i64()?), Timestamp::from_unix_millis(r.i64()?));
        let supersedes = get_list(r, get_record_id)?;
        let reason = r.text()?.to_owned();
        DayCorrected::new(day, start, end, supersedes, &reason, Timestamp::from_unix_millis(r.i64()?)).map_err(|e| invalid(&e))
    });

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(n: i64) -> Timestamp {
        Timestamp::from_unix_millis(n * 60_000)
    }

    #[test]
    fn a_speeding_episode_flags_only_past_the_margin() {
        let at = ts(10);
        let trace = vec![RecordId::new(DeviceId::from_u128(7), Seq::new(3))];
        let over = |kmh| TripEvent { at, event: DrivingEvent::Speeding { over_limit_kmh: kmh, inferred_limit: false }, trip_records: trace.clone() };
        let found = driving_observations(&[over(25), over(15), over(20)], DEFAULT_FLAG_MARGIN_KMH, IntegrityLevel::Software);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, FlagKind::Driving);
        assert_eq!(found[0].evidence, trace);
    }

    #[test]
    fn only_a_severe_harsh_event_flags_and_an_event_without_a_trace_raises_nothing() {
        let at = ts(10);
        let trace = vec![RecordId::new(DeviceId::from_u128(7), Seq::new(3))];
        let harsh = |severe, records: Vec<RecordId>| TripEvent { at, event: DrivingEvent::Harsh { severe }, trip_records: records };
        let found = driving_observations(&[harsh(true, trace.clone()), harsh(false, trace), harsh(true, Vec::new())], 20, IntegrityLevel::None);
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn a_correction_needs_a_reason_and_a_span_and_survives_the_wire() {
        let day = ts(0);
        assert_eq!(DayCorrected::new(day, ts(60), ts(120), Vec::new(), "  ", ts(200)), Err(OwnerHomeError::Reason));
        assert_eq!(DayCorrected::new(day, ts(120), ts(60), Vec::new(), "forgot", ts(200)), Err(OwnerHomeError::Span));
        let ok = DayCorrected::new(day, ts(60), ts(120), vec![RecordId::new(DeviceId::from_u128(9), Seq::new(2))], "forgot to stop", ts(200)).unwrap();
        let mut w = Writer::new();
        <DayCorrected as md_records::kind::RecordKind>::encode(&ok, &mut w).unwrap();
        let bytes = w.finish();
        let mut r = Reader::new(&bytes);
        assert_eq!(<DayCorrected as md_records::kind::RecordKind>::decode(&mut r).unwrap(), ok);
    }

    #[test]
    fn an_approval_is_numbered_from_one_and_survives_the_wire() {
        assert_eq!(HoursApproved::new(ts(5), ts(5), 1, 0, ts(9)), Err(OwnerHomeError::Period));
        assert_eq!(HoursApproved::new(ts(1), ts(5), 0, 0, ts(9)), Err(OwnerHomeError::Revision));
        let ok = HoursApproved::new(ts(1), ts(5), 2, 480, ts(9)).unwrap();
        let mut w = Writer::new();
        <HoursApproved as md_records::kind::RecordKind>::encode(&ok, &mut w).unwrap();
        let bytes = w.finish();
        let mut r = Reader::new(&bytes);
        assert_eq!(<HoursApproved as md_records::kind::RecordKind>::decode(&mut r).unwrap(), ok);
    }
}
