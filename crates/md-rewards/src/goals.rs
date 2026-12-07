//! Owner unit: md-rewards
//! Goals (RWD-03): a goal exists only once the driver accepted a specific number; the acceptance time is stored.
//! Threshold sanity (RWD-22).

use crate::progress::Score;
use md_types::ids::HouseholdId;
use md_types::time::Timestamp;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GoalId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    /// Weekly score in basis points.
    WeeklyScore,
    /// Clean scheduled days in the week (RWD-21).
    CleanDays,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum GoalError {
    #[error("a goal needs a specific, non-zero target")]
    NoTarget,
    #[error("acceptance cannot come before the proposal")]
    AcceptedBeforeProposed,
    #[error("target reachable in {weeks} weeks at the recent rate, outside 3 to 5")]
    Unreachable { weeks: u32 },
}

/// The employer's proposal. It is not a goal: nothing reads it as one until accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalProposal {
    id: GoalId,
    household: HouseholdId,
    metric: Metric,
    target: u32,
    proposed_at: Timestamp,
}

/// A goal the driver accepted. Only `GoalProposal::accept` makes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceptedGoal {
    proposal: GoalProposal,
    accepted_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoalProgress {
    pub id: GoalId,
    pub current: u32,
    pub target: u32,
    pub reached: bool,
}

impl GoalProposal {
    pub fn new(id: GoalId, household: HouseholdId, metric: Metric, target: u32, proposed_at: Timestamp) -> Result<Self, GoalError> {
        if target == 0 {
            return Err(GoalError::NoTarget);
        }
        Ok(Self { id, household, metric, target, proposed_at })
    }

    pub fn accept(self, accepted_at: Timestamp) -> Result<AcceptedGoal, GoalError> {
        if accepted_at < self.proposed_at {
            return Err(GoalError::AcceptedBeforeProposed);
        }
        Ok(AcceptedGoal { proposal: self, accepted_at })
    }
}

impl AcceptedGoal {
    pub const fn id(&self) -> GoalId {
        self.proposal.id
    }

    pub const fn household(&self) -> HouseholdId {
        self.proposal.household
    }

    pub const fn accepted_at(&self) -> Timestamp {
        self.accepted_at
    }

    pub const fn target(&self) -> u32 {
        self.proposal.target
    }

    /// Progress derived from the week's recorded events: its score and its clean days.
    pub fn progress(&self, score: Option<Score>, clean_days: u32) -> GoalProgress {
        let current = match self.proposal.metric {
            Metric::WeeklyScore => score.map_or(0, Score::basis_points),
            Metric::CleanDays => clean_days,
        };
        GoalProgress { id: self.proposal.id, current, target: self.proposal.target, reached: current >= self.proposal.target }
    }
}

/// RWD-22: accepted only when the recent weekly rate reaches `target` in 3 to 5 weeks.
/// `recent_per_week` is what the driver's data gave per week (same unit as `target`).
pub fn check_threshold(target: u32, recent_per_week: u32) -> Result<(), GoalError> {
    if recent_per_week == 0 {
        return Err(GoalError::Unreachable { weeks: u32::MAX });
    }
    let weeks = target.div_ceil(recent_per_week);
    if (3..=5).contains(&weeks) { Ok(()) } else { Err(GoalError::Unreachable { weeks }) }
}

/// The goals that exist: only accepted ones are ever stored here.
#[derive(Clone, Debug, Default)]
pub struct GoalBook(Vec<AcceptedGoal>);

impl GoalBook {
    pub fn add(&mut self, goal: AcceptedGoal) {
        self.0.push(goal);
    }

    pub fn goals(&self) -> &[AcceptedGoal] {
        &self.0
    }
}
