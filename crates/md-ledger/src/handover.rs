//! Owner unit: md-ledger-pay
//! WF-35: what the workflow hands to pay for one period: approved hours, the day's class and the day's evidence flags.

use md_types::time::{Minutes, Timestamp};

use crate::pay::PayError;
use crate::pay_run::PayPeriod;

/// The evidence flags a day carries into pay (G-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvidenceFlag {
    MockGps,
    OutsideFence,
    ClockDrift,
    NoLocation,
    NoSelfie,
    Order,
}

/// A day's class (WF-09).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayClass {
    Rest,
    Holiday,
    Leave,
    Absent,
    Half,
    Present,
}

impl DayClass {
    /// Paid half-days: a full paid day is 2, a half day 1, an absent day 0.
    pub const fn paid_halves(self) -> u32 {
        match self {
            DayClass::Absent => 0,
            DayClass::Half => 1,
            DayClass::Rest | DayClass::Holiday | DayClass::Leave | DayClass::Present => 2,
        }
    }
}

/// One day as handed to pay. `day_start` is the instant the household's local day begins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayRecord {
    pub day_start: Timestamp,
    pub approved: Minutes,
    pub class: DayClass,
    pub flags: Vec<EvidenceFlag>,
}

/// The days of one pay period: sorted, one record per day, each inside the period.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandOver {
    period: PayPeriod,
    days: Vec<DayRecord>,
}

impl HandOver {
    pub fn new(period: PayPeriod, mut days: Vec<DayRecord>) -> Result<Self, PayError> {
        days.sort_by_key(|d| d.day_start);
        if days.iter().any(|d| !period.contains(d.day_start)) {
            return Err(PayError::OutsidePeriod);
        }
        if days.windows(2).any(|w| w[0].day_start == w[1].day_start) {
            return Err(PayError::DuplicateDay);
        }
        Ok(Self { period, days })
    }

    pub fn period(&self) -> PayPeriod {
        self.period
    }

    pub fn days(&self) -> &[DayRecord] {
        &self.days
    }

    pub fn flags_on(&self, day_start: Timestamp) -> &[EvidenceFlag] {
        self.days.iter().find(|d| d.day_start == day_start).map_or(&[], |d| &d.flags)
    }

    pub fn approved_minutes(&self) -> Result<Minutes, PayError> {
        self.days.iter().try_fold(Minutes::new(0), |acc, d| acc.checked_add(d.approved)).map_err(|_| PayError::Overflow)
    }

    pub fn paid_halves(&self) -> u32 {
        self.days.iter().map(|d| d.class.paid_halves()).sum()
    }
}
