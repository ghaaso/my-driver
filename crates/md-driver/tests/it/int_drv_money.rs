//! Owner unit: md-x-int-drv-money
//! int_drv_money_001 to int_drv_money_005: the money half of md-driver. The replica is built from real encoded envelopes (pay-book
//! transactions and driver-feed records written by an owner device, the driver's own records), the views answer the shapes of
//! `prototype/driver-ui/data/stand-in-pay.js` and `stand-in-me.js`, and every command's write is turned into the record it stands for
//! (`MoneyWrite::from_json`) and read back by a rebuilt replica.

use md_consent::x_record_kinds::{ConsentEntryRecord, ConsentWithdrawal};
use md_driver::fold_money::{ExpenseClaim, LeaveDecision, MoneyWrite, NoticeKind, OwnerNotice, WriteError, day_start_ms, days_from_civil};
use md_driver::{CommandCtx, DriverReplica, Feeds, handle, query};
use md_ledger::x_record_kinds_2::PayBookTransaction;
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_rewards::x_record_kinds::GoalProposed;
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::money::Money;
use md_types::time::Timestamp;
use serde_json::{Value, json};

const OWNER: DeviceId = DeviceId::from_u128(0xd1);
const DRIVER: DeviceId = DeviceId::from_u128(0xd2);
const HOUSEHOLD: HouseholdId = HouseholdId::from_u128(0xa);

// Account codes and sides of the pay book's wire form.
const WAGES_EXPENSE: u8 = 0;
const DEDUCTIONS_RECOVERED: u8 = 3;
const PAID_OUTSIDE: u8 = 5;
const WAGES_PAYABLE: u8 = 7;
const DEBIT: u8 = 0;
const CREDIT: u8 = 1;

/// Friday 2026-12-18, noon Lahore time: the clock of every replica here.
fn noon(y: i64, m: u32, d: u32) -> i64 {
    day_start_ms(days_from_civil(y, m, d)) + 12 * 3_600_000
}

fn now() -> i64 {
    noon(2026, 12, 18)
}

fn envelope<K: RecordKind>(device: DeviceId, seq: u64, at_ms: i64, kind: &K) -> Vec<u8> {
    let times = TimeFields { elapsed_realtime_ms: 1, boot_id: 1, wall: Timestamp::from_unix_millis(at_ms), gnss: None, last_anchor: None };
    let env = Envelope::new(RecordId::new(device, Seq::new(seq)), seq, [0u8; 32], HOUSEHOLD, AuthorId(1), KeyId(1), 1, times, None, None, kind).expect("envelope");
    env.encode().expect("encoded")
}

fn tx(id: u128, seq: u64, at_ms: i64, entries: &[(u8, u8, i64)]) -> Vec<u8> {
    let entries = entries.iter().map(|(code, side, minor)| (*code, *side, Money::from_minor(*minor))).collect();
    let kind = PayBookTransaction { id: EventId::from_u128(id), sequence: seq, chain_version: 1, prev: [0u8; 32], entries, at: Timestamp::from_unix_millis(at_ms) };
    envelope(OWNER, seq, at_ms, &kind)
}

fn hex(id: u128) -> String {
    format!("{id:032x}")
}

/// Wages of Rs 90,000 on 1 Dec and a Rs 800 deduction on 8 Dec.
fn wages_and_deduction() -> Vec<Vec<u8>> {
    vec![
        tx(0x101, 1, noon(2026, 12, 1), &[(WAGES_EXPENSE, DEBIT, 9_000_000), (WAGES_PAYABLE, CREDIT, 9_000_000)]),
        tx(0x102, 2, noon(2026, 12, 8), &[(WAGES_PAYABLE, DEBIT, 80_000), (DEDUCTIONS_RECOVERED, CREDIT, 80_000)]),
    ]
}

fn build(own: &[Vec<u8>], feeds: &Feeds) -> DriverReplica {
    DriverReplica::from_feeds(DRIVER, HOUSEHOLD, own, feeds, Timestamp::from_unix_millis(now())).expect("replica builds")
}

fn with_book(pay_book: Vec<Vec<u8>>) -> Feeds {
    Feeds { pay_book, ..Feeds::default() }
}

fn view(name: &str, params: Value, replica: &DriverReplica) -> Value {
    query(name, &params, replica).expect("a known view")
}

/// Runs one command on `replica` at the replica's clock and returns its answer and the writes it made.
fn run(cmd: &str, mut args: Value, replica: &DriverReplica) -> (Value, Vec<Value>) {
    args["cmd"] = json!(cmd);
    let mut ctx = CommandCtx { now_ms: now(), writes: Vec::new() };
    let answer = handle(cmd, &args, replica, &mut ctx).expect("a known command").to_json();
    (answer, ctx.writes)
}

/// The signed-record form of a command's write: one envelope of the driver's own chain at sequence `seq`.
fn own_record(write: &Value, seq: u64) -> Vec<u8> {
    let at = now();
    match MoneyWrite::from_json(write).expect("a money record") {
        MoneyWrite::Event(e) => envelope(DRIVER, seq, at, &e),
        MoneyWrite::Expense(e) => envelope(DRIVER, seq, at, &e),
        MoneyWrite::StatementAnswer(e) => envelope(DRIVER, seq, at, &e),
        MoneyWrite::GoalAccepted(e) => envelope(DRIVER, seq, at, &e),
        MoneyWrite::ConsentWithdrawal(e) => envelope(DRIVER, seq, at, &e),
    }
}

fn error_of(answer: &Value) -> &str {
    assert_eq!(answer["ok"], false, "{answer}");
    answer["error"].as_str().expect("an error code")
}

/// int_drv_money_001: the pay and pay-notice views fold from the pay-book projection; notice_seen writes the seen record and the
/// rebuilt replica no longer asks about the notice.
#[test]
fn int_drv_money_001_pay_and_pay_notice_fold_from_the_pay_book_and_notice_seen_writes_the_seen_record() {
    let never_built = DriverReplica::default();
    assert_eq!(query("pay", &json!({}), &never_built), Some(json!({ "notBuilt": true })));
    let mut ctx = CommandCtx::default();
    let refused = handle("notice_seen", &json!({ "id": "x" }), &never_built, &mut ctx).map(|a| a.to_json());
    assert_eq!(refused, Some(json!({ "ok": false, "error": "not_built", "effects": [] })));
    assert!(ctx.writes.is_empty());

    let neutral = view("pay", json!({}), &build(&[], &Feeds::default()));
    assert_eq!((neutral["neutral"].clone(), neutral["figures"].clone(), neutral["answer"].clone()), (json!(true), Value::Null, Value::Null));
    assert_eq!(view("pay-book", json!({}), &build(&[], &Feeds::default())), json!({ "owed": null, "rows": [] }));

    let replica = build(&[], &with_book(wages_and_deduction()));
    let pay = view("pay", json!({}), &replica);
    assert_eq!(pay["neutral"], false);
    assert_eq!(pay["period"]["from"], "2026-12-01");
    assert_eq!(pay["period"]["to"], "2026-12-31");
    assert_eq!(pay["period"]["label"]["en"], "1–31 Dec");
    assert_eq!(pay["figures"], json!({ "earned": 90000, "deductions": 800, "advances": 0, "owed": 89200 }));
    assert_eq!(pay["answer"], json!({ "kind": "notice", "id": hex(0x102), "amount": 800, "title": pay["answer"]["title"].clone(), "date": "2026-12-08" }));
    let lines = pay["lines"].as_array().expect("lines");
    assert_eq!(lines.len(), 2);
    assert_eq!((lines[0]["amount"].clone(), lines[1]["amount"].clone()), (json!(90000), json!(-800)));
    assert_eq!(pay["book"][0]["kind"], "deduct");
    assert_eq!(pay["book"][0]["noticeId"], hex(0x102));
    assert_eq!(pay["advance"]["state"], "can");

    let notice = view("pay-notice", json!({ "id": hex(0x102) }), &replica);
    assert_eq!((notice["state"].clone(), notice["amount"].clone(), notice["seen"].clone(), notice["delivery"].clone()), (json!("inForce"), json!(800), json!(false), json!("delivered")));
    assert_eq!(view("pay-notice", json!({ "id": hex(0x101) }), &replica), Value::Null, "an earning is not a notice");
    assert_eq!(view("pay-notice", json!({ "id": "nope" }), &replica), Value::Null);

    let (answer, writes) = run("notice_seen", json!({ "id": hex(0x999) }), &replica);
    assert_eq!(error_of(&answer), "unknown_notice");
    assert!(writes.is_empty());

    let (answer, writes) = run("notice_seen", json!({ "id": hex(0x102) }), &replica);
    assert_eq!(answer, json!({ "ok": true, "effects": ["pay", "pay-notice", "pay-book"] }));
    assert_eq!(writes, vec![json!({ "kind": "notice_seen", "to": "owner", "id": hex(0x102), "at_unix_ms": now() })]);
    let seen = build(&[own_record(&writes[0], 1)], &with_book(wages_and_deduction()));
    assert_eq!(view("pay", json!({}), &seen)["answer"], json!({ "kind": "none" }));
    let notice = view("pay-notice", json!({ "id": hex(0x102) }), &seen);
    assert_eq!((notice["seen"].clone(), notice["delivery"].clone()), (json!(true), json!("seen")));

    // The owner withdraws the deduction on its event date: the notice is withdrawn and the row is voided.
    let mut book = wages_and_deduction();
    book.push(tx(0x103, 3, noon(2026, 12, 8), &[(WAGES_PAYABLE, CREDIT, 80_000), (DEDUCTIONS_RECOVERED, DEBIT, 80_000)]));
    let withdrawn = build(&[], &with_book(book));
    assert_eq!(view("pay-notice", json!({ "id": hex(0x102) }), &withdrawn)["state"], "withdrawn");
    assert_eq!(view("pay", json!({}), &withdrawn)["figures"]["deductions"], 0);
    let rows = view("pay-book", json!({}), &withdrawn);
    assert_eq!(rows["owed"], 90000);
    assert_eq!(rows["rows"][0]["voided"], true);
}

/// int_drv_money_002: expense_record writes an expense_claim record of the K-D4 shape, with and without a receipt_media_id.
#[test]
fn int_drv_money_002_expense_record_writes_the_k_d4_expense_claim() {
    let replica = build(&[], &Feeds::default());
    let (answer, writes) = run("expense_record", json!({ "kind": "parking", "amount": 1200, "source": "pocket", "receipt": false }), &replica);
    let id = answer["id"].as_str().expect("the claim id").to_owned();
    assert_eq!(answer, json!({ "ok": true, "effects": ["expense"], "id": id }));
    assert_eq!(writes, vec![json!({ "kind": "expense_claim", "to": "owner", "id": id, "amount_pkr": 1200, "note": "Parking · pocket", "at_unix_ms": now() })]);
    let MoneyWrite::Expense(claim) = MoneyWrite::from_json(&writes[0]).expect("a record") else { panic!("not an expense claim") };
    assert_eq!(claim, ExpenseClaim { amount_pkr: 1200, note: "Parking · pocket".to_owned(), receipt_media_id: None });

    let args = json!({ "kind": "toll", "amount": 300, "source": "float", "receipt": true, "receipt_media_id": "media-7", "note": "M2 gate" });
    let (answer, writes) = run("expense_record", args, &replica);
    assert_eq!(answer["ok"], true);
    assert_eq!(writes[0]["amount_pkr"], 300);
    assert_eq!(writes[0]["note"], "Toll · float · M2 gate");
    assert_eq!(writes[0]["receipt_media_id"], "media-7");
    // The claim is a record the owner side reads: ledger block offset 6, canonical CBOR, decoded back from a real envelope.
    let bytes = own_record(&writes[0], 1);
    let env = Envelope::decode(&bytes).expect("decodes");
    assert_eq!(env.tag, ExpenseClaim::TAG);
    assert_eq!(env.tag.get(), 806);
    let back = env.payload_as::<ExpenseClaim>().expect("claim");
    assert_eq!((back.amount_pkr, back.receipt_media_id.as_deref()), (300, Some("media-7")));

    for (args, error) in [
        (json!({ "kind": "snack", "amount": 100, "source": "pocket" }), "bad_kind"),
        (json!({ "amount": 100, "source": "pocket" }), "bad_kind"),
        (json!({ "kind": "toll", "amount": 0, "source": "pocket" }), "bad_amount"),
        (json!({ "kind": "toll", "amount": 12.5, "source": "pocket" }), "bad_amount"),
        (json!({ "kind": "toll", "amount": 2_000_000, "source": "pocket" }), "bad_amount"),
        (json!({ "kind": "toll", "amount": "100", "source": "pocket" }), "bad_amount"),
        (json!({ "kind": "toll", "amount": 100, "source": "bank" }), "bad_source"),
        (json!({ "kind": "toll", "amount": 100, "source": "pocket", "receipt_media_id": "" }), "bad_receipt"),
    ] {
        let (answer, writes) = run("expense_record", args.clone(), &replica);
        assert_eq!(error_of(&answer), error, "{args}");
        assert!(writes.is_empty(), "{args}");
    }
}

/// A household with Rs 90,000 earned, a Rs 800 deduction and a Rs 54,200 payout on 17 Dec, a statement of December from the owner
/// and a goal of 24 clean days.
fn payday_feeds() -> Feeds {
    let mut book = wages_and_deduction();
    book.push(tx(0x103, 3, noon(2026, 12, 17), &[(WAGES_PAYABLE, DEBIT, 5_420_000), (PAID_OUTSIDE, CREDIT, 5_420_000)]));
    let statement = OwnerNotice { kind: NoticeKind::Statement, period: "2026-12".to_owned(), amount_minor: 8_920_000, text: String::new(), at: Timestamp::from_unix_millis(now()) };
    let goal = GoalProposed { goal: 7, metric: 1, target: 24, at: Timestamp::from_unix_millis(now() - 1000) };
    Feeds {
        pay_book: book,
        driver_feed: vec![envelope(OWNER, 10, now(), &statement), envelope(OWNER, 11, now() - 1000, &goal)],
        ..Feeds::default()
    }
}

/// int_drv_money_003: payment_answer, statement_answer and goal_answer write their answer records addressed to the owner, and the
/// views move on once the answers are folded back.
#[test]
fn int_drv_money_003_payment_statement_and_goal_answers_write_records_for_the_owner() {
    let feeds = payday_feeds();
    let replica = build(&[], &feeds);
    let pay = view("pay", json!({}), &replica);
    assert_eq!(pay["answer"]["kind"], "payment");
    assert_eq!((pay["answer"]["id"].clone(), pay["answer"]["amount"].clone()), (json!(hex(0x103)), json!(54200)));
    assert_eq!(view("payment", json!({ "id": hex(0x103) }), &replica)["answer"], "pending");
    assert_eq!(view("payment", json!({ "id": hex(0x101) }), &replica), Value::Null);

    let (answer, _) = run("payment_answer", json!({ "id": hex(0x999), "answer": "received" }), &replica);
    assert_eq!(error_of(&answer), "unknown_payment");
    let (answer, writes) = run("payment_answer", json!({ "id": hex(0x103), "answer": "maybe" }), &replica);
    assert_eq!(error_of(&answer), "bad_answer");
    assert!(writes.is_empty());
    let (answer, writes) = run("payment_answer", json!({ "id": hex(0x103), "answer": "received" }), &replica);
    assert_eq!(answer, json!({ "ok": true, "effects": ["pay", "payment", "statement"] }));
    assert_eq!(writes, vec![json!({ "kind": "payment_answer", "to": "owner", "id": hex(0x103), "answer": "received", "at_unix_ms": now() })]);
    let after_payment = build(&[own_record(&writes[0], 1)], &feeds);
    assert_eq!(view("payment", json!({ "id": hex(0x103) }), &after_payment)["answer"], "received");

    // The statement comes next; its figures are the month's.
    let next = view("pay", json!({}), &after_payment)["answer"].clone();
    assert_eq!((next["kind"].clone(), next["id"].clone(), next["earned"].clone(), next["deductions"].clone(), next["paid"].clone()), (json!("statement"), json!("2026-12"), json!(90000), json!(800), json!(54200)));
    let statement = view("statement", json!({ "id": "2026-12" }), &after_payment);
    assert_eq!(statement["answer"], "pending");
    assert_eq!(statement["lines"][1]["amount"], -800);
    assert_eq!(view("statement", json!({ "id": "2026-11" }), &after_payment), Value::Null);

    let (answer, _) = run("statement_answer", json!({ "id": "2026-11", "answer": "confirmed" }), &after_payment);
    assert_eq!(error_of(&answer), "unknown_statement");
    let (answer, _) = run("statement_answer", json!({ "id": "2026-12", "answer": "yes" }), &after_payment);
    assert_eq!(error_of(&answer), "bad_answer");
    let (answer, writes) = run("statement_answer", json!({ "id": "2026-12", "answer": "notConfirmed" }), &after_payment);
    assert_eq!(answer, json!({ "ok": true, "effects": ["pay", "statement"] }));
    assert_eq!(writes[0]["kind"], "statement_answer");
    assert_eq!(writes[0]["to"], "owner");
    assert_eq!(writes[0]["period_start_unix_ms"], day_start_ms(days_from_civil(2026, 12, 1)));
    assert_eq!(writes[0]["period_end_unix_ms"], day_start_ms(days_from_civil(2027, 1, 1)));
    let MoneyWrite::StatementAnswer(record) = MoneyWrite::from_json(&writes[0]).expect("a record") else { panic!("not a statement answer") };
    assert!(!record.confirmed);
    let answered = build(&[own_record(&writes_of_payment(&after_payment), 1), own_record(&writes[0], 2)], &feeds);
    assert_eq!(view("statement", json!({ "id": "2026-12" }), &answered)["answer"], "notConfirmed");
    // What is left to answer is the deduction notice nobody opened yet.
    assert_eq!(view("pay", json!({}), &answered)["answer"]["kind"], "notice");

    // The goal: offered, then accepted (a GoalAccepted record) or put off (a money event).
    let me = view("me", json!({}), &replica);
    assert_eq!((me["goal"]["state"].clone(), me["goal"]["id"].clone(), me["goal"]["daysTarget"].clone()), (json!("offered"), json!("7"), json!(24)));
    assert_eq!(view("progress", json!({}), &replica)["offered"], true);
    let (answer, _) = run("goal_answer", json!({ "id": "8", "answer": "accept" }), &replica);
    assert_eq!(error_of(&answer), "not_found");
    let (answer, _) = run("goal_answer", json!({ "id": "7", "answer": "later" }), &replica);
    assert_eq!(error_of(&answer), "bad_answer");
    let (answer, writes) = run("goal_answer", json!({ "id": "7", "answer": "accept" }), &replica);
    assert_eq!(answer, json!({ "ok": true, "effects": ["me", "goal", "progress"] }));
    assert_eq!(writes, vec![json!({ "kind": "goal_answer", "to": "owner", "id": "7", "goal": 7, "answer": "accept", "at_unix_ms": now() })]);
    assert!(matches!(MoneyWrite::from_json(&writes[0]), Ok(MoneyWrite::GoalAccepted(g)) if g.goal == 7));
    let accepted = build(&[own_record(&writes[0], 1)], &feeds);
    assert_eq!(view("me", json!({}), &accepted)["goal"]["state"], "accepted");
    assert_eq!(view("progress", json!({}), &accepted)["goal"]["state"], "running");
    let (answer, _) = run("goal_answer", json!({ "id": "7", "answer": "accept" }), &accepted);
    assert_eq!(error_of(&answer), "already_answered");
    let (_, writes) = run("goal_answer", json!({ "id": "7", "answer": "not_now" }), &replica);
    let snoozed = build(&[own_record(&writes[0], 1)], &feeds);
    assert_eq!(view("me", json!({}), &snoozed)["goal"]["state"], "snoozed");
}

/// The write of the payment answer used by int_drv_money_003 (answers `received` to the 17 Dec payout).
fn writes_of_payment(replica: &DriverReplica) -> Value {
    run("payment_answer", json!({ "id": hex(0x103), "answer": "received" }), replica).1.remove(0)
}

/// int_drv_money_004: advance_request, leave_request and payout_set write their records; the leave view shows a decision folded from
/// the driver feed.
#[test]
fn int_drv_money_004_advance_leave_and_payout_write_records_and_the_leave_decision_folds_from_the_driver_feed() {
    let replica = build(&[], &with_book(wages_and_deduction()));
    let advance = view("advance", json!({}), &replica);
    assert_eq!((advance["state"].clone(), advance["available"].clone(), advance["options"].clone()), (json!("can"), json!(89200), json!([75000, 80000, 85000])));
    assert_eq!(advance["request"], Value::Null);
    let (answer, _) = run("advance_request", json!({ "amount": 12345 }), &replica);
    assert_eq!(error_of(&answer), "amount_not_offered");
    let (answer, writes) = run("advance_request", json!({ "amount": 80000 }), &replica);
    let ad_id = answer["id"].as_str().expect("request id").to_owned();
    assert_eq!(answer, json!({ "ok": true, "effects": ["pay", "advance"], "id": ad_id }));
    assert_eq!(writes, vec![json!({ "kind": "advance_request", "to": "owner", "id": ad_id, "amount_pkr": 80000, "at_unix_ms": now() })]);
    let asked = build(&[own_record(&writes[0], 1)], &with_book(wages_and_deduction()));
    let advance = view("advance", json!({}), &asked);
    assert_eq!((advance["state"].clone(), advance["request"]["state"].clone(), advance["request"]["amount"].clone()), (json!("open"), json!("pending"), json!(80000)));
    let (answer, _) = run("advance_request", json!({ "amount": 75000 }), &asked);
    assert_eq!(error_of(&answer), "open_request");
    let (answer, _) = run("advance_request", json!({ "amount": 5000 }), &build(&[], &Feeds::default()));
    assert_eq!(error_of(&answer), "advances_off");
    // The owner pays it out: an advance of the same amount in the pay book closes the request.
    let mut book = wages_and_deduction();
    book.push(tx(0x104, 3, noon(2026, 12, 18), &[(8, DEBIT, 8_000_000), (PAID_OUTSIDE, CREDIT, 8_000_000)]));
    let paid = build(&[own_record(&writes[0], 1)], &with_book(book));
    assert_eq!(view("advance", json!({}), &paid)["request"]["state"], "disbursed");
    assert_eq!(view("pay", json!({}), &paid)["figures"]["advances"], 80000);
    assert_eq!(view("pay-book", json!({}), &paid)["owed"], 9200);

    // Leave: Friday 18 Dec is today; Saturday 19th and Monday 21st are open, Sunday 20th is a rest day.
    let leave = view("leave", json!({}), &replica);
    assert_eq!(leave["days"][0], json!({ "date": "2026-12-19", "rest": false }));
    assert_eq!(leave["days"][1], json!({ "date": "2026-12-20", "rest": true }));
    assert_eq!(leave["days"].as_array().map(Vec::len), Some(7));
    for (args, error) in [
        (json!({ "days": [], "kind": "casual" }), "no_days"),
        (json!({ "kind": "casual" }), "no_days"),
        (json!({ "days": ["2026-12-19"], "kind": "holiday" }), "bad_kind"),
        (json!({ "days": ["2026-12-20"], "kind": "casual" }), "bad_day"),
        (json!({ "days": ["2026-12-18"], "kind": "casual" }), "bad_day"),
        (json!({ "days": ["2026-12-26"], "kind": "casual" }), "bad_day"),
        (json!({ "days": ["19-12-2026"], "kind": "casual" }), "bad_day"),
    ] {
        let (answer, writes) = run("leave_request", args.clone(), &replica);
        assert_eq!(error_of(&answer), error, "{args}");
        assert!(writes.is_empty());
    }
    let (answer, writes) = run("leave_request", json!({ "days": ["2026-12-21", "2026-12-19", "2026-12-21"], "kind": "sick" }), &replica);
    let lv_id = answer["id"].as_str().expect("leave id").to_owned();
    assert_eq!(answer, json!({ "ok": true, "effects": ["leave", "me"], "id": lv_id }));
    assert_eq!(writes, vec![json!({ "kind": "leave_request", "to": "owner", "id": lv_id, "days": ["2026-12-19", "2026-12-21"], "leave_kind": "sick", "at_unix_ms": now() })]);
    let own = vec![own_record(&writes[0], 1)];
    let waiting = build(&own, &Feeds::default());
    let requests = view("leave", json!({}), &waiting)["requests"].clone();
    assert_eq!((requests[0]["status"].clone(), requests[0]["kind"].clone(), requests[0]["days"].clone()), (json!("waiting"), json!("sick"), json!(["2026-12-19", "2026-12-21"])));
    assert_eq!(view("me", json!({}), &waiting)["leave"]["open"]["status"], "waiting");
    let (answer, _) = run("leave_request", json!({ "days": ["2026-12-22"], "kind": "casual" }), &waiting);
    assert_eq!(error_of(&answer), "already_open");
    for (approved, status) in [(true, "approved"), (false, "notApproved")] {
        let decision = LeaveDecision { request: lv_id.clone(), approved, at: Timestamp::from_unix_millis(now() + 60_000) };
        let decided = build(&own, &Feeds { driver_feed: vec![envelope(OWNER, 20, now() + 60_000, &decision)], ..Feeds::default() });
        assert_eq!(view("leave", json!({}), &decided)["requests"][0]["status"], status);
        let me = view("me", json!({}), &decided);
        assert_eq!((me["leave"]["open"].clone(), me["leave"]["last"]["status"].clone()), (Value::Null, json!(status)));
        // A decided request lets the driver ask again.
        assert_eq!(run("leave_request", json!({ "days": ["2026-12-22"], "kind": "casual" }), &decided).0["ok"], true);
    }

    // Payout: the account is kept for the owner, the page shows its last four characters.
    let (answer, writes) = run("payout_set", json!({ "method": "bank", "account": "0300 1234 567" }), &replica);
    assert_eq!(answer, json!({ "ok": true, "effects": ["details"] }));
    assert_eq!(writes, vec![json!({ "kind": "payout_set", "to": "owner", "method": "bank", "account": "03001234567", "at_unix_ms": now() })]);
    let paid_by_bank = build(&[own_record(&writes[0], 1)], &Feeds::default());
    assert_eq!(view("details", json!({}), &paid_by_bank)["payout"], json!({ "method": "bank", "masked": "••• 4567" }));
    let (_, writes) = run("payout_set", json!({ "method": "cash", "account": "ignored" }), &replica);
    assert_eq!(writes[0]["account"], "");
    let cash = build(&[own_record(&writes[0], 1)], &Feeds::default());
    assert_eq!(view("details", json!({}), &cash)["payout"], json!({ "method": "cash", "masked": null }));
    for (args, error) in [(json!({ "method": "card", "account": "123456" }), "bad_method"), (json!({ "method": "wallet", "account": "123" }), "bad_account"), (json!({ "method": "raast" }), "bad_account")] {
        assert_eq!(error_of(&run("payout_set", args.clone(), &replica).0), error, "{args}");
    }
}

/// int_drv_money_005: consent_withdraw writes the withdrawal and export builds the driver export.
#[test]
fn int_drv_money_005_consent_withdraw_writes_the_withdrawal_and_export_builds_the_driver_export() {
    let given = ConsentEntryRecord { purpose: 0, decision: 0, at: Timestamp::from_unix_millis(now() - 3_600_000), event_no: 1, prev: [0; 32], hash: [1; 32] };
    let own = vec![envelope(DRIVER, 1, now() - 3_600_000, &given)];
    let replica = build(&own, &Feeds::default());
    let consents = view("details", json!({}), &replica)["consents"].clone();
    let states: Vec<(Value, Value)> = consents.as_array().expect("consents").iter().map(|c| (c["id"].clone(), c["state"].clone())).collect();
    assert_eq!(states, vec![(json!("location"), json!("on")), (json!("photos"), json!("notGiven")), (json!("payRecords"), json!("notGiven"))]);

    let (answer, writes) = run("consent_withdraw", json!({ "purpose": "location" }), &replica);
    assert_eq!(answer, json!({ "ok": true, "effects": ["details", "me"] }));
    assert_eq!(writes, vec![json!({ "kind": "consent_withdrawal", "to": "owner", "purpose": "location", "purpose_code": 0, "effective_at_unix_ms": null, "at_unix_ms": now() })]);
    let MoneyWrite::ConsentWithdrawal(record) = MoneyWrite::from_json(&writes[0]).expect("a record") else { panic!("not a withdrawal") };
    assert_eq!((record.purpose, record.effective_at), (0, None));
    let mut own = own;
    own.push(own_record(&writes[0], 2));
    let withdrawing = build(&own, &Feeds::default());
    assert_eq!(view("details", json!({}), &withdrawing)["consents"][0]["state"], "withdrawing");
    // A second withdrawal while one is pending writes nothing more; a switch that was never given cannot be withdrawn.
    let (answer, writes) = run("consent_withdraw", json!({ "purpose": "location" }), &withdrawing);
    assert_eq!((answer["ok"].clone(), writes.len()), (json!(true), 0));
    assert_eq!(error_of(&run("consent_withdraw", json!({ "purpose": "photos" }), &replica).0), "not_given");
    assert_eq!(error_of(&run("consent_withdraw", json!({ "purpose": "mic" }), &replica).0), "not_found");
    // The withdrawal ends at the time it names.
    let ended = ConsentWithdrawal { purpose: 0, at: Timestamp::from_unix_millis(now() - 1000), effective_at: Some(Timestamp::from_unix_millis(now() - 500)) };
    let off = build(&[own[0].clone(), envelope(DRIVER, 2, now() - 1000, &ended)], &Feeds::default());
    assert_eq!(view("details", json!({}), &off)["consents"][0]["state"], "off");

    // The export: the driver's own records of the range, as json, csv or a summary; the write is a file, not a record.
    let (answer, writes) = run("export", json!({ "format": "json", "from": "2026-12-10", "to": "2026-12-18" }), &withdrawing);
    assert_eq!(answer, json!({ "ok": true, "effects": ["records"], "id": "exports/my-records-2026-12-10-2026-12-18.json" }));
    assert_eq!(writes[0]["kind"], "export_file");
    assert_eq!(MoneyWrite::from_json(&writes[0]), Err(WriteError::NotARecord));
    let body: Value = serde_json::from_str(writes[0]["content"].as_str().expect("content")).expect("json");
    assert_eq!(body["records"].as_array().map(Vec::len), Some(2));
    assert_eq!(body["records"][0]["kind"], "consent");
    assert_eq!(body["household"], hex(0xa));
    let (_, writes) = run("export", json!({ "format": "csv" }), &withdrawing);
    assert_eq!(writes[0]["path"], "exports/my-records-2026-12-05-2026-12-18.csv");
    assert_eq!(writes[0]["content"].as_str().map(|c| c.lines().count()), Some(3));
    assert!(writes[0]["content"].as_str().is_some_and(|c| c.starts_with("id,kind,date\n")));
    let (_, writes) = run("export", json!({ "format": "summary", "from": "2026-12-18", "to": "2026-12-18" }), &withdrawing);
    assert!(writes[0]["content"].as_str().is_some_and(|c| c.contains("2 records")));
    assert_eq!(writes[0]["path"], "exports/my-records-2026-12-18-2026-12-18.txt");
    for (args, error) in [
        (json!({ "format": "pdf" }), "bad_format"),
        (json!({}), "bad_format"),
        (json!({ "format": "json", "from": "2026-12-18", "to": "2026-12-01" }), "bad_range"),
        (json!({ "format": "json", "from": "yesterday" }), "bad_day"),
    ] {
        let (answer, writes) = run("export", args.clone(), &withdrawing);
        assert_eq!(error_of(&answer), error, "{args}");
        assert!(writes.is_empty());
    }

    // The records page lists the driver's own day and the deduction the owner confirmed.
    let day = view("records", json!({ "date": "2026-12-08" }), &build(&[], &with_book(wages_and_deduction())));
    assert_eq!((day["date"].clone(), day["prev"].clone(), day["next"].clone()), (json!("2026-12-08"), json!("2026-12-07"), json!("2026-12-09")));
    assert_eq!(day["events"][0]["kind"], "deduction");
    assert_eq!(day["events"][0]["go"], json!(["pay-notice", { "id": hex(0x102) }]));
    let today = view("records", json!({}), &replica);
    assert_eq!((today["date"].clone(), today["next"].clone(), today["range"]["from"].clone()), (json!("2026-12-18"), Value::Null, json!("2026-12-05")));
    assert_eq!(view("records", json!({ "date": "2020-01-01" }), &replica)["date"], "2026-12-05");
    assert_eq!(view("driving", json!({}), &replica)["neutral"], true);
    assert_eq!(view("driving", json!({}), &replica)["metrics"].as_array().map(Vec::len), Some(9));
    assert_eq!(view("rewards", json!({}), &replica)["items"], json!([]));
}
