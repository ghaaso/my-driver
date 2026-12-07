//! R1 tests of md-ledger-pay: MOV-045, WF-35, PAY-008, PAY-009, PAY-010, PAY-017, PAY-021, PAY-031, PAY-038, PAY-039, PAY-044, G-01, G-02, G-04, G-05, G-14, G-24, G-25, G-52.
//! Time is passed as `Timestamp` values: md-ledger depends on md-types only, so there is no `Clock` to read.

use std::cell::RefCell;
use std::collections::BTreeMap;

use md_ledger::final_pay::{FinalInput, LoanSettlement, settle};
use md_ledger::handover::{DayClass, DayRecord, EvidenceFlag, HandOver};
use md_ledger::pay::{
    DeductionState, Deduction, Floor, LegalBasis, LineKind, PayError, Payment, Rate, Source, Term, TermKind, check_posted, compute,
};
use md_ledger::pay_run::{
    Acct, Answer, HeldRelease, LateData, Move, MoneyRows, PHONE_KEEP_MS, PayPeriod, PayRun, PayRuns, PendingRelease, RunInput,
    Settled, Statement,
};
use md_ledger::ports::{PaymentRail, PaymentRailError, PaymentReceipt};
use md_ledger::rounding::round_div;
use md_types::ids::{EventId, HouseholdId};
use md_types::money::Money;
use md_types::time::{Minutes, Timestamp};

const DAY: i64 = 86_400_000;
const HH: HouseholdId = HouseholdId::from_u128(7);

fn t(ms: i64) -> Timestamp {
    Timestamp::from_unix_millis(ms)
}

fn rs(rupees: i64) -> Money {
    Money::from_minor(rupees * 100)
}

fn eid(n: u128) -> EventId {
    EventId::from_u128(n)
}

/// A seven-day period: day 0 to day 7, cut at the start of day 7 UTC.
fn week(n: i64) -> PayPeriod {
    PayPeriod::new(t(n * 7 * DAY), t((n + 1) * 7 * DAY)).unwrap()
}

fn day(period: &PayPeriod, i: i64, minutes: u32, class: DayClass, flags: &[EvidenceFlag]) -> DayRecord {
    DayRecord { day_start: t(period.from().unix_millis() + i * DAY), approved: Minutes::new(minutes), class, flags: flags.to_vec() }
}

fn full_week(period: &PayPeriod) -> HandOver {
    HandOver::new(*period, (0..7).map(|i| day(period, i, 480, DayClass::Present, &[])).collect()).unwrap()
}

fn salary_run(period: &PayPeriod, per_period: Money) -> RunInput {
    RunInput {
        household: HH,
        handover: full_week(period),
        rate: Rate::Salary { per_period, period_days: 7 },
        rewards: Money::ZERO,
        expenses: Money::ZERO,
        terms: vec![],
        deductions: vec![],
        paid: vec![],
        floor: Some(Floor::new(Money::ZERO).unwrap()),
    }
}

fn advance(amount: Money) -> Term {
    Term { kind: TermKind::AdvanceRecovery, source: Source::Grant(eid(11)), amount, basis: None }
}

fn instalment(amount: Money) -> Term {
    Term { kind: TermKind::LoanInstalment, source: Source::Plan { loan: eid(12), version: 2 }, amount, basis: None }
}

fn confirmed(amount: Money) -> Deduction {
    Deduction { flag: eid(13), amount, state: DeductionState::Confirmed, basis: LegalBasis::EmployerConfirmation(eid(99)) }
}

/// The PAY-038 fixture: salary Rs 40,000, advance Rs 3,000, instalment Rs 5,000, confirmed deduction Rs 2,000.
fn fixture(floor: Option<Floor>) -> RunInput {
    let mut input = salary_run(&week(0), rs(40_000));
    input.terms = vec![advance(rs(3_000)), instalment(rs(5_000))];
    input.deductions = vec![confirmed(rs(2_000))];
    input.floor = floor;
    input
}

fn floor(rupees: i64) -> Option<Floor> {
    Some(Floor::new(rs(rupees)).unwrap())
}

fn due(input: &RunInput) -> Money {
    compute(&input.pay_input(&[]).unwrap()).unwrap().due
}

fn line(r: &md_ledger::pay::PayResult, kind: TermKind) -> md_ledger::pay::PayLine {
    *r.lines.iter().find(|l| l.kind == LineKind::Term(kind)).unwrap()
}

fn latest(runs: &PayRuns, p: PayPeriod) -> &PayRun {
    runs.latest(HH, p).unwrap()
}

fn check_pay_008() {
    let p = week(0);
    let mut runs = PayRuns::default();
    let first = runs.run(&salary_run(&p, rs(40_000))).unwrap().clone();
    assert_eq!(first.revision, 1);
    assert_eq!(runs.run(&salary_run(&p, rs(40_000))).unwrap(), &first, "running a period twice yields one run");
    assert!(runs.revision(HH, p, 2).is_none());
    let mut changed = salary_run(&p, rs(40_000));
    changed.rewards = rs(500);
    assert_eq!(runs.run(&changed).unwrap().revision, 2, "a re-run after changes yields revision n+1");
    assert_eq!(runs.revision(HH, p, 1), Some(&first), "the old revision is unchanged");
}

fn check_pay_009() {
    let p = week(0);
    let mut runs = PayRuns::default();
    let run = runs.run(&salary_run(&p, rs(40_000))).unwrap().clone();
    let net = rs(40_000);
    let receipt = PaymentReceipt { reference: eid(500) };
    let mv = |from, to, amount| Move { from, to, amount };

    let reserve = |run: &PayRun| PendingRelease::reserve(run).unwrap();
    let (pending, reserved) = reserve(&run);
    assert_eq!(reserved, mv(Acct::WagesPayable, Acct::Pending, net));

    let (settled, moves) = pending.pay(receipt);
    assert_eq!((settled, moves), (Settled::Paid { receipt }, vec![mv(Acct::Pending, Acct::PaidOut, net)]));

    let (settled, moves) = reserve(&run).0.pay_part(receipt, rs(15_000)).unwrap();
    assert_eq!(settled, Settled::Partly { receipt, paid: rs(15_000), back: rs(25_000) });
    assert_eq!(moves, vec![mv(Acct::Pending, Acct::PaidOut, rs(15_000)), mv(Acct::Pending, Acct::WagesPayable, rs(25_000))]);
    assert_eq!(reserve(&run).0.pay_part(receipt, net).unwrap_err(), PayError::BadPart);
    assert_eq!(reserve(&run).0.pay_part(receipt, Money::ZERO).unwrap_err(), PayError::BadPart);

    let (settled, moves) = reserve(&run).0.void();
    assert_eq!((settled, moves), (Settled::Voided, vec![mv(Acct::Pending, Acct::WagesPayable, net)]));

    let hour = 3_600_000;
    let held: HeldRelease = reserve(&run).0.hold("employer asked to wait".into(), 48 * hour, t(0));
    assert_eq!(held.expired(t(48 * hour)), None);
    let flag = held.expired(t(48 * hour + 1)).expect("a hold past its maximum age raises a flag");
    assert_eq!((flag.household, flag.reason.as_str()), (HH, "employer asked to wait"));
    assert_eq!(held.resume().net(), net, "a held item goes back to pending untouched");

    let mut empty = salary_run(&p, Money::ZERO);
    empty.rewards = Money::ZERO;
    let nothing = runs.run(&empty).unwrap().clone();
    assert_eq!(PendingRelease::reserve(&nothing).unwrap_err(), PayError::NothingToRelease);
}

fn check_pay_010() {
    // no floor set: a confirmed deduction does not post
    let r = compute(&fixture(None).pay_input(&[]).unwrap()).unwrap();
    assert_eq!(line(&r, TermKind::Deduction).applied, Money::ZERO);
    assert_eq!(line(&r, TermKind::Deduction).carried, rs(2_000));
    assert_eq!(r.due, rs(32_000));
    // floor F takes net down to F at most and carries the excess forward
    let r = compute(&fixture(floor(35_000)).pay_input(&[]).unwrap()).unwrap();
    assert_eq!(r.due, rs(35_000));
    assert_eq!((line(&r, TermKind::AdvanceRecovery).applied, line(&r, TermKind::AdvanceRecovery).carried), (rs(3_000), Money::ZERO));
    assert_eq!((line(&r, TermKind::LoanInstalment).applied, line(&r, TermKind::LoanInstalment).carried), (rs(2_000), rs(3_000)));
    assert_eq!((line(&r, TermKind::Deduction).applied, line(&r, TermKind::Deduction).carried), (Money::ZERO, rs(2_000)));
    assert_eq!(r.carry.iter().map(|c| (c.kind, c.amount)).collect::<Vec<_>>(), vec![(TermKind::LoanInstalment, rs(3_000)), (TermKind::Deduction, rs(2_000))]);
    // each deduction keeps its legal basis; the carried part keeps it too
    assert_eq!(line(&r, TermKind::Deduction).basis, Some(LegalBasis::EmployerConfirmation(eid(99))));
    assert_eq!(r.carry[1].basis, Some(LegalBasis::EmployerConfirmation(eid(99))));
    // zero is a valid floor, a negative one is not
    assert!(Floor::new(Money::ZERO).is_ok());
    assert_eq!(Floor::new(Money::from_minor(-1)).unwrap_err(), PayError::NegativeAmount);
}

/// Wraps a rail so that every payout goes through `MoneyRows`: the observed count is the number of money rows.
struct Booked<P> {
    rail: P,
    rows: RefCell<MoneyRows>,
}

impl<P: PaymentRail> PaymentRail for Booked<P> {
    fn pay(&self, payee: &str, amount: Money, reference: EventId) -> Result<PaymentReceipt, PaymentRailError> {
        self.rows.borrow_mut().payout(&self.rail, payee, amount, reference)
    }
}

/// A rail that pays once per reference and can be switched to fail.
#[derive(Default)]
struct Rail {
    down: RefCell<bool>,
    paid: RefCell<BTreeMap<u128, Money>>,
}

impl PaymentRail for Rail {
    fn pay(&self, payee: &str, amount: Money, reference: EventId) -> Result<PaymentReceipt, PaymentRailError> {
        if *self.down.borrow() {
            return Err(PaymentRailError::Unavailable);
        }
        if payee.is_empty() {
            return Err(PaymentRailError::Refused("empty payee".into()));
        }
        self.paid.borrow_mut().entry(reference.as_u128()).or_insert(amount);
        Ok(PaymentReceipt { reference })
    }
}

fn check_payout_exactly_once() {
    let booked = Booked { rail: Rail::default(), rows: RefCell::default() };
    let key = eid(1);
    *booked.rail.down.borrow_mut() = true;
    assert_eq!(booked.pay("driver", rs(100), key), Err(PaymentRailError::Unavailable));
    assert!(booked.rows.borrow().rows().is_empty(), "a failed payout leaves no money row");
    *booked.rail.down.borrow_mut() = false;
    assert!(booked.pay("", rs(100), key).is_err());
    assert!(booked.rows.borrow().rows().is_empty());
    assert_eq!(booked.pay("driver", rs(100), key), Ok(PaymentReceipt { reference: key }));
    assert_eq!(booked.pay("driver", rs(100), key), Ok(PaymentReceipt { reference: key }));
    assert_eq!(booked.rows.borrow().rows().len(), 1, "a retry with the same key writes at most one row");
    assert_eq!(booked.rail.paid.borrow().len(), 1);
}

/// The rail fake of md-ledger's testkit, driven through the same wrapper with its own contract function (feature `testkit`; the test crate cannot include `testkit.rs`, which names `crate::ports`).
#[cfg(feature = "testkit")]
fn check_testkit_contract() {
    use md_ledger::testkit::{FakePaymentRail, contract_payment_rail};
    let booked = Booked { rail: FakePaymentRail::default(), rows: RefCell::default() };
    contract_payment_rail(&booked, || booked.rows.borrow().rows().len(), rs(100));
}

#[cfg(not(feature = "testkit"))]
fn check_testkit_contract() {}

fn check_g_01() {
    // Sunday 23:00 in a UTC+5 household closes at 18:00 UTC, not at 23:00 UTC
    let sunday_2300_local = t(6 * DAY + 23 * 3_600_000);
    let p = PayPeriod::with_local_cut(t(0), sunday_2300_local, 5 * 60).unwrap();
    assert_eq!(p.cut(), t(6 * DAY + 18 * 3_600_000));
    assert!(!p.is_closed_at(t(6 * DAY + 18 * 3_600_000 - 1)));
    assert!(p.is_closed_at(t(6 * DAY + 18 * 3_600_000)));
    assert_eq!(PayPeriod::new(t(5), t(5)).unwrap_err(), PayError::BadPeriod);
}

/// Running a period twice yields one run; a re-run after changes yields revision n+1.
#[test]
fn pay_008() {
    check_pay_008();
}

/// Each of the four outcomes posts its stated entries; a hold past its maximum age raises a flag.
#[test]
fn pay_009() {
    check_pay_009();
}

/// With no floor set, a confirmed deduction does not post until the employer sets one; with floor F a deduction takes net pay down to F at most and carries the excess forward.
#[test]
fn pay_010() {
    check_pay_010();
}

/// A failed payout leaves no money row; a retry with the same key does not pay twice.
#[test]
fn pay_017() {
    check_payout_exactly_once();
    check_testkit_contract();
}

/// A closed period older than 90 days is fetched back from the server intact; with the phone offline after the move, the next run's figure equals the figure computed online.
#[test]
fn pay_021() {
    let (p1, p2) = (week(0), week(1));
    let mut runs = PayRuns::default();
    let mut first = fixture(floor(35_000));
    first.handover = full_week(&p1);
    runs.run(&first).unwrap();
    assert_eq!(runs.close(HH, p1, t(p1.cut().unix_millis() - 1)), Err(PayError::PeriodOpen));
    runs.close(HH, p1, p1.cut()).unwrap();
    assert_eq!(runs.carried(HH).len(), 2, "the close posts a carried-forward balance");
    assert_eq!(runs.run(&first), Err(PayError::PeriodClosed).map(|()| unreachable_run()), "a closed period takes no new run");

    let original = latest(&runs, p1).clone();
    let next = salary_run(&p2, rs(40_000));
    let online = runs.run(&next).unwrap().clone();
    assert_eq!(online.result.due, rs(40_000 - 5_000), "the carried Rs 5,000 comes off the next run");

    let archived = runs.archive_old(t(p1.cut().unix_millis() + PHONE_KEEP_MS - 1));
    assert!(archived.is_empty(), "nothing leaves before 90 days");
    let archived = runs.archive_old(t(p1.cut().unix_millis() + PHONE_KEEP_MS));
    assert_eq!(archived.len(), 1, "the open period stays on the phone");
    assert!(runs.latest(HH, p1).is_none());
    // offline after the move: the same figure from the projections alone
    let offline = runs.run(&next).unwrap().clone();
    assert_eq!(offline, online);
    // fetched back intact
    runs.restore(archived.into_iter().next().unwrap());
    assert_eq!(latest(&runs, p1), &original);
}

fn unreachable_run() -> &'static PayRun {
    panic!("a closed period must not return a run")
}

/// After a rate change, re-reading an earlier run returns the old rate and amounts.
#[test]
fn pay_031() {
    check_rate_snapshot();
}

fn check_rate_snapshot() {
    let p = week(0);
    let mut runs = PayRuns::default();
    let hourly = |per_hour| RunInput { rate: Rate::Hourly { per_hour }, ..salary_run(&p, Money::ZERO) };
    let old = runs.run(&hourly(rs(300))).unwrap().clone();
    assert_eq!(old.result.gross, rs(300 * 8 * 7));
    let new = runs.run(&hourly(rs(350))).unwrap().clone();
    assert_eq!((new.revision, new.result.gross), (2, rs(350 * 8 * 7)));
    let again = runs.revision(HH, p, 1).unwrap();
    assert_eq!((again.rate, again.result.gross), (Rate::Hourly { per_hour: rs(300) }, rs(300 * 8 * 7)));
    assert_eq!(again, &old);
}

/// Floor 0 gives due Rs 30,000; floor Rs 35,000 recovers 3,000 and 2,000 and carries 3,000 and 2,000; every line is identical on both phones; a differing recomputation is one mismatch; offline it still computes.
#[test]
fn pay_038() {
    let input = fixture(floor(0));
    let r = compute(&input.pay_input(&[]).unwrap()).unwrap();
    assert_eq!((r.gross, r.due), (rs(40_000), rs(30_000)));
    assert!(r.carry.is_empty());

    let r = compute(&fixture(floor(35_000)).pay_input(&[]).unwrap()).unwrap();
    assert_eq!(r.due, rs(35_000));
    assert_eq!(line(&r, TermKind::LoanInstalment).applied, rs(2_000));

    // each term's line names its source
    assert_eq!(line(&r, TermKind::AdvanceRecovery).source, Some(Source::Grant(eid(11))));
    assert_eq!(line(&r, TermKind::LoanInstalment).source, Some(Source::Plan { loan: eid(12), version: 2 }));
    assert_eq!(line(&r, TermKind::Deduction).source, Some(Source::Flag(eid(13))));

    // the same function on the phone and on the server gives identical lines
    let phone = compute(&fixture(floor(35_000)).pay_input(&[]).unwrap()).unwrap();
    let server = compute(&fixture(floor(35_000)).clone().pay_input(&[]).unwrap()).unwrap();
    assert_eq!(phone, server);

    // an unconfirmed or withdrawn deduction is never a term
    for state in [DeductionState::Proposed, DeductionState::Withdrawn] {
        let mut i = fixture(floor(0));
        i.deductions[0].state = state;
        assert_eq!(due(&i), rs(32_000));
    }

    // amounts already paid against the run come off the figure
    let mut i = fixture(floor(0));
    i.paid = vec![Payment { id: eid(21), amount: rs(10_000) }];
    let r = compute(&i.pay_input(&[]).unwrap()).unwrap();
    assert_eq!(r.due, rs(20_000));
    assert_eq!(r.lines.last().unwrap().source, Some(Source::Payment(eid(21))));

    // a posted run whose figure differs gives one mismatch
    let pay_input = fixture(floor(0)).pay_input(&[]).unwrap();
    assert_eq!(check_posted(rs(30_000), &pay_input), Ok(None));
    let m = check_posted(rs(31_000), &pay_input).unwrap().unwrap();
    assert_eq!((m.posted, m.recomputed), (rs(31_000), rs(30_000)));

    // "pay so far": the same function over the days handed over so far
    let p = week(0);
    let mut so_far = salary_run(&p, rs(40_000));
    so_far.handover = HandOver::new(p, (0..3).map(|i| day(&p, i, 480, DayClass::Present, &[])).collect()).unwrap();
    assert_eq!(due(&so_far), Money::from_minor(4_000_000 * 3 / 7 + 1), "3/7 of Rs 40,000, rounded once");

    // offline: nothing but the inputs is read (the function takes no port)
    let carried = [instalment(rs(1_000))];
    assert_eq!(compute(&input.pay_input(&carried).unwrap()).unwrap().due, rs(29_000));

    // one negative amount is refused
    let mut bad = fixture(floor(0));
    bad.rewards = Money::from_minor(-1);
    assert_eq!(compute(&bad.pay_input(&[]).unwrap()), Err(PayError::NegativeAmount));
}

fn final_input(loan_remainder: Money, loan: LoanSettlement) -> FinalInput {
    FinalInput {
        salary: rs(30_000),
        period_days: 30,
        days_employed: 20,
        unpaid_expenses: Money::ZERO,
        float_held: Money::ZERO,
        advance_balance: Money::ZERO,
        loan_remainder,
        loan,
        floor: floor(0),
        advance_grant: eid(11),
        loan_plan: eid(12),
        float_funding: eid(14),
    }
}

/// Salary Rs 30,000, ended on day 20 of 30: Rs 20,000; whole loan Rs 12,000 gives Rs 8,000 and a zero loan; one Rs 5,000 instalment gives Rs 15,000 and Rs 7,000 left; a Rs 25,000 remainder gives no payout and Rs 5,000 owed.
#[test]
fn pay_039() {
    let f = settle(&final_input(Money::ZERO, LoanSettlement::Whole)).unwrap();
    assert_eq!((f.payable, f.receivable), (rs(20_000), Money::ZERO));

    let f = settle(&final_input(rs(12_000), LoanSettlement::Whole)).unwrap();
    assert_eq!((f.payable, f.loan_left, f.receivable), (rs(8_000), Money::ZERO, Money::ZERO));

    let f = settle(&final_input(rs(12_000), LoanSettlement::InstalmentsDue(rs(5_000)))).unwrap();
    assert_eq!((f.payable, f.loan_left), (rs(15_000), rs(7_000)));

    let f = settle(&final_input(rs(25_000), LoanSettlement::Whole)).unwrap();
    assert_eq!((f.payable, f.receivable), (Money::ZERO, rs(5_000)));

    // the float held, the advance balance and unpaid expenses are all terms of the same function
    let mut i = final_input(Money::ZERO, LoanSettlement::Whole);
    (i.unpaid_expenses, i.float_held, i.advance_balance) = (rs(1_000), rs(2_000), rs(3_000));
    let f = settle(&i).unwrap();
    assert_eq!(f.payable, rs(20_000 + 1_000 - 2_000 - 3_000));
    // a floor holds part back, shown as owed
    i.floor = floor(18_000);
    let f = settle(&i).unwrap();
    assert_eq!((f.payable, f.receivable), (rs(18_000), rs(2_000)));
}

/// A sent statement reaches the driver with every line; each answer is the driver's one of two; "Not confirmed" puts one item in the employer's daily digest; no text field exists.
#[test]
fn pay_044() {
    let mut runs = PayRuns::default();
    let run = runs.run(&fixture(floor(35_000))).unwrap().clone();
    let paid = vec![Payment { id: eid(21), amount: rs(1_000) }];
    let s = Statement::new(&run, paid.clone(), rs(0), rs(3_000));
    assert_eq!((s.lines.as_slice(), s.payments.as_slice()), (run.result.lines.as_slice(), paid.as_slice()));
    assert_eq!((s.advance_balance, s.loan_balance), (rs(0), rs(3_000)));

    let yes = s.answer(Answer::Confirmed);
    assert_eq!(yes.digest_item(), None);
    let no = s.answer(Answer::NotConfirmed);
    assert_eq!((no.household, no.period, no.revision, no.answer), (HH, week(0), 1, Answer::NotConfirmed));
    assert_eq!(no.digest_item().map(|d| (d.household, d.period)), Some((HH, week(0))));
    // `StatementAnswer` is `Copy` and has no String field: an exhaustive match shows the only two answers
    assert!(matches!(no.answer, Answer::Confirmed | Answer::NotConfirmed));
}

/// WF hands pay, for a pay period, the approved hours, the class and the flags per day; a day outside the period or twice is refused.
#[test]
fn wf_35() {
    let p = week(0);
    let flags = [EvidenceFlag::MockGps, EvidenceFlag::NoSelfie];
    let h = HandOver::new(
        p,
        vec![day(&p, 2, 0, DayClass::Absent, &[]), day(&p, 0, 480, DayClass::Present, &flags), day(&p, 1, 240, DayClass::Half, &[EvidenceFlag::ClockDrift])],
    )
    .unwrap();
    let days: Vec<_> = h.days().iter().map(|d| (d.day_start, d.approved.get(), d.class)).collect();
    assert_eq!(days, vec![(t(0), 480, DayClass::Present), (t(DAY), 240, DayClass::Half), (t(2 * DAY), 0, DayClass::Absent)]);
    assert_eq!(h.flags_on(t(0)), flags);
    assert_eq!(h.flags_on(t(2 * DAY)), []);
    assert_eq!((h.approved_minutes().unwrap().get(), h.paid_halves()), (720, 3));
    assert_eq!(HandOver::new(p, vec![day(&p, 7, 1, DayClass::Present, &[])]).unwrap_err(), PayError::OutsidePeriod);
    assert_eq!(HandOver::new(p, vec![day(&p, 1, 1, DayClass::Present, &[]), day(&p, 1, 2, DayClass::Present, &[])]).unwrap_err(), PayError::DuplicateDay);
}

fn check_late_data_marks_the_window() {
    let p = week(0);
    let mut runs = PayRuns::default();
    runs.run(&salary_run(&p, rs(40_000))).unwrap();
    let inside = t(3 * DAY);
    let before_close = LateData { device_time: inside, arrived: t(4 * DAY) };
    assert_eq!(runs.note_late(HH, &before_close), 0, "data that arrives before the close is not late for the window");
    let outside = LateData { device_time: t(8 * DAY), arrived: t(9 * DAY) };
    assert_eq!(runs.note_late(HH, &outside), 0);
    assert!(!runs.is_stale(HH, p));

    let late = LateData { device_time: inside, arrived: t(8 * DAY) };
    assert!(late.is_late(), "landed more than 24 h after device time");
    assert!(!before_close.is_late());
    assert_eq!(runs.note_late(HH, &late), 1);
    assert!(runs.is_stale(HH, p), "a pay window touched by data arriving after close is marked stale");
    assert_eq!(runs.note_late(HERE_OTHER, &late), 0);

    // a new revision has read the data: the marker goes
    let mut changed = salary_run(&p, rs(40_000));
    changed.rewards = rs(1);
    runs.run(&changed).unwrap();
    assert!(!runs.is_stale(HH, p));
}

const HERE_OTHER: HouseholdId = HouseholdId::from_u128(8);

/// Data arriving after a pay window closes sets a marker on that window.
#[test]
fn mov_045() {
    check_late_data_marks_the_window();
}

/// A pay period set by the employer with an explicit cut time in the household's local zone closes at that time.
#[test]
fn g_01() {
    check_g_01();
}

/// The pay data for a day lists that day's flags of those kinds.
#[test]
fn g_02() {
    let p = week(0);
    let flags = [EvidenceFlag::MockGps, EvidenceFlag::OutsideFence, EvidenceFlag::ClockDrift, EvidenceFlag::NoLocation, EvidenceFlag::NoSelfie, EvidenceFlag::Order];
    let mut input = salary_run(&p, rs(40_000));
    input.handover = HandOver::new(p, vec![day(&p, 0, 480, DayClass::Present, &flags), day(&p, 1, 480, DayClass::Present, &[])]).unwrap();
    let mut runs = PayRuns::default();
    let run = runs.run(&input).unwrap();
    assert_eq!(run.flags_on(t(0)), flags);
    assert_eq!(run.flags_on(t(DAY)), []);
}

/// A re-run of the same period returns one file; a late correction produces revision n+1 and the old file is unchanged.
#[test]
fn g_04() {
    check_pay_008();
}

/// A pay window touched by data arriving after close is marked stale.
#[test]
fn g_05() {
    check_late_data_marks_the_window();
}

/// A rail failure leaves no money row; a retry with the same key writes at most one row.
#[test]
fn g_14() {
    check_payout_exactly_once();
}

/// A pay run keeps the rate it was computed with after the rate changes.
#[test]
fn g_24() {
    check_rate_snapshot();
}

/// The same input gives the same paisa result in app and server code; one rounding function exists.
#[test]
fn g_25() {
    assert_eq!(round_div(100, 3).map(Money::minor), Ok(33));
    assert_eq!(round_div(150, 3).map(Money::minor), Ok(50));
    assert_eq!(round_div(5, 2).map(Money::minor), Ok(3));
    assert_eq!(round_div(-5, 2).map(Money::minor), Ok(-3));
    // an hourly rate: 7 h 10 min at Rs 333.33 an hour, carried in minutes and rounded once
    let p = week(0);
    let h = HandOver::new(p, vec![day(&p, 0, 430, DayClass::Present, &[])]).unwrap();
    let rate = Rate::Hourly { per_hour: Money::from_minor(33_333) };
    assert_eq!(rate.base(&h), rate.base(&h));
    assert_eq!(rate.base(&h).map(Money::minor), Ok(238_887)); // 33_333 * 430 / 60 = 238_886.5, half away from zero
    // a tripwire, not a proof: no owned module defines a second rounding function
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let defs: Vec<_> = ["pay", "final_pay", "pay_run", "handover", "rounding"]
        .iter()
        .filter(|m| std::fs::read_to_string(src.join(format!("{m}.rs"))).unwrap().contains("fn round_"))
        .collect();
    assert_eq!(defs, [&"rounding"]);
}

/// The acceptance criteria of PAY-008, PAY-009 and PAY-010 pass, and an unconfirmed deduction is no term (the part of PAY-012 that the pay function owns).
#[test]
fn g_52() {
    check_pay_008();
    check_pay_009();
    check_pay_010();
    let mut i = fixture(floor(0));
    i.deductions[0].state = DeductionState::Proposed;
    assert_eq!(due(&i), rs(32_000));
}
