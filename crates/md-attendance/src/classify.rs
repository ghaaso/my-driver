//! Owner unit: md-attendance-hours
//! Module `classify` of md-attendance: `classify_day` (WF-09, MOV-028), a pure function of one day's events and the rule version in force.

use jiff::civil::Date;
use md_types::time::{Minutes, Timestamp};

use crate::rules::{RuleError, RuleSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DayKind {
    Rest,
    Holiday,
    Leave,
    Absent,
    Half,
    Present,
}

/// The class of a day: its kind plus the `late` and `order_violation` marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayClass {
    pub kind: DayKind,
    pub late: bool,
    pub order_violation: bool,
}

/// What `classify_day` reads. `first_in` and `last_out` are the duty start and end punches inside the day's shift window;
/// no `first_in` means no duty start in the window (a no-show on a working day).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayInput {
    pub day: Date,
    pub holiday: bool,
    pub leave: bool,
    pub first_in: Option<Timestamp>,
    pub last_out: Option<Timestamp>,
    /// When the first place was reached (presence event); lateness is judged on it, else on `first_in`.
    pub first_place_reached: Option<Timestamp>,
    pub worked: Minutes,
}

impl DayInput {
    /// A day with no events and no marks.
    pub const fn new(day: Date) -> Self {
        Self {
            day,
            holiday: false,
            leave: false,
            first_in: None,
            last_out: None,
            first_place_reached: None,
            worked: Minutes::new(0),
        }
    }
}

fn whole_minutes(at: Timestamp) -> i64 {
    at.unix_millis().div_euclid(60_000)
}

/// Whole minutes by which `arrival` is past the earliest planned start of `day` (zero if early or no segment).
pub fn late_minutes(rules: &RuleSet, day: Date, arrival: Timestamp) -> Result<Minutes, RuleError> {
    let Some((start, _)) = rules.planned_segments(day)?.first().copied() else {
        return Ok(Minutes::default());
    };
    let past = (whole_minutes(arrival) - whole_minutes(start)).clamp(0, i64::from(u32::MAX));
    Ok(Minutes::new(u32::try_from(past).unwrap_or(u32::MAX)))
}

/// Classify one day. Duty on the day wins over holiday, leave and rest; then holiday, leave, rest, else absent.
/// With duty: `Half` when worked minutes are under half the planned minutes, else `Present`.
/// `late` is reaching the first place after planned start plus grace. A punch-out before any punch-in, or before the
/// punch-in, is an `order_violation` and counts as zero worked minutes.
pub fn classify_day(rules: &RuleSet, input: &DayInput) -> Result<DayClass, RuleError> {
    let order_violation = match (input.first_in, input.last_out) {
        (Some(i), Some(o)) => o < i,
        (None, Some(_)) => true,
        _ => false,
    };
    let worked = if order_violation { 0 } else { input.worked.get() };
    let planned = rules.planned_minutes(input.day).get();
    let kind = if input.first_in.is_some() {
        if planned > 0 && u64::from(worked) * 2 < u64::from(planned) { DayKind::Half } else { DayKind::Present }
    } else if input.holiday {
        DayKind::Holiday
    } else if input.leave {
        DayKind::Leave
    } else if !rules.works_on(input.day) {
        DayKind::Rest
    } else {
        DayKind::Absent
    };
    let late = match input.first_place_reached.or(input.first_in) {
        Some(arrival) if input.first_in.is_some() => {
            late_minutes(rules, input.day, arrival)?.get() > rules.grace().get()
        }
        _ => false,
    };
    Ok(DayClass { kind, late, order_violation })
}
