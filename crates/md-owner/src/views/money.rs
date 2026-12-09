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
// md-x-int-own-money2: the record kinds of the owner's money half and their fold.
use md_ledger::x_record_kinds_2::StatementAnswer;
use md_records::cbor::{CborError, Reader, Writer};
use md_records::envelope::{Envelope, EnvelopeError};
use md_records::kind::RecordKind;
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_list, get_opt, put_list, put_opt};
use md_rewards::x_record_kinds::{BudgetPublished, GoalAccepted, GoalProposed};
use md_types::ids::RecordId;
use md_types::money::Money;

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
        // md-x-int-own-money2
        "payrun" => Some(payrun(params, replica)),
        "payment" => Some(payment(params, replica)),
        "loan" => Some(loan(params, replica)),
        "rewards" => Some(rewards(replica)),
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
    pub fn is_live(&self) -> bool {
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
        "waiting": rows.as_deref().map_or_else(Vec::new, |r| waiting_claims(replica, r)),
        "balances": { "advances": count("advance"), "loans": count("loan"), "float": float },
        "statement": statement_state(replica, rows.as_deref()),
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
    let waiting = rows_of(replica).map_or_else(Vec::new, |r| waiting_claims(replica, &r));
    json!({ "waiting": waiting, "done": done })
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

// ==== md-x-int-own-money2 =========================================================================================================
// The owner's pay-run, payment, loan and rewards views, and the record kinds this half writes and reads.
//
// Record kinds (tags are inside the block of the crate that names the area; offsets 4-6 of the ledger block and offset 0 of the notify
// block were free when this unit was built):
// * `PayRunEvent` (ledger 4, owner): a pay run was run, or released as paid, partly paid, held or voided.
// * `PaymentMark` (ledger 5, owner): allocation lines of a payment (PAY-041), "posted without acknowledgement", a loan plan version.
// * `ExpenseClaim` (ledger 6, driver; contract K-D4): `{amount_pkr, note, receipt_media_id?}`, read here, written by md-driver.
// * `DriverNotice` (notify 0, owner, addressed to the driver): a statement was sent (PAY-044), a reward was approved, a thank-you.
// Goals and the budget use md-rewards' own kinds (`GoalProposed`, `GoalAccepted`, `BudgetPublished`); the driver's answer to a statement
// is md-ledger's `StatementAnswer`.

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

fn at_of(r: &mut Reader<'_>) -> Result<Timestamp, CborError> {
    r.i64().map(Timestamp::from_unix_millis)
}

/// A calendar month in Lahore time: the unit a pay run covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month(Date);

impl Month {
    /// `YYYY-MM` or a whole `YYYY-MM-DD` date (the month it is in).
    pub fn parse(text: &str) -> Option<Self> {
        if text.len() != 7 && text.len() != 10 {
            return None;
        }
        let first: Date = format!("{}-01", text.get(..7)?).parse().ok()?;
        Some(Self(first))
    }

    pub fn of(day: Date) -> Self {
        Self(day.first_of_month())
    }

    pub fn key(self) -> String {
        format!("{:04}-{:02}", self.0.year(), self.0.month())
    }

    pub fn contains(self, at_ms: i64) -> bool {
        day_of(at_ms).is_some_and(|d| Self::of(d) == self)
    }

    pub fn plus(self, months: i32) -> Option<Self> {
        self.0.checked_add(jiff::Span::new().months(months)).ok().map(Self::of)
    }
}

/// What a pay-run event says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStep {
    Run,
    Paid,
    PartlyPaid,
    Held,
    Voided,
}

impl RunStep {
    const fn code(self) -> u64 {
        match self {
            Self::Run => 0,
            Self::Paid => 1,
            Self::PartlyPaid => 2,
            Self::Held => 3,
            Self::Voided => 4,
        }
    }

    const fn from_code(code: u64) -> Option<Self> {
        match code {
            0 => Some(Self::Run),
            1 => Some(Self::Paid),
            2 => Some(Self::PartlyPaid),
            3 => Some(Self::Held),
            4 => Some(Self::Voided),
            _ => None,
        }
    }

    /// The word the pages and commands use.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Paid => "paid",
            Self::PartlyPaid => "partlyPaid",
            Self::Held => "held",
            Self::Voided => "voided",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Run, Self::Paid, Self::PartlyPaid, Self::Held, Self::Voided].into_iter().find(|s| s.name() == name)
    }
}

/// A pay run of one month was run (`step` Run, `due_minor` the net it fixed) or released (`amount_minor` is what was paid out).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayRunEvent {
    pub period: String,
    pub revision: u32,
    pub step: RunStep,
    pub due_minor: i64,
    pub amount_minor: i64,
    pub reason: String,
    pub at: Timestamp,
}

record_kind!(PayRunEvent, owner: TagOwner::Ledger, offset: 4, version: 1, requires_place: false,
    encode: |c: &PayRunEvent, w: &mut Writer| {
        w.array(7)?.text(&c.period)?.u64(u64::from(c.revision))?.u64(c.step.code())?.i64(c.due_minor)?.i64(c.amount_minor)?.text(&c.reason)?;
        w.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(7)?;
        let period = r.text()?.to_owned();
        let revision = r.u32()?;
        let step = RunStep::from_code(r.u64()?).ok_or(BAD("an unknown pay-run step"))?;
        let (due_minor, amount_minor) = (r.i64()?, r.i64()?);
        let reason = r.text()?.to_owned();
        if Month::parse(&period).is_none() || revision == 0 || due_minor <= 0 || amount_minor < 0 {
            return Err(BAD("a pay-run event needs a month, a revision and an amount due"));
        }
        Ok(PayRunEvent { period, revision, step, due_minor, amount_minor, reason, at: at_of(r)? })
    });

/// One version of a loan's repayment plan: `count` instalments of `instalment_minor` over `base_minor` (the last takes the remainder).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoanPlan {
    pub count: u32,
    pub instalment_minor: i64,
    pub base_minor: i64,
    pub reason: String,
}

/// What the owner marked on a payment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mark {
    /// The open items the payment settles: (target text, minor units). Targets: `run:<YYYY-MM>:<revision>`, `advance:<id>`,
    /// `loan:<id>`, `reward:<id>`, `expense:<claim id>`.
    Allocation(Vec<(String, i64)>),
    /// The owner posted the payment without the driver's acknowledgement (PAY-034).
    PostedNoAck,
    /// A loan plan version (the payment is the loan's grant).
    LoanPlan(LoanPlan),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentMark {
    pub payment: EventId,
    pub mark: Mark,
    pub at: Timestamp,
}

record_kind!(PaymentMark, owner: TagOwner::Ledger, offset: 5, version: 1, requires_place: false,
    encode: |c: &PaymentMark, w: &mut Writer| {
        let none: &[(String, i64)] = &[];
        let (code, lines, plan): (u64, &[(String, i64)], Option<&LoanPlan>) = match &c.mark {
            Mark::Allocation(lines) => (0, lines.as_slice(), None),
            Mark::PostedNoAck => (1, none, None),
            Mark::LoanPlan(plan) => (2, none, Some(plan)),
        };
        w.array(8)?.u128(c.payment.as_u128())?.u64(code)?;
        put_list(w, lines, |w, (target, minor)| w.array(2)?.text(target)?.i64(*minor).map(drop))?;
        w.u64(u64::from(plan.map_or(0, |p| p.count)))?.i64(plan.map_or(0, |p| p.instalment_minor))?.i64(plan.map_or(0, |p| p.base_minor))?;
        w.text(plan.map_or("", |p| p.reason.as_str()))?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(8)?;
        let payment = EventId::from_u128(r.u128()?);
        let code = r.u64()?;
        let lines = get_list(r, |r| {
            r.array(2)?;
            Ok((r.text()?.to_owned(), r.i64()?))
        })?;
        let (count, instalment_minor, base_minor) = (r.u32()?, r.i64()?, r.i64()?);
        let reason = r.text()?.to_owned();
        let at = at_of(r)?;
        let mark = match code {
            0 if !lines.is_empty() && lines.iter().all(|(_, minor)| *minor > 0) => Mark::Allocation(lines),
            1 => Mark::PostedNoAck,
            2 if count > 0 && instalment_minor > 0 && base_minor > 0 => Mark::LoanPlan(LoanPlan { count, instalment_minor, base_minor, reason }),
            _ => return Err(BAD("a payment mark needs a known kind and its figures")),
        };
        Ok(PaymentMark { payment, mark, at })
    });

/// What a notice to the driver is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    /// The period statement was sent (PAY-044); `period` is its month.
    Statement,
    RewardApproved,
    Thanks,
}

impl NoticeKind {
    const fn code(self) -> u64 {
        match self {
            Self::Statement => 0,
            Self::RewardApproved => 1,
            Self::Thanks => 2,
        }
    }

    const fn from_code(code: u64) -> Option<Self> {
        match code {
            0 => Some(Self::Statement),
            1 => Some(Self::RewardApproved),
            2 => Some(Self::Thanks),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Statement => "statement",
            Self::RewardApproved => "reward",
            Self::Thanks => "thanks",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Statement, Self::RewardApproved, Self::Thanks].into_iter().find(|k| k.name() == name)
    }
}

/// An owner-written record addressed to the driver (served by the driver feed, K-D5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverNotice {
    pub kind: NoticeKind,
    /// The month of a statement; empty for the other kinds.
    pub period: String,
    pub amount_minor: i64,
    /// A reward's title or a thank-you's reason.
    pub text: String,
    pub at: Timestamp,
}

record_kind!(DriverNotice, owner: TagOwner::Notify, offset: 0, version: 1, requires_place: false,
    encode: |c: &DriverNotice, w: &mut Writer| {
        w.array(5)?.u64(c.kind.code())?.text(&c.period)?.i64(c.amount_minor)?.text(&c.text)?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(5)?;
        let kind = NoticeKind::from_code(r.u64()?).ok_or(BAD("an unknown notice kind"))?;
        let (period, amount_minor, text) = (r.text()?.to_owned(), r.i64()?, r.text()?.to_owned());
        if (kind == NoticeKind::Statement) != Month::parse(&period).is_some() || (kind != NoticeKind::Statement && amount_minor <= 0) {
            return Err(BAD("a statement notice names its month, a reward or thank-you an amount above zero"));
        }
        Ok(DriverNotice { kind, period, amount_minor, text, at: at_of(r)? })
    });

/// K-D4: the driver's claim for an expense it paid out of its own pocket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpenseClaim {
    pub amount_pkr: u64,
    pub note: String,
    pub receipt_media_id: Option<String>,
}

record_kind!(ExpenseClaim, owner: TagOwner::Ledger, offset: 6, version: 1, requires_place: false,
    encode: |c: &ExpenseClaim, w: &mut Writer| {
        w.array(3)?.u64(c.amount_pkr)?.text(&c.note)?;
        put_opt(w, c.receipt_media_id.as_ref(), |w, id| w.text(id).map(drop))?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(3)?;
        let (amount_pkr, note) = (r.u64()?, r.text()?.to_owned());
        let receipt_media_id = get_opt(r, |r| r.text().map(str::to_owned))?;
        if amount_pkr == 0 {
            return Err(BAD("an expense claim needs an amount above zero"));
        }
        Ok(ExpenseClaim { amount_pkr, note, receipt_media_id })
    });

/// A claim as the replica holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimEntry {
    pub id: RecordId,
    pub claim: ExpenseClaim,
    pub at: Timestamp,
}

impl ClaimEntry {
    /// The id the pages and allocation targets use for a claim: `x-<device, 32 hex>-<sequence>`.
    pub fn page_id(&self) -> String {
        format!("x-{:032x}-{}", self.id.device().as_u128(), self.id.seq().get())
    }

    fn minor(&self) -> i64 {
        i64::try_from(self.claim.amount_pkr).ok().and_then(|p| p.checked_mul(100)).unwrap_or(i64::MAX)
    }
}

/// What this half of the owner reads from the household's records (`Replica::money2`).
#[derive(Clone, Debug, Default)]
pub struct Money2 {
    pub runs: Vec<PayRunEvent>,
    pub marks: Vec<PaymentMark>,
    pub notices: Vec<DriverNotice>,
    pub claims: Vec<ClaimEntry>,
    pub budgets: Vec<BudgetPublished>,
    pub goals: Vec<GoalProposed>,
    /// Goal id to the time the driver accepted it.
    pub goal_accepted: BTreeMap<u64, Timestamp>,
    pub answers: Vec<StatementAnswer>,
}

/// Reads one record into `m` when it is one of this half's kinds (owner-written kinds only from the owner's device, the claim, the
/// goal acceptance and the statement answer only from another device). A record of another kind or version is left alone.
pub fn fold_money2(m: &mut Money2, env: &Envelope, from_owner: bool) -> Result<(), EnvelopeError> {
    let (tag, version) = (env.tag, env.schema_version);
    if from_owner {
        if tag == PayRunEvent::TAG && version == PayRunEvent::SCHEMA_VERSION {
            let e = env.payload_as::<PayRunEvent>()?;
            if !m.runs.iter().any(|x| x.period == e.period && x.revision == e.revision && x.step == e.step) {
                m.runs.push(e);
            }
        } else if tag == PaymentMark::TAG && version == PaymentMark::SCHEMA_VERSION {
            let e = env.payload_as::<PaymentMark>()?;
            if !m.marks.iter().any(|x| x.payment == e.payment && x.mark == e.mark) {
                m.marks.push(e);
            }
        } else if tag == DriverNotice::TAG && version == DriverNotice::SCHEMA_VERSION {
            let e = env.payload_as::<DriverNotice>()?;
            if e.kind != NoticeKind::Statement || !m.notices.iter().any(|x| x.kind == e.kind && x.period == e.period) {
                m.notices.push(e);
            }
        } else if tag == GoalProposed::TAG && version == GoalProposed::SCHEMA_VERSION {
            let e = env.payload_as::<GoalProposed>()?;
            if !m.goals.iter().any(|g| g.goal == e.goal) {
                m.goals.push(e);
            }
        } else if tag == BudgetPublished::TAG && version == BudgetPublished::SCHEMA_VERSION {
            m.budgets.push(env.payload_as::<BudgetPublished>()?);
        }
    } else if tag == ExpenseClaim::TAG && version == ExpenseClaim::SCHEMA_VERSION {
        let claim = env.payload_as::<ExpenseClaim>()?;
        m.claims.push(ClaimEntry { id: env.id, claim, at: env.times.wall });
    } else if tag == GoalAccepted::TAG && version == GoalAccepted::SCHEMA_VERSION {
        let e = env.payload_as::<GoalAccepted>()?;
        m.goal_accepted.entry(e.goal).or_insert(e.at);
    } else if tag == StatementAnswer::TAG && version == StatementAnswer::SCHEMA_VERSION {
        m.answers.push(env.payload_as::<StatementAnswer>()?);
    }
    Ok(())
}

// ---- helpers shared with the commands ----------------------------------------------------------------------------------------

/// The live payment row with this id (a payment that is neither a reversal nor reversed).
pub fn live_payment(rows: &[Row], id: u128) -> Option<(&Row, &'static str)> {
    rows.iter().find_map(|r| match r.class {
        Class::Payment(kind) if r.id.as_u128() == id && r.is_live() => Some((r, kind)),
        _ => None,
    })
}

/// The month a page or command means: the `period` argument, else the month of the newest transaction, else the month of the clock.
pub fn month_param(params: &Value, replica: &Replica, rows: &[Row]) -> Option<Month> {
    if let Some(text) = params.get("period").and_then(Value::as_str) {
        return Month::parse(text);
    }
    let newest = rows.iter().map(|r| r.at.unix_millis()).max().or((replica.now_ms > 0).then_some(replica.now_ms))?;
    day_of(newest).map(Month::of)
}

fn month_lines(rows: &[Row], month: Month) -> Vec<&Row> {
    rows.iter()
        .filter(|r| r.is_live() && month.contains(r.at.unix_millis()))
        .filter(|r| matches!(r.class, Class::Earning | Class::RewardEarned | Class::Deduction | Class::DeductionReturned))
        .collect()
}

/// What this month's payouts have paid so far, in minor units.
fn payout_total(rows: &[Row], month: Month) -> i64 {
    rows.iter()
        .filter(|r| r.is_live() && month.contains(r.at.unix_millis()))
        .filter(|r| matches!(r.class, Class::Payment("payRunPayout" | "partialPayout")))
        .map(|r| r.minor)
        .sum()
}

/// Where a month's pay run stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunView {
    /// 0 nothing to pay, 1 ready to run, 2 run and waiting for its release, 3 released and waiting for the payout, 4 paid out.
    pub step: u8,
    /// `pending`, `paid`, `partlyPaid`, `held` or `voided`.
    pub outcome: &'static str,
    /// The run was made before the pay book changed.
    pub stale: bool,
    pub revision: Option<u32>,
    pub due_minor: Option<i64>,
    pub hold_reason: Option<String>,
    /// The net of the month's lines now.
    pub net_minor: i64,
}

pub fn run_view(replica: &Replica, rows: &[Row], month: Month) -> RunView {
    let lines = month_lines(rows, month);
    let net_minor: i64 = lines.iter().map(|r| r.effect).sum();
    let key = month.key();
    let events = &replica.money2.runs;
    let revision = events.iter().filter(|e| e.period == key && e.step == RunStep::Run).map(|e| e.revision).max();
    let (step, outcome, stale, due_minor, hold_reason) = match revision {
        None => (u8::from(!lines.is_empty()), "pending", false, None, None),
        Some(rev) => {
            let due = events.iter().find(|e| e.period == key && e.revision == rev && e.step == RunStep::Run).map(|e| e.due_minor);
            let release = events.iter().filter(|e| e.period == key && e.revision == rev && e.step != RunStep::Run).max_by_key(|e| e.at.unix_millis());
            match release.map(|e| (e.step, e.amount_minor, e.reason.clone())) {
                None => (2, "pending", due != Some(net_minor), due, None),
                Some((RunStep::Held, _, reason)) => (2, "held", false, due, Some(reason)),
                Some((RunStep::Voided, _, _)) => (1, "voided", false, due, None),
                Some((step, amount, _)) => ((if payout_total(rows, month) >= amount { 4 } else { 3 }), step.name(), false, due, None),
            }
        }
    };
    RunView { step, outcome, stale, revision, due_minor, hold_reason, net_minor }
}

/// The repayment plans of one loan payment, oldest version first; a loan with no marked plan has the one-instalment default.
pub fn plans_of(m: &Money2, loan: &Row) -> Vec<(LoanPlan, Timestamp)> {
    let marked: Vec<(LoanPlan, Timestamp)> = m
        .marks
        .iter()
        .filter(|k| k.payment == loan.id)
        .filter_map(|k| match &k.mark {
            Mark::LoanPlan(plan) => Some((plan.clone(), k.at)),
            _ => None,
        })
        .collect();
    if marked.is_empty() {
        let plan = LoanPlan { count: 1, instalment_minor: loan.minor.max(1), base_minor: loan.minor.max(1), reason: "Granted".to_owned() };
        return vec![(plan, loan.at)];
    }
    marked
}

/// One live loan with what is still owed on it (repayments are taken against the oldest loan first).
#[derive(Clone, Debug)]
pub struct LoanState<'a> {
    pub row: &'a Row,
    pub outstanding_minor: i64,
}

pub fn loans_of<'a>(rows: &'a [Row], bal: &BTreeMap<u8, i64>) -> Vec<LoanState<'a>> {
    let live: Vec<&Row> = rows.iter().filter(|r| r.is_live() && r.class == Class::Payment("loan")).collect();
    let lent: i64 = live.iter().map(|r| r.minor).sum();
    let mut repaid = lent.saturating_sub(bal.get(&9).copied().unwrap_or(0)).max(0);
    live.into_iter()
        .map(|row| {
            let part = repaid.min(row.minor);
            repaid -= part;
            LoanState { row, outstanding_minor: row.minor - part }
        })
        .collect()
}

/// Claims no live payment's allocation has settled yet.
pub fn open_claims<'a>(m: &'a Money2, rows: &[Row]) -> Vec<&'a ClaimEntry> {
    let settled: Vec<&str> = m
        .marks
        .iter()
        .filter(|k| rows.iter().any(|r| r.id == k.payment && r.is_live()))
        .filter_map(|k| match &k.mark {
            Mark::Allocation(lines) => Some(lines),
            _ => None,
        })
        .flatten()
        .filter_map(|(target, _)| target.strip_prefix("expense:"))
        .collect();
    m.claims.iter().filter(|c| !settled.contains(&c.page_id().as_str())).collect()
}

fn claim_view(c: &ClaimEntry) -> Value {
    let date = date_of(c.at);
    let waiting = t("Waiting for you", "آپ کا انتظار");
    json!({
        "id": c.page_id(), "kind": "expenseReimbursement", "kindLabel": kind_label("expenseReimbursement"), "method": null,
        "amount": pkr(c.minor()), "date": date, "ref": null,
        "steps": [
            { "at": date, "label": t("Claimed by the driver", "ڈرائیور کا دعویٰ"), "state": "done" },
            { "at": date, "label": waiting, "state": "current" },
        ],
        "answer": "pending", "answerLabel": waiting, "receipt": c.claim.receipt_media_id, "acts": [], "answered": false,
        "note": c.claim.note, "source": "expense_claim",
    })
}

fn waiting_claims(replica: &Replica, rows: &[Row]) -> Vec<Value> {
    open_claims(&replica.money2, rows).into_iter().rev().map(claim_view).collect()
}

/// The decision items the driver's open expense claims make (K-D4): the decision view of the home views adds them to its list.
pub fn expense_decision_items(replica: &Replica) -> Vec<Value> {
    let rows = rows_of(replica).unwrap_or_default();
    open_claims(&replica.money2, &rows)
        .into_iter()
        .map(|c| {
            json!({
                "id": c.page_id(), "type": "expense", "title": t("Expense claim", "اخراجات کا دعویٰ"), "amount": pkr(c.minor()),
                "note": c.claim.note, "receipt": c.claim.receipt_media_id, "date": date_of(c.at),
            })
        })
        .collect()
}

/// `notSent`, `sent` (waiting for the driver), `confirmed` or `notConfirmed`: the statement of the month of the newest transaction.
fn statement_state(replica: &Replica, rows: Option<&[Row]>) -> &'static str {
    let Some(month) = rows.and_then(|r| month_param(&Value::Null, replica, r)) else { return "notSent" };
    let key = month.key();
    let Some(sent) = replica.money2.notices.iter().find(|n| n.kind == NoticeKind::Statement && n.period == key) else { return "notSent" };
    let answer = replica
        .money2
        .answers
        .iter()
        .filter(|a| month.contains(a.period_start.unix_millis()) && a.at >= sent.at)
        .max_by_key(|a| a.at.unix_millis());
    match answer {
        None => "sent",
        Some(a) if a.confirmed => "confirmed",
        Some(_) => "notConfirmed",
    }
}

// ---- the views ---------------------------------------------------------------------------------------------------------------

fn line_label(class: Class) -> Value {
    match class {
        Class::Earning => t("Pay earned", "کمائی"),
        Class::RewardEarned => t("Reward earned", "انعام"),
        Class::Deduction => t("Deduction", "کٹوتی"),
        _ => t("Deduction returned", "کٹوتی واپس"),
    }
}

fn hours_of(replica: &Replica, month: Month) -> Value {
    let (mut total_ms, mut open) = (0i64, 0u32);
    for s in replica.sessions.iter().filter(|s| month.contains(s.start.unix_millis())) {
        match s.end {
            Some(end) => total_ms = total_ms.saturating_add((end.unix_millis() - s.start.unix_millis()).max(0)),
            None => open += 1,
        }
    }
    let tenths = total_ms / 360_000;
    let total = if tenths % 10 == 0 { json!(tenths / 10) } else { json!(tenths as f64 / 10.0) };
    json!({ "total": total, "flags": [], "openDuty": open })
}

/// `payrun`: `{period, step, revision, stale, outcome, holdReason?, hours, lines, net}` of one month; `params.period` picks it.
fn payrun(params: &Value, replica: &Replica) -> Value {
    let rows = rows_of(replica).unwrap_or_default();
    let Some(month) = month_param(params, replica, &rows) else {
        return json!({ "period": null, "step": 0, "revision": null, "stale": false, "outcome": "pending", "hours": null, "lines": [], "net": null });
    };
    let run = run_view(replica, &rows, month);
    let lines: Vec<Value> = month_lines(&rows, month)
        .iter()
        .map(|r| json!({ "label": line_label(r.class), "amount": pkr(r.effect), "source": t("Pay book", "کھاتہ") }))
        .collect();
    let mut out = json!({
        "period": month.key(), "step": run.step, "revision": run.revision, "stale": run.stale, "outcome": run.outcome,
        "hours": hours_of(replica, month), "lines": lines, "net": pkr(run.net_minor),
    });
    if let Some(reason) = run.hold_reason {
        out["holdReason"] = json!(reason);
    }
    out
}

/// The allocation lines marked on a payment, as the pages show them.
fn allocations_of(m: &Money2, payment: EventId) -> Vec<Value> {
    m.marks
        .iter()
        .filter(|k| k.payment == payment)
        .filter_map(|k| match &k.mark {
            Mark::Allocation(lines) => Some(lines),
            _ => None,
        })
        .flatten()
        .map(|(target, minor)| json!({ "target": target, "amount": pkr(*minor) }))
        .collect()
}

/// `payment`: one payment as `payments` lists it, with its allocation lines (PAY-041) and whether the owner posted it unacknowledged.
fn payment(params: &Value, replica: &Replica) -> Value {
    let rows = rows_of(replica).unwrap_or_default();
    let wanted = params.get("id").and_then(Value::as_str).unwrap_or("");
    if let Some(claim) = open_claims(&replica.money2, &rows).into_iter().find(|c| c.page_id() == wanted) {
        return claim_view(claim);
    }
    let found = u128::from_str_radix(wanted, 16).ok().and_then(|id| {
        rows.iter().find_map(|r| match r.class {
            Class::Payment(kind) if r.id.as_u128() == id && !r.is_reversal => Some((r, kind)),
            _ => None,
        })
    });
    let Some((row, kind)) = found else {
        return json!({
            "id": null, "kind": null, "method": null, "amount": null, "date": null, "ref": null, "steps": [], "answer": null,
            "receipt": null, "acts": [], "allocations": [], "ownerPosted": false
        });
    };
    let mut out = payment_view(row, kind);
    out["allocations"] = json!(allocations_of(&replica.money2, row.id));
    out["ownerPosted"] = json!(replica.money2.marks.iter().any(|k| k.payment == row.id && k.mark == Mark::PostedNoAck));
    out
}

/// `loan`: `{id, amount, plan:{version, instalment, count}, instalments:[{period, amount, paid}], history:[{version, reason}]}`.
fn loan(params: &Value, replica: &Replica) -> Value {
    let empty = json!({ "id": null, "amount": null, "plan": { "version": null, "instalment": null, "count": null }, "instalments": [], "history": [] });
    let (Some(rows), Some(bal)) = (rows_of(replica), account_balances(replica)) else { return empty };
    let loans = loans_of(&rows, &bal);
    let wanted = params.get("id").and_then(Value::as_str).and_then(|s| u128::from_str_radix(s, 16).ok());
    let Some(state) = wanted.map_or_else(|| loans.first(), |id| loans.iter().find(|l| l.row.id.as_u128() == id)) else { return empty };
    let plans = plans_of(&replica.money2, state.row);
    let Some((plan, plan_at)) = plans.last() else { return empty };
    // What was repaid since this version began settles its instalments in order.
    let mut repaid = (plan.base_minor - state.outstanding_minor).clamp(0, plan.base_minor);
    let first = day_of(plan_at.unix_millis()).map(Month::of);
    let count = i64::from(plan.count);
    let instalments: Vec<Value> = (0..count)
        .map(|i| {
            let amount = if i + 1 == count { (plan.base_minor - plan.instalment_minor * (count - 1)).max(0) } else { plan.instalment_minor };
            let paid = amount > 0 && repaid >= amount;
            if paid {
                repaid -= amount;
            }
            let period = first.and_then(|m| m.plus(i32::try_from(i + 1).ok()?)).map(Month::key);
            json!({ "period": period, "amount": pkr(amount), "paid": paid })
        })
        .collect();
    let history: Vec<Value> = plans.iter().enumerate().map(|(i, (p, _))| json!({ "version": i + 1, "reason": t(&p.reason, &p.reason) })).collect();
    json!({
        "id": id_hex(state.row.id), "amount": pkr(state.row.minor),
        "plan": { "version": plans.len(), "instalment": pkr(plan.instalment_minor), "count": plan.count },
        "instalments": instalments, "history": history,
    })
}

fn metric_title(metric: u8) -> Value {
    if metric == 0 { t("Weekly score", "ہفتہ وار سکور") } else { t("Clean on-time days", "صاف بروقت دن") }
}

/// `rewards`: `{budget, cap, locked, rules, goals, pending}`. The budget is the newest one published; the goals are the owner's
/// proposals, accepted once the driver's acceptance is in the log. Nothing in the log says which rewards are waiting for approval,
/// so `pending` is empty: the owner approves with `approve_reward` when the driver's goal is reached.
fn rewards(replica: &Replica) -> Value {
    let m = &replica.money2;
    let goals: Vec<Value> = m
        .goals
        .iter()
        .map(|g| {
            json!({
                "id": g.goal.to_string(), "title": metric_title(g.metric), "target": g.target, "progress": 0,
                "state": if m.goal_accepted.contains_key(&g.goal) { "accepted" } else { "proposed" },
            })
        })
        .collect();
    let Some(budget) = m.budgets.iter().max_by_key(|b| b.published_at.unix_millis()) else {
        return json!({ "budget": null, "cap": null, "locked": false, "rules": [], "goals": goals, "pending": [] });
    };
    let rules: Vec<Value> = budget
        .rules
        .iter()
        .map(|(_, metric, threshold, reward)| {
            let en = format!("Rs {} when {} reaches {threshold}", pkr(reward.minor()), if *metric == 0 { "the weekly score" } else { "clean on-time days" });
            t(&en, &en)
        })
        .collect();
    json!({
        "budget": pkr(budget.budget.minor()), "cap": pkr(budget.cap.minor()), "locked": replica.now_ms >= budget.period_start.unix_millis(),
        "rules": rules, "goals": goals, "pending": [],
    })
}

/// The reward budget that holds `at_ms` and what is left of it: (budget, cap, left), in minor units. `None` when no budget is published
/// for that time (RWD-07).
pub fn budget_left(m: &Money2, rows: &[Row], at_ms: i64) -> Option<(Money, Money, i64)> {
    let b = m.budgets.iter().filter(|b| b.period_start.unix_millis() <= at_ms && at_ms < b.period_end.unix_millis()).max_by_key(|b| b.published_at.unix_millis())?;
    let spent: i64 = rows
        .iter()
        .filter(|r| r.is_live() && r.class == Class::RewardEarned)
        .filter(|r| r.at >= b.period_start && r.at < b.period_end)
        .map(|r| r.minor)
        .sum();
    Some((b.budget, b.cap, b.budget.minor().saturating_sub(spent)))
}
