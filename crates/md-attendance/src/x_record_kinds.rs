//! Owner unit: md-x-record-kinds
//! Record kinds of md-attendance (`TagOwner::Attendance`, tags 0 to 2), version 1: duty started, duty ended and the
//! owner's published shift plan. Positional canonical CBOR arrays; a change is a new version and an upcaster.

use jiff::civil::{Date, Weekday};
use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_list, get_opt, put_list, put_opt};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::time::{Minutes, Timestamp};

use crate::duty::{DutyKind, DutyRecord, DutyStarted};
use crate::geofence::{ArrivalWarning, Bssid, Fix};
use crate::rules::{
    HoursPreset, MinuteOfDay, PUNJAB_DOMESTIC, RuleSet, Segment, WaitingPolicy, WeekMask, ZoneId,
};

/// A duty stop, stored when the driver taps off duty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DutyEnded {
    pub record: DutyRecord,
}

/// The owner's shift plan as published to the driver: one version of the duty rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShiftPlanPublished(pub RuleSet);

const BAD_FIX: CborError = CborError::Invalid("fix is not valid");

fn put_fix(w: &mut Writer, f: &Fix) -> Result<(), CborError> {
    w.array(6)?
        .i64(f.at.unix_millis())?
        .i64(i64::from(f.pos.lat().e7()))?
        .i64(i64::from(f.pos.lon().e7()))?;
    put_opt(w, f.accuracy.as_ref(), |w, m| w.u64(u64::from(m.get())).map(drop))?;
    w.bool(f.is_mock)?;
    put_opt(w, f.bssid.as_ref(), |w, b| w.text(b.as_str()).map(drop))
}

fn get_fix(r: &mut Reader<'_>) -> Result<Fix, CborError> {
    r.array(6)?;
    let at = Timestamp::from_unix_millis(r.i64()?);
    let lat = Latitude::from_e7(r.i32()?).map_err(|_| BAD_FIX)?;
    let lon = Longitude::from_e7(r.i32()?).map_err(|_| BAD_FIX)?;
    let accuracy = get_opt(r, |r| r.u32().map(Metres::new))?;
    let is_mock = r.bool()?;
    let bssid = get_opt(r, |r| {
        let text = r.text()?;
        // Only the stored lower-case form is canonical.
        Bssid::parse(text).ok().filter(|b| b.as_str() == text).ok_or(BAD_FIX)
    })?;
    Ok(Fix { at, pos: LatLon::new(lat, lon), accuracy, is_mock, bssid })
}

fn put_duty(w: &mut Writer, d: &DutyRecord) -> Result<(), CborError> {
    let kind = match d.kind {
        DutyKind::Start => 0,
        DutyKind::Stop => 1,
    };
    w.array(3)?.u64(kind)?.i64(d.at.unix_millis())?;
    put_fix(w, &d.fix)
}

fn get_duty(r: &mut Reader<'_>, want: DutyKind) -> Result<DutyRecord, CborError> {
    r.array(3)?;
    let kind = match r.u64()? {
        0 => DutyKind::Start,
        1 => DutyKind::Stop,
        _ => return Err(CborError::Invalid("unknown duty kind")),
    };
    if kind != want {
        return Err(CborError::Invalid("duty record is of the other kind"));
    }
    let at = Timestamp::from_unix_millis(r.i64()?);
    Ok(DutyRecord { kind, at, fix: get_fix(r)? })
}

fn put_started(s: &DutyStarted, w: &mut Writer) -> Result<(), CborError> {
    w.array(2)?;
    put_duty(w, &s.record)?;
    put_opt(w, s.warning.as_ref(), |w, a| {
        w.array(2)?.u64(u64::from(a.distance.get()))?.u64(u64::from(a.radius.get())).map(drop)
    })
}

fn get_started(r: &mut Reader<'_>) -> Result<DutyStarted, CborError> {
    r.array(2)?;
    let record = get_duty(r, DutyKind::Start)?;
    let warning = get_opt(r, |r| {
        r.array(2)?;
        Ok(ArrivalWarning { distance: Metres::new(r.u32()?), radius: Metres::new(r.u32()?) })
    })?;
    Ok(DutyStarted { record, warning })
}

fn put_ended(e: &DutyEnded, w: &mut Writer) -> Result<(), CborError> {
    w.array(1)?;
    put_duty(w, &e.record)
}

fn get_ended(r: &mut Reader<'_>) -> Result<DutyEnded, CborError> {
    r.array(1)?;
    Ok(DutyEnded { record: get_duty(r, DutyKind::Stop)? })
}

const BAD_PLAN: CborError = CborError::Invalid("shift plan is not valid");

fn put_preset(w: &mut Writer, p: &HoursPreset) -> Result<(), CborError> {
    w.array(6)?
        .text(p.id)?
        .u64(u64::from(p.daily_threshold.get()))?
        .u64(u64::from(p.weekly_threshold.get()))?
        .u64(u64::from(p.weekly_cap.get()))?
        .bool(p.weekly_rest_day)?;
    put_opt(w, p.min_daily_rest.as_ref(), |w, m| w.u64(u64::from(m.get())).map(drop))
}

/// Only presets the code knows can be named: a preset is data in code, not in the record.
fn get_preset(r: &mut Reader<'_>) -> Result<HoursPreset, CborError> {
    r.array(6)?;
    let id = r.text()?;
    let daily = Minutes::new(r.u32()?);
    let weekly = Minutes::new(r.u32()?);
    let cap = Minutes::new(r.u32()?);
    let rest = r.bool()?;
    let min_rest = get_opt(r, |r| r.u32().map(Minutes::new))?;
    let known = PUNJAB_DOMESTIC;
    let same = id == known.id
        && daily == known.daily_threshold
        && weekly == known.weekly_threshold
        && cap == known.weekly_cap
        && rest == known.weekly_rest_day
        && min_rest == known.min_daily_rest;
    if same { Ok(known) } else { Err(CborError::Invalid("unknown hours preset")) }
}

fn put_plan(p: &ShiftPlanPublished, w: &mut Writer) -> Result<(), CborError> {
    let r = &p.0;
    let d = r.valid_from();
    w.array(8)?.array(3)?.i64(i64::from(d.year()))?.u64(d.month() as u64)?.u64(d.day() as u64)?;
    let mask = (0..7u8).fold(0u64, |acc, i| match Weekday::from_monday_zero_offset(i as i8) {
        Ok(day) if r.mask().works_on(day) => acc | 1 << i,
        _ => acc,
    });
    w.u64(mask)?;
    put_list(w, r.segments(), |w, s| {
        w.array(2)?.u64(u64::from(s.start().get()))?.u64(u64::from(s.end().get())).map(drop)
    })?;
    w.u64(u64::from(r.grace().get()))?.text(r.zone().as_str())?.u64(r.week_start().to_monday_zero_offset() as u64)?;
    w.u64(match r.waiting() {
        WaitingPolicy::Counted => 0,
        WaitingPolicy::NotCounted => 1,
    })?;
    put_preset(w, r.preset())
}

fn get_plan(r: &mut Reader<'_>) -> Result<ShiftPlanPublished, CborError> {
    r.array(8)?;
    r.array(3)?;
    let year = i16::try_from(r.i64()?).map_err(|_| BAD_PLAN)?;
    let month = i8::try_from(r.u64()?).map_err(|_| BAD_PLAN)?;
    let day = i8::try_from(r.u64()?).map_err(|_| BAD_PLAN)?;
    let valid_from = Date::new(year, month, day).map_err(|_| BAD_PLAN)?;
    let bits = r.u64()?;
    if bits >= 1 << 7 {
        return Err(BAD_PLAN);
    }
    let days: Vec<Weekday> =
        (0..7u8).filter(|i| bits & (1 << i) != 0).filter_map(|i| Weekday::from_monday_zero_offset(i as i8).ok()).collect();
    let mask = WeekMask::from_days(&days).map_err(|_| BAD_PLAN)?;
    let segments = get_list(r, |r| {
        r.array(2)?;
        let start = MinuteOfDay::new(r.u16()?).map_err(|_| BAD_PLAN)?;
        let end = MinuteOfDay::new(r.u16()?).map_err(|_| BAD_PLAN)?;
        Segment::new(start, end).map_err(|_| BAD_PLAN)
    })?;
    let grace = Minutes::new(r.u32()?);
    let zone = ZoneId::new(r.text()?).map_err(|_| BAD_PLAN)?;
    let week_start =
        i8::try_from(r.u64()?).ok().and_then(|o| Weekday::from_monday_zero_offset(o).ok()).ok_or(BAD_PLAN)?;
    let waiting = match r.u64()? {
        0 => WaitingPolicy::Counted,
        1 => WaitingPolicy::NotCounted,
        _ => return Err(BAD_PLAN),
    };
    let preset = get_preset(r)?;
    let rules = RuleSet::new(valid_from, mask, segments, zone, week_start).map_err(|_| BAD_PLAN)?;
    Ok(ShiftPlanPublished(rules.with_grace(grace).with_waiting(waiting).with_preset(preset)))
}

// Offsets 0 to 2 of the Attendance block. WF-03: a duty start or stop carries the fix of the tap.
record_kind!(DutyStarted, owner: TagOwner::Attendance, offset: 0, version: 1, requires_place: true,
    encode: |s: &DutyStarted, w: &mut Writer| put_started(s, w),
    decode: |r: &mut Reader<'_>| get_started(r));

record_kind!(DutyEnded, owner: TagOwner::Attendance, offset: 1, version: 1, requires_place: true,
    encode: |e: &DutyEnded, w: &mut Writer| put_ended(e, w),
    decode: |r: &mut Reader<'_>| get_ended(r));

record_kind!(ShiftPlanPublished, owner: TagOwner::Attendance, offset: 2, version: 1, requires_place: false,
    encode: |p: &ShiftPlanPublished, w: &mut Writer| put_plan(p, w),
    decode: |r: &mut Reader<'_>| get_plan(r));
