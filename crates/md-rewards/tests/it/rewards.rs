//! R1 tests of md-rewards: score, baseline, goals, streaks, pending rewards, notifications, employer view.

use std::error::Error;

use jiff::civil::date;
use jiff::tz::TimeZone;
use md_rewards::baselines::Baseline;
use md_rewards::goals::{GoalBook, GoalError, GoalId, GoalProposal, Metric, check_threshold};
use md_rewards::progress::{DayRecord, Score, progress_view, weekly_score};
use md_rewards::rewards::{
    ConfirmedFlag, DriverRecord, EmployerApproval, LeagueTier, Param, Period, RewardBudget, RewardError, RewardKind, RewardRule,
    RewardState, StepUp, Template, change_payout_details, employer_query, notification, propose,
};
use md_rewards::streaks::{DayStatus, local_day, streak};
use md_types::ids::{EventId, HouseholdId};
use md_types::money::Money;
use md_types::time::{Minutes, Timestamp};

type R = Result<(), Box<dyn Error>>;

const DAY: i64 = 86_400_000;
const WINDOW: Minutes = Minutes::new(48 * 60);

fn ts(days: i64) -> Timestamp {
    Timestamp::from_unix_millis(days * DAY)
}

fn full_day() -> DayRecord {
    DayRecord { scheduled: true, on_time: true, trip_with_trail: true, entries_reconciled: true, flag_free: true }
}

fn rule(published_day: i64, amount: i64) -> Result<RewardRule, RewardError> {
    Ok(RewardRule { kind: RewardKind::Goal, amount: Money::from_minor(amount), period: Period::new(ts(10), ts(17))?, published_at: ts(published_day) })
}

fn budget() -> Result<RewardBudget, RewardError> {
    RewardBudget::new(Period::new(ts(10), ts(17))?, Money::from_minor(100_000), Money::from_minor(30_000))
}

fn pending_entry(events: Vec<EventId>) -> Result<md_rewards::rewards::RewardEntry, Box<dyn Error>> {
    let p = propose(rule(5, 10_000)?, &budget()?, events, ts(17), ts(12))?;
    Ok(p.approve(EmployerApproval { approved_at: ts(18) }, WINDOW)?)
}

fn scores(n: usize, value: impl Fn(usize) -> u32) -> Vec<Score> {
    (0..n).map(|i| Score::from_basis_points(value(i))).collect()
}

/// A fixture week gives the score from exactly those four inputs per scheduled day; an unrecorded event adds nothing.
#[test]
fn rwd_01() {
    let mut week = vec![full_day(); 5];
    week.push(DayRecord { scheduled: false, ..full_day() }); // unscheduled day is ignored
    assert_eq!(weekly_score(&week), Some(Score::MAX));
    week[0] = DayRecord { trip_with_trail: false, ..full_day() };
    week[1] = DayRecord { on_time: false, entries_reconciled: false, ..full_day() };
    // 20 slots, 3 missing: 17/20
    assert_eq!(weekly_score(&week).map(Score::basis_points), Some(8_500));
    assert_eq!(weekly_score(&[]), None);
}

/// With 20 fixture weeks the baseline is the mean of the best 8; with 19 it is marked provisional.
#[test]
fn rwd_02() {
    let twenty = scores(20, |i| u32::try_from(i).unwrap_or(0) * 100);
    let b = Baseline::from_weeks(&twenty);
    // best 8 are 1200..1900, mean 1550
    assert_eq!(b.map(|b| b.value().basis_points()), Some(1_550));
    assert_eq!(b.map(|b| b.provisional()), Some(false));
    let nineteen = &twenty[..19];
    assert_eq!(Baseline::from_weeks(nineteen).map(|b| b.provisional()), Some(true));
    // only the last 20 weeks count
    let twentyone = scores(21, |i| if i == 0 { 10_000 } else { 100 });
    assert_eq!(Baseline::from_weeks(&twentyone).map(|b| b.value().basis_points()), Some(100));
}

/// A goal without driver acceptance does not exist; an accepted goal stores the acceptance time.
#[test]
fn rwd_03() -> R {
    let hh = HouseholdId::from_u128(1);
    let mut book = GoalBook::default();
    let proposal = GoalProposal::new(GoalId(1), hh, Metric::CleanDays, 5, ts(1))?;
    assert!(book.goals().is_empty());
    assert_eq!(GoalProposal::new(GoalId(2), hh, Metric::CleanDays, 0, ts(1)).err(), Some(GoalError::NoTarget));
    assert_eq!(proposal.clone().accept(ts(0)).err(), Some(GoalError::AcceptedBeforeProposed));
    let goal = proposal.accept(ts(2))?;
    assert_eq!(goal.accepted_at(), ts(2));
    book.add(goal);
    assert_eq!(book.goals().len(), 1);
    Ok(())
}

/// On day 1 the progress data returns the gap, goal progress and streak.
#[test]
fn rwd_04() -> R {
    let goal = GoalProposal::new(GoalId(1), HouseholdId::from_u128(1), Metric::CleanDays, 5, ts(1))?.accept(ts(2))?;
    let baseline = Baseline::from_weeks(&[Score::from_basis_points(6_000)]);
    let view = progress_view(&[full_day()], baseline, &[goal], 3);
    assert_eq!(view.gap_to_baseline, Some(4_000));
    assert!(view.baseline_provisional);
    assert_eq!(view.goals.len(), 1);
    assert_eq!((view.goals[0].current, view.goals[0].target, view.goals[0].reached), (1, 5, false));
    assert_eq!(view.streak, 3);
    Ok(())
}

/// A fixture with an off day, approved leave and a missed day gives the stated streak; a freeze is applied once per month automatically.
#[test]
fn rwd_05() {
    use DayStatus::{Excused, Met, Missed};
    let d = |day: i8| date(2026, 3, day);
    // met, off, leave (both excused), met = 2; the miss is frozen automatically; met = 3
    let days = [(d(1), Met), (d(2), Excused), (d(3), Excused), (d(4), Met), (d(5), Missed), (d(6), Met)];
    let s = streak(&days);
    assert_eq!((s.length, s.freezes_used_this_month), (3, 1));
    // a second miss in the same month breaks it
    let broken = [(d(1), Met), (d(2), Missed), (d(3), Missed), (d(4), Met)];
    assert_eq!(streak(&broken).length, 1);
    // a new month gets a fresh freeze
    let next = [(date(2026, 3, 30), Met), (date(2026, 3, 31), Missed), (date(2026, 4, 1), Missed), (date(2026, 4, 2), Met)];
    assert_eq!(streak(&next).length, 2);
}

/// A reward entry is pending until week close plus the window; a confirmed flag in the window cancels that goal's entry only.
#[test]
fn rwd_06() -> R {
    let (e1, e2) = (EventId::from_u128(1), EventId::from_u128(2));
    let a = pending_entry(vec![e1])?;
    let b = pending_entry(vec![e2])?;
    // week close day 17 + 48 h = day 19
    assert_eq!(a.state_at(ts(18), &[]), RewardState::Pending);
    assert_eq!(a.state_at(ts(19), &[]), RewardState::Payable);
    let flag = [ConfirmedFlag { event: e1, confirmed_at: ts(18) }];
    assert_eq!(a.state_at(ts(19), &flag), RewardState::Cancelled);
    assert_eq!(b.state_at(ts(19), &flag), RewardState::Payable);
    // a flag confirmed after the window does not cancel
    let late = [ConfirmedFlag { event: e1, confirmed_at: ts(20) }];
    assert_eq!(a.state_at(ts(21), &late), RewardState::Payable);
    Ok(())
}

/// A rule created after the period start is not applied to it; the driver can read stored rules from creation.
#[test]
fn rwd_07() -> R {
    let early = rule(5, 1_000)?;
    let late = rule(11, 1_000)?;
    assert!(early.applies_to_period());
    assert!(!late.applies_to_period());
    assert_eq!(propose(late, &budget()?, vec![], ts(17), ts(12)).err(), Some(RewardError::RuleNotApplicable));
    assert!(!early.readable_by_driver(ts(4)));
    assert!(early.readable_by_driver(ts(5)));
    Ok(())
}

/// A reward payout is recorded against the employer's budget only; a payout-detail change without step-up is refused.
#[test]
fn rwd_08() -> R {
    let b = budget()?;
    assert_eq!(b.fund(Money::from_minor(80_000), Money::from_minor(20_000))?, Money::ZERO);
    assert_eq!(b.fund(Money::from_minor(90_000), Money::from_minor(20_000)).err(), Some(RewardError::OverBudget));
    assert_eq!(b.fund(Money::ZERO, Money::from_minor(30_001)).err(), Some(RewardError::OverCap));
    assert_eq!(change_payout_details("new".into(), None).err(), Some(RewardError::StepUpRequired));
    assert_eq!(change_payout_details("new".into(), Some(StepUp { verified_at: ts(1) }))?, "new");
    Ok(())
}

/// Only listed templates are generated, locally; no template contains another driver's name or handle.
#[test]
fn rwd_09() {
    assert_eq!(Template::ALL.len(), 6);
    for t in Template::ALL {
        assert!(t.key().starts_with("rewards."));
        assert!(!t.key().contains("streak") && !t.key().contains("promotion"));
    }
    // parameters are numbers and amounts only: no text channel for a name or handle
    let n = notification(Template::RewardPaid, vec![Param::Amount(Money::from_minor(500)), Param::Count(1)]);
    assert_eq!(n.template.key(), "rewards.reward_paid");
}

/// An employer query returns only that employer's own driver's progress and rewards; the tier only while sharing is on.
#[test]
fn rwd_10() -> R {
    let (mine, other) = (HouseholdId::from_u128(1), HouseholdId::from_u128(2));
    let mut record = DriverRecord {
        employer: mine,
        progress: progress_view(&[full_day()], None, &[], 0),
        rewards: vec![pending_entry(vec![])?],
        tier: Some(LeagueTier(3)),
        share_tier: false,
    };
    assert_eq!(employer_query(other, &record).err(), Some(RewardError::NotYourDriver));
    assert_eq!(employer_query(mine, &record)?.tier, None);
    assert_eq!(employer_query(mine, &record)?.rewards.len(), 1);
    record.share_tier = true;
    assert_eq!(employer_query(mine, &record)?.tier, Some(LeagueTier(3)));
    Ok(())
}

/// The module emits a proposal and writes no money; money is written only after employer approval; a flag creates no debit of paid money.
#[test]
fn rwd_21() -> R {
    let e = EventId::from_u128(1);
    let proposal = propose(rule(5, 10_000)?, &budget()?, vec![e], ts(17), ts(12))?;
    // clean scheduled days, not raw ones
    assert!(full_day().is_clean());
    assert!(!DayRecord { flag_free: false, ..full_day() }.is_clean());
    let mut entry = proposal.approve(EmployerApproval { approved_at: ts(18) }, WINDOW)?;
    assert_eq!(entry.mark_paid(ts(18), &[]).err(), Some(RewardError::NotPayable));
    entry.mark_paid(ts(20), &[])?;
    // a flag after payment leaves paid money alone
    let flag = [ConfirmedFlag { event: e, confirmed_at: ts(21) }];
    assert_eq!(entry.state_at(ts(22), &flag), RewardState::Paid);
    assert_eq!(entry.amount, Money::from_minor(10_000));
    // the day boundary follows the local zone (RWD-20 support)
    let karachi = TimeZone::get("Asia/Karachi")?;
    let at = Timestamp::from_unix_millis(DAY - 3_600_000); // 23:00 UTC = 04:00 next day in Karachi
    assert_eq!(local_day(at, &karachi), Some(date(1970, 1, 2)));
    Ok(())
}

/// A threshold is accepted only when the driver's recorded data reaches it in 3-5 weeks at the recent rate.
#[test]
fn rwd_22() {
    assert_eq!(check_threshold(10, 10), Err(GoalError::Unreachable { weeks: 1 }));
    assert_eq!(check_threshold(20, 10), Err(GoalError::Unreachable { weeks: 2 }));
    assert_eq!(check_threshold(30, 10), Ok(()));
    assert_eq!(check_threshold(41, 10), Ok(()));
    assert_eq!(check_threshold(50, 10), Ok(()));
    assert_eq!(check_threshold(51, 10), Err(GoalError::Unreachable { weeks: 6 }));
    assert!(check_threshold(5, 0).is_err());
}
