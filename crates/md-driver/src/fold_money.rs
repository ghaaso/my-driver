//! Owner unit: md-x-int-drv-money
//! The money half of the driver's read model: `MoneyState` and the fold that fills it from the pay book (owner-written pay-book
//! transactions), the driver feed (statements sent, rewards, thank-yous, goals, leave decisions), the driver's own records (what the
//! driver answered, asked or withdrew) and the notices.
//!
//! What the wire keeps of a posted transaction is its id, its event date and its entries, so the kind of a row is read from the two
//! accounts it moves (the same reading as md-owner's money views) and a reversal is the transaction that mirrors an earlier one on the
//! same date. A record that does not decode is counted in `MoneyState::unreadable`, never dropped silently.
//!
//! Record kinds this unit adds (declared here because a driver action that no crate names has no other home): `DriverMoneyEvent` (own,
//! notify block offset 20) and `LeaveDecision` (owner to driver, notify block offset 21). `OwnerNotice` mirrors md-owner's
//! `DriverNotice` (notify 0) and `ExpenseClaim` mirrors md-owner's K-D4 kind (ledger 6) with the same tag and canonical form, so the
//! owner reads what the driver writes. `MoneyWrite::from_json` turns a command's write (`CommandCtx::writes`) into the record to sign.

use std::collections::{BTreeMap, BTreeSet};

use md_consent::x_record_kinds::{ConsentEntryRecord, ConsentWithdrawal};
use md_ledger::x_record_kinds_2::{PayBookTransaction, StatementAnswer};
use md_records::cbor::{CborError, Reader, Writer};
use md_records::chain::sha256;
use md_records::envelope::Envelope;
use md_records::kind::RecordKind;
use md_records::record_kind;
use md_records::tags::{Tag, TagOwner};
use md_records::x_record_kinds::{get_opt, put_opt};
use md_rewards::x_record_kinds::{GoalAccepted, GoalProposed, RewardEntry};
use md_types::ids::EventId;
use md_types::time::Timestamp;
use serde_json::{Value, json};

use crate::replica::{DriverReplica, Records};

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

// ---- dates (Lahore time, UTC+05:00) ------------------------------------------------------------------------------------------

const LAHORE_OFFSET_MS: i64 = 5 * 3_600_000;
const DAY_MS: i64 = 86_400_000;

/// The Lahore calendar day of `unix_ms`, as days since 1970-01-01.
pub fn day_of(unix_ms: i64) -> i64 {
    (unix_ms + LAHORE_OFFSET_MS).div_euclid(DAY_MS)
}

/// The unix milliseconds of the start of Lahore day `day`.
pub fn day_start_ms(day: i64) -> i64 {
    day * DAY_MS - LAHORE_OFFSET_MS
}

/// (year, month 1-12, day 1-31) of a day number (the civil-from-days algorithm).
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

/// The day number of a civil date (the days-from-civil algorithm).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = i64::from(if m > 2 { m - 3 } else { m + 9 });
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `YYYY-MM-DD` of a day number.
pub fn day_string(day: i64) -> String {
    let (y, m, d) = civil_from_days(day);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The day number of a strict `YYYY-MM-DD` that names a real date.
pub fn parse_day(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let (y, m, d) = (text.get(0..4)?.parse::<i64>().ok()?, text.get(5..7)?.parse::<u32>().ok()?, text.get(8..10)?.parse::<u32>().ok()?);
    if !text.bytes().enumerate().all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit()) {
        return None;
    }
    let day = days_from_civil(y, m, d);
    (civil_from_days(day) == (y, m, d)).then_some(day)
}

/// 0 for Sunday .. 6 for Saturday.
pub fn weekday(day: i64) -> u32 {
    (day + 4).rem_euclid(7) as u32
}

/// The `YYYY-MM-DD` date (Lahore) of a time.
pub fn date_string(unix_ms: i64) -> String {
    day_string(day_of(unix_ms))
}

/// The first and last day number of the month that holds `day`.
pub fn month_days(day: i64) -> (i64, i64) {
    let (y, m, _) = civil_from_days(day);
    let first = days_from_civil(y, m, 1);
    let next = if m == 12 { days_from_civil(y + 1, 1, 1) } else { days_from_civil(y, m + 1, 1) };
    (first, next - 1)
}

/// `YYYY-MM` of the month that holds `day`.
pub fn month_key(day: i64) -> String {
    let (y, m, _) = civil_from_days(day);
    format!("{y:04}-{m:02}")
}

/// The first day number of the month `YYYY-MM`.
pub fn parse_month(text: &str) -> Option<i64> {
    parse_day(&format!("{text}-01")).filter(|_| text.len() == 7)
}

// ---- record kinds ------------------------------------------------------------------------------------------------------------

fn at_of(r: &mut Reader<'_>) -> Result<Timestamp, CborError> {
    r.i64().map(Timestamp::from_unix_millis)
}

/// What a `DriverMoneyEvent` records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventWhat {
    /// The driver opened a deduction notice (`id` = the notice id).
    NoticeSeen,
    /// The driver answered a payment (`id` = the payment id, `n` 1 received / 0 not received).
    PaymentAnswer,
    /// The driver asked for an advance (`id` = the request id, `n` = whole rupees).
    AdvanceRequest,
    /// The driver asked for leave (`id` = the request id, `text` = `<kind>:<day>,<day>...`).
    LeaveRequest,
    /// The driver set how to be paid (`id` = the method, `text` = the account, empty for cash).
    PayoutSet,
    /// The driver put a goal off (`id` = the goal number).
    GoalNotNow,
}

impl EventWhat {
    const fn code(self) -> u64 {
        match self {
            Self::NoticeSeen => 0,
            Self::PaymentAnswer => 1,
            Self::AdvanceRequest => 2,
            Self::LeaveRequest => 3,
            Self::PayoutSet => 4,
            Self::GoalNotNow => 5,
        }
    }

    const fn from_code(code: u64) -> Option<Self> {
        match code {
            0 => Some(Self::NoticeSeen),
            1 => Some(Self::PaymentAnswer),
            2 => Some(Self::AdvanceRequest),
            3 => Some(Self::LeaveRequest),
            4 => Some(Self::PayoutSet),
            5 => Some(Self::GoalNotNow),
            _ => None,
        }
    }
}

/// A money action of the driver that no other crate names a record for (own record, notify block offset 20).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverMoneyEvent {
    pub what: EventWhat,
    pub id: String,
    pub n: i64,
    pub text: String,
    pub at: Timestamp,
}

record_kind!(DriverMoneyEvent, owner: TagOwner::Notify, offset: 20, version: 1, requires_place: false,
    encode: |c: &DriverMoneyEvent, w: &mut Writer| {
        w.array(5)?.u64(c.what.code())?.text(&c.id)?.i64(c.n)?.text(&c.text)?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(5)?;
        let what = EventWhat::from_code(r.u64()?).ok_or(BAD("an unknown money event"))?;
        let (id, n, text) = (r.text()?.to_owned(), r.i64()?, r.text()?.to_owned());
        if id.is_empty() {
            return Err(BAD("a money event names its subject"));
        }
        Ok(DriverMoneyEvent { what, id, n, text, at: at_of(r)? })
    });

/// The owner's decision on a leave request (owner-written, served by the driver feed; notify block offset 21).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaveDecision {
    /// The id the driver's request was made under.
    pub request: String,
    pub approved: bool,
    pub at: Timestamp,
}

record_kind!(LeaveDecision, owner: TagOwner::Notify, offset: 21, version: 1, requires_place: false,
    encode: |c: &LeaveDecision, w: &mut Writer| {
        w.array(3)?.text(&c.request)?.bool(c.approved)?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(3)?;
        let request = r.text()?.to_owned();
        if request.is_empty() {
            return Err(BAD("a leave decision names its request"));
        }
        Ok(LeaveDecision { request, approved: r.bool()?, at: at_of(r)? })
    });

/// What an owner notice to the driver is about (the codes of md-owner's `NoticeKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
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
}

/// An owner-written notice (md-owner's `DriverNotice`, notify block offset 0, same canonical form).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnerNotice {
    pub kind: NoticeKind,
    /// The month (`YYYY-MM`) of a statement; empty for the other kinds.
    pub period: String,
    pub amount_minor: i64,
    pub text: String,
    pub at: Timestamp,
}

record_kind!(OwnerNotice, owner: TagOwner::Notify, offset: 0, version: 1, requires_place: false,
    encode: |c: &OwnerNotice, w: &mut Writer| {
        w.array(5)?.u64(c.kind.code())?.text(&c.period)?.i64(c.amount_minor)?.text(&c.text)?.i64(c.at.unix_millis())?;
        Ok(())
    },
    decode: |r: &mut Reader<'_>| {
        r.array(5)?;
        let kind = NoticeKind::from_code(r.u64()?).ok_or(BAD("an unknown notice kind"))?;
        let (period, amount_minor, text) = (r.text()?.to_owned(), r.i64()?, r.text()?.to_owned());
        if (kind == NoticeKind::Statement) != parse_month(&period).is_some() {
            return Err(BAD("a statement notice names its month, the others do not"));
        }
        Ok(OwnerNotice { kind, period, amount_minor, text, at: at_of(r)? })
    });

/// K-D4: the driver's claim for an expense it paid out of its own pocket (md-owner reads it; ledger block offset 6).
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

/// The consent purposes the driver pages show, with the code each has in md-consent's `Purpose` (location 0, camera 2, monitoring 6).
pub const CONSENT_PURPOSES: [(&str, u8); 3] = [("location", 0), ("photos", 2), ("payRecords", 6)];

/// Why a command's write is not a record to sign.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum WriteError {
    #[error("the write has no field {0}")]
    Missing(&'static str),
    #[error("the field {0} of the write is not valid")]
    Invalid(&'static str),
    #[error("a write of kind {0} is not a money record")]
    Unknown(String),
    /// The write builds a file (the export), not a record.
    #[error("the write is not a record")]
    NotARecord,
}

/// The record a money command's write stands for, ready for the host to seal with the device chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoneyWrite {
    Event(DriverMoneyEvent),
    Expense(ExpenseClaim),
    StatementAnswer(StatementAnswer),
    GoalAccepted(GoalAccepted),
    ConsentWithdrawal(ConsentWithdrawal),
}

fn str_field<'a>(write: &'a Value, key: &'static str) -> Result<&'a str, WriteError> {
    write.get(key).and_then(Value::as_str).ok_or(WriteError::Missing(key))
}

fn int_field(write: &Value, key: &'static str) -> Result<i64, WriteError> {
    write.get(key).and_then(Value::as_i64).ok_or(WriteError::Missing(key))
}

impl MoneyWrite {
    /// Reads one entry of `CommandCtx::writes` made by a money command.
    pub fn from_json(write: &Value) -> Result<Self, WriteError> {
        let kind = str_field(write, "kind")?;
        let at = Timestamp::from_unix_millis(int_field(write, "at_unix_ms").or_else(|e| if kind == "export_file" { Ok(0) } else { Err(e) })?);
        let event = |what: EventWhat, id: &str, n: i64, text: String| Self::Event(DriverMoneyEvent { what, id: id.to_owned(), n, text, at });
        Ok(match kind {
            "notice_seen" => event(EventWhat::NoticeSeen, str_field(write, "id")?, 0, String::new()),
            "payment_answer" => {
                let received = match str_field(write, "answer")? {
                    "received" => 1,
                    "notReceived" => 0,
                    _ => return Err(WriteError::Invalid("answer")),
                };
                event(EventWhat::PaymentAnswer, str_field(write, "id")?, received, String::new())
            }
            "advance_request" => event(EventWhat::AdvanceRequest, str_field(write, "id")?, int_field(write, "amount_pkr")?, String::new()),
            "leave_request" => {
                let days: Vec<&str> = write.get("days").and_then(Value::as_array).ok_or(WriteError::Missing("days"))?.iter().filter_map(Value::as_str).collect();
                event(EventWhat::LeaveRequest, str_field(write, "id")?, 0, format!("{}:{}", str_field(write, "leave_kind")?, days.join(",")))
            }
            "payout_set" => {
                let account = write.get("account").and_then(Value::as_str).unwrap_or("");
                event(EventWhat::PayoutSet, str_field(write, "method")?, 0, account.to_owned())
            }
            "expense_claim" => Self::Expense(ExpenseClaim {
                amount_pkr: u64::try_from(int_field(write, "amount_pkr")?).map_err(|_| WriteError::Invalid("amount_pkr"))?,
                note: str_field(write, "note")?.to_owned(),
                receipt_media_id: write.get("receipt_media_id").and_then(Value::as_str).map(str::to_owned),
            }),
            "statement_answer" => {
                let digest = str_field(write, "statement_digest")?;
                let mut statement = [0u8; 32];
                for (i, byte) in statement.iter_mut().enumerate() {
                    *byte = digest.get(2 * i..2 * i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).ok_or(WriteError::Invalid("statement_digest"))?;
                }
                Self::StatementAnswer(StatementAnswer {
                    period_start: Timestamp::from_unix_millis(int_field(write, "period_start_unix_ms")?),
                    period_end: Timestamp::from_unix_millis(int_field(write, "period_end_unix_ms")?),
                    statement,
                    confirmed: match str_field(write, "answer")? {
                        "confirmed" => true,
                        "notConfirmed" => false,
                        _ => return Err(WriteError::Invalid("answer")),
                    },
                    at,
                })
            }
            "goal_answer" => {
                let goal = write.get("goal").and_then(Value::as_u64).ok_or(WriteError::Missing("goal"))?;
                match str_field(write, "answer")? {
                    "accept" => Self::GoalAccepted(GoalAccepted { goal, at }),
                    "not_now" => event(EventWhat::GoalNotNow, &goal.to_string(), 0, String::new()),
                    _ => return Err(WriteError::Invalid("answer")),
                }
            }
            "consent_withdrawal" => Self::ConsentWithdrawal(ConsentWithdrawal {
                purpose: u8::try_from(int_field(write, "purpose_code")?).map_err(|_| WriteError::Invalid("purpose_code"))?,
                at,
                effective_at: write.get("effective_at_unix_ms").and_then(Value::as_i64).map(Timestamp::from_unix_millis),
            }),
            "export_file" => return Err(WriteError::NotARecord),
            other => return Err(WriteError::Unknown(other.to_owned())),
        })
    }
}

/// The digest a statement answer carries: the statement's period and net amount.
pub fn statement_digest(period: &str, amount_minor: i64) -> [u8; 32] {
    sha256(format!("statement:{period}:{amount_minor}").as_bytes())
}

// ---- the pay book -----------------------------------------------------------------------------------------------------------

/// The kind of a payment (what the pay book's two accounts say).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaymentKind {
    PayRunPayout,
    Advance,
    Loan,
    Reward,
    ExpenseReimbursement,
    FloatFunding,
    DriverRepayment,
    FloatReturned,
}

/// What a pay-book transaction is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Earning,
    RewardEarned,
    Deduction,
    DeductionReturned,
    Hold,
    Release,
    Payment(PaymentKind),
    Other,
}

// Account codes of the pay book's wire form.
const WAGES_EXPENSE: u8 = 0;
const REWARDS_EXPENSE: u8 = 1;
const REIMBURSED_EXPENSE: u8 = 2;
const DEDUCTIONS_RECOVERED: u8 = 3;
const PAID_OUTSIDE: u8 = 5;
const WAGES_PAYABLE: u8 = 7;
const ADVANCES: u8 = 8;
const LOANS: u8 = 9;
const FLOAT: u8 = 10;
const UNALLOCATED: u8 = 11;

fn classify(debit: u8, credit: u8) -> Class {
    use PaymentKind::{Advance, DriverRepayment, ExpenseReimbursement, FloatFunding, FloatReturned, Loan, PayRunPayout, Reward};
    match (debit, credit) {
        (WAGES_EXPENSE, WAGES_PAYABLE) => Class::Earning,
        (REWARDS_EXPENSE, WAGES_PAYABLE) => Class::RewardEarned,
        (WAGES_PAYABLE, DEDUCTIONS_RECOVERED) => Class::Deduction,
        (DEDUCTIONS_RECOVERED, WAGES_PAYABLE) => Class::DeductionReturned,
        (WAGES_PAYABLE, UNALLOCATED) => Class::Hold,
        (UNALLOCATED, WAGES_PAYABLE) => Class::Release,
        (WAGES_PAYABLE | UNALLOCATED, PAID_OUTSIDE) => Class::Payment(PayRunPayout),
        (ADVANCES, PAID_OUTSIDE) => Class::Payment(Advance),
        (LOANS, PAID_OUTSIDE) => Class::Payment(Loan),
        (REWARDS_EXPENSE, PAID_OUTSIDE) => Class::Payment(Reward),
        (REIMBURSED_EXPENSE, PAID_OUTSIDE) => Class::Payment(ExpenseReimbursement),
        (FLOAT, PAID_OUTSIDE) => Class::Payment(FloatFunding),
        (PAID_OUTSIDE, ADVANCES | LOANS | UNALLOCATED) => Class::Payment(DriverRepayment),
        (PAID_OUTSIDE, FLOAT) => Class::Payment(FloatReturned),
        _ => Class::Other,
    }
}

/// One posted transaction, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookRow {
    pub id: EventId,
    pub at_ms: i64,
    pub class: Class,
    /// The amount moved (the sum of the debits), in minor units.
    pub minor: i64,
    /// The entries as stored: (account code, side 0 debit / 1 credit, minor units).
    pub entries: Vec<(u8, u8, i64)>,
    /// The transaction that reversed this one.
    pub reversed_by: Option<EventId>,
    /// True when this transaction mirrors an earlier one.
    pub is_reversal: bool,
}

impl BookRow {
    /// Neither a reversal nor reversed.
    pub fn is_live(&self) -> bool {
        !self.is_reversal && self.reversed_by.is_none()
    }

    /// The id the pages carry: 32 lower-case hex digits.
    pub fn page_id(&self) -> String {
        format!("{:032x}", self.id.as_u128())
    }
}

fn read_row(tx: &PayBookTransaction) -> BookRow {
    let entries: Vec<(u8, u8, i64)> = tx.entries.iter().map(|(code, side, money)| (*code, *side, money.minor())).collect();
    let debits: Vec<u8> = entries.iter().filter(|e| e.1 == 0).map(|e| e.0).collect();
    let credits: Vec<u8> = entries.iter().filter(|e| e.1 == 1).map(|e| e.0).collect();
    let class = match (debits.as_slice(), credits.as_slice()) {
        ([d], [c]) => classify(*d, *c),
        _ => Class::Other,
    };
    let minor = entries.iter().filter(|e| e.1 == 0).fold(0i64, |sum, e| sum.saturating_add(e.2));
    BookRow { id: tx.id, at_ms: tx.at.unix_millis(), class, minor, entries, reversed_by: None, is_reversal: false }
}

fn mirrors(earlier: &[(u8, u8, i64)], later: &[(u8, u8, i64)]) -> bool {
    earlier.len() == later.len() && earlier.iter().zip(later).all(|(a, b)| a.0 == b.0 && a.1 != b.1 && a.2 == b.2)
}

/// Pairs each reversal with the transaction it mirrors on the same event date.
fn pair_reversals(rows: &mut [BookRow]) {
    let mut open: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for j in 0..rows.len() {
        let candidates = open.entry(rows[j].at_ms).or_default();
        if let Some(pos) = candidates.iter().rposition(|&i| mirrors(&rows[i].entries, &rows[j].entries)) {
            let i = candidates.remove(pos);
            let reversal = rows[j].id;
            rows[i].reversed_by = Some(reversal);
            rows[j].is_reversal = true;
        } else {
            candidates.push(j);
        }
    }
}

// ---- the state --------------------------------------------------------------------------------------------------------------

/// A statement the owner sent (PAY-044).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatementSent {
    /// `YYYY-MM`: the id the pages use.
    pub period: String,
    /// What the month nets to for the driver, in minor units.
    pub amount_minor: i64,
    pub at_ms: i64,
}

/// Where a reward is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewardState {
    Pending,
    Payable,
    Paid,
}

/// Where a reward came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewardKind {
    Goal,
    Thanks,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RewardItem {
    pub id: String,
    pub title: String,
    pub amount_minor: i64,
    pub state: RewardState,
    pub kind: RewardKind,
    pub at_ms: i64,
    /// The time a pending reward becomes payable.
    pub payable_after_ms: i64,
}

/// Where the driver stands with the owner's goal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalState {
    Offered,
    Snoozed,
    Accepted,
}

/// The newest goal the owner proposed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalOffer {
    pub goal: u64,
    /// 0 weekly score, 1 clean on-time days.
    pub metric: u8,
    pub target: u32,
    pub state: GoalState,
}

/// One of the driver's advance requests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdvanceRequest {
    pub id: String,
    pub amount_pkr: i64,
    pub at_ms: i64,
    /// The pay-book advance that paid it out, once there is one.
    pub disbursed: bool,
}

/// Where a leave request is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaveStatus {
    Waiting,
    Approved,
    NotApproved,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaveRequest {
    pub id: String,
    pub days: Vec<String>,
    pub kind: String,
    pub status: LeaveStatus,
    pub at_ms: i64,
}

/// How the driver is paid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payout {
    pub method: String,
    /// The last four characters of the account, `None` for cash.
    pub last4: Option<String>,
}

/// Where one consent switch is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsentState {
    NotGiven,
    On,
    /// Withdrawn; takes effect at the next duty end.
    Withdrawing,
    Off,
}

impl ConsentState {
    pub const fn name(self) -> &'static str {
        match self {
            Self::NotGiven => "notGiven",
            Self::On => "on",
            Self::Withdrawing => "withdrawing",
            Self::Off => "off",
        }
    }
}

/// How a day event is marked on the records page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Ok,
    Warn,
    Urgent,
    Info,
}

impl Mark {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Urgent => "urgent",
            Self::Info => "info",
        }
    }
}

/// One line of the records page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayEvent {
    pub at_ms: i64,
    pub kind: &'static str,
    pub en: String,
    pub ur: String,
    pub mark: Mark,
    /// A page the line opens: (page id, the id param).
    pub go: Option<(&'static str, String)>,
}

/// One of the driver's own records, for the export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnEntry {
    pub id: String,
    pub tag: u16,
    pub at_ms: i64,
    pub label: &'static str,
}

/// What the money views read (the pay book, notices, statements, advances, goals, rewards, leave and the driver's own answers).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MoneyState {
    /// The pay book in chain order, reversals paired.
    pub book: Vec<BookRow>,
    /// Deduction notices the driver opened.
    pub notices_seen: BTreeSet<String>,
    /// Payment id to whether the driver said it arrived.
    pub payment_answers: BTreeMap<String, bool>,
    pub statements: Vec<StatementSent>,
    pub statement_answers: Vec<StatementAnswer>,
    pub rewards: Vec<RewardItem>,
    pub goal: Option<GoalOffer>,
    pub advances: Vec<AdvanceRequest>,
    pub leave: Vec<LeaveRequest>,
    pub payout: Option<Payout>,
    /// The three consent switches, by page id.
    pub consents: BTreeMap<&'static str, ConsentState>,
    pub day_events: Vec<DayEvent>,
    pub own: Vec<OwnEntry>,
    /// Records of this half's kinds that did not decode.
    pub unreadable: usize,
    /// The server's export of the driver's own records, when it was fetched.
    pub export_driver: Option<Value>,
}

impl MoneyState {
    /// The balance of one account code: debits less credits, in minor units, over every transaction.
    pub fn net_debit(&self, code: u8) -> i64 {
        self.book.iter().flat_map(|r| r.entries.iter()).filter(|e| e.0 == code).map(|e| if e.1 == 0 { e.2 } else { -e.2 }).sum()
    }

    /// What the employer owes the driver: wages payable less advances not yet repaid, in minor units.
    pub fn owed_minor(&self) -> i64 {
        -self.net_debit(WAGES_PAYABLE) - self.net_debit(ADVANCES)
    }

    pub fn row_by_id(&self, id: &str) -> Option<&BookRow> {
        self.book.iter().find(|r| !r.is_reversal && r.page_id() == id)
    }

    pub fn statement(&self, period: &str) -> Option<&StatementSent> {
        self.statements.iter().find(|s| s.period == period)
    }

    /// The driver's answer to the statement of `period` (`Some(true)` confirmed), if any.
    pub fn statement_answer(&self, period: &str) -> Option<bool> {
        let start = parse_month(period).map(day_start_ms)?;
        self.statement_answers.iter().rev().find(|a| a.period_start.unix_millis() == start).map(|a| a.confirmed)
    }
}

fn read<K: RecordKind>(env: &Envelope, unreadable: &mut usize) -> Option<K> {
    if env.tag != K::TAG || env.schema_version != K::SCHEMA_VERSION {
        return None;
    }
    match env.payload_as::<K>() {
        Ok(kind) => Some(kind),
        Err(_) => {
            *unreadable += 1;
            None
        }
    }
}

fn own_label(tag: Tag) -> &'static str {
    if tag == DUTY_STARTED {
        "duty started"
    } else if tag == DUTY_ENDED {
        "duty ended"
    } else if tag == FUEL_EVENT {
        "fuel"
    } else if tag == EMERGENCY {
        "emergency"
    } else if tag == DriverMoneyEvent::TAG || tag == ExpenseClaim::TAG || tag == StatementAnswer::TAG || tag == GoalAccepted::TAG {
        "money"
    } else if tag == ConsentEntryRecord::TAG || tag == ConsentWithdrawal::TAG {
        "consent"
    } else {
        "record"
    }
}

const DUTY_STARTED: Tag = Tag::new(TagOwner::Attendance, 0);
const DUTY_ENDED: Tag = Tag::new(TagOwner::Attendance, 1);
const FUEL_EVENT: Tag = Tag::new(TagOwner::Fuel, 0);
const EMERGENCY: Tag = Tag::new(TagOwner::Location, 4);
const INSTANCE_FINISHED: Tag = Tag::new(TagOwner::Workflow, 2);
const FACE_CHECK: Tag = Tag::new(TagOwner::Face, 0);

/// The line a record of the driver makes on the records page, by its kind alone.
fn day_event_of(env: &Envelope) -> Option<DayEvent> {
    let at_ms = env.times.wall.unix_millis();
    let (kind, en, ur, mark) = match env.tag {
        t if t == DUTY_STARTED => ("duty", "Duty on", "ڈیوٹی شروع", Mark::Ok),
        t if t == DUTY_ENDED => ("duty", "Duty off", "ڈیوٹی ختم", Mark::Ok),
        t if t == FUEL_EVENT => ("fuel", "Fuel recorded", "ایندھن درج", Mark::Info),
        t if t == INSTANCE_FINISHED => ("checklist", "Checklist finished", "چیک لسٹ مکمل", Mark::Ok),
        t if t == FACE_CHECK => ("face", "Face check", "چہرے کی جانچ", Mark::Info),
        t if t == EMERGENCY => ("emergency", "Emergency", "ہنگامی", Mark::Urgent),
        _ => return None,
    };
    Some(DayEvent { at_ms, kind, en: en.to_owned(), ur: ur.to_owned(), mark, go: None })
}

/// Folds the decoded records, and the `Feeds` values that are not records (`outbox`, `consent_flags`, `export_driver`), into
/// `replica.money`. `records` is as for `fold_duty::fold`.
pub fn fold(replica: &mut DriverReplica, records: &Records<'_>) {
    let now = replica.now_ms;
    let mut m = MoneyState { export_driver: records.feeds.export_driver.clone(), ..MoneyState::default() };

    // The pay book, in chain order.
    let mut txs: Vec<PayBookTransaction> = records.pay_book.iter().filter_map(|env| read::<PayBookTransaction>(env, &mut m.unreadable)).collect();
    txs.sort_by_key(|t| (t.sequence, t.at.unix_millis()));
    m.book = txs.iter().map(read_row).collect();
    pair_reversals(&mut m.book);

    // What the owner wrote for the driver.
    let mut proposals: Vec<GoalProposed> = Vec::new();
    let mut entries: Vec<RewardEntry> = Vec::new();
    let mut decisions: BTreeMap<String, bool> = BTreeMap::new();
    for env in records.driver_feed {
        if let Some(notice) = read::<OwnerNotice>(env, &mut m.unreadable) {
            match notice.kind {
                NoticeKind::Statement => {
                    if m.statement(&notice.period).is_none() {
                        m.statements.push(StatementSent { period: notice.period, amount_minor: notice.amount_minor, at_ms: notice.at.unix_millis() });
                    }
                }
                NoticeKind::RewardApproved | NoticeKind::Thanks => {
                    let thanks = notice.kind == NoticeKind::Thanks;
                    let title = if notice.text.is_empty() { (if thanks { "Thank-you" } else { "Reward" }).to_owned() } else { notice.text };
                    m.rewards.push(RewardItem {
                        id: format!("rw-{:x}-{}", env.id.device().as_u128(), env.id.seq().get()),
                        title,
                        amount_minor: notice.amount_minor,
                        state: RewardState::Paid,
                        kind: if thanks { RewardKind::Thanks } else { RewardKind::Goal },
                        at_ms: notice.at.unix_millis(),
                        payable_after_ms: notice.at.unix_millis(),
                    });
                }
            }
        } else if let Some(goal) = read::<GoalProposed>(env, &mut m.unreadable) {
            proposals.push(goal);
        } else if let Some(entry) = read::<RewardEntry>(env, &mut m.unreadable) {
            entries.push(entry);
        } else if let Some(decision) = read::<LeaveDecision>(env, &mut m.unreadable) {
            decisions.insert(decision.request, decision.approved);
        }
    }

    // The driver's own records.
    let mut accepted: BTreeSet<u64> = BTreeSet::new();
    let mut snoozed: BTreeSet<u64> = BTreeSet::new();
    let mut entry_log: BTreeMap<u8, (i64, u64, u8)> = BTreeMap::new();
    let mut withdrawals: BTreeMap<u8, ConsentWithdrawal> = BTreeMap::new();
    let mut last_duty_end = i64::MIN;
    for env in records.own {
        let at_ms = env.times.wall.unix_millis();
        m.own.push(OwnEntry { id: format!("{:032x}-{}", env.id.device().as_u128(), env.id.seq().get()), tag: env.tag.get(), at_ms, label: own_label(env.tag) });
        if let Some(line) = day_event_of(env) {
            if env.tag == DUTY_ENDED {
                last_duty_end = last_duty_end.max(at_ms);
            }
            m.day_events.push(line);
        }
        if let Some(e) = read::<DriverMoneyEvent>(env, &mut m.unreadable) {
            match e.what {
                EventWhat::NoticeSeen => {
                    m.notices_seen.insert(e.id);
                }
                EventWhat::PaymentAnswer => {
                    m.payment_answers.insert(e.id, e.n == 1);
                }
                EventWhat::AdvanceRequest => m.advances.push(AdvanceRequest { id: e.id, amount_pkr: e.n, at_ms: e.at.unix_millis(), disbursed: false }),
                EventWhat::LeaveRequest => {
                    let (kind, days) = e.text.split_once(':').unwrap_or((e.text.as_str(), ""));
                    m.leave.push(LeaveRequest {
                        id: e.id,
                        days: days.split(',').filter(|d| !d.is_empty()).map(str::to_owned).collect(),
                        kind: kind.to_owned(),
                        status: LeaveStatus::Waiting,
                        at_ms: e.at.unix_millis(),
                    });
                }
                EventWhat::PayoutSet => {
                    let last4 = (!e.text.is_empty()).then(|| {
                        let chars: Vec<char> = e.text.chars().collect();
                        chars[chars.len().saturating_sub(4)..].iter().collect::<String>()
                    });
                    m.payout = Some(Payout { method: e.id, last4 });
                }
                EventWhat::GoalNotNow => {
                    if let Ok(goal) = e.id.parse::<u64>() {
                        snoozed.insert(goal);
                    }
                }
            }
        } else if let Some(a) = read::<StatementAnswer>(env, &mut m.unreadable) {
            m.statement_answers.push(a);
        } else if let Some(a) = read::<GoalAccepted>(env, &mut m.unreadable) {
            accepted.insert(a.goal);
        } else if let Some(c) = read::<ConsentEntryRecord>(env, &mut m.unreadable) {
            let newest = entry_log.get(&c.purpose).is_none_or(|(at, no, _)| (c.at.unix_millis(), c.event_no) >= (*at, *no));
            if newest {
                entry_log.insert(c.purpose, (c.at.unix_millis(), c.event_no, c.decision));
            }
        } else if let Some(w) = read::<ConsentWithdrawal>(env, &mut m.unreadable)
            && withdrawals.get(&w.purpose).is_none_or(|old| w.at >= old.at)
        {
            withdrawals.insert(w.purpose, w);
        }
    }

    // Leave decisions of the owner.
    for request in &mut m.leave {
        if let Some(approved) = decisions.get(&request.id) {
            request.status = if *approved { LeaveStatus::Approved } else { LeaveStatus::NotApproved };
        }
    }

    // The newest goal and where the driver stands with it.
    if let Some(latest) = proposals.iter().max_by_key(|g| (g.at, g.goal)) {
        let state = if accepted.contains(&latest.goal) {
            GoalState::Accepted
        } else if snoozed.contains(&latest.goal) {
            GoalState::Snoozed
        } else {
            GoalState::Offered
        };
        m.goal = Some(GoalOffer { goal: latest.goal, metric: latest.metric, target: latest.target, state });
    }

    // Rewards the owner earned for the driver: payable after the review window, paid when a reward payment of that amount follows.
    let mut payouts: Vec<(i64, i64, bool)> = m
        .book
        .iter()
        .filter(|r| r.is_live() && r.class == Class::Payment(PaymentKind::Reward))
        .map(|r| (r.minor, r.at_ms, false))
        .collect();
    for entry in entries {
        let minor = entry.amount.minor();
        let paid = payouts.iter_mut().find(|p| !p.2 && p.0 == minor && p.1 >= entry.earned_at.unix_millis()).map(|p| p.2 = true).is_some();
        let state = if paid {
            RewardState::Paid
        } else if entry.payable_after.unix_millis() > now {
            RewardState::Pending
        } else {
            RewardState::Payable
        };
        m.rewards.push(RewardItem {
            id: format!("rw-{:032x}", entry.id.as_u128()),
            title: if entry.goal.is_some() { "Goal reward".to_owned() } else { "Reward".to_owned() },
            amount_minor: minor,
            state,
            kind: RewardKind::Goal,
            at_ms: entry.earned_at.unix_millis(),
            payable_after_ms: entry.payable_after.unix_millis(),
        });
    }
    m.rewards.sort_by_key(|r| std::cmp::Reverse((r.at_ms, r.id.clone())));

    // An advance is paid out once a pay-book advance of the same amount follows the request.
    let mut paid_advances: Vec<(i64, i64, bool)> =
        m.book.iter().filter(|r| r.is_live() && r.class == Class::Payment(PaymentKind::Advance)).map(|r| (r.minor, r.at_ms, false)).collect();
    for request in &mut m.advances {
        let minor = request.amount_pkr.saturating_mul(100);
        request.disbursed = paid_advances.iter_mut().find(|p| !p.2 && p.0 == minor && p.1 >= day_start_ms(day_of(request.at_ms))).map(|p| p.2 = true).is_some();
    }

    // The three consent switches.
    for (page_id, code) in CONSENT_PURPOSES {
        let state = match (entry_log.get(&code), withdrawals.get(&code)) {
            (None, _) => ConsentState::NotGiven,
            (Some((_, _, 1)), _) => ConsentState::Off,
            (Some(_), None) => ConsentState::On,
            (Some((given_at, _, _)), Some(w)) if w.at.unix_millis() < *given_at => ConsentState::On,
            (Some(_), Some(w)) => match w.effective_at {
                Some(effective) if effective.unix_millis() <= now => ConsentState::Off,
                Some(_) => ConsentState::Withdrawing,
                None if last_duty_end > w.at.unix_millis() => ConsentState::Off,
                None => ConsentState::Withdrawing,
            },
        };
        m.consents.insert(page_id, state);
    }

    // The deductions are lines of the records page too.
    for row in m.book.iter().filter(|r| r.class == Class::Deduction && r.is_live()) {
        m.day_events.push(DayEvent {
            at_ms: row.at_ms,
            kind: "deduction",
            en: format!("Pay notice: deduction Rs {}", whole_or_fraction(row.minor)),
            ur: format!("تنخواہ کا نوٹس: کٹوتی Rs {}", whole_or_fraction(row.minor)),
            mark: Mark::Warn,
            go: Some(("pay-notice", row.page_id())),
        });
    }
    m.day_events.sort_by_key(|e| e.at_ms);
    replica.money = m;
}

/// Minor units as rupees for a sentence: a whole number when it is one.
pub fn whole_or_fraction(minor: i64) -> String {
    if minor % 100 == 0 { (minor / 100).to_string() } else { format!("{:.2}", minor as f64 / 100.0) }
}

/// A JSON-shaped summary of the driver's own records of `from_day` through `to_day`, for the export (a record is its id, kind and time).
pub fn export_rows(m: &MoneyState, from_day: i64, to_day: i64) -> Vec<Value> {
    m.own
        .iter()
        .filter(|e| (from_day..=to_day).contains(&day_of(e.at_ms)))
        .map(|e| json!({ "id": e.id, "tag": e.tag, "kind": e.label, "date": date_string(e.at_ms), "unix_ms": e.at_ms }))
        .collect()
}
