//! Owner unit: md-attendance-hours
//! Module `hours` of md-attendance: sessions to duty-day hours (WF-07, WF-08, WF-10, WF-12), flags (WF-13) and the weekly checks (WF-11).
//! Hours are whole minutes; there is no rounding step (rounding happens once, in pay). Flags never block a punch.

use std::collections::BTreeSet;

use jiff::ToSpan;
use jiff::civil::Date;
use md_types::time::{Minutes, Timestamp};

use crate::classify::{DayClass, DayInput, classify_day, late_minutes};
use crate::rules::{RuleBook, RuleError, RuleSet, WaitingPolicy, time_err};

/// How far from a punch a planned segment start may be to be matched to it.
pub const MATCH_WINDOW: Minutes = Minutes::new(12 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Flag {
    OverDaily,
    OverWeekly,
    OverCap,
    ShortRest,
    NoRestDay,
    Late,
    Absent,
    OpenDuty,
}

/// A state inside a session. `OnCall` counts only its interruptions (WF-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    Waiting,
    Break,
    OnCall { interrupted: Minutes },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateSpan {
    pub kind: SpanKind,
    pub from: Timestamp,
    pub to: Timestamp,
}

/// One duty session: a duty start and, once the employer or driver closes it, an end. No end means the duty is still open (WF-08).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub start: Timestamp,
    pub end: Option<Timestamp>,
    pub first_place_reached: Option<Timestamp>,
    pub spans: Vec<StateSpan>,
}

impl Session {
    pub const fn new(start: Timestamp, end: Option<Timestamp>) -> Self {
        Self { start, end, first_place_reached: None, spans: Vec::new() }
    }
}

/// Day marks that come from outside the punches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DayOff {
    pub holiday: bool,
    pub leave: bool,
}

/// A session matched to its duty day (WF-07): the day on which the nearest planned segment starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attribution {
    pub day: Date,
    /// The planned `(start, end)` it was matched to; `None` for unplanned work.
    pub planned: Option<(Timestamp, Timestamp)>,
}

/// Attribute a session to its duty day. Planned segments of the days around the punch are tried (each day under the rule version
/// in force on it); the nearest planned start within `MATCH_WINDOW` wins, the earlier on a tie. With none, the work is unplanned
/// and belongs to the local date of the punch.
pub fn attribute(book: &RuleBook, start: Timestamp) -> Result<Attribution, RuleError> {
    let utc = jiff::Timestamp::from_millisecond(start.unix_millis()).map_err(|e| time_err(&e))?;
    let utc_day = jiff::tz::TimeZone::UTC.to_datetime(utc).date();
    let mut best: Option<(i64, Attribution)> = None;
    for offset in -2i64..=2 {
        let day = utc_day.checked_add(offset.days()).map_err(|e| time_err(&e))?;
        let Some(rules) = book.in_force(day) else { continue };
        for (s, e) in rules.planned_segments(day)? {
            let distance = (s.unix_millis() - start.unix_millis()).abs();
            if distance <= i64::from(MATCH_WINDOW.get()) * 60_000 && best.is_none_or(|(d, _)| distance < d) {
                best = Some((distance, Attribution { day, planned: Some((s, e)) }));
            }
        }
    }
    if let Some((_, a)) = best {
        return Ok(a);
    }
    let rules = book.in_force(utc_day).ok_or(RuleError::NoRuleInForce(utc_day))?;
    Ok(Attribution { day: rules.local_date(start)?, planned: None })
}

fn whole_minutes(at: Timestamp) -> i64 {
    at.unix_millis().div_euclid(60_000)
}

/// Whole minutes from `a` to `b`, never negative (an end before its start counts as zero).
fn minutes_between(a: Timestamp, b: Timestamp) -> u32 {
    u32::try_from((whole_minutes(b) - whole_minutes(a)).max(0)).unwrap_or(u32::MAX)
}

/// The derived hours record of one duty day: minutes only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayHours {
    pub day: Date,
    pub sessions: u32,
    pub worked: Minutes,
    pub waiting: Minutes,
    pub rest_break: Minutes,
    pub planned: Minutes,
    pub late: Minutes,
    /// Worked minutes over the preset's daily threshold.
    pub overtime: Minutes,
    pub class: DayClass,
    pub flags: BTreeSet<Flag>,
}

struct Placed<'a> {
    session: &'a Session,
    day: Date,
    end: Timestamp,
    open: bool,
}

/// Match every session to its duty day and its effective end. An open session is computed to its planned end, never
/// auto-punched; with no planned end it is computed as zero length. Either way it is flagged open.
fn place<'a>(book: &RuleBook, sessions: &'a [Session]) -> Result<Vec<Placed<'a>>, RuleError> {
    sessions
        .iter()
        .map(|session| {
            let a = attribute(book, session.start)?;
            let (end, open) = match session.end {
                Some(end) => (end, false),
                None => (a.planned.map_or(session.start, |(_, planned_end)| planned_end), true),
            };
            Ok(Placed { session, day: a.day, end, open })
        })
        .collect()
}

fn span_minutes(spans: &[StateSpan], pick: impl Fn(&SpanKind) -> Option<u32>) -> u32 {
    spans.iter().filter_map(|s| pick(&s.kind).map(|extra| extra + minutes_between(s.from, s.to))).sum()
}

fn day_hours_of(rules: &RuleSet, day: Date, placed: &[&Placed<'_>], off: DayOff) -> Result<DayHours, RuleError> {
    let (mut worked, mut waiting, mut rest_break) = (0u32, 0u32, 0u32);
    let mut flags = BTreeSet::new();
    for p in placed {
        let total = minutes_between(p.session.start, p.end);
        let spans = &p.session.spans;
        let w = span_minutes(spans, |k| matches!(k, SpanKind::Waiting).then_some(0));
        let b = span_minutes(spans, |k| matches!(k, SpanKind::Break).then_some(0));
        let on_call_len: u32 = spans
            .iter()
            .filter(|s| matches!(s.kind, SpanKind::OnCall { .. }))
            .map(|s| minutes_between(s.from, s.to))
            .sum();
        let interrupted: u32 =
            spans.iter().map(|s| if let SpanKind::OnCall { interrupted } = s.kind { interrupted.get() } else { 0 }).sum();
        let uncounted_wait = if rules.waiting() == WaitingPolicy::NotCounted { w } else { 0 };
        worked += (total.saturating_sub(b + on_call_len + uncounted_wait)).saturating_add(interrupted);
        waiting += w;
        rest_break += b;
        if p.open {
            flags.insert(Flag::OpenDuty);
        }
    }
    let first_in = placed.iter().map(|p| p.session.start).min();
    let last_out = placed.iter().filter(|p| !p.open).map(|p| p.end).max();
    let first_place_reached = placed.iter().filter_map(|p| p.session.first_place_reached).min();
    let worked = Minutes::new(worked);
    let input = DayInput { day, holiday: off.holiday, leave: off.leave, first_in, last_out, first_place_reached, worked };
    let class = classify_day(rules, &input)?;
    let late = match (class.late, first_place_reached.or(first_in)) {
        (true, Some(arrival)) => late_minutes(rules, day, arrival)?,
        _ => Minutes::default(),
    };
    let worked = if class.order_violation { Minutes::default() } else { worked };
    let preset = rules.preset();
    if worked > preset.daily_threshold {
        flags.insert(Flag::OverDaily);
    }
    if class.late {
        flags.insert(Flag::Late);
    }
    if class.kind == crate::classify::DayKind::Absent {
        flags.insert(Flag::Absent);
    }
    Ok(DayHours {
        day,
        sessions: u32::try_from(placed.len()).unwrap_or(u32::MAX),
        worked,
        waiting: Minutes::new(waiting),
        rest_break: Minutes::new(rest_break),
        planned: rules.planned_minutes(day),
        late,
        overtime: Minutes::new(worked.get().saturating_sub(preset.daily_threshold.get())),
        class,
        flags,
    })
}

/// The hours of one duty day, under the rule version in force on that day (so later edits never change it: WF-05).
pub fn day_hours(book: &RuleBook, day: Date, sessions: &[Session], off: DayOff) -> Result<DayHours, RuleError> {
    let rules = book.in_force(day).ok_or(RuleError::NoRuleInForce(day))?;
    let placed = place(book, sessions)?;
    let mine: Vec<&Placed<'_>> = placed.iter().filter(|p| p.day == day).collect();
    day_hours_of(rules, day, &mine, off)
}

/// The weekly result over the fixed workweek.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeekCheck {
    pub start: Date,
    pub worked: Minutes,
    pub days: Vec<DayHours>,
    /// `OverWeekly`, `OverCap`, `NoRestDay` and `ShortRest`; the day flags stay on the days.
    pub flags: BTreeSet<Flag>,
}

/// Check the seven-day workweek that contains `any_day`, starting on the rule version's fixed workweek start.
/// Weeks are never averaged. `NoRestDay`: the preset wants a weekly rest day and every day has a session.
/// `ShortRest`: the gap between two sessions is under the preset's minimum daily rest (if it has one).
/// shortcut: a gap between the last session of the previous week and the first of this one is not checked; upgrade when pay needs it.
pub fn week_check(book: &RuleBook, any_day: Date, sessions: &[Session]) -> Result<WeekCheck, RuleError> {
    let rules = book.in_force(any_day).ok_or(RuleError::NoRuleInForce(any_day))?;
    let back = i64::from(any_day.weekday().since(rules.week_start()));
    let start = any_day.checked_sub(back.days()).map_err(|e| time_err(&e))?;
    let placed = place(book, sessions)?;
    let mut days = Vec::with_capacity(7);
    for n in 0..7i64 {
        let day = start.checked_add(n.days()).map_err(|e| time_err(&e))?;
        let day_rules = book.in_force(day).ok_or(RuleError::NoRuleInForce(day))?;
        let mine: Vec<&Placed<'_>> = placed.iter().filter(|p| p.day == day).collect();
        days.push(day_hours_of(day_rules, day, &mine, DayOff::default())?);
    }
    let worked = Minutes::new(days.iter().map(|d| d.worked.get()).sum());
    let preset = rules.preset();
    let mut flags = BTreeSet::new();
    if worked > preset.weekly_threshold {
        flags.insert(Flag::OverWeekly);
    }
    if worked > preset.weekly_cap {
        flags.insert(Flag::OverCap);
    }
    if preset.weekly_rest_day && days.iter().all(|d| d.sessions > 0) {
        flags.insert(Flag::NoRestDay);
    }
    if let Some(min_rest) = preset.min_daily_rest {
        let mut week: Vec<&Placed<'_>> = placed.iter().filter(|p| days.iter().any(|d| d.day == p.day)).collect();
        week.sort_by_key(|p| p.session.start);
        if week.windows(2).any(|w| minutes_between(w[0].end, w[1].session.start) < min_rest.get()) {
            flags.insert(Flag::ShortRest);
        }
    }
    Ok(WeekCheck { start, worked, days, flags })
}
