//! Owner unit: md-ledger-book
//! Module `advances` of md-ledger: the advance policy and requests (PAY-011, G-11..G-13) and the driver's advances-and-loans book (PAY-035).

use std::collections::BTreeMap;

use md_types::ids::EventId;
use md_types::money::Money;
use md_types::time::{Minutes, Timestamp};

use crate::book::{Account, Amount, Book, BookError, DriverRef, Period, Side, SignatureCheck};
use crate::rules::{Payments, balance_owed};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AdvanceError {
    #[error(transparent)]
    Book(#[from] BookError),
    #[error("advances are switched off")]
    Disabled,
    #[error("the driver already has an open request")]
    OpenRequest,
    #[error("the cooldown after the last advance has not passed")]
    Cooldown { until: Timestamp },
    #[error("nothing is available")]
    NothingAvailable,
    #[error("the amount is above what is available")]
    AboveAvailable { available: Money },
    #[error("an approval never exceeds the balance owed")]
    AboveBalanceOwed,
    #[error("no such request")]
    UnknownRequest,
    #[error("the request is not in a state that allows this")]
    WrongState,
    #[error("a rejection needs a reason of 1 to 512 characters")]
    ReasonLength,
}

/// The household's five advance settings; every one ships off (G-11).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AdvancePolicy {
    pub enabled: bool,
    pub absolute_cap: Money,
    /// The share of what the driver accrued in the period that may be advanced, in basis points.
    pub cap_bps: u32,
    pub cooldown: Minutes,
    /// Requests below this are for the employer's app to approve at once; zero is off.
    pub auto_approve_below: Money,
}

/// `max(0, min(balance owed, accrued x bps / 10000, absolute cap))` (G-11).
pub fn available(policy: &AdvancePolicy, balance_owed: Money, accrued: Money) -> Money {
    let share = i128::from(accrued.minor()) * i128::from(policy.cap_bps) / 10_000;
    let share = i64::try_from(share).unwrap_or(i64::MAX);
    Money::from_minor(balance_owed.minor().min(share).min(policy.absolute_cap.minor()).max(0))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequestState {
    Pending,
    Approved,
    /// The payout failed; the request stays open and can be tried again.
    Failed,
    Disbursed,
    Rejected { reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdvanceRequest {
    pub id: EventId,
    pub driver: DriverRef,
    pub amount: Amount,
    available_snapshot: Money,
    pub state: RequestState,
    pub requested_at: Timestamp,
    pub decided_at: Option<Timestamp>,
}

impl AdvanceRequest {
    /// What was available when the request was made; frozen on the request (G-12).
    pub const fn available_snapshot(&self) -> Money {
        self.available_snapshot
    }

    fn open(&self) -> bool {
        matches!(self.state, RequestState::Pending | RequestState::Approved | RequestState::Failed)
    }
}

pub struct Advances {
    policy: AdvancePolicy,
    requests: BTreeMap<EventId, AdvanceRequest>,
    last_disbursed: BTreeMap<DriverRef, Timestamp>,
}

impl Advances {
    pub fn new(policy: AdvancePolicy) -> Self {
        Self { policy, requests: BTreeMap::new(), last_disbursed: BTreeMap::new() }
    }

    /// The employer changes a setting; open requests keep the snapshot they were made with.
    pub fn set_policy(&mut self, policy: AdvancePolicy) {
        self.policy = policy;
    }

    pub fn get(&self, id: EventId) -> Option<&AdvanceRequest> {
        self.requests.get(&id)
    }

    /// A request, checked in a fixed order: switch, one open request, cooldown, then the amount against what is available (G-12).
    /// `amount` of `None` asks for everything available. Accrual is windowed to `pay_period` (G-11).
    // shortcut: accrual counts every credit to Wages payable in the period, reimbursements included; kind-tagged accrual, when out-of-pocket claims are common.
    pub fn request<V: SignatureCheck>(&mut self, book: &Book<V>, id: EventId, driver: DriverRef, amount: Option<Amount>, now: Timestamp, pay_period: Period) -> Result<&AdvanceRequest, AdvanceError> {
        if self.requests.contains_key(&id) {
            return self.requests.get(&id).ok_or(AdvanceError::UnknownRequest);
        }
        if !self.policy.enabled {
            return Err(AdvanceError::Disabled);
        }
        if self.requests.values().any(|r| r.driver == driver && r.open()) {
            return Err(AdvanceError::OpenRequest);
        }
        if let Some(last) = self.last_disbursed.get(&driver) {
            let until = last.checked_add(self.policy.cooldown).map_err(|_| BookError::Overflow)?;
            if now < until {
                return Err(AdvanceError::Cooldown { until });
            }
        }
        let accrued = book.turnover_in(Account::WagesPayable(driver), Side::Credit, pay_period)?;
        let avail = available(&self.policy, balance_owed(book, driver)?, accrued);
        let amount = match amount {
            Some(a) if a.money() <= avail => a,
            Some(_) => return Err(AdvanceError::AboveAvailable { available: avail }),
            None => Amount::new(avail).map_err(|_| AdvanceError::NothingAvailable)?,
        };
        let request = AdvanceRequest { id, driver, amount, available_snapshot: avail, state: RequestState::Pending, requested_at: now, decided_at: None };
        Ok(self.requests.entry(id).or_insert(request))
    }

    /// Approval re-checks only that the amount is never more than the balance owed; caps, cooldown and the switch are deliberately not re-applied (G-13).
    pub fn approve<V: SignatureCheck>(&mut self, book: &Book<V>, id: EventId, now: Timestamp) -> Result<&AdvanceRequest, AdvanceError> {
        let r = self.requests.get_mut(&id).ok_or(AdvanceError::UnknownRequest)?;
        if !matches!(r.state, RequestState::Pending | RequestState::Failed) {
            return Err(AdvanceError::WrongState);
        }
        if r.amount.money() > balance_owed(book, r.driver)? {
            return Err(AdvanceError::AboveBalanceOwed);
        }
        r.state = RequestState::Approved;
        r.decided_at = Some(now);
        Ok(r)
    }

    pub fn reject(&mut self, id: EventId, reason: &str, now: Timestamp) -> Result<(), AdvanceError> {
        let r = self.requests.get_mut(&id).ok_or(AdvanceError::UnknownRequest)?;
        if r.state != RequestState::Pending {
            return Err(AdvanceError::WrongState);
        }
        if reason.trim().is_empty() || reason.chars().count() > 512 {
            return Err(AdvanceError::ReasonLength);
        }
        r.state = RequestState::Rejected { reason: reason.to_owned() };
        r.decided_at = Some(now);
        Ok(())
    }

    /// The payout happened: the cooldown runs from the decision time of this request.
    pub fn disbursed(&mut self, id: EventId) -> Result<(), AdvanceError> {
        let r = self.requests.get_mut(&id).ok_or(AdvanceError::UnknownRequest)?;
        if r.state != RequestState::Approved {
            return Err(AdvanceError::WrongState);
        }
        r.state = RequestState::Disbursed;
        if let Some(at) = r.decided_at {
            self.last_disbursed.insert(r.driver, at);
        }
        Ok(())
    }

    /// The payout failed: no money moved, the request stays open for another try.
    pub fn failed(&mut self, id: EventId) -> Result<(), AdvanceError> {
        let r = self.requests.get_mut(&id).ok_or(AdvanceError::UnknownRequest)?;
        if r.state != RequestState::Approved {
            return Err(AdvanceError::WrongState);
        }
        r.state = RequestState::Failed;
        Ok(())
    }
}

// ---------------------------------------------------------------- PAY-035: the advances-and-loans book

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LendingKind {
    Advance,
    Loan,
}

/// One advance or loan: no interest or fee field exists (PAY-036).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LendingItem {
    pub id: EventId,
    pub kind: LendingKind,
    pub driver: DriverRef,
    pub amount: Amount,
    pub granted_on: Timestamp,
    /// The payment record that pays it out (PAY-032).
    pub disbursement: EventId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookLine {
    pub item: LendingItem,
    /// The receivable posts only when the disbursement posts (PAY-033).
    pub disbursed: bool,
    pub repayments: Vec<(EventId, Amount)>,
    pub outstanding: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverBook {
    pub lines: Vec<BookLine>,
    pub advances_outstanding: Money,
    pub loans_outstanding: Money,
}

#[derive(Default)]
pub struct Lending {
    items: Vec<LendingItem>,
}

impl Lending {
    pub fn register(&mut self, item: LendingItem) {
        if !self.items.iter().any(|i| i.id == item.id) {
            self.items.push(item);
        }
    }

    /// The driver's book: each advance and loan with its payout, repayments and outstanding balance (amount less repayments).
    /// The employer and the driver read the same book.
    pub fn book(&self, driver: DriverRef, payments: &Payments) -> Result<DriverBook, BookError> {
        let mut lines = Vec::new();
        let (mut advances_outstanding, mut loans_outstanding) = (Money::ZERO, Money::ZERO);
        for item in self.items.iter().filter(|i| i.driver == driver) {
            let disbursed = payments.posted(item.disbursement);
            let repayments = payments.repayments_to(item.id);
            let mut outstanding = Money::ZERO;
            if disbursed {
                outstanding = item.amount.money();
                for (_, a) in &repayments {
                    outstanding = outstanding.checked_sub(a.money())?;
                }
                let total = match item.kind {
                    LendingKind::Advance => &mut advances_outstanding,
                    LendingKind::Loan => &mut loans_outstanding,
                };
                *total = total.checked_add(outstanding)?;
            }
            lines.push(BookLine { item: *item, disbursed, repayments, outstanding });
        }
        Ok(DriverBook { lines, advances_outstanding, loans_outstanding })
    }
}
