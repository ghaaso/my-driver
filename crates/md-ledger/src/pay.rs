//! Owner unit: md-ledger-pay
//! The one pure pay function (PAY-038, PAY-010): gross minus advance recovery, loan instalments, expense float and confirmed deductions
//! within the employer's floor, minus what was already paid. No IO, no clock: the phones and the server compute the same lines.

use md_types::ids::EventId;
use md_types::money::{Money, MoneyError};

use crate::handover::HandOver;
use crate::rounding::ratio;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PayError {
    #[error("money arithmetic overflowed")]
    Overflow,
    #[error("division by zero")]
    ZeroDivisor,
    #[error("an amount that must not be negative is negative")]
    NegativeAmount,
    #[error("the pay period is empty or ends before it starts")]
    BadPeriod,
    #[error("a day lies outside the pay period")]
    OutsidePeriod,
    #[error("two records for one day")]
    DuplicateDay,
    #[error("the period is already closed")]
    PeriodClosed,
    #[error("the period has not reached its cut time")]
    PeriodOpen,
    #[error("no run exists for that household and period")]
    NoRun,
    #[error("nothing to release")]
    NothingToRelease,
    #[error("a part payment must be above zero and below the net")]
    BadPart,
}

impl From<MoneyError> for PayError {
    fn from(_: MoneyError) -> Self {
        PayError::Overflow
    }
}

/// The employer's deduction floor: net pay is never taken below it. Zero is allowed; negative is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Floor(Money);

impl Floor {
    pub fn new(amount: Money) -> Result<Self, PayError> {
        if amount.minor() < 0 { Err(PayError::NegativeAmount) } else { Ok(Self(amount)) }
    }

    pub fn amount(&self) -> Money {
        self.0
    }
}

/// The rate a run used, snapshotted onto the run (PAY-031, G-24).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rate {
    /// Paid per approved hour; minutes are carried and rounded once, here.
    Hourly { per_hour: Money },
    /// A salary for `period_days` days, paid in proportion to the paid half-days handed over.
    Salary { per_period: Money, period_days: u32 },
}

impl Rate {
    pub fn base(&self, handover: &HandOver) -> Result<Money, PayError> {
        match *self {
            Rate::Hourly { per_hour } => ratio(per_hour, i64::from(handover.approved_minutes()?.get()), 60),
            Rate::Salary { per_period, period_days } => {
                ratio(per_period, i64::from(handover.paid_halves()), 2 * i64::from(period_days))
            }
        }
    }
}

/// Why a deduction may be taken (PAY-010).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegalBasis {
    Statute,
    ContractTerm,
    WrittenConsent,
    /// The employer confirmed it, with this evidence record.
    EmployerConfirmation(EventId),
}

/// Where a term came from; both parties see it on the payslip line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Flag(EventId),
    Grant(EventId),
    Plan { loan: EventId, version: u32 },
    Float(EventId),
    Payment(EventId),
}

/// The terms taken off gross, in the order the floor applies to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TermKind {
    AdvanceRecovery,
    LoanInstalment,
    ExpenseFloat,
    Deduction,
}

/// An amount due to the employer this run, or carried forward from an earlier one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Term {
    pub kind: TermKind,
    pub source: Source,
    pub amount: Money,
    pub basis: Option<LegalBasis>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeductionState {
    Proposed,
    Confirmed,
    Withdrawn,
}

/// A deduction a flag proposed (PAY-012). Only a confirmed one becomes a term.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deduction {
    pub flag: EventId,
    pub amount: Money,
    pub state: DeductionState,
    pub basis: LegalBasis,
}

/// A payment already made against this run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Payment {
    pub id: EventId,
    pub amount: Money,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gross {
    pub base: Money,
    pub rewards: Money,
    pub expenses: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayInput {
    pub gross: Gross,
    pub terms: Vec<Term>,
    pub deductions: Vec<Deduction>,
    pub paid: Vec<Payment>,
    /// `None`: no floor is set, so no confirmed deduction is taken (PAY-010); the other terms stop at zero net.
    pub floor: Option<Floor>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Base,
    Rewards,
    Expenses,
    Term(TermKind),
    Paid,
}

/// One payslip line. `applied` is what changed net pay; `carried` is the part held back by the floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PayLine {
    pub kind: LineKind,
    pub source: Option<Source>,
    pub basis: Option<LegalBasis>,
    pub amount: Money,
    pub applied: Money,
    pub carried: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayResult {
    pub lines: Vec<PayLine>,
    pub gross: Money,
    pub due: Money,
    /// Parts held back by the floor, each on its own term, for the next run.
    pub carry: Vec<Term>,
}

/// A recomputation that differs from the posted figure (signed mismatch event, then an integrity flag: OA-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mismatch {
    pub posted: Money,
    pub recomputed: Money,
}

fn non_negative(m: Money) -> Result<Money, PayError> {
    if m.minor() < 0 { Err(PayError::NegativeAmount) } else { Ok(m) }
}

pub fn compute(input: &PayInput) -> Result<PayResult, PayError> {
    let Gross { base, rewards, expenses } = input.gross;
    let mut gross = Money::ZERO;
    for m in [base, rewards, expenses] {
        gross = gross.checked_add(non_negative(m)?)?;
    }
    let earning = |kind, amount| PayLine { kind, source: None, basis: None, amount, applied: amount, carried: Money::ZERO };
    let mut lines = vec![earning(LineKind::Base, base), earning(LineKind::Rewards, rewards), earning(LineKind::Expenses, expenses)];

    let mut terms = input.terms.clone();
    terms.extend(input.deductions.iter().filter(|d| d.state == DeductionState::Confirmed).map(|d| Term {
        kind: TermKind::Deduction,
        source: Source::Flag(d.flag),
        amount: d.amount,
        basis: Some(d.basis),
    }));
    terms.sort_by_key(|t| t.kind); // stable: order within a kind is kept

    let floor = input.floor.map_or(Money::ZERO, |f| f.0);
    let mut net = gross;
    let mut carry = Vec::new();
    for t in terms {
        let headroom = if t.kind == TermKind::Deduction && input.floor.is_none() {
            Money::ZERO
        } else {
            net.checked_sub(floor)?.max(Money::ZERO)
        };
        let applied = non_negative(t.amount)?.min(headroom);
        let carried = t.amount.checked_sub(applied)?;
        net = net.checked_sub(applied)?;
        lines.push(PayLine { kind: LineKind::Term(t.kind), source: Some(t.source), basis: t.basis, amount: t.amount, applied, carried });
        if carried > Money::ZERO {
            carry.push(Term { amount: carried, ..t });
        }
    }

    let mut due = net;
    for p in &input.paid {
        non_negative(p.amount)?;
        due = due.checked_sub(p.amount)?;
        lines.push(PayLine {
            kind: LineKind::Paid,
            source: Some(Source::Payment(p.id)),
            basis: None,
            amount: p.amount,
            applied: p.amount,
            carried: Money::ZERO,
        });
    }
    Ok(PayResult { lines, gross, due, carry })
}

/// The driver's phone recomputes a posted run: a differing figure is returned for a signed mismatch event.
pub fn check_posted(posted_due: Money, input: &PayInput) -> Result<Option<Mismatch>, PayError> {
    let recomputed = compute(input)?.due;
    Ok((recomputed != posted_due).then_some(Mismatch { posted: posted_due, recomputed }))
}

/// Salary pro-rated to the last employed day, rounded once.
pub fn prorate(salary: Money, days_employed: u32, period_days: u32) -> Result<Money, PayError> {
    ratio(salary, i64::from(days_employed), i64::from(period_days))
}
