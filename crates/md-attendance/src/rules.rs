//! Owner unit: md-attendance-hours
//! Module `rules` of md-attendance: versioned duty rule sets (WF-05, WF-06, MOV-027) and the hours preset as data (WF-11).
//! Dates and zones come from jiff; "now" never appears here (time enters only through the `Clock` port at the edges).

use jiff::civil::{Date, Weekday};
use jiff::tz::TimeZone;
use jiff::{Timestamp as JiffTimestamp, ToSpan};
use md_types::time::{Minutes, Timestamp};

/// Failure to build a rule set, or to convert a local time through its zone.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RuleError {
    #[error("minute of day {0} is not below 1440")]
    BadMinuteOfDay(u16),
    #[error("a segment must start and end at different minutes")]
    EmptySegment,
    #[error("a rule set needs at least one segment")]
    NoSegments,
    #[error("segments of one day overlap")]
    OverlappingSegments,
    #[error("a rule set needs at least one working day")]
    NoWorkingDays,
    #[error("unknown time zone: {0}")]
    UnknownZone(String),
    #[error("valid_from {new} is not after the latest version's {latest}")]
    NotAfterLatest { new: Date, latest: Date },
    #[error("no rule set is in force on {0}")]
    NoRuleInForce(Date),
    #[error("time conversion failed: {0}")]
    Time(String),
}

pub(crate) fn time_err(e: &jiff::Error) -> RuleError {
    RuleError::Time(e.to_string())
}

const DAY_MINUTES: u16 = 1440;

/// A local time of day as minutes after midnight, below 1440.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MinuteOfDay(u16);

impl MinuteOfDay {
    pub fn new(minutes: u16) -> Result<Self, RuleError> {
        if minutes < DAY_MINUTES { Ok(Self(minutes)) } else { Err(RuleError::BadMinuteOfDay(minutes)) }
    }

    pub fn from_hm(hour: u16, minute: u16) -> Result<Self, RuleError> {
        Self::new(hour.saturating_mul(60).saturating_add(minute))
    }

    pub const fn get(self) -> u16 {
        self.0
    }
}

/// One planned stretch of a working day. An end before the start crosses midnight (overnight).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    start: MinuteOfDay,
    end: MinuteOfDay,
}

impl Segment {
    pub fn new(start: MinuteOfDay, end: MinuteOfDay) -> Result<Self, RuleError> {
        if start == end { Err(RuleError::EmptySegment) } else { Ok(Self { start, end }) }
    }

    pub const fn start(self) -> MinuteOfDay {
        self.start
    }

    pub const fn end(self) -> MinuteOfDay {
        self.end
    }

    pub const fn is_overnight(self) -> bool {
        self.end.0 < self.start.0
    }

    pub const fn len(self) -> Minutes {
        let m = if self.is_overnight() { DAY_MINUTES - self.start.0 + self.end.0 } else { self.end.0 - self.start.0 };
        Minutes::new(m as u32)
    }

    /// Do the two segments share a minute, taking the day as a circle (so overnight segments are covered)?
    fn overlaps(self, other: Segment) -> bool {
        let ahead = |from: u16, to: u16| (to + DAY_MINUTES - from) % DAY_MINUTES;
        u32::from(ahead(self.start.0, other.start.0)) < self.len().get()
            || u32::from(ahead(other.start.0, self.start.0)) < other.len().get()
    }
}

/// The days of the week a driver works (the zeros are rest days).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeekMask(u8);

impl WeekMask {
    pub fn from_days(days: &[Weekday]) -> Result<Self, RuleError> {
        let bits = days.iter().fold(0u8, |acc, d| acc | 1 << d.to_monday_zero_offset());
        if bits == 0 { Err(RuleError::NoWorkingDays) } else { Ok(Self(bits)) }
    }

    pub fn works_on(self, day: Weekday) -> bool {
        self.0 & (1 << day.to_monday_zero_offset()) != 0
    }
}

/// A checked IANA time zone id (for example `Asia/Karachi`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneId(String);

impl ZoneId {
    pub fn new(name: &str) -> Result<Self, RuleError> {
        TimeZone::get(name).map_err(|_| RuleError::UnknownZone(name.to_owned()))?;
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn tz(&self) -> Result<TimeZone, RuleError> {
        TimeZone::get(&self.0).map_err(|e| time_err(&e))
    }
}

/// Whether time spent waiting on duty counts as working time (WF-10; default counted).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WaitingPolicy {
    #[default]
    Counted,
    NotCounted,
}

/// Overtime and rest checks as data (WF-11). `min_daily_rest` is `None` where the source gives no figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoursPreset {
    pub id: &'static str,
    pub daily_threshold: Minutes,
    pub weekly_threshold: Minutes,
    pub weekly_cap: Minutes,
    pub weekly_rest_day: bool,
    pub min_daily_rest: Option<Minutes>,
}

/// The one preset R1 ships: 8 h/day, 48 h/week, at most 56 h/week with overtime, one weekly rest day (WORKFLOW.md 1.3).
pub const PUNJAB_DOMESTIC: HoursPreset = HoursPreset {
    id: "punjab-domestic-worker",
    daily_threshold: Minutes::new(8 * 60),
    weekly_threshold: Minutes::new(48 * 60),
    weekly_cap: Minutes::new(56 * 60),
    weekly_rest_day: true,
    min_daily_rest: None,
};

/// The default grace after a planned start (MOV-027).
pub const DEFAULT_GRACE: Minutes = Minutes::new(10);

/// One version of the duty rules, in force from `valid_from` (a local date in its own zone).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleSet {
    valid_from: Date,
    mask: WeekMask,
    segments: Vec<Segment>,
    grace: Minutes,
    zone: ZoneId,
    week_start: Weekday,
    waiting: WaitingPolicy,
    preset: HoursPreset,
}

impl RuleSet {
    /// Grace 10 min, waiting counted and the Punjab preset until changed with the `with_` methods.
    pub fn new(
        valid_from: Date,
        mask: WeekMask,
        segments: Vec<Segment>,
        zone: ZoneId,
        week_start: Weekday,
    ) -> Result<Self, RuleError> {
        if segments.is_empty() {
            return Err(RuleError::NoSegments);
        }
        for (i, a) in segments.iter().enumerate() {
            if segments[i + 1..].iter().any(|b| a.overlaps(*b)) {
                return Err(RuleError::OverlappingSegments);
            }
        }
        Ok(Self {
            valid_from,
            mask,
            segments,
            grace: DEFAULT_GRACE,
            zone,
            week_start,
            waiting: WaitingPolicy::Counted,
            preset: PUNJAB_DOMESTIC,
        })
    }

    #[must_use]
    pub fn with_grace(mut self, grace: Minutes) -> Self {
        self.grace = grace;
        self
    }

    #[must_use]
    pub fn with_waiting(mut self, waiting: WaitingPolicy) -> Self {
        self.waiting = waiting;
        self
    }

    #[must_use]
    pub fn with_preset(mut self, preset: HoursPreset) -> Self {
        self.preset = preset;
        self
    }

    pub const fn valid_from(&self) -> Date {
        self.valid_from
    }

    pub const fn mask(&self) -> WeekMask {
        self.mask
    }

    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    pub const fn grace(&self) -> Minutes {
        self.grace
    }

    pub const fn zone(&self) -> &ZoneId {
        &self.zone
    }

    pub const fn week_start(&self) -> Weekday {
        self.week_start
    }

    pub const fn waiting(&self) -> WaitingPolicy {
        self.waiting
    }

    pub const fn preset(&self) -> &HoursPreset {
        &self.preset
    }

    pub fn works_on(&self, day: Date) -> bool {
        self.mask.works_on(day.weekday())
    }

    /// Total planned minutes of `day` (zero on a rest day).
    pub fn planned_minutes(&self, day: Date) -> Minutes {
        if !self.works_on(day) {
            return Minutes::default();
        }
        Minutes::new(self.segments.iter().map(|s| s.len().get()).sum())
    }

    /// The planned `(start, end)` instants of the segments that start on `day`, earliest first; empty on a rest day.
    /// An overnight segment ends on the next local date.
    pub fn planned_segments(&self, day: Date) -> Result<Vec<(Timestamp, Timestamp)>, RuleError> {
        if !self.works_on(day) {
            return Ok(Vec::new());
        }
        let tz = self.zone.tz()?;
        let next = day.checked_add(1.days()).map_err(|e| time_err(&e))?;
        let instant = |date: Date, m: MinuteOfDay| -> Result<Timestamp, RuleError> {
            let (Ok(h), Ok(min)) = (i8::try_from(m.0 / 60), i8::try_from(m.0 % 60)) else {
                return Err(RuleError::BadMinuteOfDay(m.0));
            };
            let ts = tz.to_timestamp(date.at(h, min, 0, 0)).map_err(|e| time_err(&e))?;
            Ok(Timestamp::from_unix_millis(ts.as_millisecond()))
        };
        let mut out = Vec::with_capacity(self.segments.len());
        for s in &self.segments {
            let end_day = if s.is_overnight() { next } else { day };
            out.push((instant(day, s.start)?, instant(end_day, s.end)?));
        }
        out.sort();
        Ok(out)
    }

    /// The local calendar date of `at` in this rule set's zone.
    pub fn local_date(&self, at: Timestamp) -> Result<Date, RuleError> {
        let ts = JiffTimestamp::from_millisecond(at.unix_millis()).map_err(|e| time_err(&e))?;
        Ok(self.zone.tz()?.to_datetime(ts).date())
    }
}

/// The versions of a household's rules. An edit is a new version with a later `valid_from`; days before it are untouched (WF-05).
#[derive(Clone, Debug, Default)]
pub struct RuleBook {
    versions: Vec<RuleSet>,
}

impl RuleBook {
    pub fn add(&mut self, rules: RuleSet) -> Result<(), RuleError> {
        if let Some(last) = self.versions.last()
            && rules.valid_from <= last.valid_from
        {
            return Err(RuleError::NotAfterLatest { new: rules.valid_from, latest: last.valid_from });
        }
        self.versions.push(rules);
        Ok(())
    }

    /// The version in force on `day`: the latest whose `valid_from` is not after it.
    pub fn in_force(&self, day: Date) -> Option<&RuleSet> {
        self.versions.iter().rev().find(|r| r.valid_from <= day)
    }

    pub fn versions(&self) -> &[RuleSet] {
        &self.versions
    }

    /// MOV-029: nothing is tracked on a rest day unless the driver starts duty. With no rules in force nothing is expected.
    pub fn may_track(&self, day: Date, duty_started: bool) -> bool {
        duty_started || self.in_force(day).is_some_and(|r| r.works_on(day))
    }
}
