//! Owner unit: md-ledger-book
//! Module `loans` of md-ledger: a loan's repayment plan (PAY-036) and its versions (PAY-037). Interest-free by construction: the plan only splits the principal.

use md_types::ids::EventId;
use md_types::money::Money;
use md_types::time::Timestamp;

use crate::book::{Amount, BookError, DriverRef, split};
use crate::rules::{Notice, NoticeQueue};

/// The most instalments one plan may hold (100 years of months).
const MAX_INSTALMENTS: u32 = 1200;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LoanError {
    #[error(transparent)]
    Book(#[from] BookError),
    #[error("a plan needs at least one instalment and at most {MAX_INSTALMENTS}")]
    BadInstalmentCount,
    #[error("the first instalment cannot come before the plan takes effect")]
    StartBeforeEffect,
    #[error("a plan change cannot reach into a closed period")]
    InClosedPeriod,
    #[error("a plan change needs a reason")]
    ReasonRequired,
}

/// A pay period by its running number; the calendar and cut times belong to the pay run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeriodIndex(u32);

impl PeriodIndex {
    pub const fn new(n: u32) -> Self {
        Self(n)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

/// What the employer configures at grant: an instalment amount or a number of instalments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terms {
    InstalmentAmount(Amount),
    Instalments(u32),
}

/// One version of the plan; versions are append-only and the earlier ones stay readable (PAY-037).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanVersion {
    pub version: u32,
    pub terms: Terms,
    /// The period of the first instalment of what this version schedules.
    pub first_period: PeriodIndex,
    /// Periods with no instalment; the schedule moves on to the next period.
    pub skip: Vec<PeriodIndex>,
    /// The first period this version governs; earlier instalments keep their earlier version.
    pub effective_from: PeriodIndex,
    pub reason: String,
    pub created_at: Timestamp,
}

/// A change the employer asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanChange {
    pub terms: Terms,
    pub first_period: PeriodIndex,
    pub skip: Vec<PeriodIndex>,
    pub effective_from: PeriodIndex,
    pub reason: String,
}

/// The instalment due in one period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Due {
    pub period: PeriodIndex,
    pub amount: Amount,
}

#[derive(Clone, Debug)]
pub struct Loan {
    id: EventId,
    driver: DriverRef,
    principal: Amount,
    versions: Vec<PlanVersion>,
}

impl Loan {
    /// A loan with its first plan version. Where the schedule starts is the plan's `first_period`.
    pub fn grant(id: EventId, driver: DriverRef, principal: Amount, terms: Terms, first_period: PeriodIndex, now: Timestamp) -> Result<Self, LoanError> {
        let v1 = PlanVersion { version: 1, terms, first_period, skip: Vec::new(), effective_from: first_period, reason: "granted".to_owned(), created_at: now };
        let loan = Self { id, driver, principal, versions: vec![v1] };
        loan.schedule(Money::ZERO, first_period)?;
        Ok(loan)
    }

    pub const fn id(&self) -> EventId {
        self.id
    }

    pub const fn driver(&self) -> DriverRef {
        self.driver
    }

    pub const fn principal(&self) -> Amount {
        self.principal
    }

    pub fn versions(&self) -> &[PlanVersion] {
        &self.versions
    }

    /// Adds a plan version effective from a still-open period; the driver is notified (PAY-037).
    pub fn change_plan(&mut self, change: PlanChange, open_from: PeriodIndex, now: Timestamp, notices: &mut NoticeQueue) -> Result<u32, LoanError> {
        if change.reason.trim().is_empty() {
            return Err(LoanError::ReasonRequired);
        }
        if change.effective_from < open_from {
            return Err(LoanError::InClosedPeriod);
        }
        let version = u32::try_from(self.versions.len() + 1).unwrap_or(u32::MAX);
        let reason = change.reason.clone();
        self.versions.push(PlanVersion { version, terms: change.terms, first_period: change.first_period, skip: change.skip, effective_from: change.effective_from, reason: change.reason, created_at: now });
        if let Err(e) = self.schedule(Money::ZERO, open_from) {
            self.versions.pop();
            return Err(e);
        }
        notices.push(Notice::PlanChanged { to: self.driver, loan: self.id, version, reason });
        Ok(version)
    }

    /// The instalments under the current version. Instalments before `open_from` are taken and never change;
    /// an early repayment of `early_repaid` lowers the last instalments first, and an instalment that reaches zero is gone.
    pub fn schedule(&self, early_repaid: Money, open_from: PeriodIndex) -> Result<Vec<Due>, LoanError> {
        let mut fixed: Vec<Due> = Vec::new();
        for v in &self.versions {
            if v.first_period < v.effective_from {
                return Err(LoanError::StartBeforeEffect);
            }
            fixed.retain(|d| d.period < v.effective_from);
            let scheduled: i64 = fixed.iter().map(|d| d.amount.minor()).sum();
            if let Ok(rest) = Amount::from_minor(self.principal.minor() - scheduled) {
                fixed.extend(build(rest, v)?);
            }
        }
        let mut left = early_repaid.minor().max(0);
        let mut out = Vec::with_capacity(fixed.len());
        for d in fixed.into_iter().rev() {
            let takes = if d.period < open_from { 0 } else { left.min(d.amount.minor()) };
            left -= takes;
            if let Ok(amount) = Amount::from_minor(d.amount.minor() - takes) {
                out.push(Due { period: d.period, amount });
            }
        }
        out.reverse();
        Ok(out)
    }

    /// The instalment due in `period`, zero when none.
    pub fn due_in(&self, period: PeriodIndex, early_repaid: Money, open_from: PeriodIndex) -> Result<Money, LoanError> {
        Ok(self.schedule(early_repaid, open_from)?.iter().find(|d| d.period == period).map_or(Money::ZERO, |d| d.amount.money()))
    }
}

/// `rest` split by the version's terms over its periods, the last instalment taking the remainder (PAY-004, PAY-036).
fn build(rest: Amount, v: &PlanVersion) -> Result<Vec<Due>, LoanError> {
    let amounts = match v.terms {
        Terms::Instalments(n) => {
            if n == 0 || n > MAX_INSTALMENTS {
                return Err(LoanError::BadInstalmentCount);
            }
            split(rest, n)?
        }
        Terms::InstalmentAmount(a) => {
            let count = (rest.minor() + a.minor() - 1) / a.minor();
            if count > i64::from(MAX_INSTALMENTS) {
                return Err(LoanError::BadInstalmentCount);
            }
            (0..count).map(|i| Amount::from_minor(a.minor().min(rest.minor() - i * a.minor()))).collect::<Result<Vec<_>, _>>()?
        }
    };
    let mut period = v.first_period.0;
    let mut due = Vec::with_capacity(amounts.len());
    for amount in amounts {
        while v.skip.contains(&PeriodIndex(period)) {
            period += 1;
        }
        due.push(Due { period: PeriodIndex(period), amount });
        period += 1;
    }
    Ok(due)
}
