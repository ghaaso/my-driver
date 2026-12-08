//! Owner unit: md-x-int-views-money. Tests int_views_money_001 to 005 are written here by that unit.
//! They build `Replica` fields directly (not through `replica.rs`): the pay book is md-core's own `PayReplica`, read from a log that
//! `build_post_transaction` wrote (the signature is a placeholder: `PayReplica::from_store` reads, it does not verify).

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use jiff::civil::Date;
use jiff::tz;
use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_core::store::HouseholdStore;
use md_core::x_pay::{PayReplica, build_post_transaction, plain_transaction};
use md_core::x_records::{Actor, DeviceRole};
use md_owner::views::money::DRIVER;
use md_owner::{CommandCtx, Replica, handle, query};
use md_records::envelope::{AuthorId, Envelope, KeyId, TimeFields};
use md_records::ports::{Appended, Store, StoreError};
use md_types::ids::{DeviceId, EventId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use serde_json::{Value, json};

const OWNER: DeviceId = DeviceId::from_u128(0xd1);

// Wire codes of the accounts (md-core `x_pay::account_from`) and the sides.
const WAGES_EXPENSE: u8 = 0;
const DEDUCTIONS_RECOVERED: u8 = 3;
const PAID_OUTSIDE: u8 = 5;
const WAGES_PAYABLE: u8 = 7;
const ADVANCES: u8 = 8;
const LOANS: u8 = 9;
const DEBIT: u8 = 0;
const CREDIT: u8 = 1;

#[derive(Default)]
struct MemStore(Mutex<BTreeMap<RecordId, Vec<u8>>>);

impl Store for MemStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut map = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        map.insert(id, bytes.to_vec());
        Ok(Appended::New)
    }

    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).get(&id).cloned())
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

struct PlaceholderKeys;

impl SecureKeyStore for PlaceholderKeys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(Vec::new())
    }

    fn sign(&self, _message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(vec![0; 64])
    }
}

/// A pay book being written: the owner device's log and the transactions posted into it.
struct Book {
    store: HouseholdStore<MemStore>,
    actor: Actor,
}

impl Book {
    fn new() -> Self {
        let household = HouseholdId::from_u128(0xa);
        let actor = Actor { role: DeviceRole::Owner, device: OWNER, household, author: AuthorId(1), key: KeyId(1), rule_version: 1 };
        Self { store: HouseholdStore::new(MemStore::default(), household), actor }
    }

    /// Posts one transaction (entries: account code, side, minor units) on the event time `at_ms`.
    fn post(&self, id: u128, at_ms: i64, entries: &[(u8, u8, i64)]) {
        let at = Timestamp::from_unix_millis(at_ms);
        let tx = plain_transaction(&self.actor, DRIVER, EventId::from_u128(id), at, entries, "test").expect("transaction");
        let times = TimeFields { elapsed_realtime_ms: 1, boot_id: 1, wall: at, gnss: None, last_anchor: None };
        let bytes = build_post_transaction(&self.actor, &self.store, &PlaceholderKeys, times, DRIVER, &tx).expect("posted");
        let env = Envelope::decode(&bytes).expect("envelope");
        self.store.store().append(env.id, &bytes).expect("appended");
    }

    /// Applies a write a command put into `CommandCtx::writes`, as the host would.
    fn apply(&self, write: &Value) {
        assert_eq!(write["write"], "pay_transaction");
        let id = u128::from_str_radix(write["id"].as_str().expect("id"), 16).expect("hex id");
        let entries: Vec<(u8, u8, i64)> = write["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .map(|e| (e["account"].as_u64().expect("account") as u8, e["side"].as_u64().expect("side") as u8, e["minor"].as_i64().expect("minor")))
            .collect();
        self.post(id, write["occurred_unix_ms"].as_i64().expect("time"), &entries);
    }

    fn replica(&self) -> Replica {
        Replica { pay: Some(PayReplica::from_store(&self.store, OWNER).expect("chain")), ..Replica::default() }
    }
}

/// Noon (Lahore) of an ISO date, in unix milliseconds.
fn noon(date: &str) -> i64 {
    let day: Date = date.parse().expect("date");
    tz::offset(5).to_timestamp(day.at(12, 0, 0, 0)).expect("timestamp").as_millisecond()
}

fn view(name: &str, params: Value, replica: &Replica) -> Value {
    query(name, &params, replica).unwrap_or(Value::Null)
}

fn hex(id: u128) -> String {
    format!("{id:032x}")
}

/// A household with wages of Rs 90,000 earned on 1 Dec and a Rs 300 deduction confirmed on 3 Dec.
fn wages_and_deduction() -> Book {
    let book = Book::new();
    book.post(0x101, noon("2026-12-01"), &[(WAGES_EXPENSE, DEBIT, 9_000_000), (WAGES_PAYABLE, CREDIT, 9_000_000)]);
    book.post(0x102, noon("2026-12-03"), &[(WAGES_PAYABLE, DEBIT, 30_000), (DEDUCTIONS_RECOVERED, CREDIT, 30_000)]);
    book
}

fn ledger_sum(rows: &Value) -> i64 {
    rows["rows"].as_array().expect("rows").iter().filter(|r| r["voided"] == false).map(|r| r["amount"].as_i64().expect("whole PKR")).sum()
}

fn balanced(write: &Value) -> bool {
    let side = |s: u64| -> i64 { write["entries"].as_array().expect("entries").iter().filter(|e| e["side"] == s).map(|e| e["minor"].as_i64().expect("minor")).sum() };
    side(0) == side(1) && side(0) > 0
}

/// int_views_money_001: the money view of a Replica pay book has the stand-in shape, and the balance it shows equals the ledger sum.
#[test]
fn int_views_money_001_money_view_has_the_stand_in_shape_and_balance_equals_ledger_sum() {
    let replica = wages_and_deduction().replica();
    let money = view("money", json!({}), &replica);
    for key in ["period", "payday", "waiting", "balances", "statement"] {
        assert!(money.get(key).is_some(), "key {key} in {money}");
    }
    assert_eq!(money["period"], json!({ "from": "2026-12-01", "to": "2026-12-31", "paySoFar": 90000 }));
    assert_eq!(money["payday"], Value::Null);
    assert_eq!(money["waiting"], json!([]));
    assert_eq!(money["balances"], json!({ "advances": 0, "loans": 0, "float": null }));
    assert_eq!(money["statement"], "notSent");
    assert_eq!(money["owed"], json!(89_700));
    assert_eq!(money["owed"].as_i64(), Some(ledger_sum(&view("ledger", json!({}), &replica))));
    // No pay book at all: the neutral shape, never zeros that look like facts about a book.
    let none = view("money", json!({}), &Replica::default());
    assert_eq!(none["period"], json!({ "from": null, "to": null, "paySoFar": null }));
    assert_eq!(none["owed"], json!(0));
}

/// int_views_money_002: the ledger view lists a deduction row for a posted deduction transaction (V5).
#[test]
fn int_views_money_002_ledger_lists_a_deduction_row_for_a_posted_deduction() {
    let replica = wages_and_deduction().replica();
    let ledger = view("ledger", json!({}), &replica);
    let rows = ledger["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 2);
    let deduction = &rows[0];
    assert_eq!(deduction["id"], hex(0x102));
    assert_eq!(deduction["kind"], "deduction");
    assert_eq!(deduction["amount"], json!(-300));
    assert_eq!(deduction["date"], "2026-12-03");
    assert_eq!(deduction["voided"], false);
    assert_eq!(deduction["label"]["en"], "Deduction");
    assert_eq!(rows[1]["kind"], "other");
    assert_eq!(rows[1]["amount"], json!(90_000));
    assert_eq!(view("ledger", json!({ "period": "2026-11" }), &replica), json!({ "rows": [] }));
}

/// int_views_money_003: the balances and payments views list each party's balance and each payment from the pay book.
#[test]
fn int_views_money_003_balances_and_payments_list_the_pay_book() {
    let book = wages_and_deduction();
    book.post(0x103, noon("2026-12-04"), &[(ADVANCES, DEBIT, 1_000_000), (PAID_OUTSIDE, CREDIT, 1_000_000)]);
    book.post(0x104, noon("2026-12-05"), &[(LOANS, DEBIT, 5_000_000), (PAID_OUTSIDE, CREDIT, 5_000_000)]);
    book.post(0x105, noon("2026-12-06"), &[(PAID_OUTSIDE, DEBIT, 1_000_000), (LOANS, CREDIT, 1_000_000)]);
    book.post(0x106, noon("2026-12-07"), &[(WAGES_PAYABLE, DEBIT, 2_000_000), (PAID_OUTSIDE, CREDIT, 2_000_000)]);
    let replica = book.replica();

    let balances = view("balances", json!({}), &replica);
    assert_eq!(balances["advances"], json!([{ "id": hex(0x103), "amount": 10_000, "state": "disbursed" }]));
    assert_eq!(balances["loans"], json!([{ "id": hex(0x104), "amount": 50_000, "outstanding": 40_000 }]));
    assert_eq!(balances["float"], json!({ "balance": null, "oldestUnexplainedDays": null }));

    let payments = view("payments", json!({}), &replica);
    assert_eq!(payments["waiting"], json!([]));
    let done = payments["done"].as_array().expect("done");
    let kinds: Vec<&str> = done.iter().map(|p| p["kind"].as_str().expect("kind")).collect();
    assert_eq!(kinds, ["payRunPayout", "driverRepayment", "loan", "advance"], "newest first");
    assert_eq!(done[0]["amount"], json!(20_000));
    assert_eq!(done[0]["date"], "2026-12-07");
    assert_eq!(done[0]["answer"], "postedNoAck");
    for key in ["id", "kind", "kindLabel", "method", "amount", "date", "ref", "steps", "answer", "answerLabel", "receipt", "acts"] {
        assert!(done[0].get(key).is_some(), "payment key {key}");
    }
    let form = view("record-payment", json!({}), &replica);
    assert_eq!(form["kinds"].as_array().map(Vec::len), Some(9));
    assert_eq!(form["methods"], json!(["bank", "raast", "wallet", "cash"]));
    assert_eq!(form["proposal"], Value::Null);
}

/// int_views_money_004: record_payment writes a balanced pay transaction, and the payments view then lists it.
#[test]
fn int_views_money_004_record_payment_writes_a_balanced_transaction_listed_by_payments() {
    let book = wages_and_deduction();
    let replica = book.replica();
    let mut ctx = CommandCtx { now_ms: noon("2026-12-08"), writes: Vec::new() };
    let page = json!({ "type": "record_payment", "command": "record_payment", "kind": "payRunPayout", "method": "bank", "amount": 5000,
        "date": "2026-12-05", "ref": null, "receipt": true, "mismatch": false, "period": null });
    let result = handle("record_payment", &page, &replica, &mut ctx).expect("handled");
    assert!(result.ok, "{result:?}");
    assert!(result.effects.iter().any(|e| e == "payments") && result.effects.iter().any(|e| e == "money"));
    assert_eq!(ctx.writes.len(), 1);
    let write = ctx.writes[0].clone();
    assert!(balanced(&write), "{write}");
    assert_eq!(write["occurred_unix_ms"], noon("2026-12-05") - 12 * 3_600_000, "a date alone means the start of that day");
    assert_eq!(result.id.as_deref(), write["id"].as_str());

    book.apply(&write);
    let after = book.replica();
    let done = view("payments", json!({}), &after)["done"].clone();
    assert_eq!(done[0]["kind"], "payRunPayout");
    assert_eq!(done[0]["amount"], json!(5000));
    assert_eq!(done[0]["date"], "2026-12-05");
    assert_eq!(view("money", json!({}), &after)["owed"], json!(84_700));

    // Refusals: more than is owed, an unknown kind, a bad amount; nothing is written for any of them.
    let mut quiet = CommandCtx { now_ms: noon("2026-12-08"), writes: Vec::new() };
    for (args, error) in [
        (json!({ "kind": "payRunPayout", "amount": 99_999 }), "insufficient_balance"),
        (json!({ "kind": "bonus", "amount": 10 }), "unknown_kind"),
        (json!({ "kind": "advance", "amount": -5 }), "bad_amount"),
        (json!({ "kind": "advance", "amount": 10, "method": "cheque" }), "unknown_method"),
    ] {
        let refused = handle("record_payment", &args, &after, &mut quiet).expect("handled");
        assert_eq!((refused.ok, refused.error.as_deref()), (false, Some(error)));
    }
    assert!(quiet.writes.is_empty());
}

/// int_views_money_005: withdraw_deduction reverses a deduction with a balanced transaction, and it reads the command with the page's
/// field names (`entryId` as `money.js` sends it, `paymentId` as the pages send a payment's id).
#[test]
fn int_views_money_005_withdraw_deduction_reverses_with_a_balanced_transaction() {
    let book = wages_and_deduction();
    let replica = book.replica();
    let mut ctx = CommandCtx { now_ms: noon("2026-12-08"), writes: Vec::new() };
    let page = json!({ "type": "withdraw_deduction", "command": "withdraw_deduction", "entryId": hex(0x102) });
    let result = handle("withdraw_deduction", &page, &replica, &mut ctx).expect("handled");
    assert!(result.ok, "{result:?}");
    assert!(result.effects.iter().any(|e| e == "ledger"));
    assert_eq!(ctx.writes.len(), 1);
    let write = ctx.writes[0].clone();
    assert!(balanced(&write), "{write}");
    assert_eq!(write["reverses"], hex(0x102));
    assert_eq!(write["occurred_unix_ms"], noon("2026-12-03"), "a reversal keeps the event date");

    // The same field read under the name `paymentId` gives the same write.
    let mut other = CommandCtx { now_ms: noon("2026-12-08"), writes: Vec::new() };
    handle("withdraw_deduction", &json!({ "paymentId": hex(0x102) }), &replica, &mut other).expect("handled");
    assert_eq!(other.writes, ctx.writes);

    book.apply(&write);
    let after = book.replica();
    let ledger = view("ledger", json!({}), &after);
    let rows = ledger["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 2, "the reversal is not a row of its own");
    assert_eq!(rows[0]["id"], hex(0x102));
    assert_eq!(rows[0]["voided"], true);
    assert!(rows[0]["reason"]["en"].is_string());
    assert_eq!(view("money", json!({}), &after)["owed"], json!(90_000));
    assert_eq!(ledger_sum(&ledger), 90_000);

    // A second withdrawal, an unknown entry and an entry that is no deduction are refused; nothing is written.
    let mut quiet = CommandCtx { now_ms: noon("2026-12-09"), writes: Vec::new() };
    for (id, error) in [(hex(0x102), "already_withdrawn"), (hex(0x999), "unknown_entry"), (hex(0x101), "not_a_deduction")] {
        let refused = handle("withdraw_deduction", &json!({ "entryId": id }), &after, &mut quiet).expect("handled");
        assert_eq!((refused.ok, refused.error.as_deref()), (false, Some(error)));
    }
    assert!(quiet.writes.is_empty());
    assert!(md_owner::commands::money::handle("run_pay", &json!({}), &after, &mut quiet).is_none(), "other commands are not this area's");
    assert_eq!(handle("run_pay", &json!({}), &after, &mut quiet).and_then(|r| r.error), Some("not_built".to_owned()));
}
