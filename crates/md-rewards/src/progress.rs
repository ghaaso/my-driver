//! Owner unit: md-rewards
//! Weekly score (RWD-01) and the driver's progress view (RWD-04). Pure: events in, numbers out.

use crate::baselines::Baseline;
use crate::goals::{AcceptedGoal, GoalProgress};

/// A weekly score in basis points (0..=10_000): the mean of four per-scheduled-day rates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Score(u32);

impl Score {
    pub const MAX: Score = Score(10_000);

    /// Out-of-range values clamp to `MAX`; a score never exceeds 100 %.
    pub const fn from_basis_points(bp: u32) -> Self {
        if bp > 10_000 { Self::MAX } else { Self(bp) }
    }

    pub const fn basis_points(self) -> u32 {
        self.0
    }
}

/// What was recorded and checked for one day. A missing record is `false`, so it adds nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DayRecord {
    pub scheduled: bool,
    pub on_time: bool,
    pub trip_with_trail: bool,
    pub entries_reconciled: bool,
    pub flag_free: bool,
}

impl DayRecord {
    /// A clean scheduled day (RWD-21): scheduled, on time and without a flag.
    pub const fn is_clean(&self) -> bool {
        self.scheduled && self.on_time && self.flag_free
    }
}

/// RWD-01: four inputs, each a rate per scheduled day, quality weighted equal to volume.
/// `None` when no day was scheduled (nothing to rate). One floor division, so one rounding rule.
pub fn weekly_score(days: &[DayRecord]) -> Option<Score> {
    let scheduled: Vec<&DayRecord> = days.iter().filter(|d| d.scheduled).collect();
    let n = u64::try_from(scheduled.len()).ok().filter(|n| *n > 0)?;
    let hits: u64 = scheduled
        .iter()
        .map(|d| u64::from(d.on_time) + u64::from(d.trip_with_trail) + u64::from(d.entries_reconciled) + u64::from(d.flag_free))
        .sum();
    let bp = hits * 10_000 / (4 * n);
    Some(Score::from_basis_points(u32::try_from(bp).unwrap_or(10_000)))
}

/// RWD-04: what the driver sees from day one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressView {
    /// This week's score minus the baseline, in basis points; `None` until both exist.
    pub gap_to_baseline: Option<i32>,
    pub baseline_provisional: bool,
    pub goals: Vec<GoalProgress>,
    pub streak: u32,
}

/// Builds the view from this week's days so far. `clean_days` is derived from the same records.
pub fn progress_view(week_so_far: &[DayRecord], baseline: Option<Baseline>, goals: &[AcceptedGoal], streak: u32) -> ProgressView {
    let score = weekly_score(week_so_far);
    let gap_to_baseline = match (score, baseline) {
        (Some(s), Some(b)) => i32::try_from(s.basis_points()).ok().zip(i32::try_from(b.value().basis_points()).ok()).map(|(s, b)| s - b),
        _ => None,
    };
    let clean = u32::try_from(week_so_far.iter().filter(|d| d.is_clean()).count()).unwrap_or(u32::MAX);
    ProgressView {
        gap_to_baseline,
        baseline_provisional: baseline.is_some_and(|b| b.provisional()),
        goals: goals.iter().map(|g| g.progress(score, clean)).collect(),
        streak,
    }
}
