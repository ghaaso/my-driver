//! R1 tests of md-attendance-hours: shifts and rule sets, hours, `classify_day`, leave and approval revisions.

use std::collections::BTreeSet;
use std::error::Error;

use jiff::civil::{Date, Weekday, date};
use jiff::tz::TimeZone;
use md_attendance::classify::{DayClass, DayInput, DayKind, classify_day};
use md_attendance::hours::{DayHours, DayOff, Flag, Session, SpanKind, StateSpan, day_hours, week_check};
use md_attendance::leave::LeaveBook;
use md_attendance::ports::{Clock, ClockError};
use md_attendance::revisions::{ApprovedHours, DayLog, Fix, PayPeriod, PunchKind, Reason, RevisionError};
use md_attendance::rules::{
    DEFAULT_GRACE, HoursPreset, MinuteOfDay, PUNJAB_DOMESTIC, RuleBook, RuleError, RuleSet, Segment, WaitingPolicy, WeekMask,
    ZoneId,
};
use md_types::ids::EventId;
use md_types::time::{Minutes, Timestamp};

type R = Result<(), Box<dyn Error>>;

const ZONE: &str = "Asia/Karachi";

struct FixedClock(Timestamp);

impl Clock for FixedClock {
    fn now(&self) -> Result<Timestamp, ClockError> {
        Ok(self.0)
    }
}

/// 2026-12-07 is a Monday.
fn monday() -> Date {
    date(2026, 12, 7)
}

fn day(offset: i8) -> Date {
    date(2026, 12, 7 + offset)
}

fn at(d: Date, h: i8, m: i8) -> Timestamp {
    at_s(d, h, m, 0)
}

fn at_s(d: Date, h: i8, m: i8, s: i8) -> Timestamp {
    let ts = TimeZone::get(ZONE).and_then(|tz| tz.to_timestamp(d.at(h, m, s, 0))).expect("fixture time");
    Timestamp::from_unix_millis(ts.as_millisecond())
}

fn seg(sh: u16, sm: u16, eh: u16, em: u16) -> Result<Segment, RuleError> {
    Segment::new(MinuteOfDay::from_hm(sh, sm)?, MinuteOfDay::from_hm(eh, em)?)
}

fn mon_to_sat() -> Result<WeekMask, RuleError> {
    use Weekday::*;
    WeekMask::from_days(&[Monday, Tuesday, Wednesday, Thursday, Friday, Saturday])
}

/// Monday to Saturday, 08:00-16:00, Karachi, week starts on Monday, valid from 2026-12-01.
fn day_rules() -> Result<RuleSet, RuleError> {
    RuleSet::new(date(2026, 12, 1), mon_to_sat()?, vec![seg(8, 0, 16, 0)?], ZoneId::new(ZONE)?, Weekday::Monday)
}

fn book_of(rules: RuleSet) -> Result<RuleBook, RuleError> {
    let mut b = RuleBook::default();
    b.add(rules)?;
    Ok(b)
}

fn simple_book() -> Result<RuleBook, RuleError> {
    book_of(day_rules()?)
}

fn flags(of: &[Flag]) -> BTreeSet<Flag> {
    of.iter().copied().collect()
}

fn worked_session(d: Date, from: (i8, i8), to: (i8, i8)) -> Session {
    Session::new(at(d, from.0, from.1), Some(at(d, to.0, to.1)))
}

/// A shift saved with an overnight window, a split and a default grace returns all fields.
#[test]
fn mov_027() -> R {
    let rules = RuleSet::new(
        date(2026, 12, 1),
        mon_to_sat()?,
        vec![seg(8, 0, 12, 0)?, seg(14, 0, 18, 0)?, seg(22, 0, 6, 0)?],
        ZoneId::new(ZONE)?,
        Weekday::Monday,
    )?;
    assert_eq!(rules.segments().len(), 3);
    assert!(rules.segments()[2].is_overnight());
    assert_eq!(rules.segments()[2].len(), Minutes::new(8 * 60));
    assert_eq!((rules.segments()[0].start().get(), rules.segments()[0].end().get()), (480, 720));
    assert_eq!(rules.grace(), DEFAULT_GRACE);
    assert_eq!(rules.grace(), Minutes::new(10));
    assert!(rules.mask().works_on(Weekday::Saturday) && !rules.mask().works_on(Weekday::Sunday));
    assert_eq!(rules.zone().as_str(), ZONE);
    // overlapping segments are refused, including across midnight
    let overlap = RuleSet::new(date(2026, 12, 1), mon_to_sat()?, vec![seg(22, 0, 6, 0)?, seg(5, 0, 9, 0)?], ZoneId::new(ZONE)?, Weekday::Monday);
    assert_eq!(overlap, Err(RuleError::OverlappingSegments));
    Ok(())
}

/// Fixture days give present, late and no-show exactly as defined.
#[test]
fn mov_028() -> R {
    let rules = day_rules()?;
    let d = monday();
    let class = |first_in, place| classify_day(&rules, &DayInput { first_in, first_place_reached: place, worked: Minutes::new(480), ..DayInput::new(d) });
    // reached the first place within grace (08:10 is the last minute of grace)
    let ok = class(Some(at(d, 7, 58)), Some(at(d, 8, 10)))?;
    assert_eq!((ok.kind, ok.late), (DayKind::Present, false));
    // reached it after grace
    let late = class(Some(at(d, 7, 58)), Some(at(d, 8, 11)))?;
    assert_eq!((late.kind, late.late), (DayKind::Present, true));
    // no duty start in the window on a working day
    let none = class(None, None)?;
    assert_eq!((none.kind, none.late), (DayKind::Absent, false));
    Ok(())
}

/// On a rest day with no duty tap, zero fixes are stored.
#[test]
fn mov_029() -> R {
    let book = simple_book()?;
    let sunday = day(6);
    assert_eq!(sunday.weekday(), Weekday::Sunday);
    // the tracker stores a fix only where tracking is allowed
    let stored = |day: Date, duty: bool| usize::from(book.may_track(day, duty));
    assert_eq!(stored(sunday, false), 0);
    assert_eq!(stored(sunday, true), 1);
    assert_eq!(stored(monday(), false), 1);
    Ok(())
}

/// A correction creates a new event with a reason; the earlier record is unchanged.
#[test]
fn mov_030() -> R {
    let d = monday();
    let clock = FixedClock(at(d, 18, 0));
    let mut log = DayLog::default();
    let (start_id, end_id, fix_id) = (EventId::from_u128(1), EventId::from_u128(2), EventId::from_u128(3));
    log.punch(start_id, PunchKind::DutyStart, at(d, 8, 0), &clock)?;
    log.punch(end_id, PunchKind::DutyEnd, at(d, 16, 0), &clock)?;
    let before = log.events().to_vec();
    // a blank reason is not a reason, and a correction must name a punch of the log
    assert_eq!(Reason::new("  "), Err(RevisionError::EmptyReason));
    let reason = Reason::new("left late, phone died")?;
    assert_eq!(
        log.correct(fix_id, EventId::from_u128(99), Fix::Void, reason.clone(), &clock),
        Err(RevisionError::UnknownTarget)
    );
    assert_eq!(log.correct(fix_id, end_id, Fix::SetTime(at(d, 17, 0)), reason.clone(), &clock), Ok(true));
    // the same event id again changes nothing
    assert_eq!(log.correct(fix_id, end_id, Fix::Void, reason, &clock), Ok(false));
    assert_eq!(log.events().len(), 3);
    assert_eq!(&log.events()[..2], &before[..]);
    let effective = log.effective();
    assert_eq!(effective[1], (end_id, PunchKind::DutyEnd, at(d, 17, 0)));
    Ok(())
}

/// After a rule edit, hours for days before valid_from compute identically to before the edit.
#[test]
fn wf_05() -> R {
    let mut book = simple_book()?;
    let sessions = [worked_session(day(1), (8, 0), (15, 0))];
    let before = day_hours(&book, day(1), &sessions, DayOff::default())?;
    let edited = RuleSet::new(date(2026, 12, 15), mon_to_sat()?, vec![seg(10, 0, 18, 0)?], ZoneId::new(ZONE)?, Weekday::Monday)?
        .with_grace(Minutes::new(0))
        .with_waiting(WaitingPolicy::NotCounted);
    // an edit must start later than the latest version, so it cannot reach back
    let backdated = day_rules()?;
    assert!(matches!(book.add(backdated), Err(RuleError::NotAfterLatest { .. })));
    book.add(edited)?;
    let after = day_hours(&book, day(1), &sessions, DayOff::default())?;
    assert_eq!(before, after);
    assert_eq!(book.in_force(date(2026, 12, 14)).map(RuleSet::valid_from), Some(date(2026, 12, 1)));
    assert_eq!(book.in_force(date(2026, 12, 15)).map(RuleSet::valid_from), Some(date(2026, 12, 15)));
    assert_eq!(book.in_force(date(2026, 11, 30)), None);
    Ok(())
}

/// A rule set with each feature saves and returns it; an overnight segment computes across midnight.
#[test]
fn wf_06() -> R {
    let zone = ZoneId::new(ZONE)?;
    let rules = RuleSet::new(
        date(2026, 12, 1),
        WeekMask::from_days(&[Weekday::Monday, Weekday::Tuesday, Weekday::Friday])?,
        vec![seg(8, 0, 12, 0)?, seg(22, 0, 6, 0)?],
        zone,
        Weekday::Saturday,
    )?
    .with_grace(Minutes::new(15));
    assert!(rules.mask().works_on(Weekday::Friday) && !rules.mask().works_on(Weekday::Wednesday));
    assert_eq!(rules.segments().len(), 2);
    assert_eq!(rules.grace(), Minutes::new(15));
    assert_eq!(rules.zone().as_str(), ZONE);
    assert_eq!(rules.week_start(), Weekday::Saturday);
    assert_eq!(ZoneId::new("Nowhere/Land"), Err(RuleError::UnknownZone("Nowhere/Land".to_owned())));
    // the overnight segment of Monday ends on Tuesday morning: 8 h across midnight
    let planned = rules.planned_segments(monday())?;
    assert_eq!(planned[1], (at(monday(), 22, 0), at(day(1), 6, 0)));
    let book = book_of(rules)?;
    let overnight = Session::new(at(monday(), 22, 0), Some(at(day(1), 6, 0)));
    assert_eq!(day_hours(&book, monday(), &[overnight], DayOff::default())?.worked, Minutes::new(480));
    Ok(())
}

/// A session crossing midnight is counted on the day its planned segment starts.
#[test]
fn wf_07() -> R {
    let rules = RuleSet::new(date(2026, 12, 1), mon_to_sat()?, vec![seg(22, 0, 6, 0)?], ZoneId::new(ZONE)?, Weekday::Monday)?;
    let book = book_of(rules)?;
    // a late start after midnight still belongs to the segment that began the evening before
    for start in [at(monday(), 22, 0), at(day(1), 0, 30)] {
        let s = Session::new(start, Some(at(day(1), 6, 0)));
        let mon = day_hours(&book, monday(), std::slice::from_ref(&s), DayOff::default())?;
        let tue = day_hours(&book, day(1), std::slice::from_ref(&s), DayOff::default())?;
        assert_eq!((mon.sessions, tue.sessions), (1, 0));
        assert!(mon.worked > Minutes::new(0) && tue.worked == Minutes::new(0));
    }
    Ok(())
}

/// An unclosed duty gets no automatic end event, computes to planned end and shows an open_duty flag.
#[test]
fn wf_08() -> R {
    let book = simple_book()?;
    let d = monday();
    let clock = FixedClock(at(d, 20, 0));
    let mut log = DayLog::default();
    log.punch(EventId::from_u128(1), PunchKind::DutyStart, at(d, 8, 0), &clock)?;
    // the log has no end punch and nothing adds one
    assert!(log.effective().iter().all(|(_, kind, _)| *kind != PunchKind::DutyEnd));
    assert_eq!(log.events().len(), 1);
    let open = Session::new(at(d, 8, 0), None);
    let h = day_hours(&book, d, &[open], DayOff::default())?;
    assert_eq!(h.worked, Minutes::new(8 * 60));
    assert!(h.flags.contains(&Flag::OpenDuty));
    Ok(())
}

/// The same events and rule version always give the same class; each class has a fixture.
#[test]
fn wf_09() -> R {
    let rules = day_rules()?;
    let d = monday();
    let sunday = day(6);
    let worked = |m| Minutes::new(m);
    let duty = |worked_min| DayInput {
        first_in: Some(at(d, 8, 0)),
        last_out: Some(at(d, 16, 0)),
        worked: worked(worked_min),
        ..DayInput::new(d)
    };
    let cases: Vec<(DayInput, DayClass)> = vec![
        (DayInput::new(sunday), DayClass { kind: DayKind::Rest, late: false, order_violation: false }),
        (DayInput { holiday: true, ..DayInput::new(d) }, DayClass { kind: DayKind::Holiday, late: false, order_violation: false }),
        (DayInput { leave: true, ..DayInput::new(d) }, DayClass { kind: DayKind::Leave, late: false, order_violation: false }),
        (DayInput::new(d), DayClass { kind: DayKind::Absent, late: false, order_violation: false }),
        (duty(200), DayClass { kind: DayKind::Half, late: false, order_violation: false }),
        (duty(480), DayClass { kind: DayKind::Present, late: false, order_violation: false }),
        (
            DayInput { first_in: Some(at(d, 9, 0)), last_out: Some(at(d, 16, 0)), worked: worked(420), ..DayInput::new(d) },
            DayClass { kind: DayKind::Present, late: true, order_violation: false },
        ),
        (
            DayInput { first_in: Some(at(d, 16, 0)), last_out: Some(at(d, 8, 0)), worked: worked(480), ..DayInput::new(d) },
            DayClass { kind: DayKind::Half, late: true, order_violation: true },
        ),
        (
            DayInput { last_out: Some(at(d, 16, 0)), ..DayInput::new(d) },
            DayClass { kind: DayKind::Absent, late: false, order_violation: true },
        ),
    ];
    for (input, want) in cases {
        assert_eq!(classify_day(&rules, &input)?, want);
        assert_eq!(classify_day(&rules, &input)?, classify_day(&rules, &input)?);
    }
    Ok(())
}

/// A fixture with 1 h waiting adds 1 h to worked minutes by default and 0 h when the rule set turns it off.
#[test]
fn wf_10() -> R {
    let d = monday();
    let mut s = worked_session(d, (8, 0), (16, 0));
    s.spans.push(StateSpan { kind: SpanKind::Waiting, from: at(d, 10, 0), to: at(d, 11, 0) });
    let counted = day_hours(&simple_book()?, d, std::slice::from_ref(&s), DayOff::default())?;
    let off = book_of(day_rules()?.with_waiting(WaitingPolicy::NotCounted))?;
    let not_counted = day_hours(&off, d, std::slice::from_ref(&s), DayOff::default())?;
    assert_eq!(counted.worked, Minutes::new(480));
    assert_eq!(not_counted.worked, Minutes::new(420));
    assert_eq!((counted.waiting, not_counted.waiting), (Minutes::new(60), Minutes::new(60)));
    // on-call counts only its interruptions
    let mut c = worked_session(d, (8, 0), (16, 0));
    c.spans.push(StateSpan { kind: SpanKind::OnCall { interrupted: Minutes::new(25) }, from: at(d, 12, 0), to: at(d, 16, 0) });
    assert_eq!(day_hours(&simple_book()?, d, &[c], DayOff::default())?.worked, Minutes::new(240 + 25));
    Ok(())
}

/// The preset holds 8 h/day, 48 h/week, max 56 h and a weekly rest day and raises over_daily and over_weekly on fixtures.
#[test]
fn wf_11() -> R {
    assert_eq!(PUNJAB_DOMESTIC.daily_threshold, Minutes::new(8 * 60));
    assert_eq!(PUNJAB_DOMESTIC.weekly_threshold, Minutes::new(48 * 60));
    assert_eq!(PUNJAB_DOMESTIC.weekly_cap, Minutes::new(56 * 60));
    assert!(std::hint::black_box(PUNJAB_DOMESTIC).weekly_rest_day);
    let book = simple_book()?;
    let nine = day_hours(&book, monday(), &[worked_session(monday(), (8, 0), (17, 0))], DayOff::default())?;
    assert!(nine.flags.contains(&Flag::OverDaily));
    assert_eq!(nine.overtime, Minutes::new(60));
    let eight = day_hours(&book, monday(), &[worked_session(monday(), (8, 0), (16, 0))], DayOff::default())?;
    assert!(!eight.flags.contains(&Flag::OverDaily));
    // six 9 h days = 54 h: over the week threshold, under the cap
    let week: Vec<Session> = (0..6).map(|n| worked_session(day(n), (8, 0), (17, 0))).collect();
    let w = week_check(&book, day(3), &week)?;
    assert_eq!((w.start, w.worked), (monday(), Minutes::new(54 * 60)));
    assert!(w.flags.contains(&Flag::OverWeekly) && !w.flags.contains(&Flag::OverCap));
    // a data change, not a code change: another preset moves the thresholds
    let lenient = HoursPreset { daily_threshold: Minutes::new(10 * 60), ..PUNJAB_DOMESTIC };
    let b2 = book_of(day_rules()?.with_preset(lenient))?;
    assert!(!day_hours(&b2, monday(), &[worked_session(monday(), (8, 0), (17, 0))], DayOff::default())?.flags.contains(&Flag::OverDaily));
    Ok(())
}

/// Computed hours are whole minutes with no rounding step.
#[test]
fn wf_12() -> R {
    let book = simple_book()?;
    let d = monday();
    // 08:00:30 to 15:23:45 is 7 h 23 min; seconds are dropped at the boundaries, never rounded to a step
    let s = Session::new(at_s(d, 8, 0, 30), Some(at_s(d, 15, 23, 45)));
    let h = day_hours(&book, d, &[s], DayOff::default())?;
    let worked: Minutes = h.worked;
    assert_eq!(worked.get(), 7 * 60 + 23);
    // two sessions add exactly, with no per-session rounding
    let two = [worked_session(d, (8, 0), (8, 7)), worked_session(d, (9, 0), (9, 5))];
    assert_eq!(day_hours(&book, d, &two, DayOff::default())?.worked, Minutes::new(12));
    Ok(())
}

/// Each of the eight conditions raises its flag on a fixture and the punch is accepted.
#[test]
fn wf_13() -> R {
    let book = simple_book()?;
    let d = monday();
    // the punch is accepted whatever the day looks like: the log answers Ok(true), never a refusal
    let clock = FixedClock(at(d, 23, 0));
    let mut log = DayLog::default();
    assert_eq!(log.punch(EventId::from_u128(1), PunchKind::DutyStart, at(d, 8, 0), &clock), Ok(true));
    // over_daily
    let long = day_hours(&book, d, &[worked_session(d, (8, 0), (18, 0))], DayOff::default())?;
    assert!(long.flags.contains(&Flag::OverDaily));
    // over_weekly (54 h) and over_cap (60 h)
    let nine: Vec<Session> = (0..6).map(|n| worked_session(day(n), (8, 0), (17, 0))).collect();
    assert!(week_check(&book, d, &nine)?.flags.contains(&Flag::OverWeekly));
    let ten: Vec<Session> = (0..6).map(|n| worked_session(day(n), (8, 0), (18, 0))).collect();
    let capped = week_check(&book, d, &ten)?;
    assert!(capped.flags.contains(&Flag::OverCap) && capped.flags.contains(&Flag::OverWeekly));
    // no_rest_day: a session on every one of the seven days (Sunday is unplanned work)
    let mut seven: Vec<Session> = (0..6).map(|n| worked_session(day(n), (8, 0), (12, 0))).collect();
    seven.push(worked_session(day(6), (9, 0), (10, 0)));
    assert!(week_check(&book, d, &seven)?.flags.contains(&Flag::NoRestDay));
    assert!(!week_check(&book, d, &seven[..6])?.flags.contains(&Flag::NoRestDay));
    // short_rest: a preset that asks for 11 h between sessions, gap of 10 h
    let preset = HoursPreset { min_daily_rest: Some(Minutes::new(11 * 60)), ..PUNJAB_DOMESTIC };
    let strict = book_of(day_rules()?.with_preset(preset))?;
    let tight = [worked_session(d, (8, 0), (20, 0)), worked_session(day(1), (6, 0), (14, 0))];
    assert!(week_check(&strict, d, &tight)?.flags.contains(&Flag::ShortRest));
    let spaced = [worked_session(d, (8, 0), (16, 0)), worked_session(day(1), (6, 0), (14, 0))];
    assert!(!week_check(&strict, d, &spaced)?.flags.contains(&Flag::ShortRest));
    // late: the first place reached after grace
    let mut late = worked_session(d, (8, 0), (16, 0));
    late.first_place_reached = Some(at(d, 8, 30));
    let h = day_hours(&book, d, &[late], DayOff::default())?;
    assert!(h.flags.contains(&Flag::Late));
    assert_eq!(h.late, Minutes::new(30));
    // absent: a working day with no session
    assert_eq!(day_hours(&book, day(1), &[], DayOff::default())?.flags, flags(&[Flag::Absent]));
    // open_duty
    assert!(day_hours(&book, d, &[Session::new(at(d, 8, 0), None)], DayOff::default())?.flags.contains(&Flag::OpenDuty));
    Ok(())
}

fn approved_day(worked: u32) -> Result<DayHours, Box<dyn Error>> {
    let d = monday();
    let end = i8::try_from(8 + worked / 60)?;
    Ok(day_hours(&simple_book()?, d, &[worked_session(d, (8, 0), (end, 0))], DayOff::default())?)
}

/// A correction after approval creates revision n+1 and leaves revision n unchanged.
#[test]
fn wf_14() -> R {
    let period = PayPeriod::new(date(2026, 12, 1), date(2026, 12, 31))?;
    let clock = FixedClock(at(day(10), 9, 0));
    let mut hours = ApprovedHours::approve(period, vec![approved_day(8 * 60)?], &clock)?;
    let first = hours.revisions()[0].clone();
    assert_eq!(first.number, 1);
    let n = hours.correct(vec![approved_day(7 * 60)?], Reason::new("left an hour early")?, &clock)?;
    assert_eq!(n, 2);
    assert_eq!(hours.revisions().len(), 2);
    assert_eq!(hours.revisions()[0], first);
    assert_eq!(hours.current().map(|r| r.days[0].worked), Some(Minutes::new(7 * 60)));
    assert_eq!(first.days[0].worked, Minutes::new(8 * 60));
    // a day outside the period is refused
    let narrow = PayPeriod::new(date(2026, 12, 14), date(2026, 12, 20))?;
    let err = ApprovedHours::approve(narrow, vec![approved_day(8 * 60)?], &clock).err();
    assert!(matches!(err, Some(RevisionError::DayOutsidePeriod { .. })));
    Ok(())
}

/// An approved leave day creates no duty-bound instance.
#[test]
fn wf_15() -> R {
    let book = simple_book()?;
    let mut leave = LeaveBook::default();
    let id = leave.request(day(2), day(3))?;
    // requested but not approved: checklists still run; a decline is no leave either
    assert!(!leave.suppresses_duty_checklists(&book, day(2)));
    leave.approve(id)?;
    assert!(leave.suppresses_duty_checklists(&book, day(2)) && leave.suppresses_duty_checklists(&book, day(3)));
    assert!(!leave.suppresses_duty_checklists(&book, day(4)));
    // a decided request cannot be decided again
    assert!(leave.decline(id).is_err());
    let declined = leave.request(day(4), day(4))?;
    leave.decline(declined)?;
    assert!(!leave.suppresses_duty_checklists(&book, day(4)));
    // rest days suppress too (Sunday is outside the Monday-Saturday mask)
    assert!(leave.suppresses_duty_checklists(&book, day(6)));
    assert!(leave.request(day(3), day(2)).is_err());
    Ok(())
}
