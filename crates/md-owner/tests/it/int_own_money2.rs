//! Owner unit: md-x-int-own-money2. Tests int_own_money2_001 to 005 are written here by that unit.
//!
//! A household is built from signed-looking records on two devices (the owner's and the driver's), as in `int_owner_core`: the pay book
//! through md-core's own writers, the new kinds through `build_owner_record` (the function the owner cycle calls) or, for the driver's
//! records, a small chain helper. A `Replica` is built from the records every time (`Replica::from_records`), so each check reads what
//! the real pipeline would. The commands are called through `md_owner::commands::money::handle`: `lib.rs`'s `COMMAND_NAMES` has no
//! entry yet for `approve_reward`, `propose_goal`, `send_statement` and `send_thanks`.

use std::cell::RefCell;
use std::collections::BTreeMap;

use jiff::civil::Date;
use jiff::tz;
use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_core::store::HouseholdStore;
use md_core::x_pay::{build_post_transaction, driver_ref, plain_transaction};
use md_core::x_records::{Actor, DeviceRole};
use md_ledger::x_record_kinds_2::StatementAnswer;
use md_owner::commands::money::{build_owner_record, handle};
use md_owner::views::money::{DriverNotice, ExpenseClaim, NoticeKind, expense_decision_items};
use md_owner::{CommandCtx, Replica, query};
use md_records::chain::GENESIS;
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_records::ports::{Appended, Store, StoreError};
use md_records::tags::TagOwner;
use md_rewards::x_record_kinds::{BudgetPublished, GoalAccepted, GoalProposed};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::money::Money;
use md_types::time::Timestamp;
use serde_json::{Value, json};

const HOUSEHOLD: HouseholdId = HouseholdId::from_u128(0x4d59_0002);
const OWNER: DeviceId = DeviceId::from_u128(0x0a);
const DRIVER: DeviceId = DeviceId::from_u128(0xd1);

// Wire codes of the accounts (md-core `x_pay::account_from`) and the sides.
const WAGES_EXPENSE: u8 = 0;
const DEDUCTIONS_RECOVERED: u8 = 3;
const WAGES_PAYABLE: u8 = 7;
const DEBIT: u8 = 0;
const CREDIT: u8 = 1;

#[derive(Default)]
struct Mem(RefCell<BTreeMap<RecordId, Vec<u8>>>);

impl Store for Mem {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        self.0.borrow_mut().insert(id, bytes.to_vec());
        Ok(Appended::New)
    }

    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.0.borrow().get(&id).cloned())
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self.0.borrow().keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

struct DummyKeys;

impl SecureKeyStore for DummyKeys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(vec![4; 65])
    }

    fn sign(&self, _message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(vec![7; 64])
    }
}

fn times(wall_ms: i64) -> TimeFields {
    TimeFields { elapsed_realtime_ms: u64::try_from(wall_ms).unwrap_or(0), boot_id: 1, wall: Timestamp::from_unix_millis(wall_ms), gnss: None, last_anchor: None }
}

/// Noon (Lahore) of an ISO date, in unix milliseconds.
fn noon(date: &str) -> i64 {
    let day: Date = date.parse().expect("date");
    tz::offset(5).to_timestamp(day.at(12, 0, 0, 0)).expect("timestamp").as_millisecond()
}

fn eid(n: u128) -> EventId {
    EventId::from_u128(n)
}

struct Device {
    store: HouseholdStore<Mem>,
    actor: Actor,
}

impl Device {
    fn new(role: DeviceRole, device: DeviceId) -> Self {
        let actor = Actor { role, device, household: HOUSEHOLD, author: AuthorId(device.as_u128()), key: KeyId(1), rule_version: 1 };
        Self { store: HouseholdStore::new(Mem::default(), HOUSEHOLD), actor }
    }

    fn keep(&self, bytes: Vec<u8>) {
        let env = Envelope::decode(&bytes).expect("decode what was just built");
        self.store.store().append(env.id, &bytes).expect("append");
    }

    fn records(&self) -> Vec<Vec<u8>> {
        self.store.store().0.borrow().values().cloned().collect()
    }

    /// The next record of this device's chain for `kind`, signed with the dummy key (what md-core's private `build` does).
    fn put<K: RecordKind>(&self, wall_ms: i64, kind: &K) {
        let raw = self.store.store();
        let (seq, prev, lamport) = match raw.last_seq(self.actor.device).expect("last_seq") {
            None => (Seq::new(1), GENESIS, 1),
            Some(last) => {
                let bytes = raw.get(RecordId::new(self.actor.device, last)).expect("get").expect("last record is there");
                let prev = Envelope::decode(&bytes).expect("decode");
                (Seq::new(last.get() + 1), prev.hash().expect("hash"), prev.lamport + 1)
            }
        };
        let a = &self.actor;
        let mut env = Envelope::new(RecordId::new(a.device, seq), lamport, prev, a.household, a.author, a.key, a.rule_version, times(wall_ms), None, None, kind).expect("envelope");
        env.signature = DummyKeys.sign(&env.signing_bytes().expect("signing bytes"), false).expect("sign");
        self.keep(env.encode().expect("encode"));
    }

    /// Owner: a pay-book transaction through md-core's writer (the book's own checks run).
    fn pay(&self, wall_ms: i64, id: u128, entries: &[(u8, u8, i64)], note: &str) {
        let who = driver_ref(DRIVER);
        let tx = plain_transaction(&self.actor, who, eid(id), Timestamp::from_unix_millis(wall_ms), entries, note).expect("plain_transaction");
        let bytes = build_post_transaction(&self.actor, &self.store, &DummyKeys, times(wall_ms), who, &tx).expect("build_post_transaction");
        self.keep(bytes);
    }

    /// Applies one write a command put on `CommandCtx::writes`, as the owner cycle does.
    fn apply(&self, write: &Value, now_ms: i64) {
        if write["write"] == "pay_transaction" {
            let entries: Vec<(u8, u8, i64)> = write["entries"]
                .as_array()
                .expect("entries")
                .iter()
                .map(|e| (e["account"].as_u64().expect("account") as u8, e["side"].as_u64().expect("side") as u8, e["minor"].as_i64().expect("minor")))
                .collect();
            let id = u128::from_str_radix(write["id"].as_str().expect("id"), 16).expect("hex id");
            self.pay(write["occurred_unix_ms"].as_i64().expect("time"), id, &entries, write["note"].as_str().expect("note"));
        } else {
            let bytes = build_owner_record(&self.actor, &self.store, &DummyKeys, times(now_ms), write).expect("an owner record");
            self.keep(bytes);
        }
    }
}

struct World {
    owner: Device,
    driver: Device,
}

impl World {
    fn new() -> Self {
        Self { owner: Device::new(DeviceRole::Owner, OWNER), driver: Device::new(DeviceRole::Driver, DRIVER) }
    }

    fn replica(&self, now_ms: i64) -> Replica {
        let mut records = self.owner.records();
        records.extend(self.driver.records());
        Replica::from_records(OWNER, HOUSEHOLD, &records, Timestamp::from_unix_millis(now_ms)).expect("the replica builds")
    }

    /// Runs a command against a fresh replica; applies its writes when it is accepted and returns them, else returns the refusal
    /// (and checks that a refused command wrote nothing).
    fn cmd(&self, name: &str, args: Value, now_ms: i64) -> Result<Vec<Value>, String> {
        let replica = self.replica(now_ms);
        let mut ctx = CommandCtx { now_ms, writes: Vec::new() };
        let out = handle(name, &args, &replica, &mut ctx).expect("a money command");
        if !out.ok {
            assert!(ctx.writes.is_empty(), "a refused command writes nothing");
            return Err(out.error.expect("a refusal names its reason"));
        }
        for write in &ctx.writes {
            self.owner.apply(write, now_ms);
        }
        Ok(ctx.writes)
    }

    fn view(&self, name: &str, params: Value, now_ms: i64) -> Value {
        query(name, &params, &self.replica(now_ms)).expect("a known view")
    }

    /// Rs 55,000 earned on 1 Dec and a Rs 800 deduction confirmed on 10 Dec.
    fn december_pay(&self) {
        self.owner.pay(noon("2026-12-01"), 0x101, &[(WAGES_EXPENSE, DEBIT, 5_500_000), (WAGES_PAYABLE, CREDIT, 5_500_000)], "wages");
        self.owner.pay(noon("2026-12-10"), 0x102, &[(WAGES_PAYABLE, DEBIT, 80_000), (DEDUCTIONS_RECOVERED, CREDIT, 80_000)], "late start");
    }
}

fn first_payment_id(world: &World, now_ms: i64) -> String {
    world.view("payments", json!({}), now_ms)["done"][0]["id"].as_str().expect("a payment id").to_owned()
}

/// int_own_money2_001: the payrun and payment views fold the pay records; run_pay and release_pay write the pay-run records.
#[test]
fn int_own_money2_001() {
    let w = World::new();
    w.december_pay();
    let now = noon("2026-12-30");

    let v = w.view("payrun", json!({}), now);
    assert_eq!((v["period"].as_str(), v["step"].as_u64(), v["outcome"].as_str()), (Some("2026-12"), Some(1), Some("pending")));
    assert_eq!(v["lines"].as_array().expect("lines").len(), 2);
    assert_eq!(v["net"], 54_200);

    // run_pay writes a pay-run record fixing the net; the view follows; a second run is refused.
    let writes = w.cmd("run_pay", json!({ "period": "2026-12" }), now).expect("run_pay");
    assert_eq!((writes.len(), writes[0]["write"].as_str(), writes[0]["due_minor"].as_i64()), (1, Some("pay_run"), Some(5_420_000)));
    let v = w.view("payrun", json!({}), now);
    assert_eq!((v["step"].as_u64(), v["revision"].as_u64(), v["stale"].as_bool()), (Some(2), Some(1), Some(false)));
    assert_eq!(w.cmd("run_pay", json!({}), now), Err("already_run".to_owned()));

    // A deduction after the run makes it stale: it cannot be released, and running again makes revision 2.
    w.owner.pay(noon("2026-12-12"), 0x103, &[(WAGES_PAYABLE, DEBIT, 20_000), (DEDUCTIONS_RECOVERED, CREDIT, 20_000)], "late again");
    assert_eq!(w.view("payrun", json!({}), now)["stale"], true);
    assert_eq!(w.cmd("release_pay", json!({ "outcome": "paid" }), now), Err("stale_run".to_owned()));
    assert_eq!(w.cmd("release_pay", json!({ "outcome": "bogus" }), now), Err("unknown_outcome".to_owned()));
    w.cmd("run_pay", json!({}), now).expect("run again");
    let v = w.view("payrun", json!({}), now);
    assert_eq!((v["revision"].as_u64(), v["step"].as_u64(), v["net"].as_i64()), (Some(2), Some(2), Some(54_000)));

    // Held, then released as partly paid and paid: the outcomes follow the records.
    w.cmd("release_pay", json!({ "outcome": "held", "reason": "Waiting for the bank" }), now).expect("held");
    let v = w.view("payrun", json!({}), now);
    assert_eq!((v["outcome"].as_str(), v["holdReason"].as_str(), v["step"].as_u64()), (Some("held"), Some("Waiting for the bank"), Some(2)));
    assert_eq!(w.cmd("release_pay", json!({ "outcome": "partlyPaid", "amount": 54_000 }), now), Err("bad_amount".to_owned()));
    w.cmd("release_pay", json!({ "outcome": "paid" }), now).expect("paid");
    let v = w.view("payrun", json!({}), now);
    assert_eq!((v["outcome"].as_str(), v["step"].as_u64()), (Some("paid"), Some(3)));
    assert_eq!(w.cmd("release_pay", json!({ "outcome": "voided" }), now), Err("already_released".to_owned()));

    // The payout is a payment record; the pay run is then paid out and the payment view shows it.
    w.cmd("record_payment", json!({ "kind": "payRunPayout", "method": "bank", "amount": 54_000, "date": "2026-12-30" }), now).expect("payout");
    assert_eq!(w.view("payrun", json!({}), now)["step"], 4);
    let id = first_payment_id(&w, now);
    let p = w.view("payment", json!({ "id": id }), now);
    assert_eq!((p["kind"].as_str(), p["amount"].as_i64(), p["allocations"].as_array().map(Vec::len)), (Some("payRunPayout"), Some(54_000), Some(0)));
}

/// int_own_money2_002: record-payment with allocation lines writes the lines, and the payment view shows them (PAY-041).
#[test]
fn int_own_money2_002() {
    let w = World::new();
    w.december_pay();
    let now = noon("2026-12-30");
    w.cmd("run_pay", json!({}), now).expect("run_pay");

    // Nothing is matched by guessing: an unknown item, or more than the payment, is refused and nothing is written.
    let pay = |allocations: Value| json!({ "kind": "payRunPayout", "method": "bank", "amount": 50_000, "date": "2026-12-30", "allocations": allocations });
    assert_eq!(w.cmd("record_payment", pay(json!([{ "target": "run:2026-12:9", "amount": 100 }])), now), Err("unknown_allocation_target".to_owned()));
    assert_eq!(w.cmd("record_payment", pay(json!([{ "target": "loan:0f", "amount": 100 }])), now), Err("unknown_allocation_target".to_owned()));
    assert_eq!(w.cmd("record_payment", pay(json!([{ "target": "run:2026-12:1", "amount": 50_001 }])), now), Err("allocation_exceeds_payment".to_owned()));

    let writes = w.cmd("record_payment", pay(json!([{ "target": "run:2026-12:1", "amount": 40_000 }])), now).expect("record_payment");
    assert_eq!(writes.iter().map(|x| x["write"].as_str().expect("kind")).collect::<Vec<_>>(), ["pay_transaction", "payment_mark"]);
    assert_eq!(writes[1]["lines"], json!([{ "target": "run:2026-12:1", "minor": 4_000_000 }]));

    let id = first_payment_id(&w, now);
    let p = w.view("payment", json!({ "id": id }), now);
    assert_eq!(p["amount"], 50_000);
    assert_eq!(p["allocations"], json!([{ "target": "run:2026-12:1", "amount": 40_000 }]));
    // A payment without allocation lines closes no open item.
    w.cmd("record_payment", json!({ "kind": "advance", "method": "cash", "amount": 1_000, "date": "2026-12-30" }), now).expect("advance");
    let other = w.view("payments", json!({}), now)["done"][0]["id"].as_str().expect("id").to_owned();
    assert_eq!(w.view("payment", json!({ "id": other }), now)["allocations"], json!([]));
}

/// int_own_money2_003: post_without_ack, void_payment and change_loan_plan write their records, and the payment and loan views follow.
#[test]
fn int_own_money2_003() {
    let w = World::new();
    w.december_pay();
    let now = noon("2026-12-30");

    // A loan of Rs 60,000 granted in 10 instalments; a new plan version has one more.
    w.cmd("record_payment", json!({ "kind": "loan", "method": "bank", "amount": 60_000, "date": "2026-12-15", "instalments": 10 }), now).expect("loan");
    let loan_id = w.view("balances", json!({}), now)["loans"][0]["id"].as_str().expect("loan id").to_owned();
    let l = w.view("loan", json!({ "id": loan_id }), now);
    assert_eq!((l["plan"]["version"].as_u64(), l["plan"]["count"].as_u64(), l["plan"]["instalment"].as_i64()), (Some(1), Some(10), Some(6_000)));
    assert_eq!(l["instalments"].as_array().expect("instalments").len(), 10);
    assert_eq!(l["instalments"][0]["period"], "2027-01");
    assert_eq!(w.cmd("change_loan_plan", json!({ "loanId": loan_id, "direction": 0 }), now), Err("bad_direction".to_owned()));
    assert_eq!(w.cmd("change_loan_plan", json!({ "loanId": "ff", "direction": 1 }), now), Err("unknown_loan".to_owned()));
    let writes = w.cmd("change_loan_plan", json!({ "loanId": loan_id, "direction": 1, "reason": "Eid expenses" }), now).expect("plan");
    assert_eq!((writes[0]["write"].as_str(), writes[0]["mark"].as_str(), writes[0]["count"].as_i64()), (Some("payment_mark"), Some("loan_plan"), Some(11)));
    let l = w.view("loan", json!({ "id": loan_id }), now);
    assert_eq!((l["plan"]["version"].as_u64(), l["plan"]["count"].as_u64()), (Some(2), Some(11)));
    assert_eq!(l["history"].as_array().expect("history").len(), 2);
    assert_eq!(l["history"][1]["reason"]["en"], "Eid expenses");

    // A payment posted without the driver's acknowledgement is marked once; a voided one shows as voided, once.
    w.cmd("record_payment", json!({ "kind": "payRunPayout", "method": "bank", "amount": 1_000, "date": "2026-12-30" }), now).expect("payout");
    let id = w.view("payments", json!({}), now)["done"].as_array().expect("done").iter().find(|p| p["kind"] == "payRunPayout").expect("payout row")["id"]
        .as_str()
        .expect("id")
        .to_owned();
    assert_eq!(w.view("payment", json!({ "id": id }), now)["ownerPosted"], false);
    w.cmd("post_without_ack", json!({ "paymentId": id }), now).expect("post_without_ack");
    assert_eq!(w.view("payment", json!({ "id": id }), now)["ownerPosted"], true);
    assert_eq!(w.cmd("post_without_ack", json!({ "paymentId": id }), now), Err("already_posted".to_owned()));
    assert_eq!(w.cmd("post_without_ack", json!({ "paymentId": "ab" }), now), Err("unknown_payment".to_owned()));
    let owed_before = w.view("money", json!({}), now)["owed"].as_i64().expect("owed");
    let writes = w.cmd("void_payment", json!({ "paymentId": id }), now).expect("void_payment");
    assert_eq!(writes[0]["reverses"], id.as_str());
    assert_eq!(w.view("payment", json!({ "id": id }), now)["answer"], "voided");
    assert_eq!(w.view("money", json!({}), now)["owed"].as_i64().expect("owed"), owed_before + 1_000);
    assert_eq!(w.cmd("void_payment", json!({ "paymentId": id }), now), Err("already_voided".to_owned()));
}

fn budget(w: &World) {
    let b = BudgetPublished {
        id: eid(0xb1),
        period_start: Timestamp::from_unix_millis(noon("2026-12-01")),
        period_end: Timestamp::from_unix_millis(noon("2027-01-01")),
        budget: Money::from_minor(1_000_000),
        cap: Money::from_minor(400_000),
        rules: vec![(1, 1, 24, Money::from_minor(300_000))],
        published_at: Timestamp::from_unix_millis(noon("2026-11-28")),
    };
    w.owner.put(noon("2026-11-28"), &b);
}

/// The owner's records the driver is sent: (tag, decoded notice) for every notice-block record.
fn owner_notices(w: &World) -> Vec<DriverNotice> {
    w.owner
        .records()
        .iter()
        .map(|b| Envelope::decode(b).expect("decode"))
        .filter(|e| TagOwner::owner_of(e.tag.get()) == Some(TagOwner::Notify))
        .map(|e| e.payload_as::<DriverNotice>().expect("a notice"))
        .collect()
}

/// int_own_money2_004: propose_goal, approve_reward, send_statement and send_thanks each write their record addressed to the driver.
#[test]
fn int_own_money2_004() {
    let w = World::new();
    w.december_pay();
    let now = noon("2026-12-30");
    assert_eq!(w.cmd("send_thanks", json!({ "amount": 1_000, "reason": "Careful in the rain" }), now), Err("no_budget".to_owned()));
    budget(&w);

    let r = w.view("rewards", json!({}), now);
    assert_eq!((r["budget"].as_i64(), r["cap"].as_i64(), r["locked"].as_bool(), r["rules"].as_array().map(Vec::len)), (Some(10_000), Some(4_000), Some(true), Some(1)));

    // A goal: reachable in 3 to 5 weeks at the recent rate (when given), proposed once, accepted by the driver.
    assert_eq!(w.cmd("propose_goal", json!({ "metric": "cleanDays", "target": 24, "recentPerWeek": 100 }), now), Err("target_unreachable".to_owned()));
    assert_eq!(w.cmd("propose_goal", json!({ "metric": "x", "target": 24 }), now), Err("bad_metric".to_owned()));
    let writes = w.cmd("propose_goal", json!({ "metric": "cleanDays", "target": 24, "recentPerWeek": 6 }), now).expect("propose_goal");
    assert_eq!((writes[0]["write"].as_str(), writes[0]["target"].as_u64()), (Some("goal_proposed"), Some(24)));
    assert_eq!(w.cmd("propose_goal", json!({ "metric": "cleanDays", "target": 24 }), now), Err("goal_exists".to_owned()));
    let goals = w.view("rewards", json!({}), now)["goals"].clone();
    assert_eq!((goals[0]["state"].as_str(), goals[0]["target"].as_u64()), (Some("proposed"), Some(24)));
    let goal = w.replica(now).money2.goals[0].goal;
    w.driver.put(noon("2026-12-31"), &GoalAccepted { goal, at: Timestamp::from_unix_millis(noon("2026-12-31")) });
    assert_eq!(w.view("rewards", json!({}), now)["goals"][0]["state"], "accepted");
    let proposed: Vec<GoalProposed> = w.owner.records().iter().filter_map(|b| Envelope::decode(b).expect("decode").payload_as::<GoalProposed>().ok()).collect();
    assert_eq!((proposed.len(), proposed[0].metric), (1, 1));

    // A reward approved by the owner pays out of the budget once; over the cap or the budget it is refused.
    assert_eq!(w.cmd("approve_reward", json!({ "id": "rw-1", "amount": 5_000, "title": "Goal" }), now), Err("over_cap".to_owned()));
    w.cmd("approve_reward", json!({ "id": "rw-1", "amount": 3_000, "title": "Clean on-time days" }), now).expect("approve_reward");
    assert_eq!(w.cmd("approve_reward", json!({ "id": "rw-1", "amount": 3_000 }), now), Err("already_approved".to_owned()));
    let lines = w.view("payrun", json!({}), now)["lines"].as_array().expect("lines").clone();
    assert!(lines.iter().any(|l| l["label"]["en"] == "Reward earned" && l["amount"] == 3_000));

    // A thank-you: an amount and a reason, from the same budget (3,000 of 10,000 is spent).
    assert_eq!(w.cmd("send_thanks", json!({ "amount": 1_000 }), now), Err("bad_reason".to_owned()));
    w.cmd("send_thanks", json!({ "amount": 1_000, "reason": "Careful in the rain" }), now).expect("send_thanks");

    // The statement: sent once, then answered by the driver.
    assert_eq!(w.view("money", json!({}), now)["statement"], "notSent");
    w.cmd("send_statement", json!({ "period": "2026-12" }), now).expect("send_statement");
    assert_eq!(w.cmd("send_statement", json!({}), now), Err("already_sent".to_owned()));
    assert_eq!(w.view("money", json!({}), now)["statement"], "sent");
    let answer = StatementAnswer {
        period_start: Timestamp::from_unix_millis(noon("2026-12-01")),
        period_end: Timestamp::from_unix_millis(noon("2026-12-30")),
        statement: [0; 32],
        confirmed: true,
        at: Timestamp::from_unix_millis(now + 60_000),
    };
    w.driver.put(now + 60_000, &answer);
    assert_eq!(w.view("money", json!({}), now + 120_000)["statement"], "confirmed");

    // Each notice is a record of the notice block, written by the owner's device, with its figures.
    let notices = owner_notices(&w);
    let kinds: Vec<NoticeKind> = notices.iter().map(|n| n.kind).collect();
    assert_eq!(kinds, [NoticeKind::RewardApproved, NoticeKind::Thanks, NoticeKind::Statement]);
    assert_eq!((notices[0].amount_minor, notices[0].text.as_str()), (300_000, "Clean on-time days"));
    assert_eq!((notices[1].amount_minor, notices[1].text.as_str()), (100_000, "Careful in the rain"));
    assert_eq!((notices[2].period.as_str(), notices[2].amount_minor), ("2026-12", 5_500_000 - 80_000 + 300_000 + 100_000));
}

/// int_own_money2_005: an expense_claim record of the K-D4 shape appears in the payments and decision views until a payment's
/// allocation line settles it.
#[test]
fn int_own_money2_005() {
    let w = World::new();
    w.december_pay();
    let now = noon("2026-12-30");
    assert_eq!(w.view("payments", json!({}), now)["waiting"], json!([]));

    w.driver.put(noon("2026-12-20"), &ExpenseClaim { amount_pkr: 1_200, note: "Parking at the airport".to_owned(), receipt_media_id: Some("m-7".to_owned()) });
    w.driver.put(noon("2026-12-21"), &ExpenseClaim { amount_pkr: 300, note: "Car wash".to_owned(), receipt_media_id: None });

    let waiting = w.view("payments", json!({}), now)["waiting"].clone();
    assert_eq!(waiting.as_array().expect("waiting").len(), 2);
    let first = waiting.as_array().expect("waiting").iter().find(|c| c["note"] == "Parking at the airport").expect("the claim").clone();
    assert_eq!((first["kind"].as_str(), first["amount"].as_i64(), first["receipt"].as_str(), first["answer"].as_str()), (Some("expenseReimbursement"), Some(1_200), Some("m-7"), Some("pending")));
    let second = waiting.as_array().expect("waiting").iter().find(|c| c["note"] == "Car wash").expect("the claim");
    assert_eq!((second["amount"].as_i64(), second["receipt"].is_null()), (Some(300), true));
    assert_eq!(w.view("money", json!({}), now)["waiting"].as_array().map(Vec::len), Some(2));

    // The decision view's items for the claims (home2's decision view adds them).
    let items = expense_decision_items(&w.replica(now));
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|i| i["type"] == "expense"));

    // The claim's page works as a payment, and paying it with an allocation line settles it.
    let id = first["id"].as_str().expect("claim id").to_owned();
    assert_eq!(w.view("payment", json!({ "id": id }), now)["note"], "Parking at the airport");
    let pay = json!({ "kind": "expenseReimbursement", "method": "cash", "amount": 1_200, "date": "2026-12-30", "allocations": [{ "target": format!("expense:{id}"), "amount": 1_200 }] });
    w.cmd("record_payment", pay, now).expect("reimburse");
    let waiting = w.view("payments", json!({}), now)["waiting"].clone();
    assert_eq!(waiting.as_array().expect("waiting").len(), 1);
    assert_eq!(waiting[0]["note"], "Car wash");
    assert_eq!(expense_decision_items(&w.replica(now)).len(), 1);
}
