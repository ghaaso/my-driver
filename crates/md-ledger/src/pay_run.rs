//! Owner unit: md-ledger-pay
//! Pay periods and runs: one run per household and period, numbered revisions, rate snapshot, stale marker for late data, period close with a
//! carried-forward balance, the 90-day archive move, the record-only release (PAY-009), the rail payout row (PAY-017) and the period statement (PAY-044).

use std::collections::{BTreeMap, BTreeSet};

use md_types::ids::{EventId, HouseholdId};
use md_types::money::Money;
use md_types::time::Timestamp;

use crate::handover::{DayRecord, HandOver};
use crate::pay::{Deduction, Floor, PayError, PayInput, PayLine, PayResult, Payment, Rate, Term, compute};
use crate::ports::{PaymentRail, PaymentRailError, PaymentReceipt};

const HOUR_MS: i64 = 3_600_000;
/// Data that lands more than this after its device time is late (G-05).
pub const LATE_SYNC_MS: i64 = 24 * HOUR_MS;
/// Closed periods leave the phone after this long (PAY-021, D-45).
pub const PHONE_KEEP_MS: i64 = 90 * 24 * HOUR_MS;

/// An employer-set period: `from` (inclusive) to its explicit cut time (exclusive), both in UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PayPeriod {
    from: Timestamp,
    cut: Timestamp,
}

impl PayPeriod {
    pub fn new(from: Timestamp, cut: Timestamp) -> Result<Self, PayError> {
        if from < cut { Ok(Self { from, cut }) } else { Err(PayError::BadPeriod) }
    }

    /// The cut given as the household's local wall time; `zone_offset_minutes` is local minus UTC.
    pub fn with_local_cut(from: Timestamp, cut_local: Timestamp, zone_offset_minutes: i32) -> Result<Self, PayError> {
        let cut = cut_local.unix_millis().checked_sub(i64::from(zone_offset_minutes) * 60_000).ok_or(PayError::Overflow)?;
        Self::new(from, Timestamp::from_unix_millis(cut))
    }

    pub fn from(&self) -> Timestamp {
        self.from
    }

    pub fn cut(&self) -> Timestamp {
        self.cut
    }

    pub fn contains(&self, t: Timestamp) -> bool {
        self.from <= t && t < self.cut
    }

    pub fn is_closed_at(&self, now: Timestamp) -> bool {
        now >= self.cut
    }
}

/// A record that reached a device-synced store: when the device made it and when it arrived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LateData {
    pub device_time: Timestamp,
    pub arrived: Timestamp,
}

impl LateData {
    /// Landed more than 24 h after device time (the late-sync audit).
    pub fn is_late(&self) -> bool {
        self.arrived.unix_millis().saturating_sub(self.device_time.unix_millis()) > LATE_SYNC_MS
    }

    /// It describes a day of `period` but arrived once the window was closed.
    pub fn touches_closed(&self, period: &PayPeriod) -> bool {
        period.contains(self.device_time) && period.is_closed_at(self.arrived)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunInput {
    pub household: HouseholdId,
    pub handover: HandOver,
    pub rate: Rate,
    pub rewards: Money,
    pub expenses: Money,
    pub terms: Vec<Term>,
    pub deductions: Vec<Deduction>,
    pub paid: Vec<Payment>,
    pub floor: Option<Floor>,
}

impl RunInput {
    /// The pay function's input; the same over an open period gives the "pay so far" preview.
    pub fn pay_input(&self, carried: &[Term]) -> Result<PayInput, PayError> {
        let mut terms = carried.to_vec();
        terms.extend_from_slice(&self.terms);
        Ok(PayInput {
            gross: crate::pay::Gross { base: self.rate.base(&self.handover)?, rewards: self.rewards, expenses: self.expenses },
            terms,
            deductions: self.deductions.clone(),
            paid: self.paid.clone(),
            floor: self.floor,
        })
    }
}

/// One revision of a run. Never changed after it is made: a later rate change leaves it as it was (PAY-031).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayRun {
    pub household: HouseholdId,
    pub period: PayPeriod,
    pub revision: u32,
    pub rate: Rate,
    pub days: Vec<DayRecord>,
    pub result: PayResult,
}

impl PayRun {
    /// The evidence flags of one day (G-02).
    pub fn flags_on(&self, day_start: Timestamp) -> &[crate::handover::EvidenceFlag] {
        self.days.iter().find(|d| d.day_start == day_start).map_or(&[], |d| &d.flags)
    }

    fn same_body(&self, other: &PayRun) -> bool {
        (self.rate, &self.days, &self.result) == (other.rate, &other.days, &other.result)
    }
}

type Key = (HouseholdId, PayPeriod);

/// A closed period's runs, moved off the phone to the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Archived {
    pub household: HouseholdId,
    pub period: PayPeriod,
    pub revisions: Vec<PayRun>,
}

/// The runs a device holds, plus the projections it keeps after closed periods leave (carried balance, closed set).
#[derive(Debug, Default)]
pub struct PayRuns {
    runs: BTreeMap<Key, Vec<PayRun>>,
    closed: BTreeSet<Key>,
    stale: BTreeSet<Key>,
    carried: BTreeMap<HouseholdId, Vec<Term>>,
}

impl PayRuns {
    /// Runs the period: the same figures again return the existing revision; changed figures make revision n+1.
    pub fn run(&mut self, input: &RunInput) -> Result<&PayRun, PayError> {
        let key = (input.household, input.handover.period());
        if self.closed.contains(&key) {
            return Err(PayError::PeriodClosed);
        }
        let result = compute(&input.pay_input(self.carried(input.household))?)?;
        let mut run = PayRun {
            household: input.household,
            period: key.1,
            revision: 1,
            rate: input.rate,
            days: input.handover.days().to_vec(),
            result,
        };
        let revisions = self.runs.entry(key).or_default();
        if let Some(last) = revisions.last() {
            if last.same_body(&run) {
                return revisions.last().ok_or(PayError::NoRun);
            }
            run.revision = last.revision + 1;
            self.stale.remove(&key); // the new revision has read the late data
        }
        revisions.push(run);
        revisions.last().ok_or(PayError::NoRun)
    }

    pub fn revision(&self, household: HouseholdId, period: PayPeriod, n: u32) -> Option<&PayRun> {
        self.runs.get(&(household, period))?.iter().find(|r| r.revision == n)
    }

    pub fn latest(&self, household: HouseholdId, period: PayPeriod) -> Option<&PayRun> {
        self.runs.get(&(household, period))?.last()
    }

    /// Marks every window of the household that the late record touches; returns how many.
    pub fn note_late(&mut self, household: HouseholdId, late: &LateData) -> usize {
        let hit: Vec<Key> = self.runs.keys().filter(|(h, p)| *h == household && late.touches_closed(p)).copied().collect();
        self.stale.extend(hit.iter().copied());
        hit.len()
    }

    pub fn is_stale(&self, household: HouseholdId, period: PayPeriod) -> bool {
        self.stale.contains(&(household, period))
    }

    /// Closes a period at or after its cut: the latest revision's held-back terms become the carried-forward balance.
    pub fn close(&mut self, household: HouseholdId, period: PayPeriod, now: Timestamp) -> Result<(), PayError> {
        if !period.is_closed_at(now) {
            return Err(PayError::PeriodOpen);
        }
        let carry = self.latest(household, period).ok_or(PayError::NoRun)?.result.carry.clone();
        self.carried.insert(household, carry);
        self.closed.insert((household, period));
        Ok(())
    }

    pub fn carried(&self, household: HouseholdId) -> &[Term] {
        self.carried.get(&household).map_or(&[], Vec::as_slice)
    }

    /// Moves closed periods older than 90 days off the phone. The balances and the closed marks stay as projections.
    pub fn archive_old(&mut self, now: Timestamp) -> Vec<Archived> {
        let old: Vec<Key> = self
            .closed
            .iter()
            .filter(|(_, p)| now.unix_millis().saturating_sub(p.cut().unix_millis()) >= PHONE_KEEP_MS)
            .copied()
            .collect();
        old.into_iter()
            .filter_map(|k| self.runs.remove(&k).map(|revisions| Archived { household: k.0, period: k.1, revisions }))
            .collect()
    }

    /// Puts a fetched archive back.
    pub fn restore(&mut self, a: Archived) {
        self.runs.insert((a.household, a.period), a.revisions);
    }
}

/// The accounts a release moves between (record-only: the money moves outside the app, UR-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acct {
    WagesPayable,
    Pending,
    PaidOut,
}

/// One posted entry of a release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: Acct,
    pub to: Acct,
    pub amount: Money,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    Paid { receipt: PaymentReceipt },
    Partly { receipt: PaymentReceipt, paid: Money, back: Money },
    Voided,
}

/// A net reserved as a pending payable. Resolving it consumes it, so it cannot resolve twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingRelease {
    household: HouseholdId,
    period: PayPeriod,
    net: Money,
}

impl PendingRelease {
    pub fn reserve(run: &PayRun) -> Result<(Self, Move), PayError> {
        let net = run.result.due;
        if net <= Money::ZERO {
            return Err(PayError::NothingToRelease);
        }
        let hold = Move { from: Acct::WagesPayable, to: Acct::Pending, amount: net };
        Ok((Self { household: run.household, period: run.period, net }, hold))
    }

    pub fn net(&self) -> Money {
        self.net
    }

    /// Recorded paid: the rail's receipt is the proof, so a failed payout cannot reach here.
    pub fn pay(self, receipt: PaymentReceipt) -> (Settled, Vec<Move>) {
        (Settled::Paid { receipt }, vec![Move { from: Acct::Pending, to: Acct::PaidOut, amount: self.net }])
    }

    /// Partly paid: the rest goes back to payable.
    pub fn pay_part(self, receipt: PaymentReceipt, paid: Money) -> Result<(Settled, Vec<Move>), PayError> {
        if paid <= Money::ZERO || paid >= self.net {
            return Err(PayError::BadPart);
        }
        let back = self.net.checked_sub(paid)?;
        let moves = vec![
            Move { from: Acct::Pending, to: Acct::PaidOut, amount: paid },
            Move { from: Acct::Pending, to: Acct::WagesPayable, amount: back },
        ];
        Ok((Settled::Partly { receipt, paid, back }, moves))
    }

    pub fn void(self) -> (Settled, Vec<Move>) {
        (Settled::Voided, vec![Move { from: Acct::Pending, to: Acct::WagesPayable, amount: self.net }])
    }

    pub fn hold(self, reason: String, max_age_ms: i64, at: Timestamp) -> HeldRelease {
        HeldRelease { pending: self, reason, max_age_ms, since: at }
    }
}

/// A pending item left open with a reason and a maximum age.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldRelease {
    pending: PendingRelease,
    reason: String,
    max_age_ms: i64,
    since: Timestamp,
}

/// Raised once a hold is older than its maximum age: the employer is prompted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldExpired {
    pub household: HouseholdId,
    pub period: PayPeriod,
    pub reason: String,
    pub age_ms: i64,
}

impl HeldRelease {
    pub fn expired(&self, now: Timestamp) -> Option<HoldExpired> {
        let age_ms = now.unix_millis().saturating_sub(self.since.unix_millis());
        (age_ms > self.max_age_ms).then(|| HoldExpired {
            household: self.pending.household,
            period: self.pending.period,
            reason: self.reason.clone(),
            age_ms,
        })
    }

    pub fn resume(self) -> PendingRelease {
        self.pending
    }
}

/// A money row of the book: one per payout key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoneyRow {
    pub key: EventId,
    pub payee: String,
    pub amount: Money,
}

#[derive(Debug, Default)]
pub struct MoneyRows(Vec<MoneyRow>);

impl MoneyRows {
    pub fn rows(&self) -> &[MoneyRow] {
        &self.0
    }

    /// Pays through the rail with `key` as the idempotency key. A failure leaves no row; a retry with the same key adds none.
    pub fn payout<P: PaymentRail>(&mut self, rail: &P, payee: &str, amount: Money, key: EventId) -> Result<PaymentReceipt, PaymentRailError> {
        let receipt = rail.pay(payee, amount, key)?;
        if self.0.iter().all(|r| r.key != key) {
            self.0.push(MoneyRow { key, payee: payee.to_owned(), amount });
        }
        Ok(receipt)
    }
}

/// What the employer sends the driver at period end: every payslip line, the payments and the balances.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub household: HouseholdId,
    pub period: PayPeriod,
    pub revision: u32,
    pub lines: Vec<PayLine>,
    pub payments: Vec<Payment>,
    pub advance_balance: Money,
    pub loan_balance: Money,
}

/// The driver's only two answers; there is no text field (D-42).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Confirmed,
    NotConfirmed,
}

/// The answer to one statement, ready to be signed as the driver's event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatementAnswer {
    pub household: HouseholdId,
    pub period: PayPeriod,
    pub revision: u32,
    pub answer: Answer,
}

/// The one item "Not confirmed" puts in the employer's daily digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DigestItem {
    pub household: HouseholdId,
    pub period: PayPeriod,
}

impl Statement {
    pub fn new(run: &PayRun, payments: Vec<Payment>, advance_balance: Money, loan_balance: Money) -> Self {
        Self {
            household: run.household,
            period: run.period,
            revision: run.revision,
            lines: run.result.lines.clone(),
            payments,
            advance_balance,
            loan_balance,
        }
    }

    pub fn answer(&self, answer: Answer) -> StatementAnswer {
        StatementAnswer { household: self.household, period: self.period, revision: self.revision, answer }
    }
}

impl StatementAnswer {
    pub fn digest_item(&self) -> Option<DigestItem> {
        (self.answer == Answer::NotConfirmed).then_some(DigestItem { household: self.household, period: self.period })
    }
}
