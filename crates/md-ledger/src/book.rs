//! Owner unit: md-ledger-book
//! Module `book` of md-ledger: the household pay book. Two-sided money (typed accounts, atomic transactions that sum to zero),
//! derived balances only, append-only with reversals, idempotent client-made ids, one posting device (PAY-001..005, 007, 019, 020; G-06..G-10).

use std::collections::{BTreeMap, BTreeSet};

use md_types::ids::{DeviceId, EventId};
use md_types::money::{Money, MoneyError};
use md_types::time::{Minutes, Timestamp};
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BookError {
    #[error("an amount must be above zero")]
    NotPositive,
    #[error("money arithmetic overflowed")]
    Overflow,
    #[error("a split needs at least one part and one paisa per part")]
    BadSplit,
    #[error("a transaction needs at least two entries")]
    TooFewEntries,
    #[error("the entries do not sum to zero")]
    Unbalanced,
    #[error("a note is required")]
    NoteRequired,
    #[error("a note or reason is at most 512 characters")]
    NoteTooLong,
    #[error("the transaction id exists with other fields")]
    IdConflict,
    #[error("the id belongs to a failed attempt; a retry needs a new id")]
    IdBurned,
    #[error("only the posting device posts")]
    NotPostingDevice,
    #[error("the signature does not verify with the device key")]
    BadSignature,
    #[error("the posting would overdraw an account")]
    Overdraft,
    #[error("posted entries are never deleted")]
    PostedIsFinal,
    #[error("no such transaction")]
    Unknown,
    #[error("the transaction is already resolved")]
    AlreadyResolved,
    #[error("a reversal must mirror its posted original and keep its date")]
    BadReversal,
    #[error("a deduction needs the employer's confirmation: employer actor, id derived from the flag, a legal basis")]
    NotConfirmed,
}

impl From<MoneyError> for BookError {
    fn from(_: MoneyError) -> Self {
        Self::Overflow
    }
}

/// A strictly positive amount of PKR minor units (PAY-004: negative and zero amounts are not representable).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amount(Money);

impl Amount {
    pub fn new(money: Money) -> Result<Self, BookError> {
        if money.minor() > 0 { Ok(Self(money)) } else { Err(BookError::NotPositive) }
    }

    pub fn from_minor(minor: i64) -> Result<Self, BookError> {
        Self::new(Money::from_minor(minor))
    }

    pub const fn money(self) -> Money {
        self.0
    }

    pub const fn minor(self) -> i64 {
        self.0.minor()
    }
}

/// Splits `total` into `parts`; every part is the whole share and the last takes the remainder (PAY-004).
pub fn split(total: Amount, parts: u32) -> Result<Vec<Amount>, BookError> {
    let n = i64::from(parts);
    if n == 0 || total.minor() < n {
        return Err(BookError::BadSplit);
    }
    let (share, rest) = (total.minor() / n, total.minor() % n);
    (1..=n).map(|i| Amount::from_minor(if i == n { share + rest } else { share })).collect()
}

/// The whole minutes from `then` to `now`; zero when `then` is later.
pub fn age_minutes(now: Timestamp, then: Timestamp) -> Minutes {
    let m = (now.unix_millis().saturating_sub(then.unix_millis()) / 60_000).clamp(0, i64::from(u32::MAX));
    Minutes::new(u32::try_from(m).unwrap_or(u32::MAX))
}

/// Half-open span of event dates; periods read the event date, never the creation time (G-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    pub start: Timestamp,
    pub end: Timestamp,
}

impl Period {
    pub fn contains(&self, t: Timestamp) -> bool {
        self.start <= t && t < self.end
    }
}

/// The driver a driver-level account belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DriverRef(u128);

impl DriverRef {
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }

    pub const fn as_u128(self) -> u128 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountType {
    Asset,
    Liability,
    Equity,
    Income,
    Expense,
}

/// The pay book's chart of accounts (PAY-LEDGER D5). Receivables are per driver (PAY-035).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Account {
    WagesExpense,
    RewardsExpense,
    ReimbursedExpense,
    DeductionsRecovered,
    EmployerFunds,
    /// Money paid or received outside the app (recorded rails); negative when more went out than came in.
    PaidOutside,
    OpeningEquity,
    WagesPayable(DriverRef),
    AdvancesReceivable(DriverRef),
    LoansReceivable(DriverRef),
    ExpenseFloat(DriverRef),
    /// Money moved between the parties that no open item claims; shown as a credit line in the next run.
    UnallocatedCredit(DriverRef),
}

impl Account {
    pub const fn kind(self) -> AccountType {
        match self {
            Self::WagesExpense | Self::RewardsExpense | Self::ReimbursedExpense => AccountType::Expense,
            Self::DeductionsRecovered => AccountType::Income,
            Self::EmployerFunds | Self::PaidOutside | Self::AdvancesReceivable(_) | Self::LoansReceivable(_) | Self::ExpenseFloat(_) => AccountType::Asset,
            Self::OpeningEquity => AccountType::Equity,
            Self::WagesPayable(_) | Self::UnallocatedCredit(_) => AccountType::Liability,
        }
    }

    pub const fn driver(self) -> Option<DriverRef> {
        match self {
            Self::WagesPayable(d) | Self::AdvancesReceivable(d) | Self::LoansReceivable(d) | Self::ExpenseFloat(d) | Self::UnallocatedCredit(d) => Some(d),
            _ => None,
        }
    }

    /// Assets and expenses grow on the debit side.
    const fn debit_normal(self) -> bool {
        matches!(self.kind(), AccountType::Asset | AccountType::Expense)
    }

    /// No-overdraft accounts: what is owed, or is to be recovered, can never be taken below zero (D17, G-13).
    const fn guarded(self) -> bool {
        matches!(self, Self::WagesPayable(_) | Self::AdvancesReceivable(_) | Self::LoansReceivable(_) | Self::ExpenseFloat(_))
    }

    fn code(self) -> (u8, u128) {
        match self {
            Self::WagesExpense => (1, 0),
            Self::RewardsExpense => (2, 0),
            Self::ReimbursedExpense => (3, 0),
            Self::DeductionsRecovered => (4, 0),
            Self::EmployerFunds => (5, 0),
            Self::PaidOutside => (6, 0),
            Self::OpeningEquity => (7, 0),
            Self::WagesPayable(d) => (8, d.0),
            Self::AdvancesReceivable(d) => (9, d.0),
            Self::LoansReceivable(d) => (10, d.0),
            Self::ExpenseFloat(d) => (11, d.0),
            Self::UnallocatedCredit(d) => (12, d.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    Debit,
    Credit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Entry {
    pub account: Account,
    pub side: Side,
    pub amount: Amount,
}

impl Entry {
    pub const fn debit(account: Account, amount: Amount) -> Self {
        Self { account, side: Side::Debit, amount }
    }

    pub const fn credit(account: Account, amount: Amount) -> Self {
        Self { account, side: Side::Credit, amount }
    }

    /// The change to the account's normal balance: the one sign map every balance is computed from (G-10).
    fn effect(&self) -> Money {
        let grows = self.account.debit_normal() == (self.side == Side::Debit);
        Money::from_minor(if grows { self.amount.minor() } else { -self.amount.minor() })
    }

    const fn flipped(self) -> Self {
        Self { side: if matches!(self.side, Side::Debit) { Side::Credit } else { Side::Debit }, ..self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Actor {
    Employer = 1,
    Driver = 2,
    /// Scheduled work (a pay run) has a defined actor of its own (G-15).
    System = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum ReasonCode {
    Payroll = 1,
    Advance = 2,
    AdvanceRecovery = 3,
    Loan = 4,
    LoanInstalment = 5,
    Deduction = 6,
    Reward = 7,
    Expense = 8,
    Float = 9,
    Payout = 10,
    Repayment = 11,
    Correction = 12,
    Opening = 13,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum LegalBasis {
    Statute = 1,
    Contract = 2,
    WrittenConsent = 3,
    EmployerConfirmation = 4,
}

/// The id of the deduction posted for `flag`: the same flag always gives the same id, so a second confirmation posts nothing (PAY-012).
pub fn deduction_id(flag: EventId) -> EventId {
    let digest = Sha256::new().chain_update(b"deduction").chain_update(flag.as_u128().to_be_bytes()).finalize();
    let mut id = [0u8; 16];
    id.copy_from_slice(&digest[..16]);
    EventId::from_u128(u128::from_be_bytes(id))
}

/// Makes 128-bit time-based ids on the originating device, each strictly above the last (PAY-005).
#[derive(Debug, Default)]
pub struct IdMaker {
    last: u128,
}

impl IdMaker {
    pub fn make(&mut self, now: Timestamp) -> EventId {
        let millis = u64::try_from(now.unix_millis()).unwrap_or(0);
        self.last = (u128::from(millis) << 64).max(self.last + 1);
        EventId::from_u128(self.last)
    }
}

/// One money event. Posted transactions are never edited or deleted (PAY-003).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transaction {
    pub id: EventId,
    /// The event date: periods read this (G-07).
    pub occurred_on: Timestamp,
    pub created_at: Timestamp,
    pub entries: Vec<Entry>,
    pub actor: Actor,
    pub device: DeviceId,
    /// The event that caused it: a flag, a pay run, a grant, a payment.
    pub source: EventId,
    pub reason_code: ReasonCode,
    /// The mandatory human note shown to the worker (G-08); for a reversal, the void reason.
    pub note: String,
    pub evidence: Vec<EventId>,
    pub legal_basis: Option<LegalBasis>,
    pub reverses: Option<EventId>,
    /// The originating device's signature over `signing_bytes` (PAY-020).
    pub signature: Vec<u8>,
}

impl Transaction {
    /// The canonical bytes the device signs: every field but the signature, fixed order, lengths prefixed.
    pub fn signing_bytes(&self) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&self.id.as_u128().to_be_bytes());
        b.extend_from_slice(&self.occurred_on.unix_millis().to_be_bytes());
        b.extend_from_slice(&self.created_at.unix_millis().to_be_bytes());
        b.extend_from_slice(&(self.entries.len() as u64).to_be_bytes());
        for e in &self.entries {
            let (code, who) = e.account.code();
            b.push(code);
            b.extend_from_slice(&who.to_be_bytes());
            b.push(e.side as u8);
            b.extend_from_slice(&e.amount.minor().to_be_bytes());
        }
        b.push(self.actor as u8);
        b.extend_from_slice(&self.device.as_u128().to_be_bytes());
        b.extend_from_slice(&self.source.as_u128().to_be_bytes());
        b.push(self.reason_code as u8);
        b.extend_from_slice(&(self.note.len() as u64).to_be_bytes());
        b.extend_from_slice(self.note.as_bytes());
        b.extend_from_slice(&(self.evidence.len() as u64).to_be_bytes());
        for e in &self.evidence {
            b.extend_from_slice(&e.as_u128().to_be_bytes());
        }
        b.push(self.legal_basis.map_or(0, |l| l as u8));
        b.extend_from_slice(&self.reverses.map_or(0, EventId::as_u128).to_be_bytes());
        b
    }

    /// The unsigned reversal of this transaction: mirrored entries, the same event date (PAY-003); the caller signs it.
    pub fn reversal_of(&self, id: EventId, created_at: Timestamp, device: DeviceId, actor: Actor, reason: String) -> Transaction {
        Transaction {
            id,
            occurred_on: self.occurred_on,
            created_at,
            entries: self.entries.iter().map(|e| e.flipped()).collect(),
            actor,
            device,
            source: self.id,
            reason_code: ReasonCode::Correction,
            note: reason,
            evidence: Vec::new(),
            legal_basis: None,
            reverses: Some(self.id),
            signature: Vec::new(),
        }
    }
}

/// Verifies a device signature; the identity layer implements it, the ledger only asks.
pub trait SignatureCheck {
    fn verify(&self, device: DeviceId, message: &[u8], signature: &[u8]) -> bool;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TxState {
    /// Proposed and waiting for one resolution; balances show it apart (PAY-033).
    Pending,
    Posted,
    /// A pending transaction that was voided before it posted.
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    Post,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostOutcome {
    Posted,
    /// A replay of a known id, or a second void of a voided transaction: success, nothing changes.
    Exists,
}

/// Who voided a posted transaction, when, and why (G-09); the first void is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Void {
    pub reversal: EventId,
    pub by: DeviceId,
    pub at: Timestamp,
    pub reason: String,
}

struct Stored {
    tx: Transaction,
    state: TxState,
    voided: Option<Void>,
}

/// What a check of the book found (PAY-019).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding {
    Unbalanced { tx: EventId, debits: Money, credits: Money },
    AgedClearing { account: Account, age: Minutes },
    /// A flag or pay run (`source`) that has no transaction.
    MissingTransaction { source: EventId },
}

/// The household pay book. There is no balance field and no way to write one: every figure comes from `sum` (PAY-002, G-10).
pub struct Book<V> {
    posting_device: DeviceId,
    verifier: V,
    txs: BTreeMap<EventId, Stored>,
    order: Vec<EventId>,
    burned: BTreeSet<EventId>,
}

impl<V: SignatureCheck> Book<V> {
    pub fn new(posting_device: DeviceId, verifier: V) -> Self {
        Self { posting_device, verifier, txs: BTreeMap::new(), order: Vec::new(), burned: BTreeSet::new() }
    }

    pub fn posting_device(&self) -> DeviceId {
        self.posting_device
    }

    pub fn verify(&self, device: DeviceId, message: &[u8], signature: &[u8]) -> bool {
        self.verifier.verify(device, message, signature)
    }

    /// Posts at once. A replay of the same transaction is `Exists`; the same id with other fields is a fault (PAY-005).
    pub fn post(&mut self, poster: DeviceId, tx: Transaction) -> Result<PostOutcome, BookError> {
        self.admit(poster, tx, TxState::Posted)
    }

    /// Records a transaction that waits for one resolution (an unacknowledged payment).
    pub fn propose_pending(&mut self, poster: DeviceId, tx: Transaction) -> Result<PostOutcome, BookError> {
        self.admit(poster, tx, TxState::Pending)
    }

    /// Resolves a pending transaction once; a second resolution is refused (PAY-007).
    pub fn resolve(&mut self, poster: DeviceId, id: EventId, how: Resolution) -> Result<(), BookError> {
        self.check_poster(poster)?;
        let s = self.txs.get_mut(&id).ok_or(BookError::Unknown)?;
        if s.state != TxState::Pending {
            return Err(BookError::AlreadyResolved);
        }
        s.state = if how == Resolution::Post { TxState::Posted } else { TxState::Cancelled };
        Ok(())
    }

    /// Posted entries are never deleted; a correction is a reversal (PAY-003).
    pub fn delete(&mut self, id: EventId) -> Result<(), BookError> {
        if self.txs.contains_key(&id) { Err(BookError::PostedIsFinal) } else { Err(BookError::Unknown) }
    }

    pub fn get(&self, id: EventId) -> Option<(&Transaction, TxState)> {
        self.txs.get(&id).map(|s| (&s.tx, s.state))
    }

    pub fn voided(&self, id: EventId) -> Option<&Void> {
        self.txs.get(&id).and_then(|s| s.voided.as_ref())
    }

    /// Every transaction in the order it was admitted.
    pub fn transactions(&self) -> impl Iterator<Item = (&Transaction, TxState)> {
        self.order.iter().filter_map(|id| self.txs.get(id)).map(|s| (&s.tx, s.state))
    }

    /// The posted balance of `account`, in its normal direction.
    pub fn balance(&self, account: Account) -> Result<Money, BookError> {
        self.sum(account, |s| s.state == TxState::Posted)
    }

    /// What pending transactions would add; shown apart from the posted balance.
    pub fn pending(&self, account: Account) -> Result<Money, BookError> {
        self.sum(account, |s| s.state == TxState::Pending)
    }

    /// The posted balance of the transactions whose event date falls in `period` (G-07).
    pub fn balance_in(&self, account: Account, period: Period) -> Result<Money, BookError> {
        self.sum(account, |s| s.state == TxState::Posted && period.contains(s.tx.occurred_on))
    }

    /// What was added on `side` of `account` in `period` by transactions that were neither reversed nor reversals.
    pub fn turnover_in(&self, account: Account, side: Side, period: Period) -> Result<Money, BookError> {
        let mut total = Money::ZERO;
        for s in self.txs.values().filter(|s| s.state == TxState::Posted && s.voided.is_none() && s.tx.reverses.is_none() && period.contains(s.tx.occurred_on)) {
            for e in s.tx.entries.iter().filter(|e| e.account == account && e.side == side) {
                total = total.checked_add(e.amount.money())?;
            }
        }
        Ok(total)
    }

    /// The daily check of PAY-019 over the posted transactions.
    pub fn check(&self, now: Timestamp, max_clearing_age: Minutes, expected_sources: &[EventId]) -> Vec<Finding> {
        check_transactions(self.transactions().filter(|(_, s)| *s == TxState::Posted).map(|(t, _)| t), now, max_clearing_age, expected_sources)
    }

    fn check_poster(&self, poster: DeviceId) -> Result<(), BookError> {
        if poster == self.posting_device { Ok(()) } else { Err(BookError::NotPostingDevice) }
    }

    /// The only place a balance is computed.
    fn sum(&self, account: Account, keep: impl Fn(&Stored) -> bool) -> Result<Money, BookError> {
        let mut total = Money::ZERO;
        for s in self.txs.values().filter(|s| keep(s)) {
            for e in s.tx.entries.iter().filter(|e| e.account == account) {
                total = total.checked_add(e.effect())?;
            }
        }
        Ok(total)
    }

    fn admit(&mut self, poster: DeviceId, tx: Transaction, state: TxState) -> Result<PostOutcome, BookError> {
        self.check_poster(poster)?;
        if let Some(old) = self.txs.get(&tx.id) {
            return if old.tx == tx { Ok(PostOutcome::Exists) } else { Err(BookError::IdConflict) };
        }
        if tx.reverses.and_then(|o| self.txs.get(&o)).is_some_and(|o| o.voided.is_some()) {
            return Ok(PostOutcome::Exists);
        }
        if self.burned.contains(&tx.id) {
            return Err(BookError::IdBurned);
        }
        if let Err(e) = self.validate(&tx) {
            // Only a client-made id burns: a derived id (a deduction's) must stay usable, and a refused signature or confirmation is not the id owner's attempt.
            if tx.id != deduction_id(tx.source) && !matches!(e, BookError::BadSignature | BookError::NotConfirmed) {
                self.burned.insert(tx.id);
            }
            return Err(e);
        }
        if let Some(original) = tx.reverses.and_then(|o| self.txs.get_mut(&o)) {
            original.voided = Some(Void { reversal: tx.id, by: tx.device, at: tx.created_at, reason: tx.note.clone() });
        }
        self.order.push(tx.id);
        self.txs.insert(tx.id, Stored { tx, state, voided: None });
        Ok(PostOutcome::Posted)
    }

    fn validate(&self, tx: &Transaction) -> Result<(), BookError> {
        if !self.verifier.verify(tx.device, &tx.signing_bytes(), &tx.signature) {
            return Err(BookError::BadSignature);
        }
        if tx.note.trim().is_empty() {
            return Err(BookError::NoteRequired);
        }
        if tx.note.chars().count() > 512 {
            return Err(BookError::NoteTooLong);
        }
        if tx.entries.len() < 2 {
            return Err(BookError::TooFewEntries);
        }
        let (debits, credits) = side_totals(&tx.entries)?;
        if debits != credits {
            return Err(BookError::Unbalanced);
        }
        if tx.reason_code == ReasonCode::Deduction && (tx.actor != Actor::Employer || tx.id != deduction_id(tx.source) || tx.legal_basis.is_none()) {
            return Err(BookError::NotConfirmed);
        }
        if let Some(original) = tx.reverses {
            let o = self.txs.get(&original).filter(|o| o.state == TxState::Posted).ok_or(BookError::BadReversal)?;
            let sorted = |entries: &[Entry]| {
                let mut v = entries.to_vec();
                v.sort();
                v
            };
            let mirrored: Vec<Entry> = o.tx.entries.iter().map(|e| e.flipped()).collect();
            if sorted(&mirrored) != sorted(&tx.entries) || o.tx.occurred_on != tx.occurred_on {
                return Err(BookError::BadReversal);
            }
        }
        let touched: BTreeSet<Account> = tx.entries.iter().map(|e| e.account).filter(|a| a.guarded()).collect();
        for account in touched {
            let mut projected = self.sum(account, |s| s.state != TxState::Cancelled)?;
            for e in tx.entries.iter().filter(|e| e.account == account) {
                projected = projected.checked_add(e.effect())?;
            }
            if projected.minor() < 0 {
                return Err(BookError::Overdraft);
            }
        }
        Ok(())
    }
}

fn side_totals(entries: &[Entry]) -> Result<(Money, Money), BookError> {
    let (mut debits, mut credits) = (Money::ZERO, Money::ZERO);
    for e in entries {
        match e.side {
            Side::Debit => debits = debits.checked_add(e.amount.money())?,
            Side::Credit => credits = credits.checked_add(e.amount.money())?,
        }
    }
    Ok((debits, credits))
}

/// The checks of PAY-019 over any set of transactions (a replica may hold what `post` would refuse):
/// every transaction balances, a float with a balance ages, every expected source has its transaction.
pub fn check_transactions<'a>(txs: impl IntoIterator<Item = &'a Transaction>, now: Timestamp, max_clearing_age: Minutes, expected_sources: &[EventId]) -> Vec<Finding> {
    let txs: Vec<&Transaction> = txs.into_iter().collect();
    let mut found = Vec::new();
    for t in &txs {
        if let Ok((debits, credits)) = side_totals(&t.entries)
            && debits != credits
        {
            found.push(Finding::Unbalanced { tx: t.id, debits, credits });
        }
    }
    // shortcut: a clearing item's age is the age of the oldest transaction touching a float that still has a balance; FIFO matching, when the float turns over often.
    let floats: BTreeSet<Account> = txs.iter().flat_map(|t| t.entries.iter().map(|e| e.account)).filter(|a| matches!(a, Account::ExpenseFloat(_))).collect();
    for account in floats {
        let balance: i64 = txs.iter().flat_map(|t| t.entries.iter()).filter(|e| e.account == account).map(|e| e.effect().minor()).sum();
        let oldest = txs.iter().filter(|t| t.entries.iter().any(|e| e.account == account)).map(|t| t.occurred_on).min();
        if let (true, Some(oldest)) = (balance != 0, oldest) {
            let age = age_minutes(now, oldest);
            if age > max_clearing_age {
                found.push(Finding::AgedClearing { account, age });
            }
        }
    }
    for source in expected_sources {
        if !txs.iter().any(|t| t.source == *source) {
            found.push(Finding::MissingTransaction { source: *source });
        }
    }
    found
}
