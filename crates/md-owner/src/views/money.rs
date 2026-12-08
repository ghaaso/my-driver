//! Owner unit: md-x-int-views-money
//! The money views (K1): money, ledger, balances, payments and record-payment, in the shape of `MD_STANDIN.views`
//! (`prototype/owner-ui/data/stand-in.js:20-98`), read from the Replica's pay book (`PayReplica`, `balances`, `daily_figure`).
//!
//! What the wire keeps of a posted transaction is its id, its event date and its entries (`PayBookTransaction`): no reason code, note,
//! kind, method or reference. So the kind of a payment and the label of a ledger row are read from the accounts the entries touch
//! (`classify`), a reversal is the transaction whose entries mirror an earlier one on the same date (PAY-003), and the fields the
//! book does not hold (method, reference, receipt, the driver's answer) are `null` or the neutral value the pages already render.
//! One household has one driver, so every per-driver account is read for the same `DRIVER` reference.

use std::collections::BTreeMap;

use jiff::civil::Date;
use jiff::tz;
use md_core::x_pay::{PayReplica, account_from, balances, daily_figure};
use md_ledger::book::{Account, DriverRef};
use md_ledger::x_record_kinds_2::PayBookTransaction;
use md_types::ids::EventId;
use md_types::time::Timestamp;
use serde_json::{Value, json};

use crate::replica::Replica;

/// The one driver of the household: the per-driver accounts of the pay book are read for this reference.
pub const DRIVER: DriverRef = DriverRef::from_u128(0);

/// The nine payment kinds the pages offer, in the order of the stand-in (`KINDS9`).
pub const KINDS: [&str; 9] =
    ["payRunPayout", "partialPayout", "advance", "loan", "reward", "expenseReimbursement", "floatFunding", "driverRepayment", "floatReturned"];

/// Lahore time, UTC+05:00: the pages show dates in it (stand-in conventions).
const LOCAL_HOURS: i8 = 5;

/// The answer of a money view for `view`, else `None`.
pub fn query(view: &str, params: &Value, replica: &Replica) -> Option<Value> {
    match view {
        "money" => Some(money(replica)),
        "ledger" => Some(ledger(params, replica)),
        "balances" => Some(balances_view(replica)),
        "payments" => Some(payments(replica)),
        "record-payment" => Some(record_payment()),
        _ => None,
    }
}

// ---- reading the pay book ----------------------------------------------------------------------------------------------

/// What a transaction is, read from the two accounts it moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Earning,
    RewardEarned,
    Deduction,
    DeductionReturned,
    Hold,
    Release,
    /// A payment of this kind (one of `KINDS`).
    Payment(&'static str),
    Other,
}

/// One posted transaction, read.
#[derive(Clone, Debug)]
pub struct Row {
    pub id: EventId,
    pub at: Timestamp,
    pub class: Class,
    /// The amount moved, in minor units (the sum of the debits).
    pub minor: i64,
    /// The change to what the employer owes the driver (wages payable less advances not repaid), in minor units.
    pub effect: i64,
    /// The entries as stored: (account code, side 0 debit / 1 credit, minor units).
    pub entries: Vec<(u8, u8, i64)>,
    /// The id of the transaction that reversed this one.
    pub reversed_by: Option<EventId>,
    /// True when this transaction is the mirror of an earlier one.
    pub is_reversal: bool,
}

impl Row {
    /// Neither a reversal nor reversed.
    fn is_live(&self) -> bool {
        !self.is_reversal && self.reversed_by.is_none()
    }
}

/// What a transaction with one debit and one credit account is.
pub fn classify(debit: Account, credit: Account) -> Class {
    use Account::{
        AdvancesReceivable, DeductionsRecovered, ExpenseFloat, LoansReceivable, PaidOutside, ReimbursedExpense, RewardsExpense,
        UnallocatedCredit, WagesExpense, WagesPayable,
    };
    match (debit, credit) {
        (WagesExpense, WagesPayable(_)) => Class::Earning,
        (RewardsExpense, WagesPayable(_)) => Class::RewardEarned,
        (WagesPayable(_), DeductionsRecovered) => Class::Deduction,
        (DeductionsRecovered, WagesPayable(_)) => Class::DeductionReturned,
        (WagesPayable(_), UnallocatedCredit(_)) => Class::Hold,
        (UnallocatedCredit(_), WagesPayable(_)) => Class::Release,
        (WagesPayable(_) | UnallocatedCredit(_), PaidOutside) => Class::Payment("payRunPayout"),
        (AdvancesReceivable(_), PaidOutside) => Class::Payment("advance"),
        (LoansReceivable(_), PaidOutside) => Class::Payment("loan"),
        (RewardsExpense, PaidOutside) => Class::Payment("reward"),
        (ReimbursedExpense, PaidOutside) => Class::Payment("expenseReimbursement"),
        (ExpenseFloat(_), PaidOutside) => Class::Payment("floatFunding"),
        (PaidOutside, AdvancesReceivable(_) | LoansReceivable(_) | UnallocatedCredit(_)) => Class::Payment("driverRepayment"),
        (PaidOutside, ExpenseFloat(_)) => Class::Payment("floatReturned"),
        _ => Class::Other,
    }
}

fn read_row(rec: &PayBookTransaction) -> Option<Row> {
    let mut entries = Vec::with_capacity(rec.entries.len());
    let (mut debit, mut credit, mut debited, mut effect) = (None, None, 0i64, 0i64);
    for (code, side, money) in &rec.entries {
        let account = account_from(*code, DRIVER).ok()?;
        let minor = money.minor();
        entries.push((*code, *side, minor));
        let credited = *side == 1;
        if credited {
            credit = Some(account);
        } else {
            debit = Some(account);
            debited = debited.checked_add(minor)?;
        }
        let sign = if credited { minor } else { minor.checked_neg()? };
        match account {
            Account::WagesPayable(_) => effect = effect.checked_add(sign)?,
            Account::AdvancesReceivable(_) => effect = effect.checked_sub(sign)?,
            _ => {}
        }
    }
    let class = match (rec.entries.len(), debit, credit) {
        (2, Some(d), Some(c)) => classify(d, c),
        _ => Class::Other,
    };
    Some(Row { id: rec.id, at: rec.at, class, minor: debited, effect, entries, reversed_by: None, is_reversal: false })
}

/// True when `later` mirrors `earlier`: the same accounts and amounts on the opposite sides.
pub fn mirrors(earlier: &[(u8, u8, i64)], later: &[(u8, u8, i64)]) -> bool {
    earlier.len() == later.len() && earlier.iter().zip(later).all(|(a, b)| a.0 == b.0 && a.1 != b.1 && a.2 == b.2)
}

/// Every transaction of the chain in sequence order, with reversals paired (a reversal keeps its original's event date, PAY-003).
/// `None` when an entry names an account that does not exist.
pub fn rows(pay: &PayReplica) -> Option<Vec<Row>> {
    let mut out: Vec<Row> = pay.transactions().iter().map(read_row).collect::<Option<_>>()?;
    let mut open: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for j in 0..out.len() {
        let at = out[j].at.unix_millis();
        let candidates = open.entry(at).or_default();
        if let Some(pos) = candidates.iter().rposition(|&i| mirrors(&out[i].entries, &out[j].entries)) {
            let i = candidates.remove(pos);
            let reversal = out[j].id;
            out[i].reversed_by = Some(reversal);
            out[j].is_reversal = true;
        } else {
            candidates.push(j);
        }
    }
    Some(out)
}

/// The rows of the replica's pay book (an absent book is an empty one), or `None` if the chain cannot be read.
pub fn rows_of(replica: &Replica) -> Option<Vec<Row>> {
    replica.pay.as_ref().map_or_else(|| Some(Vec::new()), rows)
}

/// The balance of every account code, in minor units (an absent book gives all zeros; `None` if the book refuses its own chain).
pub fn account_balances(replica: &Replica) -> Option<BTreeMap<u8, i64>> {
    let Some(pay) = &replica.pay else { return Some((0..=11).map(|c| (c, 0)).collect()) };
    let book = pay.book(DRIVER).ok()?;
    let map = balances(&book, DRIVER).ok()?;
    Some(map.into_iter().map(|(code, money)| (code, money.minor())).collect())
}

// ---- values of the answers -----------------------------------------------------------------------------------------------

fn t(en: &str, ur: &str) -> Value {
    json!({ "en": en, "ur": ur })
}

/// PKR for the pages (`Money = integer PKR`): minor units over 100, a whole number when it is one.
fn pkr(minor: i64) -> Value {
    if minor % 100 == 0 { json!(minor / 100) } else { json!(minor as f64 / 100.0) }
}

/// The unix milliseconds of the start of `day` in Lahore time.
pub fn start_of(day: Date) -> Option<i64> {
    tz::offset(LOCAL_HOURS).to_timestamp(day.at(0, 0, 0, 0)).ok().map(|t| t.as_millisecond())
}

/// The Lahore calendar day of a time.
fn day_of(unix_ms: i64) -> Option<Date> {
    let ts = jiff::Timestamp::from_millisecond(unix_ms).ok()?;
    Some(tz::offset(LOCAL_HOURS).to_datetime(ts).date())
}

/// The ISO date (Lahore) of a time.
pub fn date_of(at: Timestamp) -> Option<String> {
    day_of(at.unix_millis()).map(|d| d.to_string())
}

/// The id as the pages carry it: 32 lower-case hex digits.
pub fn id_hex(id: EventId) -> String {
    format!("{:032x}", id.as_u128())
}

/// The kind label (stand-in `KIND_LABELS`).
fn kind_label(kind: &str) -> Value {
    match kind {
        "payRunPayout" => t("Pay-run payout", "تنخواہ کی ادائیگی"),
        "partialPayout" => t("Partial payout", "جزوی ادائیگی"),
        "advance" => t("Advance", "پیشگی"),
        "loan" => t("Loan", "قرض"),
        "reward" => t("Reward", "انعام"),
        "expenseReimbursement" => t("Expense reimbursement", "اخراجات کی واپسی"),
        "floatFunding" => t("Float funding", "فلوٹ کی رقم"),
        "driverRepayment" => t("Driver's repayment", "ڈرائیور کی واپسی"),
        "floatReturned" => t("Float returned", "فلوٹ واپس"),
        other => t(other, other),
    }
}

fn payment_view(row: &Row, kind: &str) -> Value {
    let date = date_of(row.at);
    let voided = row.reversed_by.is_some();
    let mut steps = vec![json!({ "at": date, "label": t("Recorded by you", "آپ نے درج کیا"), "state": "done" })];
    let (answer, label) = if voided {
        steps.push(json!({ "at": date, "label": t("Voided: by you", "منسوخ"), "state": "done" }));
        ("voided", t("Voided", "منسوخ"))
    } else {
        steps.push(json!({ "at": date, "label": t("Posted without acknowledgement", "بغیر تصدیق درج"), "state": "done" }));
        ("postedNoAck", t("Posted without acknowledgement", "بغیر تصدیق درج"))
    };
    json!({
        "id": id_hex(row.id), "kind": kind, "kindLabel": kind_label(kind), "method": null, "amount": pkr(row.minor), "date": date,
        "ref": null, "steps": steps, "answer": answer, "answerLabel": label, "receipt": null, "acts": [],
        "answered": false, "voidReason": if voided { json!("Voided by you") } else { Value::Null }
    })
}

// ---- the views -----------------------------------------------------------------------------------------------------------

/// `money`: the period, what is waiting, the balances in brief and the statement. Extra: `owed` (what the employer owes the driver).
fn money(replica: &Replica) -> Value {
    let rows = rows_of(replica);
    let bal = account_balances(replica);
    let get = |code: u8| bal.as_ref().and_then(|b| b.get(&code).copied());
    let count = |kind: &'static str| rows.as_ref().map(|r| r.iter().filter(|x| x.is_live() && x.class == Class::Payment(kind)).count());
    let float = rows.as_ref().filter(|r| r.iter().any(|x| x.is_live() && x.class == Class::Payment("floatFunding"))).and_then(|_| get(10)).map(pkr);
    let owed = get(7).zip(get(8)).and_then(|(payable, advances)| payable.checked_sub(advances)).map(pkr);
    json!({
        "period": period(replica, rows.as_deref()),
        "payday": null,
        "waiting": [],
        "balances": { "advances": count("advance"), "loans": count("loan"), "float": float },
        "statement": "notSent",
        "owed": owed,
    })
}

/// `{from, to, paySoFar}` of the month of the newest transaction; `paySoFar` is the period's gross from `daily_figure`.
fn period(replica: &Replica, rows: Option<&[Row]>) -> Value {
    let empty = json!({ "from": null, "to": null, "paySoFar": null });
    let Some(last) = rows.and_then(|r| r.iter().map(|x| x.at.unix_millis()).max()) else { return empty };
    let Some(day) = day_of(last) else { return empty };
    let (first, end) = (day.first_of_month(), day.last_of_month());
    let figure = start_of(first).zip(end.tomorrow().ok().and_then(start_of)).and_then(|(from, to)| {
        let book = replica.pay.as_ref()?.book(DRIVER).ok()?;
        daily_figure(&book, DRIVER, Timestamp::from_unix_millis(from), Timestamp::from_unix_millis(to)).ok().flatten()
    });
    json!({ "from": first.to_string(), "to": end.to_string(), "paySoFar": figure.map(|f| pkr(f.gross.minor())) })
}

/// `ledger`: `{rows:[{id,date,label,amount,note,voided,reason?,kind}]}`, newest first; `params.period` ("YYYY-MM") filters.
/// `amount` is the change to what the employer owes the driver (the signed sum of the ledger kinds, G-10); a reversal is not a row of
/// its own: the transaction it reverses is shown as voided, and the rows that are not voided sum to what the employer owes.
fn ledger(params: &Value, replica: &Replica) -> Value {
    let period = params.get("period").and_then(Value::as_str);
    let Some(rows) = rows_of(replica) else { return json!({ "rows": [] }) };
    let list: Vec<Value> = rows
        .iter()
        .rev()
        .filter(|r| !r.is_reversal)
        .filter_map(|r| {
            let date = date_of(r.at)?;
            if period.is_some_and(|p| !date.starts_with(p)) {
                return None;
            }
            let (label, kind) = match r.class {
                Class::Earning => (t("Pay earned", "کمائی"), "other"),
                Class::RewardEarned => (t("Reward earned", "انعام"), "other"),
                Class::Deduction => (t("Deduction", "کٹوتی"), "deduction"),
                Class::DeductionReturned => (t("Deduction returned", "کٹوتی واپس"), "other"),
                Class::Hold => (t("Pay held for payment", "ادائیگی کے لیے روکی گئی"), "other"),
                Class::Release => (t("Held pay released", "روکی گئی رقم جاری"), "other"),
                Class::Payment(k) => (kind_label(k), "other"),
                Class::Other => (t("Entry", "اندراج"), "other"),
            };
            let voided = r.reversed_by.is_some();
            let mut row = json!({
                "id": id_hex(r.id), "date": date, "label": label, "amount": pkr(r.effect), "note": null, "voided": voided, "kind": kind,
            });
            if voided {
                row["reason"] = t("Withdrawn by you", "آپ نے واپس لی");
            }
            Some(row)
        })
        .collect();
    json!({ "rows": list })
}

/// `balances`: `{advances:[{id,amount,state}], loans:[{id,amount,outstanding}], float:{balance,oldestUnexplainedDays}}`, and the extra
/// `unallocated` (money no open item claims). A loan's outstanding part is what the repayments leave, taken oldest loan first.
fn balances_view(replica: &Replica) -> Value {
    let (Some(rows), Some(bal)) = (rows_of(replica), account_balances(replica)) else {
        return json!({ "advances": [], "loans": [], "float": { "balance": null, "oldestUnexplainedDays": null }, "unallocated": null });
    };
    let live = |kind: &'static str| rows.iter().filter(move |r| r.is_live() && r.class == Class::Payment(kind));
    let advances: Vec<Value> = live("advance").map(|r| json!({ "id": id_hex(r.id), "amount": pkr(r.minor), "state": "disbursed" })).collect();
    let lent: i64 = live("loan").map(|r| r.minor).sum();
    let mut repaid = lent.saturating_sub(bal.get(&9).copied().unwrap_or(0)).max(0);
    let loans: Vec<Value> = live("loan")
        .map(|r| {
            let part = repaid.min(r.minor);
            repaid -= part;
            json!({ "id": id_hex(r.id), "amount": pkr(r.minor), "outstanding": pkr(r.minor - part) })
        })
        .collect();
    let float = if live("floatFunding").next().is_some() { bal.get(&10).copied().map(pkr) } else { None };
    json!({
        "advances": advances, "loans": loans, "float": { "balance": float, "oldestUnexplainedDays": null },
        "unallocated": bal.get(&11).copied().map(pkr),
    })
}

/// `payments`: `{waiting, done}`, newest first. The book holds posted transactions only and not the driver's answer, so none waits
/// and each posted payment is `postedNoAck` (or `voided` once reversed).
fn payments(replica: &Replica) -> Value {
    let done: Vec<Value> = rows_of(replica)
        .unwrap_or_default()
        .iter()
        .rev()
        .filter(|r| !r.is_reversal)
        .filter_map(|r| match r.class {
            Class::Payment(kind) => Some(payment_view(r, kind)),
            _ => None,
        })
        .collect();
    json!({ "waiting": [], "done": done })
}

/// `record-payment`: the form's options. The payee's details are not in the book, so they are neutral.
fn record_payment() -> Value {
    let labels: serde_json::Map<String, Value> = KINDS.iter().map(|k| ((*k).to_owned(), kind_label(k))).collect();
    json!({
        "kinds": KINDS, "kindLabels": labels, "methods": ["bank", "raast", "wallet", "cash"],
        "payTo": { "iban": null, "raast": null, "ref": null, "masked": null, "mismatch": false },
        "proposal": null, "defaults": { "kind": null, "method": "bank" },
    })
}
