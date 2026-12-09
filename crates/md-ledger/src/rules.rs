//! Owner unit: md-ledger-book
//! Module `rules` of md-ledger: the G ledger rules (kinds and signs, trust window, late payments), notices to the driver,
//! employer-confirmed deductions, float, expense and reward entries, and payment records with their handshake and daily check.

use std::collections::BTreeMap;

use md_types::ids::{DeviceId, EventId};
use md_types::money::Money;
use md_types::time::{Minutes, Timestamp};
use sha2::{Digest, Sha256};

use crate::book::{Account, Actor, Amount, Book, BookError, DriverRef, Entry, LegalBasis, ReasonCode, Resolution, SignatureCheck, Transaction, age_minutes, deduction_id};
use crate::loans::PeriodIndex;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RuleError {
    #[error(transparent)]
    Book(#[from] BookError),
    #[error("the flag has no proposed deduction")]
    UnknownFlag,
    #[error("the flag already has a different proposal")]
    ProposalExists,
    #[error("the deduction is not confirmed")]
    NotConfirmed,
    #[error("a bank, Raast or wallet payment needs a receipt file")]
    ReceiptRequired,
    #[error("the receipt is on another live payment record")]
    ReceiptInUse,
    #[error("the allocation lines do not fit the payment")]
    BadAllocation,
    #[error("this party may not record this kind of payment")]
    NotAllowed,
    #[error("only the other party answers, from its own device")]
    WrongParty,
    #[error("no such payment record")]
    UnknownPayment,
    #[error("the payment record is not pending")]
    NotPending,
    #[error("the payment id exists with other fields")]
    PaymentConflict,
    #[error("a change of payout details needs a step-up")]
    StepUpRequired,
}

/// Signs the bytes with the originating device's key.
pub type Signer<'a> = &'a dyn Fn(&[u8]) -> Vec<u8>;

// ---------------------------------------------------------------- G-06, G-10: kinds and balances

/// The five ledger kinds; the kind decides the sign (G-06). EMS kinds are templates over the pay book's accounts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LedgerKind {
    Earning,
    AdjustmentCredit,
    Advance,
    Settlement,
    /// A deduction: only with the employer's confirmation (A8).
    AdjustmentDebit,
}

impl LedgerKind {
    /// +1 when the kind raises what the employer owes the driver, -1 when it lowers it.
    pub const fn sign(self) -> i64 {
        match self {
            Self::Earning | Self::AdjustmentCredit => 1,
            Self::Advance | Self::Settlement | Self::AdjustmentDebit => -1,
        }
    }

    pub fn entries(self, driver: DriverRef, amount: Amount) -> [Entry; 2] {
        match self {
            Self::Earning => [Entry::debit(Account::WagesExpense, amount), Entry::credit(Account::WagesPayable(driver), amount)],
            Self::AdjustmentCredit => [Entry::debit(Account::RewardsExpense, amount), Entry::credit(Account::WagesPayable(driver), amount)],
            Self::Advance => [Entry::debit(Account::AdvancesReceivable(driver), amount), Entry::credit(Account::PaidOutside, amount)],
            Self::Settlement => [Entry::debit(Account::WagesPayable(driver), amount), Entry::credit(Account::PaidOutside, amount)],
            Self::AdjustmentDebit => [Entry::debit(Account::WagesPayable(driver), amount), Entry::credit(Account::DeductionsRecovered, amount)],
        }
    }
}

/// What the employer owes the driver: wages payable less advances the driver has not yet repaid (the signed sum of the five kinds, G-10).
pub fn balance_owed<V: SignatureCheck>(book: &Book<V>, driver: DriverRef) -> Result<Money, BookError> {
    Ok(book.balance(Account::WagesPayable(driver))?.checked_sub(book.balance(Account::AdvancesReceivable(driver))?)?)
}

// ---------------------------------------------------------------- G-23, G-45

/// A capture time is kept as the device gave it only inside the trust window around the time the posting device received it (G-23).
pub fn captured_at(claimed: Timestamp, received: Timestamp, window: Minutes) -> Timestamp {
    if claimed.unix_millis().abs_diff(received.unix_millis()) <= u64::from(window.get()) * 60_000 { claimed } else { received }
}

/// How a payment arrived against its due date. There is no refusing variant: a late payment is accepted and flagged (G-45).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrival {
    OnTime,
    Late { by: Minutes },
}

pub fn arrival(due: Timestamp, arrived: Timestamp) -> Arrival {
    if arrived <= due { Arrival::OnTime } else { Arrival::Late { by: age_minutes(arrived, due) } }
}

// ---------------------------------------------------------------- notices

/// What the driver is told, delivered at the driver's next sync.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    Deduction { to: DriverRef, entry: EventId, amount: Amount, evidence: Vec<EventId>, explanation: String },
    DeductionWithdrawn { to: DriverRef, entry: EventId, reversal: EventId, amount: Amount, reason: String },
    /// Carries amount, method, date, reference, allocation and receipts (UR-18).
    Payment { to: DriverRef, record: PaymentRecord },
    PlanChanged { to: DriverRef, loan: EventId, version: u32, reason: String },
}

impl Notice {
    pub const fn to(&self) -> DriverRef {
        match self {
            Self::Deduction { to, .. } | Self::DeductionWithdrawn { to, .. } | Self::Payment { to, .. } | Self::PlanChanged { to, .. } => *to,
        }
    }
}

#[derive(Debug, Default)]
pub struct NoticeQueue {
    items: Vec<Notice>,
}

impl NoticeQueue {
    pub fn push(&mut self, notice: Notice) {
        self.items.push(notice);
    }

    /// Hands the driver everything waiting for them: called at the driver's sync.
    pub fn take_for(&mut self, driver: DriverRef) -> Vec<Notice> {
        let (mine, rest) = std::mem::take(&mut self.items).into_iter().partition(|n| n.to() == driver);
        self.items = rest;
        mine
    }
}

// ---------------------------------------------------------------- PAY-012, PAY-013, PRV-011: deductions

struct Proposal {
    driver: DriverRef,
    amount: Amount,
    evidence: Vec<EventId>,
    confirmed: Option<(Transaction, Notice)>,
    withdrawn: Option<(Transaction, Notice)>,
}

/// Proposed deductions by flag. A proposal is not a ledger entry; nothing posts without the employer's confirmation.
#[derive(Default)]
pub struct Deductions(BTreeMap<EventId, Proposal>);

impl Deductions {
    /// A flag proposes a deduction with its evidence; the same proposal again changes nothing.
    pub fn propose(&mut self, flag: EventId, driver: DriverRef, amount: Amount, evidence: Vec<EventId>) -> Result<(), RuleError> {
        match self.0.get(&flag) {
            Some(p) if p.driver == driver && p.amount == amount && p.evidence == evidence => Ok(()),
            Some(_) => Err(RuleError::ProposalExists),
            None => {
                self.0.insert(flag, Proposal { driver, amount, evidence, confirmed: None, withdrawn: None });
                Ok(())
            }
        }
    }

    /// The employer confirms the proposed amount or enters another. The posted id comes from the flag id, so a second confirmation
    /// returns the same signed transaction and posts nothing more. Queue the notice once the transaction has posted.
    pub fn confirm(&mut self, flag: EventId, amount: Option<Amount>, device: DeviceId, now: Timestamp, explanation: String, sign: Signer<'_>) -> Result<(Transaction, Notice), RuleError> {
        let p = self.0.get_mut(&flag).ok_or(RuleError::UnknownFlag)?;
        if let Some(done) = &p.confirmed {
            return Ok(done.clone());
        }
        let amount = amount.unwrap_or(p.amount);
        let mut tx = Transaction {
            id: deduction_id(flag),
            occurred_on: now,
            created_at: now,
            entries: LedgerKind::AdjustmentDebit.entries(p.driver, amount).to_vec(),
            actor: Actor::Employer,
            device,
            source: flag,
            reason_code: ReasonCode::Deduction,
            note: explanation.clone(),
            evidence: p.evidence.clone(),
            legal_basis: Some(LegalBasis::EmployerConfirmation),
            reverses: None,
            signature: Vec::new(),
        };
        tx.signature = sign(&tx.signing_bytes());
        let notice = Notice::Deduction { to: p.driver, entry: tx.id, amount, evidence: p.evidence.clone(), explanation };
        p.confirmed = Some((tx.clone(), notice.clone()));
        Ok((tx, notice))
    }

    /// Withdraws a confirmed deduction: a reversal of it (PAY-013) and a notice.
    pub fn withdraw(&mut self, flag: EventId, reversal_id: EventId, device: DeviceId, now: Timestamp, reason: String, sign: Signer<'_>) -> Result<(Transaction, Notice), RuleError> {
        let p = self.0.get_mut(&flag).ok_or(RuleError::UnknownFlag)?;
        if let Some(done) = &p.withdrawn {
            return Ok(done.clone());
        }
        let (original, Notice::Deduction { amount, .. }) = p.confirmed.as_ref().ok_or(RuleError::NotConfirmed)? else {
            return Err(RuleError::NotConfirmed);
        };
        let mut tx = original.reversal_of(reversal_id, now, device, Actor::Employer, reason.clone());
        tx.signature = sign(&tx.signing_bytes());
        let notice = Notice::DeductionWithdrawn { to: p.driver, entry: original.id, reversal: reversal_id, amount: *amount, reason };
        p.withdrawn = Some((tx.clone(), notice.clone()));
        Ok((tx, notice))
    }
}

// ---------------------------------------------------------------- PAY-014, PAY-015: float, expenses, rewards

/// The employer funds the driver's expense float (recorded as a payment, PAY-032).
pub fn float_funding(driver: DriverRef, amount: Amount) -> [Entry; 2] {
    [Entry::debit(Account::ExpenseFloat(driver), amount), Entry::credit(Account::PaidOutside, amount)]
}

/// An approved expense clears the float.
pub fn expense_from_float(driver: DriverRef, amount: Amount) -> [Entry; 2] {
    [Entry::debit(Account::ReimbursedExpense, amount), Entry::credit(Account::ExpenseFloat(driver), amount)]
}

/// An approved out-of-pocket expense is owed to the driver and reimbursed in the next run.
pub fn expense_out_of_pocket(driver: DriverRef, amount: Amount) -> [Entry; 2] {
    [Entry::debit(Account::ReimbursedExpense, amount), Entry::credit(Account::WagesPayable(driver), amount)]
}

/// A reward is the employer's Rewards expense, paid in the run or released at once; no product account takes part.
pub fn reward(driver: DriverRef, amount: Amount) -> [Entry; 2] {
    [Entry::debit(Account::RewardsExpense, amount), Entry::credit(Account::WagesPayable(driver), amount)]
}

// ---------------------------------------------------------------- PAY-032, PAY-033, PAY-041: payment records

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaymentKind {
    PayRunPayout,
    PartialPayout,
    Advance,
    Loan,
    Reward,
    ExpenseReimbursement,
    FloatFunding,
    DriverRepayment,
    FloatReturned,
}

impl PaymentKind {
    /// Money the employer received from the driver.
    const fn to_employer(self) -> bool {
        matches!(self, Self::DriverRepayment | Self::FloatReturned)
    }

    /// Disbursements and returns are the item itself; they leave no unallocated remainder.
    const fn whole(self) -> bool {
        matches!(self, Self::Advance | Self::Loan | Self::FloatFunding | Self::FloatReturned)
    }

    fn accepts(self, item: &OpenItem) -> bool {
        match self {
            Self::PayRunPayout | Self::PartialPayout | Self::Reward | Self::ExpenseReimbursement => matches!(item, OpenItem::PayRun { .. } | OpenItem::Reward(_) | OpenItem::Expense(_)),
            Self::Advance => matches!(item, OpenItem::Advance(_)),
            Self::Loan => matches!(item, OpenItem::Loan(_)),
            Self::DriverRepayment => matches!(item, OpenItem::Advance(_) | OpenItem::Loan(_) | OpenItem::LoanInstalment { .. }),
            Self::FloatFunding | Self::FloatReturned => false,
        }
    }

    const fn reason(self) -> ReasonCode {
        match self {
            Self::PayRunPayout | Self::PartialPayout => ReasonCode::Payout,
            Self::Advance => ReasonCode::Advance,
            Self::Loan => ReasonCode::Loan,
            Self::Reward => ReasonCode::Reward,
            Self::ExpenseReimbursement => ReasonCode::Expense,
            Self::FloatFunding => ReasonCode::Float,
            Self::DriverRepayment | Self::FloatReturned => ReasonCode::Repayment,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    BankTransfer,
    Raast,
    MobileWallet,
    Cash,
}

/// A receipt file's SHA-256: a swapped file fails `verify` (M4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt([u8; 32]);

impl Receipt {
    pub fn of(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }

    pub fn verify(&self, bytes: &[u8]) -> bool {
        *self == Self::of(bytes)
    }

    pub const fn sha256(&self) -> [u8; 32] {
        self.0
    }
}

/// An open item a payment settles; nothing is matched by guessing (PAY-041).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenItem {
    PayRun { run: EventId, revision: u32 },
    Advance(EventId),
    Loan(EventId),
    LoanInstalment { loan: EventId, period: PeriodIndex },
    Reward(EventId),
    Expense(EventId),
}

impl OpenItem {
    pub const fn id(&self) -> EventId {
        match self {
            Self::PayRun { run: id, .. } | Self::Advance(id) | Self::Loan(id) | Self::LoanInstalment { loan: id, .. } | Self::Reward(id) | Self::Expense(id) => *id,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allocation {
    pub item: OpenItem,
    pub amount: Amount,
}

/// The driver's payout details (on the profile; a change needs a step-up, M9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayoutDetails {
    Iban(String),
    RaastId(String),
    WalletNumber(String),
}

/// One money movement made outside the app, in either direction (PAY-032).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentRecord {
    /// Also the id of its transaction and the idempotency key.
    pub id: EventId,
    pub driver: DriverRef,
    pub kind: PaymentKind,
    pub method: Method,
    pub amount: Amount,
    pub paid_on: Timestamp,
    pub recorded_at: Timestamp,
    pub reference: Option<String>,
    pub receipts: Vec<Receipt>,
    pub allocations: Vec<Allocation>,
    /// Who recorded it: the employer or the driver.
    pub recorder: Actor,
    pub device: DeviceId,
    /// The payout details current when it was recorded.
    pub payout_details: Option<PayoutDetails>,
}

impl PaymentRecord {
    fn allocated(&self) -> i64 {
        self.allocations.iter().map(|a| a.amount.minor()).sum()
    }

    /// The part no open item claims.
    fn remainder(&self) -> i64 {
        if self.kind.whole() { 0 } else { self.amount.minor() - self.allocated() }
    }

    /// The record says the recorder paid the other party: it waits for that party (M3).
    fn starts_pending(&self) -> bool {
        (self.recorder == Actor::Employer) != self.kind.to_employer()
    }

    const fn answerer(&self) -> Actor {
        if matches!(self.recorder, Actor::Employer) { Actor::Driver } else { Actor::Employer }
    }

    fn validate(&self) -> Result<(), RuleError> {
        let allowed = match self.recorder {
            Actor::Employer => true,
            Actor::Driver => self.kind.to_employer(),
            Actor::System => false,
        };
        if !allowed {
            return Err(RuleError::NotAllowed);
        }
        if self.method != Method::Cash && self.receipts.is_empty() {
            return Err(RuleError::ReceiptRequired);
        }
        let total = self.allocations.iter().try_fold(0i64, |t, a| t.checked_add(a.amount.minor())).ok_or(BookError::Overflow)?;
        if total > self.amount.minor() || !self.allocations.iter().all(|a| self.kind.accepts(&a.item)) {
            return Err(RuleError::BadAllocation);
        }
        Ok(())
    }

    /// The entries of the payment's transaction (M3: Dr Wages payable / Cr Paid outside the app, and the mirror for money received).
    fn entries(&self) -> Result<Vec<Entry>, RuleError> {
        let d = self.driver;
        let mut lines: Vec<Entry> = Vec::new();
        let mut add = |account: Account, minor: i64, debit: bool| -> Result<(), BookError> {
            if minor > 0 {
                let a = Amount::from_minor(minor)?;
                lines.push(if debit { Entry::debit(account, a) } else { Entry::credit(account, a) });
            }
            Ok(())
        };
        let amount = self.amount.minor();
        match self.kind {
            PaymentKind::PayRunPayout | PaymentKind::PartialPayout | PaymentKind::Reward | PaymentKind::ExpenseReimbursement => {
                add(Account::WagesPayable(d), self.allocated(), true)?;
                add(Account::UnallocatedCredit(d), self.remainder(), true)?;
                add(Account::PaidOutside, amount, false)?;
            }
            PaymentKind::Advance => {
                add(Account::AdvancesReceivable(d), amount, true)?;
                add(Account::PaidOutside, amount, false)?;
            }
            PaymentKind::Loan => {
                add(Account::LoansReceivable(d), amount, true)?;
                add(Account::PaidOutside, amount, false)?;
            }
            PaymentKind::FloatFunding => {
                add(Account::ExpenseFloat(d), amount, true)?;
                add(Account::PaidOutside, amount, false)?;
            }
            PaymentKind::FloatReturned => {
                add(Account::PaidOutside, amount, true)?;
                add(Account::ExpenseFloat(d), amount, false)?;
            }
            PaymentKind::DriverRepayment => {
                add(Account::PaidOutside, amount, true)?;
                let towards = |loans: bool| -> i64 { self.allocations.iter().filter(|a| matches!(a.item, OpenItem::Advance(_)) != loans).map(|a| a.amount.minor()).sum() };
                add(Account::AdvancesReceivable(d), towards(false), false)?;
                add(Account::LoansReceivable(d), towards(true), false)?;
                add(Account::UnallocatedCredit(d), self.remainder(), false)?;
            }
        }
        Ok(lines)
    }

    fn transaction(&self, sign: Signer<'_>) -> Result<Transaction, RuleError> {
        let mut tx = Transaction {
            id: self.id,
            occurred_on: self.paid_on,
            created_at: self.recorded_at,
            entries: self.entries()?,
            actor: self.recorder,
            device: self.device,
            source: self.allocations.first().map_or(self.id, |a| a.item.id()),
            reason_code: self.kind.reason(),
            note: format!("{:?} by {:?}", self.kind, self.method),
            evidence: Vec::new(),
            legal_basis: None,
            reverses: None,
            signature: Vec::new(),
        };
        tx.signature = sign(&tx.signing_bytes());
        Ok(tx)
    }
}

/// The other party's two answers; there is no free text (WF-29).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// "Received" (the driver) or "Handed over" (the employer).
    Received,
    NotReceived,
}

/// The answer, an event signed by the answering device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Acknowledgement {
    pub record: EventId,
    pub answer: Answer,
    pub by: Actor,
    pub device: DeviceId,
    pub at: Timestamp,
    pub signature: Vec<u8>,
}

impl Acknowledgement {
    pub fn signing_bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(48);
        b.extend_from_slice(&self.record.as_u128().to_be_bytes());
        b.push(self.answer as u8);
        b.push(self.by as u8);
        b.extend_from_slice(&self.device.as_u128().to_be_bytes());
        b.extend_from_slice(&self.at.unix_millis().to_be_bytes());
        b
    }
}

/// What both parties see of a record: its state, who set it and when (M3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaymentState {
    /// Waiting for the other party; `answer` holds a "Not received".
    Pending { answer: Option<Acknowledgement> },
    /// Posted: acknowledged, or posted at once because it was in the other party's favour (`ack` is None).
    Posted { ack: Option<Acknowledgement> },
    PostedWithoutAck { last: Option<Acknowledgement> },
    Voided,
}

/// An item that should be paid by `due` (PAY-042).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedItem {
    pub item: OpenItem,
    pub driver: DriverRef,
    pub amount: Amount,
    pub due: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WatchKind {
    ExpectedPastDue,
    PendingPastWindow,
    PostedWithoutAck,
    UnallocatedCredit,
}

/// One line of the employer's daily digest: how many, and the age of the oldest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WatchItem {
    pub kind: WatchKind,
    pub count: usize,
    pub oldest: Minutes,
}

/// Parameters of a void of a payment record.
#[derive(Clone, Debug)]
pub struct Voiding {
    pub reversal_id: EventId,
    pub device: DeviceId,
    pub at: Timestamp,
    pub reason: String,
}

struct Item {
    rec: PaymentRecord,
    state: PaymentState,
}

/// The household's payment records and expected items.
#[derive(Default)]
pub struct Payments {
    items: BTreeMap<EventId, Item>,
    expected: Vec<ExpectedItem>,
}

impl Payments {
    pub fn expect(&mut self, item: ExpectedItem) {
        self.expected.push(item);
    }

    /// Records a payment. One that says the recorder paid is pending until the other party answers; one in the recorder's favour posts at once.
    /// A bank, Raast or wallet record needs a receipt; a receipt on another live record is refused; a replay is a success.
    pub fn record<V: SignatureCheck>(&mut self, book: &mut Book<V>, poster: DeviceId, rec: PaymentRecord, sign: Signer<'_>, notices: &mut NoticeQueue) -> Result<PaymentState, RuleError> {
        if let Some(old) = self.items.get(&rec.id) {
            return if old.rec == rec { Ok(old.state.clone()) } else { Err(RuleError::PaymentConflict) };
        }
        rec.validate()?;
        if self.items.values().any(|i| i.state != PaymentState::Voided && i.rec.receipts.iter().any(|r| rec.receipts.contains(r))) {
            return Err(RuleError::ReceiptInUse);
        }
        let tx = rec.transaction(sign)?;
        let state = if rec.starts_pending() {
            book.propose_pending(poster, tx)?;
            PaymentState::Pending { answer: None }
        } else {
            book.post(poster, tx)?;
            PaymentState::Posted { ack: None }
        };
        if rec.recorder == Actor::Employer {
            notices.push(Notice::Payment { to: rec.driver, record: rec.clone() });
        }
        self.items.insert(rec.id, Item { rec, state: state.clone() });
        Ok(state)
    }

    /// The other party's answer. "Received" posts the record; "Not received" leaves it pending. Only the other party answers, from a device that did not record it.
    // shortcut: the device-to-role mapping is the identity layer's; here the claimed role and a different device stand in for it, until md-identity is wired.
    pub fn acknowledge<V: SignatureCheck>(&mut self, book: &mut Book<V>, poster: DeviceId, ack: Acknowledgement) -> Result<PaymentState, RuleError> {
        let item = self.items.get_mut(&ack.record).ok_or(RuleError::UnknownPayment)?;
        if !matches!(item.state, PaymentState::Pending { .. }) {
            return Err(RuleError::NotPending);
        }
        if ack.by != item.rec.answerer() || ack.device == item.rec.device {
            return Err(RuleError::WrongParty);
        }
        if !book.verify(ack.device, &ack.signing_bytes(), &ack.signature) {
            return Err(BookError::BadSignature.into());
        }
        item.state = match ack.answer {
            Answer::Received => {
                book.resolve(poster, ack.record, Resolution::Post)?;
                PaymentState::Posted { ack: Some(ack) }
            }
            Answer::NotReceived => PaymentState::Pending { answer: Some(ack) },
        };
        Ok(item.state.clone())
    }

    /// The employer posts a pending record without the other party's answer; the record keeps what was answered.
    pub fn post_without_ack<V: SignatureCheck>(&mut self, book: &mut Book<V>, poster: DeviceId, id: EventId) -> Result<PaymentState, RuleError> {
        let item = self.items.get_mut(&id).ok_or(RuleError::UnknownPayment)?;
        let PaymentState::Pending { answer } = &item.state else {
            return Err(RuleError::NotPending);
        };
        let last = answer.clone();
        book.resolve(poster, id, Resolution::Post)?;
        item.state = PaymentState::PostedWithoutAck { last };
        Ok(item.state.clone())
    }

    /// Voids a record: a pending one is cancelled, a posted one is reversed (PAY-003). Its receipts are free again.
    pub fn void<V: SignatureCheck>(&mut self, book: &mut Book<V>, poster: DeviceId, id: EventId, v: Voiding, sign: Signer<'_>) -> Result<(), RuleError> {
        let item = self.items.get_mut(&id).ok_or(RuleError::UnknownPayment)?;
        match item.state {
            PaymentState::Voided => return Ok(()),
            PaymentState::Pending { .. } => book.resolve(poster, id, Resolution::Cancel)?,
            _ => {
                let (original, _) = book.get(id).ok_or(BookError::Unknown)?;
                let mut tx = original.reversal_of(v.reversal_id, v.at, v.device, Actor::Employer, v.reason);
                tx.signature = sign(&tx.signing_bytes());
                book.post(poster, tx)?;
            }
        }
        item.state = PaymentState::Voided;
        Ok(())
    }

    pub fn state(&self, id: EventId) -> Option<&PaymentState> {
        self.items.get(&id).map(|i| &i.state)
    }

    pub fn record_of(&self, id: EventId) -> Option<&PaymentRecord> {
        self.items.get(&id).map(|i| &i.rec)
    }

    /// Whether the record has posted, so what it books is in the balances.
    pub fn posted(&self, id: EventId) -> bool {
        self.items.get(&id).is_some_and(|i| matches!(i.state, PaymentState::Posted { .. } | PaymentState::PostedWithoutAck { .. }))
    }

    /// Posted repayments by the driver allocated to `item`, with the amount each put towards it.
    pub fn repayments_to(&self, item: EventId) -> Vec<(EventId, Amount)> {
        let mut out = Vec::new();
        for i in self.items.values().filter(|i| i.rec.kind == PaymentKind::DriverRepayment && self.posted(i.rec.id)) {
            for a in i.rec.allocations.iter().filter(|a| a.item.id() == item) {
                out.push((i.rec.id, a.amount));
            }
        }
        out
    }

    /// What posted payments moved without naming an open item: shown as a credit line in the driver's next run (PAY-041).
    pub fn unallocated_credit(&self, driver: DriverRef) -> Money {
        let minor: i64 = self.items.values().filter(|i| i.rec.driver == driver && self.posted(i.rec.id)).map(|i| i.rec.remainder()).sum();
        Money::from_minor(minor)
    }

    /// The daily check on the posting device (PAY-042): one line per kind that has anything, with the age of the oldest.
    pub fn daily_check(&self, now: Timestamp, window: Minutes) -> Vec<WatchItem> {
        let live = |item: &OpenItem| self.items.values().any(|i| i.state != PaymentState::Voided && i.rec.allocations.iter().any(|a| a.item == *item));
        let ages = |kind: WatchKind, ages: Vec<Minutes>| ages.iter().max().map(|&oldest| WatchItem { kind, count: ages.len(), oldest });
        let age = |i: &Item| age_minutes(now, i.rec.recorded_at);
        let past_due = self.expected.iter().filter(|e| e.due < now && !live(&e.item)).map(|e| age_minutes(now, e.due)).collect();
        let pending = self.items.values().filter(|i| matches!(i.state, PaymentState::Pending { .. }) && age(i) > window).map(age).collect();
        let unacked = self.items.values().filter(|i| matches!(i.state, PaymentState::PostedWithoutAck { .. })).map(age).collect();
        let credit = self.items.values().filter(|i| self.posted(i.rec.id) && i.rec.remainder() > 0).map(age).collect();
        [ages(WatchKind::ExpectedPastDue, past_due), ages(WatchKind::PendingPastWindow, pending), ages(WatchKind::PostedWithoutAck, unacked), ages(WatchKind::UnallocatedCredit, credit)].into_iter().flatten().collect()
    }
}

// ---------------------------------------------------------------- PAY-043: payout details and instructions

/// Proof that the identity layer ran RWD-08's step-up for this change.
#[derive(Clone, Copy, Debug)]
pub struct StepUp(());

impl StepUp {
    /// Called by the identity layer after a passed step-up, and nowhere else.
    pub const fn attested() -> Self {
        Self(())
    }
}

#[derive(Clone, Debug, Default)]
pub struct PayoutProfile {
    details: Option<PayoutDetails>,
}

impl PayoutProfile {
    pub fn details(&self) -> Option<&PayoutDetails> {
        self.details.as_ref()
    }

    /// Every change of payout details, for every payment kind, needs the step-up (M9).
    pub fn change(&mut self, new: PayoutDetails, step_up: Option<StepUp>) -> Result<(), RuleError> {
        step_up.ok_or(RuleError::StepUpRequired)?;
        self.details = Some(new);
        Ok(())
    }
}

/// The reference code for a payment: its whole 128-bit id, so it maps back to exactly one payment.
pub fn reference_code(id: EventId) -> String {
    format!("{:032X}", id.as_u128())
}

pub fn payment_for_reference(code: &str) -> Option<EventId> {
    if code.len() == 32 { u128::from_str_radix(code, 16).ok().map(EventId::from_u128) } else { None }
}

/// What the app shows the employer when a bank, Raast or wallet payment is recorded: the stored details and the code, each with a copy button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instructions {
    pub details: PayoutDetails,
    pub reference_code: String,
}

pub fn instructions(profile: &PayoutProfile, payment: EventId) -> Option<Instructions> {
    profile.details().map(|d| Instructions { details: d.clone(), reference_code: reference_code(payment) })
}
