//! Owner unit: md-x-ffi-session
//! Exports of the pay actions of md-core (`md_core::x_pay`) that had no FFI form: the driver's pay check (a different figure becomes
//! a signed mismatch event, PAY-038), the statement answer (PAY-044) and the owner's reward budget and reward (RWD-06, RWD-07,
//! RWD-08), with flat records for `PayInput`, `Statement` and the reward input. Each export builds and signs through md-core and
//! applies through the session, so an upload is queued. Everything from the shell is untrusted: ids are 16 bytes, codes are
//! range-checked, lists are bounded, a bad value is `FfiError`, never a panic.
// An export takes the session parts the shell passes, then the record's own parts.
#![allow(clippy::too_many_arguments)]

use std::sync::Arc;

use md_core::x_pay as xp;
use md_ledger::pay::{Deduction, DeductionState, Floor, Gross, LegalBasis, LineKind, PayInput, PayLine, Payment, Source, Term, TermKind};
use md_ledger::pay_run::{Answer, PayPeriod, Statement};
use md_records::envelope::TimeFields;
use md_rewards::rewards::RewardKind;
use md_types::ids::{DeviceId, EventId, HouseholdId};
use md_types::money::Money;
use md_types::time::{Minutes, Timestamp};

use crate::bindings::{FfiActor, FfiTimes, Session, actor, bad, core_err, id128, lock};
use crate::bridge::{SecureKeyStoreBridge, SecureKeyStoreFfi};
use crate::errors::{FfiError, guard};

/// The most items one list of an input carries.
const MAX_ITEMS: usize = 1_000;

/// Where a term or line came from: `kind` 0 flag, 1 grant, 2 plan (`id` the loan, `version` its plan version), 3 float, 4 payment.
#[derive(uniffi::Record)]
pub struct FfiPaySource {
    pub kind: u8,
    pub id: Vec<u8>,
    pub version: u32,
}

/// Why a deduction may be taken: `kind` 0 statute, 1 contract term, 2 written consent, 3 employer confirmation (`evidence` is its 16-byte record id; empty otherwise).
#[derive(uniffi::Record)]
pub struct FfiLegalBasis {
    pub kind: u8,
    pub evidence: Vec<u8>,
}

/// A term taken off gross; `kind` 0 advance recovery, 1 loan instalment, 2 expense float, 3 deduction.
#[derive(uniffi::Record)]
pub struct FfiPayTerm {
    pub kind: u8,
    pub source: FfiPaySource,
    pub amount_minor: i64,
    pub basis: Option<FfiLegalBasis>,
}

/// A deduction a flag proposed; `state` 0 proposed, 1 confirmed, 2 withdrawn.
#[derive(uniffi::Record)]
pub struct FfiPayDeduction {
    pub flag: Vec<u8>,
    pub amount_minor: i64,
    pub state: u8,
    pub basis: FfiLegalBasis,
}

#[derive(uniffi::Record)]
pub struct FfiPayPayment {
    pub id: Vec<u8>,
    pub amount_minor: i64,
}

/// The inputs of the one pay function; `floor_minor` is `None` when no floor is set.
#[derive(uniffi::Record)]
pub struct FfiPayInput {
    pub base_minor: i64,
    pub rewards_minor: i64,
    pub expenses_minor: i64,
    pub terms: Vec<FfiPayTerm>,
    pub deductions: Vec<FfiPayDeduction>,
    pub paid: Vec<FfiPayPayment>,
    pub floor_minor: Option<i64>,
}

/// One payslip line; `kind` 0 base, 1 rewards, 2 expenses, 3 to 6 the term kinds (advance recovery .. deduction), 7 paid.
#[derive(uniffi::Record)]
pub struct FfiPayLine {
    pub kind: u8,
    pub source: Option<FfiPaySource>,
    pub basis: Option<FfiLegalBasis>,
    pub amount_minor: i64,
    pub applied_minor: i64,
    pub carried_minor: i64,
}

/// A period statement as the driver sees it.
#[derive(uniffi::Record)]
pub struct FfiStatement {
    pub household: Vec<u8>,
    pub period_from_unix_ms: i64,
    pub period_cut_unix_ms: i64,
    pub revision: u32,
    pub lines: Vec<FfiPayLine>,
    pub payments: Vec<FfiPayPayment>,
    pub advance_balance_minor: i64,
    pub loan_balance_minor: i64,
}

/// One rule of a reward budget: id, metric code, threshold and the reward.
#[derive(uniffi::Record)]
pub struct FfiBudgetRule {
    pub id: u64,
    pub metric: u8,
    pub threshold: u32,
    pub reward_minor: i64,
}

/// What the employer approves: one earned reward; `kind` 0 goal, 1 recognition, 2 milestone.
#[derive(uniffi::Record)]
pub struct FfiRewardInput {
    pub id: Vec<u8>,
    pub goal: Option<u64>,
    pub kind: u8,
    pub amount_minor: i64,
    pub events: Vec<Vec<u8>>,
    pub week_close_unix_ms: i64,
    pub flag_window_minutes: u32,
}

fn event(b: &[u8]) -> Result<EventId, FfiError> {
    Ok(EventId::from_u128(id128(b)?))
}

fn bounded<T>(v: &[T]) -> Result<(), FfiError> {
    if v.len() > MAX_ITEMS { Err(bad("too many items")) } else { Ok(()) }
}

fn source_of(s: &FfiPaySource) -> Result<Source, FfiError> {
    let id = event(&s.id)?;
    Ok(match s.kind {
        0 => Source::Flag(id),
        1 => Source::Grant(id),
        2 => Source::Plan { loan: id, version: s.version },
        3 => Source::Float(id),
        4 => Source::Payment(id),
        _ => return Err(bad("an unknown source kind")),
    })
}

fn basis_of(b: &FfiLegalBasis) -> Result<LegalBasis, FfiError> {
    Ok(match b.kind {
        0 => LegalBasis::Statute,
        1 => LegalBasis::ContractTerm,
        2 => LegalBasis::WrittenConsent,
        3 => LegalBasis::EmployerConfirmation(event(&b.evidence)?),
        _ => return Err(bad("an unknown legal basis")),
    })
}

fn term_kind(code: u8) -> Result<TermKind, FfiError> {
    Ok(match code {
        0 => TermKind::AdvanceRecovery,
        1 => TermKind::LoanInstalment,
        2 => TermKind::ExpenseFloat,
        3 => TermKind::Deduction,
        _ => return Err(bad("an unknown term kind")),
    })
}

fn money(minor: i64) -> Money {
    Money::from_minor(minor)
}

fn payments_of(p: &[FfiPayPayment]) -> Result<Vec<Payment>, FfiError> {
    bounded(p)?;
    p.iter().map(|p| Ok(Payment { id: event(&p.id)?, amount: money(p.amount_minor) })).collect()
}

/// The flat input as the domain's `PayInput`.
fn pay_input(i: &FfiPayInput) -> Result<PayInput, FfiError> {
    bounded(&i.terms)?;
    bounded(&i.deductions)?;
    let terms = i
        .terms
        .iter()
        .map(|t| Ok(Term { kind: term_kind(t.kind)?, source: source_of(&t.source)?, amount: money(t.amount_minor), basis: t.basis.as_ref().map(basis_of).transpose()? }))
        .collect::<Result<_, FfiError>>()?;
    let deductions = i
        .deductions
        .iter()
        .map(|d| {
            let state = match d.state {
                0 => DeductionState::Proposed,
                1 => DeductionState::Confirmed,
                2 => DeductionState::Withdrawn,
                _ => return Err(bad("an unknown deduction state")),
            };
            Ok(Deduction { flag: event(&d.flag)?, amount: money(d.amount_minor), state, basis: basis_of(&d.basis)? })
        })
        .collect::<Result<_, FfiError>>()?;
    Ok(PayInput {
        gross: Gross { base: money(i.base_minor), rewards: money(i.rewards_minor), expenses: money(i.expenses_minor) },
        terms,
        deductions,
        paid: payments_of(&i.paid)?,
        floor: i.floor_minor.map(|f| Floor::new(money(f)).map_err(bad)).transpose()?,
    })
}

fn line_of(l: &FfiPayLine) -> Result<PayLine, FfiError> {
    let kind = match l.kind {
        0 => LineKind::Base,
        1 => LineKind::Rewards,
        2 => LineKind::Expenses,
        3..=6 => LineKind::Term(term_kind(l.kind - 3)?),
        7 => LineKind::Paid,
        _ => return Err(bad("an unknown line kind")),
    };
    Ok(PayLine { kind, source: l.source.as_ref().map(source_of).transpose()?, basis: l.basis.as_ref().map(basis_of).transpose()?, amount: money(l.amount_minor), applied: money(l.applied_minor), carried: money(l.carried_minor) })
}

fn statement_of(s: &FfiStatement) -> Result<Statement, FfiError> {
    bounded(&s.lines)?;
    Ok(Statement {
        household: HouseholdId::from_u128(id128(&s.household)?),
        period: PayPeriod::new(Timestamp::from_unix_millis(s.period_from_unix_ms), Timestamp::from_unix_millis(s.period_cut_unix_ms)).map_err(bad)?,
        revision: s.revision,
        lines: s.lines.iter().map(line_of).collect::<Result<_, _>>()?,
        payments: payments_of(&s.payments)?,
        advance_balance: money(s.advance_balance_minor),
        loan_balance: money(s.loan_balance_minor),
    })
}

fn times_of(t: &FfiTimes) -> Result<TimeFields, FfiError> {
    Ok(TimeFields { elapsed_realtime_ms: t.elapsed_realtime_ms, boot_id: id128(&t.boot_id)?, wall: Timestamp::from_unix_millis(t.wall_unix_ms), gnss: None, last_anchor: None })
}

#[uniffi::export]
impl Session {
    /// Driver: recomputes the posted run `run` with the one pay function; a different figure than `posted_due_minor` is written as a
    /// signed mismatch event and `true` is returned. The same figure writes nothing and returns `false` (PAY-038).
    pub fn write_pay_check(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, run: Vec<u8>, posted_due_minor: i64, input: FfiPayInput) -> Result<bool, FfiError> {
        guard(|| {
            let (a, times, input) = (actor(&actor_of)?, times_of(&times)?, pay_input(&input)?);
            let built = xp::build_check_pay_run(&a, lock(&self.core.0).store(), &SecureKeyStoreBridge::new(keys), times, event(&run)?, money(posted_due_minor), &input).map_err(core_err)?;
            built.map_or(Ok(false), |bytes| self.apply(bytes))
        })
    }

    /// Driver: answers a period statement, confirmed or not (no text, D-42), as a signed record (PAY-044).
    pub fn write_statement_answer(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, statement: FfiStatement, confirmed: bool) -> Result<bool, FfiError> {
        guard(|| {
            let (a, times, statement) = (actor(&actor_of)?, times_of(&times)?, statement_of(&statement)?);
            let answer = if confirmed { Answer::Confirmed } else { Answer::NotConfirmed };
            let (bytes, _digest_item) = xp::build_answer_statement(&a, lock(&self.core.0).store(), &SecureKeyStoreBridge::new(keys), times, &statement, answer).map_err(core_err)?;
            self.apply(bytes)
        })
    }

    /// Owner: publishes a period's budget, cap and rules; it must be stored before the period starts (RWD-07).
    pub fn write_reward_budget(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, id: Vec<u8>, period_start_unix_ms: i64, period_end_unix_ms: i64, budget_minor: i64, cap_minor: i64, rules: Vec<FfiBudgetRule>) -> Result<bool, FfiError> {
        guard(|| {
            bounded(&rules)?;
            let (a, times) = (actor(&actor_of)?, times_of(&times)?);
            let rules = rules.iter().map(|r| (r.id, r.metric, r.threshold, money(r.reward_minor))).collect();
            let bytes = xp::build_publish_budget(
                &a,
                lock(&self.core.0).store(),
                &SecureKeyStoreBridge::new(keys),
                times,
                event(&id)?,
                Timestamp::from_unix_millis(period_start_unix_ms),
                Timestamp::from_unix_millis(period_end_unix_ms),
                money(budget_minor),
                money(cap_minor),
                rules,
            )
            .map_err(core_err)?;
            self.apply(bytes)
        })
    }

    /// Owner: approves one reward for `driver` (a device id): checked against the stored budget and the ledger, then the ledger
    /// entry and the reward record are written (RWD-06, RWD-08). `true` when the reward was new.
    pub fn write_reward(&self, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times: FfiTimes, driver: Vec<u8>, input: FfiRewardInput) -> Result<bool, FfiError> {
        guard(|| {
            bounded(&input.events)?;
            let (a, times) = (actor(&actor_of)?, times_of(&times)?);
            let kind = match input.kind {
                0 => RewardKind::Goal,
                1 => RewardKind::Recognition,
                2 => RewardKind::Milestone,
                _ => return Err(bad("an unknown reward kind")),
            };
            let driver = xp::driver_ref(DeviceId::from_u128(id128(&driver)?));
            let reward = xp::RewardInput {
                id: event(&input.id)?,
                goal: input.goal,
                kind,
                amount: money(input.amount_minor),
                events: input.events.iter().map(|e| event(e)).collect::<Result<_, _>>()?,
                week_close: Timestamp::from_unix_millis(input.week_close_unix_ms),
                flag_window: Minutes::new(input.flag_window_minutes),
            };
            let keys = SecureKeyStoreBridge::new(keys);
            // Checks first, then the ledger entry, then the reward record (it chains on the entry's record).
            let (plan, entry) = {
                let core = lock(&self.core.0);
                let plan = xp::plan_reward(&a, core.store(), times, driver, &reward).map_err(core_err)?;
                let entry = xp::build_post_transaction(&a, core.store(), &keys, times, driver, &plan.transaction).map_err(core_err)?;
                (plan, entry)
            };
            let new = self.apply(entry)?;
            let record = xp::build_reward_record(&a, lock(&self.core.0).store(), &keys, times, &plan).map_err(core_err)?;
            Ok(self.apply(record)? && new)
        })
    }
}
