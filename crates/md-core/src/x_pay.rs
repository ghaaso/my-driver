//! Owner unit: md-x-core-pay
//! Module `x_pay` of md-core: the pay book, pay runs, statements and rewards as the phone writes and reads them.
//! Posted ledger transactions are written as `PayBookTransaction` records (PAY-006, PAY-026) in a hash chain of their own
//! (`prev` is stored, a transaction's own hash is recomputed); merging or reading a chain with a break is refused whole
//! (nothing applied). A release posts its stated moves (PAY-009); closed periods leave as bytes for md-archive (PAY-021, PAY-025);
//! the driver's pay check and statement answer are signed records (PAY-038, PAY-044); rewards are posted to the ledger and
//! checked against the stored budget (RWD-06, RWD-07, RWD-08, RWD-20, RWD-22). Role rule before signing: the owner device
//! writes the book, rewards and goal proposals; the driver device writes its own check, answer and goal acceptance.
//! Builder-designed choices are listed in the unit's hand-back.

// An action takes the actor, store, keys and times as the phone passes them, then the record's own parts.
#![allow(clippy::too_many_arguments)]

use std::collections::BTreeMap;

use md_flags::engine::{Confirmed, Flag, FlagError};
use md_ledger::book::{Account, Actor as BookActor, Amount, Book, BookError, DriverRef, Entry, Period as BookPeriod, PostOutcome, ReasonCode, Side, SignatureCheck, Transaction};
use md_ledger::handover::{DayClass, DayRecord, EvidenceFlag};
use md_ledger::pay::{LineKind, PayError as LedgerPayError, PayInput, PayLine, PayResult, Rate, Term, check_posted};
use md_ledger::pay_run::{Acct, Answer, Archived, DigestItem, Move, PayPeriod, PayRun, PayRuns, Statement};
use md_ledger::x_record_kinds::{get_line, put_line};
use md_ledger::x_record_kinds_2::{MismatchEvent, PayBookTransaction, StatementAnswer as StatementAnswerRecord};
use md_records::cbor::{CborError, Reader, Writer};
use md_records::chain::{GENESIS, Hash, sha256};
use md_records::envelope::{Envelope, TimeFields};
use md_records::kind::RecordKind;
use md_records::ports::Store;
use md_records::x_record_kinds::{get_list, put_list};
use md_rewards::goals::{AcceptedGoal, GoalError, GoalId, GoalProposal, Metric, check_threshold};
use md_rewards::rewards::{ConfirmedFlag, EmployerApproval, Period as RewardPeriod, RewardBudget, RewardEntry, RewardError, RewardKind, RewardRule, RewardState, propose};
use md_rewards::x_record_kinds::{BudgetPublished, GoalAccepted, GoalProposed, RewardEntry as RewardRecord};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::money::Money;
use md_types::time::{Minutes, Timestamp};
use p256::ecdsa::VerifyingKey;
use ids::derived_id;

use crate::ports::SecureKeyStore;
use crate::store::{Committed, HouseholdStore};
use crate::x_records::{Actor, RecordWriteError, build, refuse_owner, refuse_unless, write};

/// The pay-book chain's version (written into every transaction; a transaction with another value breaks the chain).
pub const CHAIN_VERSION: u8 = 1;
/// Most entries one transaction may carry (a bound on what a phone or the wire can make us allocate).
pub const MAX_ENTRIES: usize = 32;
/// Most records one merge takes.
pub const MAX_MERGE: usize = 100_000;
/// Largest record a merge takes.
pub const MAX_RECORD_BYTES: usize = 1024 * 1024;
/// Most rules one budget carries.
pub const MAX_RULES: usize = 64;
/// How many recent weeks make "the recorded weekly rate" of RWD-22.
pub const RATE_WEEKS: usize = 4;

mod ids {
    use md_records::chain::sha256;
    use md_types::ids::EventId;

    /// A 128-bit id derived from a source id and a position, so a retry of the same action makes the same ids (PAY-005).
    pub fn derived_id(tag: &[u8], source: EventId, n: u8) -> EventId {
        let mut input = tag.to_vec();
        input.extend_from_slice(&source.as_u128().to_be_bytes());
        input.push(n);
        let digest = sha256(&input);
        let mut id = [0u8; 16];
        id.copy_from_slice(&digest[..16]);
        EventId::from_u128(u128::from_be_bytes(id))
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PayWriteError {
    #[error(transparent)]
    Write(#[from] RecordWriteError),
    #[error("the pay book refused: {0}")]
    Book(#[from] BookError),
    #[error("the pay-book chain of device {device:?} breaks at sequence {sequence}")]
    ChainBroken { device: DeviceId, sequence: u64 },
    #[error("a pay record is not valid: {0}")]
    Invalid(&'static str),
    #[error("the transaction touches the accounts of more than one driver")]
    DriverMismatch,
    #[error("a reward or goal refused: {0}")]
    Reward(#[from] RewardError),
    #[error("a goal refused: {0}")]
    Goal(#[from] GoalError),
    #[error("pay refused: {0}")]
    Pay(#[from] LedgerPayError),
    #[error("the flag refused: {0}")]
    Flag(#[from] FlagError),
    #[error("no budget is published for that time")]
    NoBudget,
    #[error("the bytes could not be read: {0}")]
    Cbor(#[from] CborError),
}

fn cbor(e: CborError) -> PayWriteError {
    PayWriteError::Cbor(e)
}

/// The book's signature check on a replica: every record's envelope signature was verified before it got here
/// (`HouseholdStore::apply` for the own log, `PayReplica::merge` for a fetched one), so the book trusts what it is given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Trusted;

impl SignatureCheck for Trusted {
    fn verify(&self, _device: DeviceId, _message: &[u8], _signature: &[u8]) -> bool {
        true
    }
}

/// The driver an account belongs to is the household's driver device.
pub fn driver_ref(device: DeviceId) -> DriverRef {
    DriverRef::from_u128(device.as_u128())
}

/// The id a pay run is known by (a pay-mismatch event and a release name it).
pub fn run_id(run: &PayRun) -> EventId {
    let mut input = run.household.as_u128().to_be_bytes().to_vec();
    input.extend_from_slice(&run.period.from().unix_millis().to_be_bytes());
    input.extend_from_slice(&run.period.cut().unix_millis().to_be_bytes());
    input.extend_from_slice(&run.revision.to_be_bytes());
    derived_id(&input, EventId::from_u128(0), 0)
}

// ---- the chain -------------------------------------------------------------------------------------------------------

/// The hash of a transaction: SHA-256 of its record payload. The next transaction's `prev` holds it.
pub fn tx_hash(t: &PayBookTransaction) -> Result<Hash, CborError> {
    let mut w = Writer::new();
    t.encode(&mut w)?;
    Ok(sha256(&w.finish()))
}

/// Recomputes every hash of `txs` (sorted by sequence) and refuses a break: a gap or repeat in the sequence, a wrong version,
/// or a `prev` that is not the hash of the transaction before (PAY-026).
pub fn verify_chain(device: DeviceId, txs: &[PayBookTransaction]) -> Result<(), PayWriteError> {
    let mut prev = GENESIS;
    for (i, t) in txs.iter().enumerate() {
        let want = u64::try_from(i).map_err(|_| PayWriteError::Invalid("a chain this long"))?.saturating_add(1);
        if t.sequence != want || t.prev != prev || t.chain_version != CHAIN_VERSION {
            return Err(PayWriteError::ChainBroken { device, sequence: t.sequence });
        }
        prev = tx_hash(t).map_err(cbor)?;
    }
    Ok(())
}

fn account_code(a: Account) -> (u8, Option<DriverRef>) {
    match a {
        Account::WagesExpense => (0, None),
        Account::RewardsExpense => (1, None),
        Account::ReimbursedExpense => (2, None),
        Account::DeductionsRecovered => (3, None),
        Account::EmployerFunds => (4, None),
        Account::PaidOutside => (5, None),
        Account::OpeningEquity => (6, None),
        Account::WagesPayable(d) => (7, Some(d)),
        Account::AdvancesReceivable(d) => (8, Some(d)),
        Account::LoansReceivable(d) => (9, Some(d)),
        Account::ExpenseFloat(d) => (10, Some(d)),
        Account::UnallocatedCredit(d) => (11, Some(d)),
    }
}

/// The account of a wire code; the per-driver accounts (7-11) belong to `driver`.
pub fn account_from(code: u8, driver: DriverRef) -> Result<Account, PayWriteError> {
    Ok(match code {
        0 => Account::WagesExpense,
        1 => Account::RewardsExpense,
        2 => Account::ReimbursedExpense,
        3 => Account::DeductionsRecovered,
        4 => Account::EmployerFunds,
        5 => Account::PaidOutside,
        6 => Account::OpeningEquity,
        7 => Account::WagesPayable(driver),
        8 => Account::AdvancesReceivable(driver),
        9 => Account::LoansReceivable(driver),
        10 => Account::ExpenseFloat(driver),
        11 => Account::UnallocatedCredit(driver),
        _ => return Err(PayWriteError::Invalid("an unknown account")),
    })
}

/// The record of a ledger transaction at `sequence`, chained after `prev`. Only the entries, the id and the event date are
/// kept on the wire (the kind has no note, actor or source: see the hand-back).
pub fn to_record(tx: &Transaction, driver: DriverRef, sequence: u64, prev: Hash) -> Result<PayBookTransaction, PayWriteError> {
    if tx.entries.len() > MAX_ENTRIES {
        return Err(PayWriteError::Invalid("too many entries"));
    }
    let mut entries = Vec::with_capacity(tx.entries.len());
    for e in &tx.entries {
        let (code, owner) = account_code(e.account);
        if owner.is_some_and(|d| d != driver) {
            return Err(PayWriteError::DriverMismatch);
        }
        entries.push((code, u8::from(e.side == Side::Credit), e.amount.money()));
    }
    Ok(PayBookTransaction { id: tx.id, sequence, chain_version: CHAIN_VERSION, prev, entries, at: tx.occurred_on })
}

/// The ledger transaction a stored record stands for (the fields the wire does not keep are filled in: the actor is the
/// employer, the reason `Payroll`, the note a fixed text, the source the id itself).
pub fn from_record(device: DeviceId, rec: &PayBookTransaction, driver: DriverRef) -> Result<Transaction, PayWriteError> {
    let mut entries = Vec::with_capacity(rec.entries.len());
    for (code, side, amount) in &rec.entries {
        let amount = Amount::new(*amount)?;
        let account = account_from(*code, driver)?;
        entries.push(if *side == 0 { Entry::debit(account, amount) } else { Entry::credit(account, amount) });
    }
    Ok(Transaction {
        id: rec.id,
        occurred_on: rec.at,
        created_at: rec.at,
        entries,
        actor: BookActor::Employer,
        device,
        source: rec.id,
        reason_code: ReasonCode::Payroll,
        note: "pay-book record".to_owned(),
        evidence: Vec::new(),
        legal_basis: None,
        reverses: None,
        signature: Vec::new(),
    })
}

fn scan<S: Store, K: RecordKind>(store: &HouseholdStore<S>, device: DeviceId) -> Result<Vec<K>, PayWriteError> {
    let raw = store.store();
    let mut out = Vec::new();
    let Some(last) = raw.last_seq(device).map_err(|e| crate::x_records::log(crate::session::SessionError::Store(e)))? else { return Ok(out) };
    for n in 1..=last.get() {
        let Some(bytes) = raw.get(RecordId::new(device, Seq::new(n))).map_err(|e| crate::x_records::log(crate::session::SessionError::Store(e)))? else { continue };
        let env = Envelope::decode(&bytes).map_err(RecordWriteError::Envelope)?;
        if env.tag == K::TAG && env.schema_version == K::SCHEMA_VERSION {
            out.push(env.payload_as::<K>().map_err(RecordWriteError::Envelope)?);
        }
    }
    Ok(out)
}

// ---- the replica -----------------------------------------------------------------------------------------------------

/// One posting device's pay-book chain, as a phone holds it: its own (read from its log) or fetched (merged).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayReplica {
    posting: DeviceId,
    chain: Vec<PayBookTransaction>,
}

impl PayReplica {
    pub fn empty(posting: DeviceId) -> Self {
        Self { posting, chain: Vec::new() }
    }

    /// The chain `posting` wrote into the local log; refused if it breaks.
    pub fn from_store<S: Store>(store: &HouseholdStore<S>, posting: DeviceId) -> Result<Self, PayWriteError> {
        let chain = scan::<_, PayBookTransaction>(store, posting)?;
        verify_chain(posting, &chain)?;
        Ok(Self { posting, chain })
    }

    pub fn len(&self) -> usize {
        self.chain.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chain.is_empty()
    }

    pub fn transactions(&self) -> &[PayBookTransaction] {
        &self.chain
    }

    /// The sequence and `prev` the next transaction takes.
    pub fn next(&self) -> Result<(u64, Hash), PayWriteError> {
        match self.chain.last() {
            None => Ok((1, GENESIS)),
            Some(t) => Ok((t.sequence.checked_add(1).ok_or(PayWriteError::Invalid("a chain this long"))?, tx_hash(t).map_err(cbor)?)),
        }
    }

    /// Merges fetched envelopes (the posting device's pay-book records, as bytes) by the union of sequences. Each envelope is
    /// checked (household, the posting device's signature with `key`, canonical form, kind), a repeat is skipped, another
    /// transaction at a known sequence is a break, and the chain of the union is recomputed. Any refusal leaves the replica as it
    /// was (nothing applied). Returns how many transactions were new.
    pub fn merge(&mut self, records: &[Vec<u8>], household: HouseholdId, key: &VerifyingKey) -> Result<usize, PayWriteError> {
        if records.len() > MAX_MERGE {
            return Err(PayWriteError::Invalid("too many records in one merge"));
        }
        let mut next = self.chain.clone();
        let mut added = 0;
        for bytes in records {
            if bytes.len() > MAX_RECORD_BYTES {
                return Err(PayWriteError::Invalid("a record is too large"));
            }
            let env = Envelope::decode(bytes).map_err(RecordWriteError::Envelope)?;
            if env.household != household || env.id.device() != self.posting {
                return Err(PayWriteError::Invalid("a record of another household or device"));
            }
            env.verify(key).map_err(RecordWriteError::Envelope)?;
            if env.encode().map_err(cbor)? != *bytes {
                return Err(PayWriteError::Invalid("a record is not in canonical form"));
            }
            if env.tag != PayBookTransaction::TAG || env.schema_version != PayBookTransaction::SCHEMA_VERSION {
                return Err(PayWriteError::Invalid("not a pay-book record"));
            }
            let tx: PayBookTransaction = env.payload_as().map_err(RecordWriteError::Envelope)?;
            match next.iter().find(|t| t.sequence == tx.sequence) {
                Some(old) if *old == tx => {}
                Some(_) => return Err(PayWriteError::ChainBroken { device: self.posting, sequence: tx.sequence }),
                None => {
                    next.push(tx);
                    added += 1;
                }
            }
        }
        next.sort_by_key(|t| t.sequence);
        verify_chain(self.posting, &next)?;
        self.chain = next;
        Ok(added)
    }

    /// The book this chain makes, posted in sequence order (every posting is checked again: balanced, no overdraft).
    pub fn book(&self, driver: DriverRef) -> Result<Book<Trusted>, PayWriteError> {
        let mut book = Book::new(self.posting, Trusted);
        for rec in &self.chain {
            book.post(self.posting, from_record(self.posting, rec, driver)?)?;
        }
        Ok(book)
    }
}

// ---- posting ---------------------------------------------------------------------------------------------------------

fn is_owner_write(a: &Actor, what: &'static str) -> Result<(), PayWriteError> {
    refuse_unless(a, false, what).map_err(PayWriteError::from)
}

/// Checks `tx` against the whole book as it stands (balanced, noted, no overdraft, new id) and returns the replica's next slot.
fn precheck<S: Store>(a: &Actor, store: &HouseholdStore<S>, driver: DriverRef, txs: &[Transaction]) -> Result<(), PayWriteError> {
    let mut book = PayReplica::from_store(store, a.device)?.book(driver)?;
    for tx in txs {
        if tx.device != a.device {
            return Err(PayWriteError::Invalid("the transaction names another device"));
        }
        if book.post(a.device, tx.clone())? == PostOutcome::Exists {
            return Err(PayWriteError::Book(BookError::IdConflict));
        }
    }
    Ok(())
}

/// Owner: builds and signs the record of one ledger transaction (nothing is applied). Role rule and the book's rules first.
pub fn build_post_transaction<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, driver: DriverRef, tx: &Transaction) -> Result<Vec<u8>, PayWriteError> {
    is_owner_write(a, "a pay-book transaction")?;
    precheck(a, store, driver, std::slice::from_ref(tx))?;
    let (sequence, prev) = PayReplica::from_store(store, a.device)?.next()?;
    let rec = to_record(tx, driver, sequence, prev)?;
    // Money asks for user authentication.
    Ok(build(a, store, keys, times, None, &rec, true)?)
}

/// Owner: posts one ledger transaction as the next pay-book record (PAY-006).
pub fn post_transaction<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, driver: DriverRef, tx: &Transaction) -> Result<Committed, PayWriteError> {
    let bytes = build_post_transaction(a, store, keys, times, driver, tx)?;
    store.apply(&bytes).map_err(|e| PayWriteError::Write(crate::x_records::log(e)))
}

fn new_tx(a: &Actor, id: EventId, source: EventId, at: Timestamp, entries: Vec<Entry>, reason: ReasonCode, note: &str) -> Transaction {
    Transaction {
        id,
        occurred_on: at,
        created_at: at,
        entries,
        actor: BookActor::Employer,
        device: a.device,
        source,
        reason_code: reason,
        note: note.to_owned(),
        evidence: Vec::new(),
        legal_basis: None,
        reverses: None,
        signature: Vec::new(),
    }
}

/// A transaction from plain parts (what the phone shell hands over): entries are (account code, side 0 debit / 1 credit,
/// amount in minor units); the id is the caller's, so a retry is a replay.
pub fn plain_transaction(a: &Actor, driver: DriverRef, id: EventId, occurred_on: Timestamp, entries: &[(u8, u8, i64)], note: &str) -> Result<Transaction, PayWriteError> {
    if entries.len() > MAX_ENTRIES {
        return Err(PayWriteError::Invalid("too many entries"));
    }
    let mut out = Vec::with_capacity(entries.len());
    for (code, side, minor) in entries {
        let amount = Amount::from_minor(*minor)?;
        let account = account_from(*code, driver)?;
        out.push(match side {
            0 => Entry::debit(account, amount),
            1 => Entry::credit(account, amount),
            _ => return Err(PayWriteError::Invalid("a side is 0 or 1")),
        });
    }
    Ok(new_tx(a, id, id, occurred_on, out, ReasonCode::Payroll, note))
}

const fn acct(a: Acct, driver: DriverRef) -> Account {
    match a {
        Acct::WagesPayable => Account::WagesPayable(driver),
        // The pending hold is a liability the wages owed move into until the payment is recorded (UnallocatedCredit).
        Acct::Pending => Account::UnallocatedCredit(driver),
        Acct::PaidOut => Account::PaidOutside,
    }
}

/// The transactions of a release's stated moves: `from` is debited, `to` credited; ids come from `source` and the position.
pub fn release_transactions(a: &Actor, driver: DriverRef, source: EventId, at: Timestamp, moves: &[Move]) -> Result<Vec<Transaction>, PayWriteError> {
    if moves.len() > MAX_ENTRIES {
        return Err(PayWriteError::Invalid("too many moves"));
    }
    let mut out = Vec::with_capacity(moves.len());
    for (i, m) in moves.iter().enumerate() {
        let n = u8::try_from(i).map_err(|_| PayWriteError::Invalid("too many moves"))?;
        let amount = Amount::new(m.amount)?;
        let entries = vec![Entry::debit(acct(m.from, driver), amount), Entry::credit(acct(m.to, driver), amount)];
        out.push(new_tx(a, derived_id(b"release", source, n), source, at, entries, ReasonCode::Payout, "pay release"));
    }
    Ok(out)
}

/// Owner: posts a release's moves (PAY-009), all or none as far as the book's rules go: every move is checked against the book
/// before the first is written. `moves` come from `PendingRelease::reserve`, `pay`, `pay_part` or `void`.
pub fn post_release<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, driver: DriverRef, source: EventId, moves: &[Move]) -> Result<Vec<Committed>, PayWriteError> {
    is_owner_write(a, "a pay release")?;
    let txs = release_transactions(a, driver, source, times.wall, moves)?;
    precheck(a, store, driver, &txs)?;
    txs.iter().map(|tx| post_transaction(a, store, keys, times, driver, tx)).collect()
}

// ---- the driver's pay check and statement answer ---------------------------------------------------------------------

/// Driver: recomputes a posted run with the one pay function; a differing figure is written as a signed mismatch event (PAY-038)
/// and returned. The same figures give `None` and write nothing.
pub fn check_pay_run<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, run: EventId, posted_due: Money, input: &PayInput) -> Result<Option<Committed>, PayWriteError> {
    let Some(bytes) = build_check_pay_run(a, store, keys, times, run, posted_due, input)? else { return Ok(None) };
    store.apply(&bytes).map(Some).map_err(|e| PayWriteError::Write(crate::x_records::log(e)))
}

/// `check_pay_run` without applying: the signed mismatch record's bytes (the phone applies them through its session, so an upload is queued).
pub fn build_check_pay_run<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, run: EventId, posted_due: Money, input: &PayInput) -> Result<Option<Vec<u8>>, PayWriteError> {
    refuse_owner(a, "a pay mismatch")?;
    let Some(m) = check_posted(posted_due, input)? else { return Ok(None) };
    Ok(Some(build(a, store, keys, times, None, &MismatchEvent { run, signed: m.posted, recomputed: m.recomputed, at: times.wall }, false)?))
}

/// What the answer is about: SHA-256 over the statement's lines, payments and balances.
pub fn statement_digest(s: &Statement) -> Result<Hash, CborError> {
    let mut w = Writer::new();
    w.array(8)?.u128(s.household.as_u128())?.i64(s.period.from().unix_millis())?.i64(s.period.cut().unix_millis())?.u64(u64::from(s.revision))?;
    put_list(&mut w, &s.lines, put_line)?;
    put_list(&mut w, &s.payments, |w, p| w.array(2)?.u128(p.id.as_u128())?.i64(p.amount.minor()).map(drop))?;
    w.i64(s.advance_balance.minor())?.i64(s.loan_balance.minor())?;
    Ok(sha256(&w.finish()))
}

/// Driver: the answer to a period statement as a signed record (PAY-044). The employer's daily digest gets one item for
/// "Not confirmed" (`DigestItem`), none for "Confirmed"; the server raises it from the record.
pub fn answer_statement<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, statement: &Statement, answer: Answer) -> Result<(Committed, Option<DigestItem>), PayWriteError> {
    let (bytes, item) = build_answer_statement(a, store, keys, times, statement, answer)?;
    Ok((store.apply(&bytes).map_err(|e| PayWriteError::Write(crate::x_records::log(e)))?, item))
}

/// `answer_statement` without applying: the signed answer's bytes and the digest item.
pub fn build_answer_statement<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, statement: &Statement, answer: Answer) -> Result<(Vec<u8>, Option<DigestItem>), PayWriteError> {
    refuse_owner(a, "a statement answer")?;
    let rec = StatementAnswerRecord { period_start: statement.period.from(), period_end: statement.period.cut(), statement: statement_digest(statement).map_err(cbor)?, confirmed: answer == Answer::Confirmed, at: times.wall };
    Ok((build(a, store, keys, times, None, &rec, false)?, statement.answer(answer).digest_item()))
}

// ---- closed periods (PAY-021, PAY-025) ------------------------------------------------------------------------------

fn flag_code(f: EvidenceFlag) -> u64 {
    match f {
        EvidenceFlag::MockGps => 0,
        EvidenceFlag::OutsideFence => 1,
        EvidenceFlag::ClockDrift => 2,
        EvidenceFlag::NoLocation => 3,
        EvidenceFlag::NoSelfie => 4,
        EvidenceFlag::Order => 5,
    }
}

fn flag_from(c: u64) -> Result<EvidenceFlag, CborError> {
    Ok(match c {
        0 => EvidenceFlag::MockGps,
        1 => EvidenceFlag::OutsideFence,
        2 => EvidenceFlag::ClockDrift,
        3 => EvidenceFlag::NoLocation,
        4 => EvidenceFlag::NoSelfie,
        5 => EvidenceFlag::Order,
        _ => return Err(CborError::Invalid("unknown evidence flag")),
    })
}

fn class_code(c: DayClass) -> u64 {
    match c {
        DayClass::Rest => 0,
        DayClass::Holiday => 1,
        DayClass::Leave => 2,
        DayClass::Absent => 3,
        DayClass::Half => 4,
        DayClass::Present => 5,
    }
}

fn class_from(c: u64) -> Result<DayClass, CborError> {
    Ok(match c {
        0 => DayClass::Rest,
        1 => DayClass::Holiday,
        2 => DayClass::Leave,
        3 => DayClass::Absent,
        4 => DayClass::Half,
        5 => DayClass::Present,
        _ => return Err(CborError::Invalid("unknown day class")),
    })
}

fn put_run(w: &mut Writer, r: &PayRun) -> Result<(), CborError> {
    w.array(8)?.u128(r.household.as_u128())?.i64(r.period.from().unix_millis())?.i64(r.period.cut().unix_millis())?.u64(u64::from(r.revision))?;
    match r.rate {
        Rate::Hourly { per_hour } => w.array(3)?.u64(0)?.i64(per_hour.minor())?.u64(0)?,
        Rate::Salary { per_period, period_days } => w.array(3)?.u64(1)?.i64(per_period.minor())?.u64(u64::from(period_days))?,
    };
    put_list(w, &r.days, |w, d| {
        w.array(4)?.i64(d.day_start.unix_millis())?.u64(u64::from(d.approved.get()))?.u64(class_code(d.class))?;
        put_list(w, &d.flags, |w, f| w.u64(flag_code(*f)).map(drop))
    })?;
    w.array(4)?;
    put_list(w, &r.result.lines, put_line)?;
    w.i64(r.result.gross.minor())?.i64(r.result.due.minor())?;
    // A carried term is stored as a line of its own kind (applied and carried zero).
    put_list(w, &r.result.carry, |w, t| put_line(w, &PayLine { kind: LineKind::Term(t.kind), source: Some(t.source), basis: t.basis, amount: t.amount, applied: Money::ZERO, carried: Money::ZERO }))
}

fn get_run(r: &mut Reader<'_>) -> Result<PayRun, CborError> {
    r.array(8)?;
    let household = HouseholdId::from_u128(r.u128()?);
    let (from, cut) = (Timestamp::from_unix_millis(r.i64()?), Timestamp::from_unix_millis(r.i64()?));
    let period = PayPeriod::new(from, cut).map_err(|_| CborError::Invalid("a period ends before it starts"))?;
    let revision = r.u32()?;
    r.array(3)?;
    let rate = match (r.u64()?, r.i64()?, r.u32()?) {
        (0, per_hour, 0) => Rate::Hourly { per_hour: Money::from_minor(per_hour) },
        (1, per_period, period_days) => Rate::Salary { per_period: Money::from_minor(per_period), period_days },
        _ => return Err(CborError::Invalid("unknown rate")),
    };
    let days = get_list(r, |r| {
        r.array(4)?;
        let (day_start, approved, class) = (Timestamp::from_unix_millis(r.i64()?), Minutes::new(r.u32()?), class_from(r.u64()?)?);
        let flags = get_list(r, |r| flag_from(r.u64()?))?;
        Ok(DayRecord { day_start, approved, class, flags })
    })?;
    r.array(4)?;
    let lines = get_list(r, get_line)?;
    let (gross, due) = (Money::from_minor(r.i64()?), Money::from_minor(r.i64()?));
    let carry = get_list(r, |r| {
        let l = get_line(r)?;
        match (l.kind, l.source) {
            (LineKind::Term(kind), Some(source)) => Ok(Term { kind, source, amount: l.amount, basis: l.basis }),
            _ => Err(CborError::Invalid("a carried term is a term line with a source")),
        }
    })?;
    Ok(PayRun { household, period, revision, rate, days, result: PayResult { lines, gross, due, carry } })
}

/// The bytes of a closed period's runs, the form that goes to md-archive and comes back.
pub fn encode_archived(a: &Archived) -> Result<Vec<u8>, CborError> {
    let mut w = Writer::new();
    w.array(4)?.u128(a.household.as_u128())?.i64(a.period.from().unix_millis())?.i64(a.period.cut().unix_millis())?;
    put_list(&mut w, &a.revisions, put_run)?;
    Ok(w.finish())
}

pub fn decode_archived(bytes: &[u8]) -> Result<Archived, CborError> {
    let mut r = Reader::new(bytes);
    r.array(4)?;
    let household = HouseholdId::from_u128(r.u128()?);
    let (from, cut) = (Timestamp::from_unix_millis(r.i64()?), Timestamp::from_unix_millis(r.i64()?));
    let period = PayPeriod::new(from, cut).map_err(|_| CborError::Invalid("a period ends before it starts"))?;
    let revisions = get_list(&mut r, get_run)?;
    r.finish()?;
    Ok(Archived { household, period, revisions })
}

/// One closed period ready for md-archive: its bytes and the content id (SHA-256 of the bytes) the archive names it by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveItem {
    pub id: Hash,
    pub bytes: Vec<u8>,
    pub archived: Archived,
}

/// Takes the closed periods older than the phone keeps (90 days) off `runs` and encodes them. The caller uploads each item and
/// drops it only after the archive's acknowledgement; on a failed upload `restore_archived` puts it back. If an item cannot be
/// encoded every period is put back and the error returned.
pub fn archive_closed(runs: &mut PayRuns, now: Timestamp) -> Result<Vec<ArchiveItem>, PayWriteError> {
    let old = runs.archive_old(now);
    let mut items = Vec::with_capacity(old.len());
    let mut failed = None;
    for archived in &old {
        match encode_archived(archived) {
            Ok(bytes) => items.push(ArchiveItem { id: sha256(&bytes), bytes, archived: archived.clone() }),
            Err(e) => {
                failed = Some(e);
                break;
            }
        }
    }
    if let Some(e) = failed {
        old.into_iter().for_each(|a| runs.restore(a));
        return Err(cbor(e));
    }
    Ok(items)
}

/// Puts fetched archive bytes back on `runs`; the bytes must hash to `id` (the name they were archived under).
pub fn restore_archived(runs: &mut PayRuns, id: &Hash, bytes: &[u8]) -> Result<Archived, PayWriteError> {
    if sha256(bytes) != *id {
        return Err(PayWriteError::Invalid("the fetched bytes do not match their name"));
    }
    let archived = decode_archived(bytes).map_err(cbor)?;
    runs.restore(archived.clone());
    Ok(archived)
}

// ---- rewards (RWD-06, RWD-07, RWD-08, RWD-20, RWD-22) ----------------------------------------------------------------

/// Owner: publishes the budget, the per-period cap and the rules of a period. They must be stored before the period starts
/// (RWD-07): the time on the record is the device's, and one at or after `period_start` is refused before anything is signed.
#[allow(clippy::too_many_arguments)]
pub fn publish_budget<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, id: EventId, period_start: Timestamp, period_end: Timestamp, budget: Money, cap: Money, rules: Vec<(u64, u8, u32, Money)>) -> Result<Committed, PayWriteError> {
    let bytes = build_publish_budget(a, store, keys, times, id, period_start, period_end, budget, cap, rules)?;
    store.apply(&bytes).map_err(|e| PayWriteError::Write(crate::x_records::log(e)))
}

/// `publish_budget` without applying: the signed record's bytes.
pub fn build_publish_budget<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, id: EventId, period_start: Timestamp, period_end: Timestamp, budget: Money, cap: Money, rules: Vec<(u64, u8, u32, Money)>) -> Result<Vec<u8>, PayWriteError> {
    is_owner_write(a, "a reward budget")?;
    let period = RewardPeriod::new(period_start, period_end)?;
    RewardBudget::new(period, budget, cap)?;
    if times.wall >= period_start {
        return Err(RewardError::RuleNotApplicable.into());
    }
    if rules.len() > MAX_RULES {
        return Err(PayWriteError::Invalid("too many rules"));
    }
    if rules.iter().any(|(_, _, _, reward)| *reward > cap) {
        return Err(RewardError::OverCap.into());
    }
    Ok(build(a, store, keys, times, None, &BudgetPublished { id, period_start, period_end, budget, cap, rules, published_at: times.wall }, false)?)
}

/// What the employer approves: one earned reward.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RewardInput {
    pub id: EventId,
    pub goal: Option<u64>,
    pub kind: RewardKind,
    pub amount: Money,
    pub events: Vec<EventId>,
    pub week_close: Timestamp,
    pub flag_window: Minutes,
}

/// A reward ready to write: its ledger transaction, its record and the domain entry (for the flag check).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RewardPlan {
    pub transaction: Transaction,
    pub record: RewardRecord,
    pub entry: RewardEntry,
}

/// Owner: checks a reward against the stored budget and the ledger and makes its parts, writing nothing. The budget is the
/// latest published one whose period holds now; the rule must have been published before the period began (RWD-07); the amount
/// is checked against the cap and the budget left after what the ledger already holds as rewards in the period (RWD-08, `fund`).
pub fn plan_reward<S: Store>(a: &Actor, store: &HouseholdStore<S>, times: TimeFields, driver: DriverRef, input: &RewardInput) -> Result<RewardPlan, PayWriteError> {
    is_owner_write(a, "a reward")?;
    let now = times.wall;
    let published = scan::<_, BudgetPublished>(store, a.device)?;
    let bp = published.iter().rev().find(|b| b.period_start <= now && now < b.period_end).ok_or(PayWriteError::NoBudget)?;
    let period = RewardPeriod::new(bp.period_start, bp.period_end)?;
    let rule = RewardRule { kind: input.kind, amount: input.amount, period, published_at: bp.published_at };
    let budget = RewardBudget::new(period, bp.budget, bp.cap)?;
    let entry = propose(rule, &budget, input.events.clone(), input.week_close, now)?.approve(EmployerApproval { approved_at: now }, input.flag_window)?;
    let payable_after = input.week_close.checked_add(input.flag_window).map_err(RewardError::from)?;
    let book = PayReplica::from_store(store, a.device)?.book(driver)?;
    let spent = book.turnover_in(Account::RewardsExpense, Side::Debit, BookPeriod { start: bp.period_start, end: bp.period_end })?;
    budget.fund(spent, entry.amount)?;
    let amount = Amount::new(entry.amount)?;
    let entries = vec![Entry::debit(Account::RewardsExpense, amount), Entry::credit(Account::WagesPayable(driver), amount)];
    let transaction = new_tx(a, derived_id(b"reward", input.id, 0), input.id, now, entries, ReasonCode::Reward, "reward");
    let record = RewardRecord { id: input.id, goal: input.goal, amount: entry.amount, earned_at: now, payable_after };
    Ok(RewardPlan { transaction, record, entry })
}

/// Owner: builds and signs the reward's record (nothing applied); its ledger transaction is `build_post_transaction`.
pub fn build_reward_record<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, plan: &RewardPlan) -> Result<Vec<u8>, PayWriteError> {
    Ok(build(a, store, keys, times, None, &plan.record, false)?)
}

/// Owner: approves a reward: the ledger entry (RWD-06) and the reward record, after the budget checks. Returns the domain entry.
pub fn post_reward<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, driver: DriverRef, input: &RewardInput) -> Result<RewardPlan, PayWriteError> {
    let plan = plan_reward(a, store, times, driver, input)?;
    post_transaction(a, store, keys, times, driver, &plan.transaction)?;
    write(a, store, keys, times, None, &plan.record, false)?;
    Ok(plan)
}

/// The confirmed flag of md-flags as the reward check reads it (RWD-06): the flag is on `event`; the confirmation time is the
/// flag's own.
pub fn confirmed_flag(flag: &Flag<Confirmed>, event: EventId) -> Result<ConfirmedFlag, PayWriteError> {
    let (_, entry) = flag.clone().deduct(Money::from_minor(1))?;
    Ok(ConfirmedFlag { event, confirmed_at: entry.confirmed_at })
}

/// Owner: a reward that a confirmed flag cancelled inside its window is reversed in the ledger (a mirrored transaction); a reward
/// in any other state is left as it is. Returns whether a reversal was posted.
#[allow(clippy::too_many_arguments)]
pub fn cancel_reward<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, driver: DriverRef, plan: &RewardPlan, flags: &[ConfirmedFlag]) -> Result<bool, PayWriteError> {
    is_owner_write(a, "a reward cancellation")?;
    if plan.entry.state_at(times.wall, flags) != RewardState::Cancelled {
        return Ok(false);
    }
    let reversal = plan.transaction.reversal_of(derived_id(b"reward-cancel", plan.record.id, 0), times.wall, a.device, BookActor::Employer, "reward cancelled by a confirmed flag".to_owned());
    post_transaction(a, store, keys, times, driver, &reversal)?;
    Ok(true)
}

/// The day's figures (RWD-20), computed from the ledger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DailyFigure {
    /// What accrued in the day (wages, rewards, reimbursed expenses).
    pub gross: Money,
    /// What the driver is owed now.
    pub net: Money,
}

/// The driver's figure for the day `[day_start, day_end)`; the boundaries are the shift's: a day ends when the shift ends, so
/// work after midnight still belongs to the shift's day. Gross and net are apart. A day with no activity gives `None` (silence).
pub fn daily_figure<V: SignatureCheck>(book: &Book<V>, driver: DriverRef, day_start: Timestamp, day_end: Timestamp) -> Result<Option<DailyFigure>, BookError> {
    let day = BookPeriod { start: day_start, end: day_end };
    let mut gross = Money::ZERO;
    for account in [Account::WagesExpense, Account::RewardsExpense, Account::ReimbursedExpense] {
        gross = gross.checked_add(book.turnover_in(account, Side::Debit, day)?)?;
    }
    let payable = Account::WagesPayable(driver);
    let moved = book.turnover_in(payable, Side::Debit, day)?.checked_add(book.turnover_in(payable, Side::Credit, day)?)?;
    if gross == Money::ZERO && moved == Money::ZERO {
        return Ok(None);
    }
    Ok(Some(DailyFigure { gross, net: book.balance(payable)? }))
}

fn metric_of(code: u8) -> Result<Metric, PayWriteError> {
    match code {
        0 => Ok(Metric::WeeklyScore),
        1 => Ok(Metric::CleanDays),
        _ => Err(PayWriteError::Invalid("an unknown goal metric")),
    }
}

/// The recorded weekly rate: the mean of the last `RATE_WEEKS` weekly figures (0 for no data).
pub fn recent_rate_per_week(weeks: &[u32]) -> u32 {
    let recent = &weeks[weeks.len().saturating_sub(RATE_WEEKS)..];
    let sum: u64 = recent.iter().map(|w| u64::from(*w)).sum();
    u32::try_from(sum.checked_div(u64::try_from(recent.len()).unwrap_or(0)).unwrap_or(0)).unwrap_or(u32::MAX)
}

/// Owner: proposes a goal; the target must be reachable in 3 to 5 weeks at the recorded weekly rate (RWD-22).
pub fn propose_goal<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, goal: u64, metric: u8, target: u32, recent_per_week: u32) -> Result<Committed, PayWriteError> {
    is_owner_write(a, "a goal proposal")?;
    GoalProposal::new(GoalId(goal), a.household, metric_of(metric)?, target, times.wall)?;
    check_threshold(target, recent_per_week)?;
    Ok(write(a, store, keys, times, None, &GoalProposed { goal, metric, target, at: times.wall }, false)?)
}

/// Driver: accepts a proposed goal; the threshold is checked again at the driver's own recorded rate (RWD-22).
pub fn accept_goal<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, proposed: &GoalProposed, recent_per_week: u32) -> Result<(Committed, AcceptedGoal), PayWriteError> {
    refuse_owner(a, "a goal acceptance")?;
    let proposal = GoalProposal::new(GoalId(proposed.goal), a.household, metric_of(proposed.metric)?, proposed.target, proposed.at)?;
    check_threshold(proposed.target, recent_per_week)?;
    let accepted = proposal.accept(times.wall)?;
    Ok((write(a, store, keys, times, None, &GoalAccepted { goal: proposed.goal, at: times.wall }, false)?, accepted))
}

/// The balances of every account the book holds, for comparing two books.
pub fn balances<V: SignatureCheck>(book: &Book<V>, driver: DriverRef) -> Result<BTreeMap<u8, Money>, BookError> {
    let mut out = BTreeMap::new();
    for code in 0..=11u8 {
        if let Ok(account) = account_from(code, driver) {
            out.insert(code, book.balance(account)?);
        }
    }
    Ok(out)
}
