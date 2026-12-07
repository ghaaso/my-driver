//! Owner unit: md-rewards
//! Rewards as pending ledger entries (RWD-06), rules and budget stored before the period (RWD-07),
//! employer-funded record-only payouts (RWD-08), the fixed notification set (RWD-09),
//! the employer's own-driver view (RWD-10) and the proposal-then-approval rule (RWD-21).
//! Pure: no money is written here. An approved proposal becomes a pending entry for the ledger to take.

use crate::progress::ProgressView;
use md_types::ids::{EventId, HouseholdId};
use md_types::money::{Money, MoneyError};
use md_types::time::{Minutes, TimeError, Timestamp};

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum RewardError {
    #[error("period must end after it starts")]
    BadPeriod,
    #[error("cap is above the budget")]
    CapAboveBudget,
    #[error("rule was published at or after the period start and does not apply to it")]
    RuleNotApplicable,
    #[error("amount is above the per-period cap")]
    OverCap,
    #[error("amount is above the remaining budget")]
    OverBudget,
    #[error("a payout-detail change needs a step-up")]
    StepUpRequired,
    #[error("only a payable entry can be marked paid")]
    NotPayable,
    #[error("this household is not the driver's employer")]
    NotYourDriver,
    #[error(transparent)]
    Money(#[from] MoneyError),
    #[error(transparent)]
    Time(#[from] TimeError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewardKind {
    Goal,
    Recognition,
    Milestone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    start: Timestamp,
    end: Timestamp,
}

impl Period {
    pub fn new(start: Timestamp, end: Timestamp) -> Result<Self, RewardError> {
        if end <= start { Err(RewardError::BadPeriod) } else { Ok(Self { start, end }) }
    }

    pub const fn start(&self) -> Timestamp {
        self.start
    }
}

/// One reward rule, stored with the time it was published (RWD-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RewardRule {
    pub kind: RewardKind,
    pub amount: Money,
    pub period: Period,
    pub published_at: Timestamp,
}

impl RewardRule {
    /// A rule created at or after the period start is not applied to that period.
    pub fn applies_to_period(&self) -> bool {
        self.published_at < self.period.start
    }

    /// The driver reads a rule from the moment it is created.
    pub fn readable_by_driver(&self, now: Timestamp) -> bool {
        self.published_at <= now
    }
}

/// The employer's budget and per-period cap for one period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RewardBudget {
    period: Period,
    budget: Money,
    cap: Money,
}

impl RewardBudget {
    pub fn new(period: Period, budget: Money, cap: Money) -> Result<Self, RewardError> {
        if cap > budget { Err(RewardError::CapAboveBudget) } else { Ok(Self { period, budget, cap }) }
    }

    /// RWD-08: a payout is recorded against the employer's budget only. Returns the budget left.
    pub fn fund(&self, already_spent: Money, amount: Money) -> Result<Money, RewardError> {
        if amount > self.cap {
            return Err(RewardError::OverCap);
        }
        let spent = already_spent.checked_add(amount)?;
        if spent > self.budget {
            return Err(RewardError::OverBudget);
        }
        Ok(self.budget.checked_sub(spent)?)
    }
}

/// A risk-based step-up the device already verified (PIN or biometric).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepUp {
    pub verified_at: Timestamp,
}

/// RWD-08: payout details change only with a step-up.
pub fn change_payout_details(new: String, step_up: Option<StepUp>) -> Result<String, RewardError> {
    step_up.map(|_| new).ok_or(RewardError::StepUpRequired)
}

/// A flag the employer confirmed (status confirmed, WF-33) on one underlying event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfirmedFlag {
    pub event: EventId,
    pub confirmed_at: Timestamp,
}

/// A reward that was earned but not yet approved. It carries no money entry: approving it is the only way to get one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RewardProposal {
    rule: RewardRule,
    events: Vec<EventId>,
    week_close: Timestamp,
}

/// The employer's approval (RWD-21: never an automatic payout).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmployerApproval {
    pub approved_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewardState {
    Pending,
    Payable,
    Paid,
    Cancelled,
}

/// One pending ledger entry for one earned reward (RWD-06).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RewardEntry {
    pub kind: RewardKind,
    pub amount: Money,
    events: Vec<EventId>,
    hold_ends_at: Timestamp,
    paid_at: Option<Timestamp>,
}

/// Proposes a reward for `rule` earned on `events`; `now` comes from the injected clock.
pub fn propose(rule: RewardRule, budget: &RewardBudget, events: Vec<EventId>, week_close: Timestamp, now: Timestamp) -> Result<RewardProposal, RewardError> {
    if !rule.applies_to_period() || rule.published_at > now {
        return Err(RewardError::RuleNotApplicable);
    }
    if rule.amount > budget.cap {
        return Err(RewardError::OverCap);
    }
    Ok(RewardProposal { rule, events, week_close })
}

impl RewardProposal {
    /// Only an employer approval turns a proposal into an entry. `flag_window` is the flag-review window.
    pub fn approve(self, _approval: EmployerApproval, flag_window: Minutes) -> Result<RewardEntry, RewardError> {
        let hold_ends_at = self.week_close.checked_add(flag_window)?;
        Ok(RewardEntry { kind: self.rule.kind, amount: self.rule.amount, events: self.events, hold_ends_at, paid_at: None })
    }
}

impl RewardEntry {
    /// Pending until week close plus the window; a confirmed flag inside the window on this entry's events
    /// cancels this entry only. Paid money is never debited by a flag.
    pub fn state_at(&self, now: Timestamp, flags: &[ConfirmedFlag]) -> RewardState {
        if self.paid_at.is_some() {
            return RewardState::Paid;
        }
        if flags.iter().any(|f| self.events.contains(&f.event) && f.confirmed_at <= self.hold_ends_at) {
            RewardState::Cancelled
        } else if now >= self.hold_ends_at {
            RewardState::Payable
        } else {
            RewardState::Pending
        }
    }

    pub fn mark_paid(&mut self, now: Timestamp, flags: &[ConfirmedFlag]) -> Result<(), RewardError> {
        if self.state_at(now, flags) != RewardState::Payable {
            return Err(RewardError::NotPayable);
        }
        self.paid_at = Some(now);
        Ok(())
    }
}

/// RWD-09: the fixed set. Nothing else is generated; no streak-at-risk, no promotion zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template {
    WeeklyResult,
    GoalReached,
    RewardPending,
    RewardPaid,
    EmployerWeeklySummary,
    RewardDueForApproval,
}

impl Template {
    pub const ALL: [Template; 6] = [
        Template::WeeklyResult,
        Template::GoalReached,
        Template::RewardPending,
        Template::RewardPaid,
        Template::EmployerWeeklySummary,
        Template::RewardDueForApproval,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Template::WeeklyResult => "rewards.weekly_result",
            Template::GoalReached => "rewards.goal_reached",
            Template::RewardPending => "rewards.reward_pending",
            Template::RewardPaid => "rewards.reward_paid",
            Template::EmployerWeeklySummary => "rewards.employer_weekly_summary",
            Template::RewardDueForApproval => "rewards.reward_due_for_approval",
        }
    }
}

/// A parameter is a number or an amount, never text, so no name or handle can ride along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Param {
    Count(u32),
    Amount(Money),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    pub template: Template,
    pub params: Vec<Param>,
}

/// Generated on the device from synced data; the shell turns key plus parameters into words.
pub fn notification(template: Template, params: Vec<Param>) -> Notification {
    Notification { template, params }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeagueTier(pub u8);

/// What is stored about one driver on the phone, with the household that employs them.
#[derive(Clone, Debug)]
pub struct DriverRecord {
    pub employer: HouseholdId,
    pub progress: ProgressView,
    pub rewards: Vec<RewardEntry>,
    pub tier: Option<LeagueTier>,
    pub share_tier: bool,
}

#[derive(Clone, Debug)]
pub struct EmployerView<'a> {
    pub progress: &'a ProgressView,
    pub rewards: &'a [RewardEntry],
    pub tier: Option<LeagueTier>,
}

/// RWD-10: an employer sees only their own driver, and the league tier only while sharing is on.
pub fn employer_query(employer: HouseholdId, record: &DriverRecord) -> Result<EmployerView<'_>, RewardError> {
    if record.employer != employer {
        return Err(RewardError::NotYourDriver);
    }
    Ok(EmployerView { progress: &record.progress, rewards: &record.rewards, tier: record.tier.filter(|_| record.share_tier) })
}
