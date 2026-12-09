//! R1 criteria of md-ledger-book: the two-sided pay book, payments, advances, loans and the G ledger rules.

use md_ledger::advances::*;
use md_ledger::book::*;
use md_ledger::loans::*;
use md_ledger::rules::*;
use md_types::ids::{DeviceId, EventId};
use md_types::money::Money;
use md_types::time::{Minutes, Timestamp};
use sha2::{Digest, Sha256};

const MIN: i64 = 60_000;
const DAY: i64 = 24 * 60 * MIN;
/// The employer's primary device, the household's posting device.
const EMP: DeviceId = DeviceId::from_u128(1);
const EMP2: DeviceId = DeviceId::from_u128(2);
const DRV_DEV: DeviceId = DeviceId::from_u128(3);
const D: DriverRef = DriverRef::from_u128(7);

fn ts(day: i64) -> Timestamp {
    Timestamp::from_unix_millis(day * DAY)
}

fn amt(minor: i64) -> Amount {
    Amount::from_minor(minor).unwrap()
}

fn money(minor: i64) -> Money {
    Money::from_minor(minor)
}

fn eid(n: u128) -> EventId {
    EventId::from_u128(n)
}

/// A toy device key: the signature is a hash of the device id and the message.
fn toy_sign(device: DeviceId, message: &[u8]) -> Vec<u8> {
    Sha256::new().chain_update(device.as_u128().to_be_bytes()).chain_update(message).finalize().to_vec()
}

struct Toy;

impl SignatureCheck for Toy {
    fn verify(&self, device: DeviceId, message: &[u8], signature: &[u8]) -> bool {
        toy_sign(device, message) == signature
    }
}

fn signer(device: DeviceId) -> impl Fn(&[u8]) -> Vec<u8> {
    move |m| toy_sign(device, m)
}

fn sign(mut t: Transaction) -> Transaction {
    t.signature = toy_sign(t.device, &t.signing_bytes());
    t
}

/// A signed employer transaction on event day `day`.
fn mk(id: EventId, day: i64, entries: Vec<Entry>) -> Transaction {
    sign(Transaction {
        id,
        occurred_on: ts(day),
        created_at: ts(day),
        entries,
        actor: Actor::Employer,
        device: EMP,
        source: id,
        reason_code: ReasonCode::Payroll,
        note: "monthly pay".to_owned(),
        evidence: Vec::new(),
        legal_basis: None,
        reverses: None,
        signature: Vec::new(),
    })
}

fn kind_tx(id: EventId, day: i64, kind: LedgerKind, minor: i64) -> Transaction {
    mk(id, day, kind.entries(D, amt(minor)).to_vec())
}

fn reversal(orig: &Transaction, id: EventId, day: i64, reason: &str) -> Transaction {
    sign(orig.reversal_of(id, ts(day), EMP, Actor::Employer, reason.to_owned()))
}

struct Ctx {
    book: Book<Toy>,
    pay: Payments,
    notices: NoticeQueue,
    ids: IdMaker,
    tick: i64,
}

impl Ctx {
    fn new() -> Self {
        Self { book: Book::new(EMP, Toy), pay: Payments::default(), notices: NoticeQueue::default(), ids: IdMaker::default(), tick: 0 }
    }

    fn id(&mut self) -> EventId {
        self.tick += 1;
        self.ids.make(Timestamp::from_unix_millis(self.tick * 1000))
    }

    fn post(&mut self, t: Transaction) -> PostOutcome {
        self.book.post(EMP, t).unwrap()
    }

    /// Posts a transaction with entries made by `entries` on a fresh id.
    fn post_entries(&mut self, day: i64, entries: Vec<Entry>) -> EventId {
        let id = self.id();
        self.post(mk(id, day, entries));
        id
    }

    /// Posts a ledger-kind row and returns its id.
    fn row(&mut self, day: i64, kind: LedgerKind, minor: i64) -> EventId {
        self.post_entries(day, kind.entries(D, amt(minor)).to_vec())
    }

    fn payable(&self) -> i64 {
        self.book.balance(Account::WagesPayable(D)).unwrap().minor()
    }

    fn record(&mut self, rec: PaymentRecord) -> Result<PaymentState, RuleError> {
        let sign = signer(rec.device);
        self.pay.record(&mut self.book, EMP, rec, &sign, &mut self.notices)
    }

    fn answer(&mut self, record: EventId, answer: Answer, by: Actor, device: DeviceId, day: i64) -> Result<PaymentState, RuleError> {
        let mut ack = Acknowledgement { record, answer, by, device, at: ts(day), signature: Vec::new() };
        ack.signature = toy_sign(device, &ack.signing_bytes());
        self.pay.acknowledge(&mut self.book, EMP, ack)
    }

    /// The driver answers "Received".
    fn driver_received(&mut self, record: EventId, day: i64) -> PaymentState {
        self.answer(record, Answer::Received, Actor::Driver, DRV_DEV, day).unwrap()
    }
}

fn alloc(item: OpenItem, minor: i64) -> Allocation {
    Allocation { item, amount: amt(minor) }
}

/// An employer-recorded payment on `day`; a bank, Raast or wallet method carries one receipt made from the id.
fn rec(id: EventId, kind: PaymentKind, method: Method, minor: i64, allocations: Vec<Allocation>, day: i64) -> PaymentRecord {
    let receipts = if method == Method::Cash { Vec::new() } else { vec![Receipt::of(&id.as_u128().to_be_bytes())] };
    PaymentRecord { id, driver: D, kind, method, amount: amt(minor), paid_on: ts(day), recorded_at: ts(day), reference: None, receipts, allocations, recorder: Actor::Employer, device: EMP, payout_details: None }
}

fn run(n: u128) -> OpenItem {
    OpenItem::PayRun { run: eid(n), revision: 1 }
}

fn open_period() -> Period {
    Period { start: ts(0), end: ts(30) }
}

fn policy() -> AdvancePolicy {
    AdvancePolicy { enabled: true, absolute_cap: money(100_000), cap_bps: 5_000, cooldown: Minutes::new(24 * 60), ..AdvancePolicy::default() }
}

/// PAY-001: Each household has a double-entry pay book whose accounts are typed (asset, liability, equity, income, expense) and whose transactions are atomic and sum to zero.
/// Criterion: A transaction whose entries do not sum to zero is rejected; a failed transaction leaves no partial entry.
#[test]
fn pay_001() {
    let mut c = Ctx::new();
    let unbalanced = mk(eid(1), 1, vec![Entry::debit(Account::WagesExpense, amt(100)), Entry::credit(Account::WagesPayable(D), amt(99))]);
    assert_eq!(c.book.post(EMP, unbalanced), Err(BookError::Unbalanced));
    let lone = mk(eid(2), 1, vec![Entry::debit(Account::WagesExpense, amt(100))]);
    assert_eq!(c.book.post(EMP, lone), Err(BookError::TooFewEntries));
    // A failure after the entries were known (an overdraft) leaves nothing either.
    let overdraft = kind_tx(eid(3), 1, LedgerKind::AdjustmentDebit, 10);
    assert_eq!(c.book.post(EMP, overdraft), Err(BookError::Overdraft));
    assert_eq!(c.book.transactions().count(), 0);
    for a in [Account::WagesExpense, Account::WagesPayable(D), Account::DeductionsRecovered, Account::PaidOutside] {
        assert_eq!(c.book.balance(a), Ok(Money::ZERO));
    }
    // The five account types are all in the chart.
    let kinds = [
        (Account::WagesExpense, AccountType::Expense),
        (Account::WagesPayable(D), AccountType::Liability),
        (Account::AdvancesReceivable(D), AccountType::Asset),
        (Account::DeductionsRecovered, AccountType::Income),
        (Account::OpeningEquity, AccountType::Equity),
    ];
    for (account, kind) in kinds {
        assert_eq!(account.kind(), kind);
    }
    c.row(1, LedgerKind::Earning, 100);
    assert_eq!(c.book.transactions().count(), 1);
}

/// PAY-002: Every balance is derived from entries; no writable balance exists.
/// Criterion: No API writes a balance; balances recomputed from entries equal the shown ones.
#[test]
fn pay_002() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 100_000);
    c.row(2, LedgerKind::Earning, 50_000);
    c.row(3, LedgerKind::AdjustmentDebit, 20_000);
    c.row(4, LedgerKind::Settlement, 30_000);
    let mut recomputed = 0i64;
    for (t, state) in c.book.transactions() {
        assert_eq!(state, TxState::Posted);
        for e in t.entries.iter().filter(|e| e.account == Account::WagesPayable(D)) {
            recomputed += if e.side == Side::Credit { e.amount.minor() } else { -e.amount.minor() };
        }
    }
    assert_eq!(recomputed, 100_000);
    assert_eq!(c.payable(), recomputed);
}

/// PAY-003: Posted entries are never edited or deleted; a correction is a reversal referencing the original and keeping its date.
/// Criterion: An edit or delete of a posted entry is refused; a reversal references the original and keeps its date.
#[test]
fn pay_003() {
    let mut c = Ctx::new();
    let id = c.row(5, LedgerKind::Earning, 1_000);
    let orig = c.book.get(id).unwrap().0.clone();
    // An edit is the same id with other fields: refused.
    let mut edited = orig.clone();
    edited.note = "edited".into();
    assert_eq!(c.book.post(EMP, sign(edited)), Err(BookError::IdConflict));
    assert_eq!(c.book.delete(id), Err(BookError::PostedIsFinal));
    // A reversal on another date is not a reversal.
    let mut moved = orig.reversal_of(eid(90), ts(9), EMP, Actor::Employer, "wrong".into());
    moved.occurred_on = ts(9);
    assert_eq!(c.book.post(EMP, sign(moved)), Err(BookError::BadReversal));
    let rev = reversal(&orig, eid(91), 9, "entered twice");
    assert_eq!(rev.reverses, Some(id));
    assert_eq!(rev.occurred_on, orig.occurred_on);
    c.post(rev);
    assert_eq!(c.payable(), 0);
    assert_eq!(c.book.voided(id).map(|v| v.reversal), Some(eid(91)));
    assert!(c.book.get(id).is_some());
}

/// PAY-004: Amounts are unsigned 64-bit integers in paisa with a currency code, and every split gives its remainder to the last part.
/// Criterion: A split of 100 paisa into 3 gives 33, 33, 34; negative amounts are not representable.
#[test]
fn pay_004() {
    let parts: Vec<i64> = split(amt(100), 3).unwrap().iter().map(|a| a.minor()).collect();
    assert_eq!(parts, [33, 33, 34]);
    assert_eq!(Amount::from_minor(-1), Err(BookError::NotPositive));
    assert_eq!(Amount::from_minor(0), Err(BookError::NotPositive));
    assert_eq!(split(amt(2), 3), Err(BookError::BadSplit));
    for total in [1_000, 5_000_000, 99_999, 7] {
        for n in 1..=7u32 {
            if let Ok(parts) = split(amt(total), n) {
                assert_eq!(parts.iter().map(|a| a.minor()).sum::<i64>(), total);
                assert!(parts[..parts.len() - 1].windows(2).all(|w| w[0] == w[1]));
            }
        }
    }
}

/// PAY-005: Transactions carry client-made 128-bit time-based ids; a replay returns exists and counts as success; the same id with other fields is a fault; an id is never reused after a transient failure.
/// Criterion: A replay returns exists; the same id with different fields returns a fault; a retried failed transaction uses a new id.
#[test]
fn pay_005() {
    let mut c = Ctx::new();
    let id = c.id();
    assert_eq!(id.as_u128() >> 64, 1000);
    let t = kind_tx(id, 1, LedgerKind::Earning, 500);
    assert_eq!(c.book.post(EMP, t.clone()), Ok(PostOutcome::Posted));
    assert_eq!(c.book.post(EMP, t.clone()), Ok(PostOutcome::Exists));
    assert_eq!(c.payable(), 500);
    let mut other = t;
    other.note = "something else".into();
    assert_eq!(c.book.post(EMP, sign(other)), Err(BookError::IdConflict));
    // A failed attempt burns its id; the retry has a new one, strictly later.
    let failed_id = c.id();
    let bad = mk(failed_id, 1, vec![Entry::debit(Account::WagesExpense, amt(5)), Entry::credit(Account::WagesPayable(D), amt(4))]);
    assert_eq!(c.book.post(EMP, bad), Err(BookError::Unbalanced));
    assert_eq!(c.book.post(EMP, kind_tx(failed_id, 1, LedgerKind::Earning, 5)), Err(BookError::IdBurned));
    let retry_id = c.id();
    assert!(retry_id > failed_id);
    assert_eq!(c.book.post(EMP, kind_tx(retry_id, 1, LedgerKind::Earning, 5)), Ok(PostOutcome::Posted));
}

/// PAY-007: One designated posting device per household enforces no-overdraft, resolve-once and the period close; other devices only propose.
/// Criterion: A non-posting device cannot post; the posting device refuses an overdraft and a second resolution.
#[test]
fn pay_007() {
    let mut c = Ctx::new();
    let earn = kind_tx(c.id(), 1, LedgerKind::Earning, 100);
    assert_eq!(c.book.post(EMP2, earn.clone()), Err(BookError::NotPostingDevice));
    assert_eq!(c.book.transactions().count(), 0);
    c.post(earn);
    let too_much = kind_tx(c.id(), 2, LedgerKind::Settlement, 101);
    assert_eq!(c.book.post(EMP, too_much), Err(BookError::Overdraft));
    let pending = c.id();
    c.book.propose_pending(EMP, kind_tx(pending, 2, LedgerKind::Settlement, 100)).unwrap();
    // The pending settlement counts: nothing more can be taken from the payable.
    let one_more = kind_tx(c.id(), 3, LedgerKind::Settlement, 1);
    assert_eq!(c.book.post(EMP, one_more), Err(BookError::Overdraft));
    assert_eq!(c.book.resolve(EMP2, pending, Resolution::Post), Err(BookError::NotPostingDevice));
    assert_eq!(c.book.resolve(EMP, pending, Resolution::Post), Ok(()));
    assert_eq!(c.book.resolve(EMP, pending, Resolution::Post), Err(BookError::AlreadyResolved));
    assert_eq!(c.book.resolve(EMP, pending, Resolution::Cancel), Err(BookError::AlreadyResolved));
}

/// PAY-011: Advances follow D10 (limits and recovery terms) and are booked as a linked wallet transfer plus Advances receivable.
/// Criterion: An advance beyond the limit formula is refused; a granted advance books a linked transfer and an Advances receivable entry.
#[test]
fn pay_011() {
    let mut c = Ctx::new();
    c.row(5, LedgerKind::Earning, 60_000);
    let mut adv = Advances::new(policy());
    let req = eid(500);
    assert_eq!(adv.request(&c.book, req, D, Some(amt(30_001)), ts(6), open_period()).unwrap_err(), AdvanceError::AboveAvailable { available: money(30_000) });
    let r = adv.request(&c.book, req, D, Some(amt(30_000)), ts(6), open_period()).unwrap();
    assert_eq!(r.available_snapshot(), money(30_000));
    adv.approve(&c.book, req, ts(6)).unwrap();
    // The payout is a payment record linked to the request; the receivable posts when it posts.
    let pid = c.id();
    c.record(rec(pid, PaymentKind::Advance, Method::Cash, 30_000, vec![alloc(OpenItem::Advance(req), 30_000)], 6)).unwrap();
    assert_eq!(c.book.balance(Account::AdvancesReceivable(D)), Ok(Money::ZERO));
    c.driver_received(pid, 6);
    adv.disbursed(req).unwrap();
    assert_eq!(c.book.balance(Account::AdvancesReceivable(D)), Ok(money(30_000)));
    assert_eq!(c.book.get(pid).unwrap().0.source, req);
    // With the settings off (their default) nothing is available.
    let mut off = Advances::new(AdvancePolicy::default());
    assert_eq!(off.request(&c.book, eid(501), D, None, ts(6), open_period()).unwrap_err(), AdvanceError::Disabled);
}

/// PAY-012: A flag creates a proposed deduction with evidence; only the employer's confirmation posts it, with an id derived from the flag id; the driver is notified with entry id, amount, evidence and explanation.
/// Criterion: For any flag type the employer can confirm a deduction of the amount the flag proposes or an amount the employer enters; the posted id is derived from the flag id, so a second confirmation posts nothing; the driver is notified with entry id, amount, evidence and explanation; no entry exists without a confirmation.
#[test]
fn pay_012() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 50_000);
    let (flag1, flag2, ev1, ev2) = (eid(101), eid(102), eid(201), eid(202));
    let mut ded = Deductions::default();
    ded.propose(flag1, D, amt(5_000), vec![ev1]).unwrap();
    ded.propose(flag2, D, amt(8_000), vec![ev2]).unwrap();
    assert_eq!(ded.propose(flag1, D, amt(1), vec![]), Err(RuleError::ProposalExists));
    assert_eq!(c.book.transactions().count(), 1, "a proposal is not an entry");
    let sign_emp = signer(EMP);

    let (tx1, n1) = ded.confirm(flag1, None, EMP, ts(3), "fuel gap on 3 May".into(), &sign_emp).unwrap();
    assert_eq!(tx1.id, deduction_id(flag1));
    assert_eq!(tx1.entries, LedgerKind::AdjustmentDebit.entries(D, amt(5_000)).to_vec());
    assert_eq!(c.book.post(EMP, tx1.clone()), Ok(PostOutcome::Posted));
    c.notices.push(n1);
    let (tx2, _) = ded.confirm(flag2, Some(amt(7_500)), EMP, ts(3), "other flag".into(), &sign_emp).unwrap();
    assert_eq!(tx2.entries, LedgerKind::AdjustmentDebit.entries(D, amt(7_500)).to_vec());
    c.post(tx2);
    // A second confirmation returns the same transaction and posts nothing.
    let (again, _) = ded.confirm(flag1, Some(amt(9_999)), EMP, ts(4), "again".into(), &sign_emp).unwrap();
    assert_eq!(again, tx1);
    assert_eq!(c.book.post(EMP, again), Ok(PostOutcome::Exists));
    assert_eq!(c.payable(), 50_000 - 5_000 - 7_500);
    assert_eq!(ded.confirm(eid(999), None, EMP, ts(3), "x".into(), &sign_emp), Err(RuleError::UnknownFlag));
    let seen = c.notices.take_for(D);
    assert_eq!(seen, [Notice::Deduction { to: D, entry: tx1.id, amount: amt(5_000), evidence: vec![ev1], explanation: "fuel gap on 3 May".into() }]);
}

/// PAY-013: Withdrawing a confirmed deduction posts a reversal and notifies the driver.
/// Criterion: A withdrawal posts a reversal referencing the deduction and a notification is delivered at the driver's next sync.
#[test]
fn pay_013() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 50_000);
    let flag = eid(101);
    let mut ded = Deductions::default();
    ded.propose(flag, D, amt(5_000), vec![eid(201)]).unwrap();
    let sign_emp = signer(EMP);
    assert_eq!(ded.withdraw(flag, eid(301), EMP, ts(4), "x".into(), &sign_emp), Err(RuleError::NotConfirmed));
    let (tx, _) = ded.confirm(flag, None, EMP, ts(3), "fuel gap".into(), &sign_emp).unwrap();
    c.post(tx.clone());
    assert_eq!(c.payable(), 45_000);
    let (rev, notice) = ded.withdraw(flag, eid(301), EMP, ts(4), "receipt found".into(), &sign_emp).unwrap();
    assert_eq!(rev.reverses, Some(tx.id));
    c.post(rev);
    c.notices.push(notice);
    assert_eq!(c.payable(), 50_000);
    // The driver gets it at the driver's sync, nobody else does.
    assert!(c.notices.take_for(DriverRef::from_u128(8)).is_empty());
    let got = c.notices.take_for(D);
    assert!(matches!(got.as_slice(), [Notice::DeductionWithdrawn { entry, reversal, .. }] if *entry == tx.id && *reversal == eid(301)));
    assert!(c.notices.take_for(D).is_empty());
}

/// PAY-014: The employer funds an expense float; expenses are recorded with evidence and approved; an approved expense clears the float; out-of-pocket expenses are reimbursed in the next run; unexplained float ages as a clearing item.
/// Criterion: A float funding, an approved expense and an out-of-pocket expense each post the stated entries; unexplained float shows age.
#[test]
fn pay_014() {
    let mut c = Ctx::new();
    let fund = c.id();
    c.record(rec(fund, PaymentKind::FloatFunding, Method::Cash, 10_000, vec![], 1)).unwrap();
    c.driver_received(fund, 1);
    assert_eq!(c.book.balance(Account::ExpenseFloat(D)), Ok(money(10_000)));
    assert_eq!(c.book.get(fund).unwrap().0.entries, float_funding(D, amt(10_000)).to_vec());

    let mut approved = mk(c.id(), 2, expense_from_float(D, amt(4_000)).to_vec());
    approved.evidence = vec![eid(700)];
    approved.reason_code = ReasonCode::Expense;
    c.post(sign(approved));
    assert_eq!(c.book.balance(Account::ExpenseFloat(D)), Ok(money(6_000)));
    assert_eq!(c.book.balance(Account::ReimbursedExpense), Ok(money(4_000)));

    c.post_entries(3, expense_out_of_pocket(D, amt(2_500)).to_vec());
    assert_eq!(c.payable(), 2_500);
    assert_eq!(c.book.balance(Account::ReimbursedExpense), Ok(money(6_500)));

    // The 6,000 left in the float since day 1 is shown as an aged clearing item on day 10.
    let found = c.book.check(ts(10), Minutes::new(3 * 24 * 60), &[]);
    assert_eq!(found, [Finding::AgedClearing { account: Account::ExpenseFloat(D), age: Minutes::new(9 * 24 * 60) }]);
}

/// PAY-015: Rewards are booked as employer Rewards expense and paid in the run or released at once; the product never funds a reward.
/// Criterion: A reward books to Rewards expense on the employer's account; no entry draws on a product-owned account.
#[test]
fn pay_015() {
    let mut c = Ctx::new();
    c.post_entries(1, reward(D, amt(3_000)).to_vec());
    assert_eq!(c.book.balance(Account::RewardsExpense), Ok(money(3_000)));
    assert_eq!(c.payable(), 3_000);
    // Only the employer's two accounts took part; the chart has no account of the product.
    for a in [Account::WagesExpense, Account::ReimbursedExpense, Account::DeductionsRecovered, Account::EmployerFunds, Account::PaidOutside, Account::OpeningEquity, Account::AdvancesReceivable(D), Account::LoansReceivable(D), Account::ExpenseFloat(D), Account::UnallocatedCredit(D)] {
        assert_eq!(c.book.balance(a), Ok(Money::ZERO));
    }
    // Released at once: a payment of the reward clears the payable.
    let pid = c.id();
    c.record(rec(pid, PaymentKind::Reward, Method::Cash, 3_000, vec![alloc(OpenItem::Reward(eid(60)), 3_000)], 2)).unwrap();
    c.driver_received(pid, 2);
    assert_eq!(c.payable(), 0);
}

/// PAY-019: Each household's pay book is checked for balance, for the age of clearing items and for completeness (every flag and pay run has its transaction).
/// Criterion: The check reports an unbalanced book, an aged clearing item and a flag or pay run without a transaction on fixtures.
#[test]
fn pay_019() {
    let mut c = Ctx::new();
    let run_id = c.row(1, LedgerKind::Earning, 1_000);
    assert!(c.book.check(ts(2), Minutes::new(60), &[run_id]).is_empty());
    let missing = eid(777);
    assert_eq!(c.book.check(ts(2), Minutes::new(60), &[run_id, missing]), [Finding::MissingTransaction { source: missing }]);
    // A replica can hold what `post` would refuse: the check still finds it.
    let bad = mk(eid(5), 1, vec![Entry::debit(Account::WagesExpense, amt(10)), Entry::credit(Account::WagesPayable(D), amt(9))]);
    let float = mk(eid(6), 1, float_funding(D, amt(100)).to_vec());
    let found = check_transactions([&bad, &float], ts(5), Minutes::new(60), &[]);
    assert!(found.contains(&Finding::Unbalanced { tx: eid(5), debits: money(10), credits: money(9) }));
    assert!(found.contains(&Finding::AgedClearing { account: Account::ExpenseFloat(D), age: Minutes::new(4 * 24 * 60) }));
    assert_eq!(found.len(), 2);
}

/// PAY-020: Every transaction records actor, device, source event id, reason code, evidence references, the legal basis of a deduction and a signature by the originating device's key.
/// Criterion: A stored transaction has all fields and a signature that verifies with the device key.
#[test]
fn pay_020() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 50_000);
    let mut ded = Deductions::default();
    ded.propose(eid(1), D, amt(100), vec![eid(2)]).unwrap();
    let (tx, _) = ded.confirm(eid(1), None, EMP, ts(2), "gap".into(), &signer(EMP)).unwrap();
    c.post(tx.clone());
    let (stored, _) = c.book.get(tx.id).unwrap();
    assert_eq!((stored.actor, stored.device, stored.source, stored.reason_code), (Actor::Employer, EMP, eid(1), ReasonCode::Deduction));
    assert_eq!((stored.evidence.clone(), stored.legal_basis), (vec![eid(2)], Some(LegalBasis::EmployerConfirmation)));
    assert!(Toy.verify(stored.device, &stored.signing_bytes(), &stored.signature));
    // Other fields or another device's key do not verify.
    let mut forged = tx.clone();
    forged.id = eid(3);
    assert_eq!(c.book.post(EMP, forged), Err(BookError::BadSignature));
    let mut other_key = kind_tx(eid(4), 2, LedgerKind::Earning, 1);
    other_key.signature = toy_sign(DRV_DEV, &other_key.signing_bytes());
    assert_eq!(c.book.post(EMP, other_key), Err(BookError::BadSignature));
}

/// PAY-032: Every money movement made outside the app, in either direction, is one payment record with kind, method, amount, dates, reference and allocation lines; a bank, Raast or wallet record needs a receipt file stored with its SHA-256; cash needs none.
/// Criterion: A bank, Raast or wallet record without a receipt is refused; with one it stores kind, method, amount, paid date, recorded time, reference and the receipt's SHA-256; a cash record saves with no receipt; a receipt whose bytes are swapped after saving fails verification; a receipt whose hash is on another live record of the household is refused, and accepted once that record is voided (D-41).
#[test]
fn pay_032() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 50_000);
    let bytes = b"bank receipt pdf";
    let a = c.id();
    let mut no_receipt = rec(a, PaymentKind::PayRunPayout, Method::Raast, 1_000, vec![alloc(run(1), 1_000)], 2);
    no_receipt.receipts.clear();
    assert_eq!(c.record(no_receipt.clone()), Err(RuleError::ReceiptRequired));
    let mut with = no_receipt;
    with.receipts = vec![Receipt::of(bytes)];
    with.reference = Some("IBFT-123".into());
    c.record(with.clone()).unwrap();
    let stored = c.pay.record_of(a).unwrap();
    assert_eq!((stored.kind, stored.method, stored.amount, stored.paid_on, stored.recorded_at), (PaymentKind::PayRunPayout, Method::Raast, amt(1_000), ts(2), ts(2)));
    assert_eq!(stored.reference.as_deref(), Some("IBFT-123"));
    assert_eq!(stored.receipts[0].sha256().as_slice(), Sha256::digest(bytes).as_slice());
    assert!(stored.receipts[0].verify(bytes));
    assert!(!stored.receipts[0].verify(b"swapped after saving"));
    // Cash needs no receipt.
    let cash = c.id();
    c.record(rec(cash, PaymentKind::PartialPayout, Method::Cash, 500, vec![alloc(run(1), 500)], 3)).unwrap();
    // The same receipt on another live record is refused, and accepted once the first is voided.
    let b = c.id();
    let mut second = rec(b, PaymentKind::PayRunPayout, Method::BankTransfer, 700, vec![alloc(run(2), 700)], 4);
    second.receipts = vec![Receipt::of(bytes)];
    assert_eq!(c.record(second.clone()), Err(RuleError::ReceiptInUse));
    let void = Voiding { reversal_id: eid(9_000), device: EMP, at: ts(5), reason: "wrong amount".into() };
    c.pay.void(&mut c.book, EMP, a, void, &signer(EMP)).unwrap();
    assert_eq!(c.pay.state(a), Some(&PaymentState::Voided));
    assert_eq!(c.record(second), Ok(PaymentState::Pending { answer: None }));
    // A replay of a record is a success; the same id with other fields is a fault.
    assert!(c.record(with.clone()).is_ok());
    with.amount = amt(2_000);
    assert_eq!(c.record(with), Err(RuleError::PaymentConflict));
}

/// PAY-033: A record saying the recorder paid the other party is pending until that party answers; the answer is an event signed by the answering device with no free text; "Received" posts it; a record in the other party's favour posts at once and notifies the driver.
/// Criterion: A payout to the driver stays pending, shown apart from posted balances, until the driver's "Received", which posts it and shows the driver's signed event and time on both phones; an employer-recorded repayment from the driver posts at once and notifies the driver; no device but the answering party's can set the answer; the answer has no free-text field (WF-29); the driver's notice carries amount, method, date, reference, allocation and receipt.
#[test]
fn pay_033() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 50_000);
    let pid = c.id();
    let payout = rec(pid, PaymentKind::PayRunPayout, Method::BankTransfer, 50_000, vec![alloc(run(1), 50_000)], 2);
    assert_eq!(c.record(payout.clone()), Ok(PaymentState::Pending { answer: None }));
    assert_eq!((c.payable(), c.book.pending(Account::WagesPayable(D))), (50_000, Ok(money(-50_000))));
    // The driver's notice carries what the record says.
    assert_eq!(c.notices.take_for(D), [Notice::Payment { to: D, record: payout }]);
    // Only the other party answers, from its own device, with a valid signature.
    assert_eq!(c.answer(pid, Answer::Received, Actor::Employer, EMP2, 3), Err(RuleError::WrongParty));
    assert_eq!(c.answer(pid, Answer::Received, Actor::Driver, EMP, 3), Err(RuleError::WrongParty));
    let forged = Acknowledgement { record: pid, answer: Answer::Received, by: Actor::Driver, device: DRV_DEV, at: ts(3), signature: vec![1, 2, 3] };
    assert_eq!(c.pay.acknowledge(&mut c.book, EMP, forged), Err(RuleError::Book(BookError::BadSignature)));
    // "Not received" leaves it pending and visible.
    let state = c.answer(pid, Answer::NotReceived, Actor::Driver, DRV_DEV, 3).unwrap();
    assert!(matches!(state, PaymentState::Pending { answer: Some(Acknowledgement { answer: Answer::NotReceived, .. }) }));
    assert_eq!(c.payable(), 50_000);
    // "Received" posts it and keeps the driver's signed event with its time.
    let PaymentState::Posted { ack: Some(ack) } = c.driver_received(pid, 4) else { panic!("posted with the answer") };
    assert_eq!((ack.device, ack.at), (DRV_DEV, ts(4)));
    assert!(Toy.verify(ack.device, &ack.signing_bytes(), &ack.signature));
    // The answer has no free-text field: this destructuring lists every field.
    let Acknowledgement { record: _, answer: _, by: _, device: _, at: _, signature: _ } = ack;
    assert_eq!((c.payable(), c.book.pending(Account::WagesPayable(D))), (0, Ok(Money::ZERO)));
    assert_eq!(c.answer(pid, Answer::Received, Actor::Driver, DRV_DEV, 5), Err(RuleError::NotPending));

    // Money the employer received from the driver posts at once and notifies the driver.
    c.row(6, LedgerKind::Advance, 5_000);
    let adv = eid(40);
    let back = c.id();
    let repay = rec(back, PaymentKind::DriverRepayment, Method::Cash, 1_000, vec![alloc(OpenItem::Advance(adv), 1_000)], 7);
    assert_eq!(c.record(repay.clone()), Ok(PaymentState::Posted { ack: None }));
    assert_eq!(c.book.balance(Account::AdvancesReceivable(D)), Ok(money(4_000)));
    assert_eq!(c.notices.take_for(D), [Notice::Payment { to: D, record: repay }]);

    // A driver's cash repayment waits for the employer, who alone can answer it.
    let mine = c.id();
    let mut handed = rec(mine, PaymentKind::DriverRepayment, Method::Cash, 500, vec![alloc(OpenItem::Advance(adv), 500)], 8);
    (handed.recorder, handed.device) = (Actor::Driver, DRV_DEV);
    assert_eq!(c.record(handed), Ok(PaymentState::Pending { answer: None }));
    assert_eq!(c.answer(mine, Answer::Received, Actor::Driver, EMP2, 9), Err(RuleError::WrongParty));
    assert!(matches!(c.answer(mine, Answer::Received, Actor::Employer, EMP2, 9), Ok(PaymentState::Posted { ack: Some(_) })));
    assert_eq!(c.book.balance(Account::AdvancesReceivable(D)), Ok(money(3_500)));
    // The driver may not record a payout to the driver.
    let wrong = c.id();
    let mut not_allowed = rec(wrong, PaymentKind::PayRunPayout, Method::Cash, 5, vec![], 9);
    (not_allowed.recorder, not_allowed.device) = (Actor::Driver, DRV_DEV);
    assert_eq!(c.record(not_allowed), Err(RuleError::NotAllowed));
}

/// PAY-035: Each driver has an advances-and-loans book, advances and loans each with their own receivable per driver, readable by the employer and the driver.
/// Criterion: For a fixture driver with two advances and one loan the book lists all three with payouts and repayments; each outstanding balance equals amount minus repayments recomputed from entries (PAY-002); an unacknowledged disbursement posts no receivable; the driver's query returns the same book.
#[test]
fn pay_035() {
    let mut c = Ctx::new();
    let mut lending = Lending::default();
    let (a1, a2, l1) = (eid(1_001), eid(1_002), eid(1_003));
    let mut disburse = |c: &mut Ctx, item: EventId, kind: PaymentKind, minor: i64, acked: bool| {
        let pid = c.id();
        let open = if kind == PaymentKind::Loan { OpenItem::Loan(item) } else { OpenItem::Advance(item) };
        c.record(rec(pid, kind, Method::Cash, minor, vec![alloc(open, minor)], 2)).unwrap();
        if acked {
            c.driver_received(pid, 2);
        }
        let item_kind = if kind == PaymentKind::Loan { LendingKind::Loan } else { LendingKind::Advance };
        lending.register(LendingItem { id: item, kind: item_kind, driver: D, amount: amt(minor), granted_on: ts(2), disbursement: pid });
    };
    disburse(&mut c, a1, PaymentKind::Advance, 5_000, true);
    disburse(&mut c, a2, PaymentKind::Advance, 3_000, false);
    disburse(&mut c, l1, PaymentKind::Loan, 50_000, true);
    // Repayments from the driver: 2,000 towards the first advance, 10,000 towards the loan.
    let (r1, r2) = (c.id(), c.id());
    c.record(rec(r1, PaymentKind::DriverRepayment, Method::Cash, 2_000, vec![alloc(OpenItem::Advance(a1), 2_000)], 3)).unwrap();
    c.record(rec(r2, PaymentKind::DriverRepayment, Method::Cash, 10_000, vec![alloc(OpenItem::LoanInstalment { loan: l1, period: PeriodIndex::new(3) }, 10_000)], 3)).unwrap();

    let book = lending.book(D, &c.pay).unwrap();
    let lines: Vec<_> = book.lines.iter().map(|l| (l.item.id, l.item.kind, l.disbursed, l.outstanding.minor())).collect();
    assert_eq!(lines, [(a1, LendingKind::Advance, true, 3_000), (a2, LendingKind::Advance, false, 0), (l1, LendingKind::Loan, true, 40_000)]);
    assert_eq!(book.lines[0].repayments, [(r1, amt(2_000))]);
    // Recomputed from the entries: each receivable equals the book's outstanding, and the unacknowledged advance is in neither.
    assert_eq!(c.book.balance(Account::AdvancesReceivable(D)), Ok(book.advances_outstanding));
    assert_eq!(c.book.balance(Account::LoansReceivable(D)), Ok(book.loans_outstanding));
    assert_eq!((book.advances_outstanding, book.loans_outstanding), (money(3_000), money(40_000)));
    // The employer and the driver read the same book; another driver's is empty.
    assert_eq!(lending.book(D, &c.pay).unwrap(), book);
    assert!(lending.book(DriverRef::from_u128(8), &c.pay).unwrap().lines.is_empty());
}

/// PAY-036: A loan has a repayment plan the employer configures at grant: an instalment amount or a number of instalments, and the pay period of the first instalment; the plan derives the instalment due each period, the last taking the remainder; no interest or fee is charged on an advance or a loan in R1.
/// Criterion: A loan of Rs 50,000.00 in 6 instalments from March gives five instalments of Rs 8,333.33 and a last of Rs 8,333.35, none due before March; the same loan with an instalment amount of Rs 10,000.00 gives 5 instalments; no interest or fee field exists on an advance or a loan.
#[test]
fn pay_036() {
    let march = PeriodIndex::new(3);
    let loan = Loan::grant(eid(1), D, amt(5_000_000), Terms::Instalments(6), march, ts(1)).unwrap();
    let due = loan.schedule(Money::ZERO, march).unwrap();
    let got: Vec<(u32, i64)> = due.iter().map(|d| (d.period.get(), d.amount.minor())).collect();
    assert_eq!(got, [(3, 833_333), (4, 833_333), (5, 833_333), (6, 833_333), (7, 833_333), (8, 833_335)]);
    assert_eq!(loan.due_in(PeriodIndex::new(2), Money::ZERO, march), Ok(Money::ZERO));
    let by_amount = Loan::grant(eid(2), D, amt(5_000_000), Terms::InstalmentAmount(amt(1_000_000)), march, ts(1)).unwrap();
    let due = by_amount.schedule(Money::ZERO, march).unwrap();
    assert_eq!(due.len(), 5);
    assert_eq!(due.iter().map(|d| d.amount.minor()).sum::<i64>(), 5_000_000);
    assert_eq!(Loan::grant(eid(3), D, amt(100), Terms::Instalments(0), march, ts(1)).unwrap_err(), LoanError::BadInstalmentCount);
    // No interest or fee field: a plan version and a lending item list every field they have (a new field breaks this destructuring).
    let PlanVersion { version: _, terms: _, first_period: _, skip: _, effective_from: _, reason: _, created_at: _ } = loan.versions()[0].clone();
    let LendingItem { id: _, kind: _, driver: _, amount: _, granted_on: _, disbursement: _ } = LendingItem { id: eid(1), kind: LendingKind::Loan, driver: D, amount: amt(1), granted_on: ts(1), disbursement: eid(2) };
}

/// PAY-037: The employer may change a loan's plan; each change is a new plan version with a reason, effective from a stated period; the driver is notified and earlier versions stay readable; instalments taken in closed periods never change. An early repayment lowers the outstanding principal and the last instalment shrinks first.
/// Criterion: After a plan change from May, closed periods' instalments are unchanged, the driver is notified, and versions 1 and 2 are both readable with their reasons; a loan of Rs 40,000 as 4 instalments of Rs 10,000 from April to July with an early repayment of Rs 15,000 in March gives April Rs 10,000, May Rs 10,000, June Rs 5,000, July Rs 0.
#[test]
fn pay_037() {
    let (apr, may) = (PeriodIndex::new(4), PeriodIndex::new(5));
    let mut loan = Loan::grant(eid(1), D, amt(4_000_000), Terms::Instalments(4), apr, ts(1)).unwrap();
    // Early repayment of Rs 15,000 before April: the last instalment shrinks first.
    let early = money(1_500_000);
    let due = |p: u32| loan.due_in(PeriodIndex::new(p), early, apr).unwrap().minor();
    assert_eq!([due(4), due(5), due(6), due(7)], [1_000_000, 1_000_000, 500_000, 0]);
    // A plan change from May: April (closed) is untouched, May and June take the rest.
    let mut notices = NoticeQueue::default();
    let change = PlanChange { terms: Terms::Instalments(2), first_period: may, skip: vec![], effective_from: may, reason: "the driver asked".into() };
    assert_eq!(loan.change_plan(change.clone(), may, ts(40), &mut notices), Ok(2));
    let got: Vec<(u32, i64)> = loan.schedule(Money::ZERO, may).unwrap().iter().map(|d| (d.period.get(), d.amount.minor())).collect();
    assert_eq!(got, [(4, 1_000_000), (5, 1_500_000), (6, 1_500_000)]);
    assert!(matches!(notices.take_for(D).as_slice(), [Notice::PlanChanged { loan: l, version: 2, .. }] if *l == eid(1)));
    let reasons: Vec<(u32, &str)> = loan.versions().iter().map(|v| (v.version, v.reason.as_str())).collect();
    assert_eq!(reasons, [(1, "granted"), (2, "the driver asked")]);
    // Skipping a period moves the instalment on; a change cannot reach into a closed period or go without a reason.
    let skip = PlanChange { terms: Terms::Instalments(2), first_period: may, skip: vec![PeriodIndex::new(6)], effective_from: may, reason: "skip June".into() };
    assert_eq!(loan.change_plan(skip, may, ts(41), &mut notices), Ok(3));
    let got: Vec<u32> = loan.schedule(Money::ZERO, may).unwrap().iter().map(|d| d.period.get()).collect();
    assert_eq!(got, [4, 5, 7]);
    let closed = PlanChange { effective_from: apr, first_period: apr, ..change.clone() };
    assert_eq!(loan.change_plan(closed, may, ts(42), &mut notices), Err(LoanError::InClosedPeriod));
    assert_eq!(loan.change_plan(PlanChange { reason: "  ".into(), ..change.clone() }, may, ts(42), &mut notices), Err(LoanError::ReasonRequired));
    assert_eq!(loan.change_plan(PlanChange { terms: Terms::Instalments(0), ..change }, may, ts(42), &mut notices), Err(LoanError::BadInstalmentCount));
    assert_eq!(loan.versions().len(), 3);
}

/// PAY-041: A payment record's allocation lines name exactly which open items it settles; nothing is matched by guessing; an amount not allocated stays an unallocated credit in the driver's favour, carried to the next run.
/// Criterion: A Rs 50,000 payout allocated Rs 40,000 to a run leaves Rs 10,000 as an unallocated credit shown as a credit line in the next run; a payout with no allocation closes no open item.
#[test]
fn pay_041() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 5_000_000);
    c.pay.expect(ExpectedItem { item: run(1), driver: D, amount: amt(4_000_000), due: ts(5) });
    c.pay.expect(ExpectedItem { item: run(2), driver: D, amount: amt(100_000), due: ts(5) });
    let pid = c.id();
    c.record(rec(pid, PaymentKind::PayRunPayout, Method::BankTransfer, 5_000_000, vec![alloc(run(1), 4_000_000)], 3)).unwrap();
    c.driver_received(pid, 3);
    assert_eq!(c.pay.unallocated_credit(D), money(1_000_000));
    // A payout of exactly run 2's amount with no allocation settles nothing: nothing is matched by amount.
    let loose = c.id();
    c.record(rec(loose, PaymentKind::PartialPayout, Method::Cash, 100_000, vec![], 4)).unwrap();
    c.driver_received(loose, 4);
    let past_due: Vec<_> = c.pay.daily_check(ts(6), Minutes::new(60)).into_iter().filter(|w| w.kind == WatchKind::ExpectedPastDue).collect();
    assert_eq!(past_due, [WatchItem { kind: WatchKind::ExpectedPastDue, count: 1, oldest: Minutes::new(24 * 60) }]);
    assert_eq!(c.pay.unallocated_credit(D), money(1_100_000));
    // Lines that do not fit the payment are refused.
    let bad = c.id();
    assert_eq!(c.record(rec(bad, PaymentKind::PayRunPayout, Method::Cash, 1_000, vec![alloc(run(3), 1_001)], 5)), Err(RuleError::BadAllocation));
    let wrong_item = c.id();
    assert_eq!(c.record(rec(wrong_item, PaymentKind::PayRunPayout, Method::Cash, 1_000, vec![alloc(OpenItem::Advance(eid(9)), 1_000)], 5)), Err(RuleError::BadAllocation));
}

/// PAY-042: Every pay run, grant, instalment and approved reimbursement opens an expected item with a due date; a daily check on the posting device reports expected items past due with no payment record, records pending acknowledgement past the window, records posted without acknowledgement and unallocated credits, each with the age of the oldest.
/// Criterion: A fixture of each of the four kinds gives one entry with its age in that day's digest; a closed expected item gives none; nothing is reported outside the household.
#[test]
fn pay_042() {
    let mut c = Ctx::new();
    assert!(c.pay.daily_check(ts(30), Minutes::new(72 * 60)).is_empty());
    c.row(1, LedgerKind::Earning, 100_000);
    for n in [1, 2] {
        c.pay.expect(ExpectedItem { item: run(n), driver: D, amount: amt(20_000), due: ts(10) });
    }
    // Run 2 is paid and closed.
    let closed = c.id();
    c.record(rec(closed, PaymentKind::PayRunPayout, Method::Cash, 20_000, vec![alloc(run(2), 20_000)], 9)).unwrap();
    c.driver_received(closed, 9);
    // Pending past the 72-hour window since day 20.
    let pending = c.id();
    c.record(rec(pending, PaymentKind::Reward, Method::Cash, 1_000, vec![alloc(OpenItem::Reward(eid(5)), 1_000)], 20)).unwrap();
    // Posted by the employer without the driver's answer, since day 25.
    let unacked = c.id();
    c.record(rec(unacked, PaymentKind::ExpenseReimbursement, Method::Cash, 2_000, vec![alloc(OpenItem::Expense(eid(6)), 2_000)], 25)).unwrap();
    c.pay.post_without_ack(&mut c.book, EMP, unacked).unwrap();
    // An unallocated credit since day 28.
    let credit = c.id();
    c.record(rec(credit, PaymentKind::Reward, Method::Cash, 3_000, vec![alloc(OpenItem::Reward(eid(7)), 2_000)], 28)).unwrap();
    c.driver_received(credit, 28);

    let digest = c.pay.daily_check(ts(30), Minutes::new(72 * 60));
    let at = |kind, days: u32| WatchItem { kind, count: 1, oldest: Minutes::new(days * 24 * 60) };
    assert_eq!(digest, [at(WatchKind::ExpectedPastDue, 20), at(WatchKind::PendingPastWindow, 10), at(WatchKind::PostedWithoutAck, 5), at(WatchKind::UnallocatedCredit, 2)]);
    // Inside the window a pending record is not reported.
    assert!(!c.pay.daily_check(ts(21), Minutes::new(72 * 60)).iter().any(|w| w.kind == WatchKind::PendingPastWindow));
}

/// PAY-043: Pay instructions: the driver's payout details are on the driver's profile; the app shows them with a reference code derived from the payment id; the payment record keeps a snapshot; a change of payout details needs a step-up.
/// Criterion: The instructions show the stored details and a reference code that maps back to exactly one payment id; a record made before a detail change still shows the old details; a detail change without step-up is refused.
#[test]
fn pay_043() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 50_000);
    let mut profile = PayoutProfile::default();
    assert_eq!(instructions(&profile, eid(1)), None);
    assert_eq!(profile.change(PayoutDetails::Iban("PK36SCBL0000001123456702".into()), None), Err(RuleError::StepUpRequired));
    assert_eq!(profile.details(), None);
    profile.change(PayoutDetails::Iban("PK36SCBL0000001123456702".into()), Some(StepUp::attested())).unwrap();
    let pid = c.id();
    let mut r = rec(pid, PaymentKind::PayRunPayout, Method::BankTransfer, 10_000, vec![alloc(run(1), 10_000)], 2);
    r.payout_details = profile.details().cloned();
    c.record(r).unwrap();
    let shown = instructions(&profile, pid).unwrap();
    assert_eq!(shown.details, PayoutDetails::Iban("PK36SCBL0000001123456702".into()));
    assert_eq!(payment_for_reference(&shown.reference_code), Some(pid));
    assert_ne!(reference_code(pid), reference_code(eid(pid.as_u128() + 1)));
    assert_eq!(payment_for_reference("short"), None);
    // A later change leaves the record's snapshot alone.
    profile.change(PayoutDetails::RaastId("0300-1234567".into()), Some(StepUp::attested())).unwrap();
    assert_eq!(c.pay.record_of(pid).unwrap().payout_details, Some(PayoutDetails::Iban("PK36SCBL0000001123456702".into())));
    assert_eq!(instructions(&profile, pid).unwrap().details, PayoutDetails::RaastId("0300-1234567".into()));
}

/// PRV-011: Pay is deducted only on the employer's explicit confirmation of one flag, and the driver is then notified with the full evidence.
/// Criterion: A deduction without the employer's confirmation of that flag cannot be posted; after confirmation the driver gets the evidence.
#[test]
fn prv_011() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 10_000);
    let flag = eid(1);
    let hand = |id: EventId, actor: Actor, basis: Option<LegalBasis>| {
        let mut t = kind_tx(id, 2, LedgerKind::AdjustmentDebit, 500);
        (t.reason_code, t.source, t.actor, t.legal_basis) = (ReasonCode::Deduction, flag, actor, basis);
        sign(t)
    };
    let basis = Some(LegalBasis::EmployerConfirmation);
    assert_eq!(c.book.post(EMP, hand(deduction_id(flag), Actor::Driver, basis)), Err(BookError::NotConfirmed));
    assert_eq!(c.book.post(EMP, hand(eid(55), Actor::Employer, basis)), Err(BookError::NotConfirmed));
    assert_eq!(c.book.post(EMP, hand(deduction_id(flag), Actor::Employer, None)), Err(BookError::NotConfirmed));
    assert_eq!((c.payable(), c.book.transactions().count()), (10_000, 1));
    let mut ded = Deductions::default();
    ded.propose(flag, D, amt(500), vec![eid(8), eid(9)]).unwrap();
    let (tx, notice) = ded.confirm(flag, None, EMP, ts(2), "fuel gap".into(), &signer(EMP)).unwrap();
    c.post(tx);
    c.notices.push(notice);
    assert_eq!(c.payable(), 9_500);
    assert!(matches!(c.notices.take_for(D).as_slice(), [Notice::Deduction { evidence, .. }] if *evidence == [eid(8), eid(9)]));
}

/// G-06: Five ledger kinds, kind decides sign, unsigned integer minor units, amount > 0, client_id unique; A8 deduction = adjustment_debit with employer confirmation.
/// Criterion: A deduction is recorded as the adjustment_debit kind only after employer confirmation; a zero or negative amount is rejected.
#[test]
fn g_06() {
    let signs = [(LedgerKind::Earning, 1), (LedgerKind::AdjustmentCredit, 1), (LedgerKind::Advance, -1), (LedgerKind::Settlement, -1), (LedgerKind::AdjustmentDebit, -1)];
    for (kind, sign) in signs {
        assert_eq!(kind.sign(), sign);
        let [a, b] = kind.entries(D, amt(10));
        assert_ne!(a.side, b.side, "every kind is two-sided");
        assert_eq!(a.amount, b.amount);
    }
    assert_eq!(Amount::from_minor(0), Err(BookError::NotPositive));
    assert_eq!(Amount::from_minor(-100), Err(BookError::NotPositive));
    // A deduction posts as the adjustment_debit entries, and only through the employer's confirmation.
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 1_000);
    let mut ded = Deductions::default();
    ded.propose(eid(1), D, amt(100), vec![]).unwrap();
    let (tx, _) = ded.confirm(eid(1), None, EMP, ts(2), "gap".into(), &signer(EMP)).unwrap();
    assert_eq!(tx.entries, LedgerKind::AdjustmentDebit.entries(D, amt(100)).to_vec());
    let mut unconfirmed = tx.clone();
    unconfirmed.id = eid(2);
    assert_eq!(c.book.post(EMP, sign(unconfirmed)), Err(BookError::NotConfirmed));
    // The client id is unique.
    c.post(tx.clone());
    assert_eq!(c.book.post(EMP, tx), Ok(PostOutcome::Exists));
}

/// G-07: occurred_on (event date) vs created_at; periods read occurred_on.
/// Criterion: A back-entered advance lands in the period of its event date, not its creation date.
#[test]
fn g_07() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 10_000);
    let mut advance = kind_tx(c.id(), 10, LedgerKind::Advance, 2_000);
    advance.created_at = ts(70);
    c.post(sign(advance));
    let (jan, mar) = (Period { start: ts(0), end: ts(31) }, Period { start: ts(59), end: ts(90) });
    let receivable = Account::AdvancesReceivable(D);
    assert_eq!(c.book.balance_in(receivable, jan), Ok(money(2_000)));
    assert_eq!(c.book.balance_in(receivable, mar), Ok(Money::ZERO));
}

/// G-08: Mandatory human note on every row, shown to the worker.
/// Criterion: A ledger row without a reason or note is rejected; the driver sees it.
#[test]
fn g_08() {
    let mut c = Ctx::new();
    for note in ["", "   "] {
        let mut t = kind_tx(c.id(), 1, LedgerKind::Earning, 100);
        t.note = note.into();
        assert_eq!(c.book.post(EMP, sign(t)), Err(BookError::NoteRequired));
    }
    let mut t = kind_tx(c.id(), 1, LedgerKind::Earning, 100);
    t.note = "April wages".into();
    let id = t.id;
    c.post(sign(t));
    // The note travels with the transaction the driver's phone replicates.
    let seen: Vec<&str> = c.book.transactions().filter(|(t, _)| t.entries.iter().any(|e| e.account.driver() == Some(D))).map(|(t, _)| t.note.as_str()).collect();
    assert_eq!(seen, ["April wages"]);
    assert_eq!(c.book.get(id).unwrap().0.note, "April wages");
}

/// G-09: Void + re-log; reason up to 512 characters, voided_by, voided_at; void of a voided row is a no-op keeping the first reason.
/// Criterion: A second void of a voided row changes nothing and keeps the first reason.
#[test]
fn g_09() {
    let mut c = Ctx::new();
    let id = c.row(1, LedgerKind::Earning, 1_000);
    let orig = c.book.get(id).unwrap().0.clone();
    let long = "x".repeat(513);
    assert_eq!(c.book.post(EMP, reversal(&orig, eid(10), 2, &long)), Err(BookError::NoteTooLong));
    c.post(reversal(&orig, eid(11), 2, &"y".repeat(512)));
    let first = c.book.voided(id).unwrap().clone();
    assert_eq!((first.by, first.at, first.reason.len()), (EMP, ts(2), 512));
    let before = c.book.transactions().count();
    assert_eq!(c.book.post(EMP, reversal(&orig, eid(12), 3, "a later reason")), Ok(PostOutcome::Exists));
    assert_eq!(c.book.transactions().count(), before);
    assert_eq!(c.book.voided(id), Some(&first));
    assert_eq!(c.payable(), 0);
}

/// G-10: Balance = signed sum of non-voided rows computed from the same sign map in one place.
/// Criterion: Only one function computes balances, and it equals the signed sum of non-voided rows.
#[test]
fn g_10() {
    let mut c = Ctx::new();
    let rows = [(LedgerKind::Earning, 100_000, false), (LedgerKind::AdjustmentCredit, 10_000, false), (LedgerKind::Advance, 30_000, false), (LedgerKind::Settlement, 20_000, false), (LedgerKind::AdjustmentDebit, 5_000, true)];
    for (i, (kind, minor, voided)) in rows.into_iter().enumerate() {
        let id = c.row(i as i64 + 1, kind, minor);
        if voided {
            let orig = c.book.get(id).unwrap().0.clone();
            c.post(reversal(&orig, eid(900 + i as u128), 9, "entered by mistake"));
        }
    }
    let signed_sum: i64 = rows.iter().filter(|(_, _, voided)| !voided).map(|(kind, minor, _)| kind.sign() * minor).sum();
    assert_eq!(signed_sum, 60_000);
    assert_eq!(balance_owed(&c.book, D), Ok(money(signed_sum)));
}

/// G-11: Advance available = max(0, min(balance, accrued x bps / 10000, absolute cap)); cooldown from last disbursement; all policy ships OFF; accrual windowed to the pay period.
/// Criterion: An advance above the formula is refused; a request inside the cooldown is refused; the policy is off by default.
#[test]
fn g_11() {
    let p = policy();
    let av = |owed, accrued, p: &AdvancePolicy| available(p, money(owed), money(accrued)).minor();
    assert_eq!(av(60_000, 60_000, &p), 30_000);
    assert_eq!(av(10_000, 60_000, &p), 10_000);
    assert_eq!(av(60_000, 60_000, &AdvancePolicy { absolute_cap: money(20_000), ..p }), 20_000);
    assert_eq!(av(-5, 60_000, &p), 0);
    assert_eq!(AdvancePolicy::default(), AdvancePolicy { enabled: false, absolute_cap: Money::ZERO, cap_bps: 0, cooldown: Minutes::new(0), auto_approve_below: Money::ZERO });
    // Accrual is windowed to the pay period: day 50's pay is outside it.
    let mut c = Ctx::new();
    c.row(5, LedgerKind::Earning, 60_000);
    c.row(50, LedgerKind::Earning, 60_000);
    let mut adv = Advances::new(policy());
    assert_eq!(adv.request(&c.book, eid(1), D, Some(amt(30_001)), ts(6), open_period()).unwrap_err(), AdvanceError::AboveAvailable { available: money(30_000) });
    adv.request(&c.book, eid(1), D, None, ts(6), open_period()).unwrap();
    adv.approve(&c.book, eid(1), ts(6)).unwrap();
    adv.disbursed(eid(1)).unwrap();
    // The cooldown runs 24 hours from the decision.
    let inside = Timestamp::from_unix_millis(ts(6).unix_millis() + 23 * 60 * MIN);
    assert_eq!(adv.request(&c.book, eid(2), D, None, inside, open_period()).unwrap_err(), AdvanceError::Cooldown { until: ts(7) });
    assert!(adv.request(&c.book, eid(2), D, None, ts(7), open_period()).is_ok());
}

/// G-12: One open request (pending or failed); fixed order of checks; available_snapshot frozen on the request.
/// Criterion: A second request while one is open is refused; the snapshot on a request does not change.
#[test]
fn g_12() {
    let mut c = Ctx::new();
    c.row(5, LedgerKind::Earning, 60_000);
    let mut adv = Advances::new(policy());
    adv.request(&c.book, eid(1), D, Some(amt(1_000)), ts(6), open_period()).unwrap();
    // The open request is checked first, whatever else is wrong with the second.
    assert_eq!(adv.request(&c.book, eid(2), D, Some(amt(999_999)), ts(6), open_period()).unwrap_err(), AdvanceError::OpenRequest);
    adv.approve(&c.book, eid(1), ts(6)).unwrap();
    adv.failed(eid(1)).unwrap();
    assert_eq!(adv.get(eid(1)).map(|r| r.state.clone()), Some(RequestState::Failed));
    assert_eq!(adv.request(&c.book, eid(2), D, None, ts(7), open_period()).unwrap_err(), AdvanceError::OpenRequest);
    // More pay arrives; the first request keeps what was available when it was made.
    c.row(8, LedgerKind::Earning, 60_000);
    assert_eq!(adv.get(eid(1)).unwrap().available_snapshot(), money(30_000));
    // A replay of the request id returns the same request.
    assert_eq!(adv.request(&c.book, eid(1), D, Some(amt(5)), ts(9), open_period()).unwrap().amount, amt(1_000));
    // A failed request can be tried again, and a disbursed one can no longer be rejected.
    adv.approve(&c.book, eid(1), ts(9)).unwrap();
    adv.disbursed(eid(1)).unwrap();
    assert_eq!(adv.reject(eid(1), "no", ts(9)), Err(AdvanceError::WrongState));
}

/// G-13: Approval re-checks only "never more than the balance owed"; caps, cooldown, switch deliberately not re-applied.
/// Criterion: An approval above the balance owed is refused; an approval within it passes even if the cooldown has changed.
#[test]
fn g_13() {
    let mut c = Ctx::new();
    c.row(5, LedgerKind::Earning, 60_000);
    let mut adv = Advances::new(policy());
    adv.request(&c.book, eid(1), D, Some(amt(30_000)), ts(6), open_period()).unwrap();
    // The balance owed falls under the request: refused.
    c.row(6, LedgerKind::Settlement, 40_000);
    assert_eq!(adv.approve(&c.book, eid(1), ts(7)).unwrap_err(), AdvanceError::AboveBalanceOwed);
    assert_eq!(adv.get(eid(1)).map(|r| r.state.clone()), Some(RequestState::Pending));
    // Within the balance, a changed policy (switched off, cooldown raised) does not matter.
    let mut adv = Advances::new(policy());
    adv.request(&c.book, eid(2), D, Some(amt(15_000)), ts(6), open_period()).unwrap();
    adv.set_policy(AdvancePolicy { cooldown: Minutes::new(10 * 24 * 60), ..AdvancePolicy::default() });
    assert_eq!(adv.approve(&c.book, eid(2), ts(7)).map(|r| r.state.clone()), Ok(RequestState::Approved));
    // A rejection needs a reason of 1 to 512 characters.
    let mut adv = Advances::new(policy());
    adv.request(&c.book, eid(3), D, Some(amt(1_000)), ts(6), open_period()).unwrap();
    assert_eq!(adv.reject(eid(3), " ", ts(7)), Err(AdvanceError::ReasonLength));
    assert_eq!(adv.reject(eid(3), &"r".repeat(513), ts(7)), Err(AdvanceError::ReasonLength));
    assert_eq!(adv.reject(eid(3), "not this month", ts(7)), Ok(()));
}

/// G-23: Payment void stamps (voided_at/by), captured_at kept only inside a trust window, reason required for a manager entry on a closed record.
/// Criterion: A capture time outside the trust window is not kept as given; a manager entry on a closed record needs a reason.
#[test]
fn g_23() {
    let window = Minutes::new(60);
    let received = ts(10);
    let inside = Timestamp::from_unix_millis(received.unix_millis() - 59 * MIN);
    let outside = Timestamp::from_unix_millis(received.unix_millis() + 61 * MIN);
    assert_eq!(captured_at(inside, received, window), inside);
    assert_eq!(captured_at(outside, received, window), received);
    // A voided (closed) record takes a reversal only with a reason; the void is stamped.
    let mut c = Ctx::new();
    let id = c.row(1, LedgerKind::Earning, 1_000);
    let orig = c.book.get(id).unwrap().0.clone();
    assert_eq!(c.book.post(EMP, reversal(&orig, eid(10), 2, " ")), Err(BookError::NoteRequired));
    c.post(reversal(&orig, eid(11), 2, "paid twice"));
    let v = c.book.voided(id).unwrap();
    assert_eq!((v.by, v.at), (EMP, ts(2)));
}

/// G-45: Sequencing: new client outbox before server money guards; accept late payments and flag, never reject.
/// Criterion: A late payment is accepted and flagged, never rejected.
#[test]
fn g_45() {
    let mut c = Ctx::new();
    c.row(1, LedgerKind::Earning, 10_000);
    let due = ts(5);
    c.pay.expect(ExpectedItem { item: run(1), driver: D, amount: amt(10_000), due });
    let pid = c.id();
    // Recorded 20 days after it was due: accepted, and flagged late.
    let late = rec(pid, PaymentKind::PayRunPayout, Method::Cash, 10_000, vec![alloc(run(1), 10_000)], 25);
    assert_eq!(arrival(due, late.recorded_at), Arrival::Late { by: Minutes::new(20 * 24 * 60) });
    assert_eq!(c.record(late), Ok(PaymentState::Pending { answer: None }));
    c.driver_received(pid, 26);
    assert_eq!(c.payable(), 0);
    assert_eq!(arrival(due, due), Arrival::OnTime);
    assert!(c.pay.daily_check(ts(30), Minutes::new(60)).is_empty());
}
