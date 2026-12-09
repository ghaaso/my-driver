//! Owner unit: md-x-int-drv-money
//! The money-side driver views (K-D1): pay, pay-notice, payment, statement, advance, pay-book, me, progress, rewards, leave, driving,
//! records, details, in the shapes documented in the headers of `prototype/driver-ui/data/stand-in-pay.js` and `stand-in-me.js`.
//! Everything is read from `replica.money`; a value the records do not hold yet is `null` (the pages render it neutral, never as 0),
//! and money is whole rupees (a fraction only when the book holds one). A replica that was never built answers `None` (the host then
//! answers `{"notBuilt":true}`), and an id that names nothing answers `null`.

use serde_json::{Value, json};

use crate::fold_money::{
    BookRow, Class, ConsentState, GoalState, LeaveStatus, MoneyState, PaymentKind, RewardState, civil_from_days, date_string, day_of, day_string,
    month_days, parse_day, parse_month, weekday,
};
use crate::replica::DriverReplica;

const MONTHS_EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_UR: [&str; 12] = ["جنوری", "فروری", "مارچ", "اپریل", "مئی", "جون", "جولائی", "اگست", "ستمبر", "اکتوبر", "نومبر", "دسمبر"];
/// The cash advances the page offers are steps of this many rupees, the three largest that the pay owed covers.
const ADVANCE_STEP_PKR: i64 = 5_000;
const ADVANCE_OPTIONS: usize = 3;
/// The records page reaches this many days back (today included).
const RECORD_DAYS: i64 = 14;
/// The days ahead a leave request may name.
pub const LEAVE_AHEAD_DAYS: i64 = 7;

/// The view object of `view` when this module builds it, `None` otherwise.
pub fn query(view: &str, params: &Value, replica: &DriverReplica) -> Option<Value> {
    if !replica.built {
        return None;
    }
    let id = params.get("id").and_then(Value::as_str).unwrap_or("");
    Some(match view {
        "pay" => pay(replica),
        "pay-notice" => pay_notice(replica, id),
        "payment" => payment(replica, id),
        "statement" => statement(replica, id),
        "advance" => advance(replica),
        "pay-book" => pay_book(replica),
        "me" => me(replica),
        "progress" => progress(replica),
        "rewards" => rewards(replica),
        "leave" => leave(replica),
        "driving" => driving(replica),
        "records" => records(replica, params),
        "details" => details(replica),
        _ => return None,
    })
}

// ---- values ----------------------------------------------------------------------------------------------------------------

pub fn t(en: &str, ur: &str) -> Value {
    json!({ "en": en, "ur": ur })
}

/// Rupees for the pages: a whole number when the minor units are one.
pub fn pkr(minor: i64) -> Value {
    if minor % 100 == 0 { json!(minor / 100) } else { json!(minor as f64 / 100.0) }
}

fn today(replica: &DriverReplica) -> i64 {
    day_of(replica.now_ms)
}

fn month_name(day: i64) -> (&'static str, &'static str) {
    let (_, m, _) = civil_from_days(day);
    let i = (m as usize).saturating_sub(1).min(11);
    (MONTHS_EN[i], MONTHS_UR[i])
}

fn period_label(first: i64, last: i64) -> Value {
    let (_, _, d1) = civil_from_days(first);
    let (_, _, d2) = civil_from_days(last);
    let (en, ur) = month_name(first);
    t(&format!("{d1}–{d2} {en}"), &format!("{d1}–{d2} {ur}"))
}

fn taken_from(day: i64) -> Value {
    let (en, ur) = month_name(day);
    t(&format!("Taken from {en} pay"), &format!("{ur} کی تنخواہ سے کٹے گا"))
}

fn in_days(row: &BookRow, first: i64, last: i64) -> bool {
    (first..=last).contains(&day_of(row.at_ms))
}

fn sum(rows: &[&BookRow], classes: &[Class]) -> i64 {
    rows.iter().filter(|r| classes.contains(&r.class)).map(|r| r.minor).sum()
}

fn masked(m: &MoneyState) -> Value {
    m.payout.as_ref().and_then(|p| p.last4.as_ref()).map_or(Value::Null, |l| json!(format!("••• {l}")))
}

fn method(m: &MoneyState) -> Value {
    m.payout.as_ref().map_or(Value::Null, |p| json!(p.method))
}

// ---- the pay book rows -----------------------------------------------------------------------------------------------------

fn payment_label(kind: PaymentKind) -> (&'static str, &'static str) {
    match kind {
        PaymentKind::PayRunPayout => ("Pay paid", "تنخواہ ادا"),
        PaymentKind::Advance => ("Advance", "پیشگی"),
        PaymentKind::Loan => ("Loan", "قرض"),
        PaymentKind::Reward => ("Reward paid", "انعام ادا"),
        PaymentKind::ExpenseReimbursement => ("Expense paid back", "خرچہ واپس"),
        PaymentKind::FloatFunding => ("Float given", "فلوٹ کی رقم"),
        PaymentKind::DriverRepayment => ("Your repayment", "آپ کی واپسی"),
        PaymentKind::FloatReturned => ("Float returned", "فلوٹ واپس"),
    }
}

/// The page row of a transaction: (kind, signed minor, label), or `None` for a movement the driver is not shown (holds, releases and
/// anything the book classes as other).
fn page_row(row: &BookRow) -> Option<(&'static str, i64, (&'static str, &'static str))> {
    Some(match row.class {
        Class::Earning => ("earn", row.minor, ("Pay earned", "تنخواہ")),
        Class::RewardEarned => ("reward", row.minor, ("Reward earned", "انعام ملا")),
        Class::DeductionReturned => ("earn", row.minor, ("Deduction returned", "کٹوتی واپس")),
        Class::Deduction => ("deduct", -row.minor, ("Deduction", "کٹوتی")),
        Class::Payment(PaymentKind::Advance) => ("advance", -row.minor, payment_label(PaymentKind::Advance)),
        Class::Payment(PaymentKind::ExpenseReimbursement) => ("expense", row.minor, payment_label(PaymentKind::ExpenseReimbursement)),
        Class::Payment(kind @ (PaymentKind::DriverRepayment | PaymentKind::FloatReturned)) => ("payment", -row.minor, payment_label(kind)),
        Class::Payment(kind) => ("payment", row.minor, payment_label(kind)),
        Class::Hold | Class::Release | Class::Other => return None,
    })
}

fn note_of(row: &BookRow) -> Value {
    match row.class {
        Class::Earning | Class::RewardEarned => t("From the pay settings of your owner.", "آپ کے مالک کی تنخواہ کی ترتیب سے۔"),
        Class::Deduction => t("Confirmed by your owner.", "آپ کے مالک نے تصدیق کی۔"),
        _ => t("Entered by your owner.", "آپ کے مالک نے درج کیا۔"),
    }
}

/// Every row the driver sees, newest first.
fn book_rows(m: &MoneyState) -> Vec<Value> {
    let mut rows: Vec<(usize, &BookRow)> = m.book.iter().enumerate().filter(|(_, r)| !r.is_reversal).collect();
    rows.sort_by_key(|(i, r)| std::cmp::Reverse((day_of(r.at_ms), *i)));
    rows.into_iter()
        .filter_map(|(_, r)| {
            let (kind, signed, (en, ur)) = page_row(r)?;
            let voided = r.reversed_by.is_some();
            let mut row = json!({
                "id": r.page_id(), "date": date_string(r.at_ms), "label": t(en, ur), "amount": pkr(signed), "kind": kind,
                "note": note_of(r), "voided": voided,
                "reason": if voided { t("Your owner withdrew it.", "آپ کے مالک نے واپس لے لیا۔") } else { Value::Null },
            });
            if r.class == Class::Deduction {
                row["noticeId"] = json!(r.page_id());
            }
            Some(row)
        })
        .collect()
}

// ---- advances ---------------------------------------------------------------------------------------------------------------

/// Where the advance stands: the state word, what is available (whole rupees, `None` while nothing is known) and the amounts offered.
pub struct AdvanceOffer {
    pub state: &'static str,
    pub available: Option<i64>,
    pub options: Vec<i64>,
}

/// `off` before there is any pay, `open` while a request waits, `none` when what is owed covers no step, else `can`.
pub fn advance_offer(m: &MoneyState) -> AdvanceOffer {
    if m.book.is_empty() {
        return AdvanceOffer { state: "off", available: None, options: Vec::new() };
    }
    let owed = (m.owed_minor() / 100).max(0);
    if m.advances.iter().any(|a| !a.disbursed) {
        return AdvanceOffer { state: "open", available: Some(owed), options: Vec::new() };
    }
    let mut steps: Vec<i64> = (1..=owed / ADVANCE_STEP_PKR).map(|n| n * ADVANCE_STEP_PKR).collect();
    let keep = steps.len().saturating_sub(ADVANCE_OPTIONS);
    let options = steps.split_off(keep);
    AdvanceOffer { state: if options.is_empty() { "none" } else { "can" }, available: Some(owed), options }
}

fn advance(replica: &DriverReplica) -> Value {
    let m = &replica.money;
    let offer = advance_offer(m);
    let request = m.advances.iter().rev().find(|a| !a.disbursed).or(m.advances.last());
    json!({
        "state": offer.state, "available": offer.available, "options": offer.options, "takenFrom": taken_from(today(replica)),
        "request": request.map(|a| json!({
            "id": a.id, "amount": a.amount_pkr, "state": if a.disbursed { "disbursed" } else { "pending" },
            "takenFrom": taken_from(day_of(a.at_ms)), "date": date_string(a.at_ms), "queued": false,
        })),
    })
}

// ---- pay --------------------------------------------------------------------------------------------------------------------

/// The statement of `period` as figures: (earned, deductions, paid), in minor units, over the live rows of the month.
fn month_figures(m: &MoneyState, first: i64, last: i64) -> (i64, i64, i64) {
    let live: Vec<&BookRow> = m.book.iter().filter(|r| r.is_live() && in_days(r, first, last)).collect();
    (
        sum(&live, &[Class::Earning, Class::RewardEarned]),
        sum(&live, &[Class::Deduction]),
        sum(&live, &[Class::Payment(PaymentKind::PayRunPayout)]),
    )
}

fn statement_label(first: i64) -> Value {
    let (en, ur) = month_name(first);
    t(&format!("Statement · {en}"), &format!("گوشوارہ · {ur}"))
}

fn pending_payment(m: &MoneyState) -> Option<&BookRow> {
    m.book.iter().find(|r| r.is_live() && r.class == Class::Payment(PaymentKind::PayRunPayout) && !m.payment_answers.contains_key(&r.page_id()))
}

fn pay(replica: &DriverReplica) -> Value {
    let m = &replica.money;
    let neutral = m.book.is_empty();
    let day = today(replica);
    let (first, last) = month_days(day);
    let live: Vec<&BookRow> = m.book.iter().filter(|r| r.is_live() && in_days(r, first, last)).collect();
    let figures = if neutral {
        Value::Null
    } else {
        json!({
            "earned": pkr(sum(&live, &[Class::Earning, Class::RewardEarned])), "deductions": pkr(sum(&live, &[Class::Deduction])),
            "advances": pkr(sum(&live, &[Class::Payment(PaymentKind::Advance)])), "owed": pkr(m.owed_minor()),
        })
    };
    let lines: Vec<Value> = live
        .iter()
        .filter(|r| matches!(r.class, Class::Earning | Class::RewardEarned | Class::Deduction | Class::Payment(PaymentKind::Advance)))
        .filter_map(|r| {
            let (_, signed, (en, ur)) = page_row(r)?;
            let source = match r.class {
                Class::Earning => t("Pay settings", "تنخواہ کی ترتیب"),
                Class::Deduction => t("Owner confirmed", "مالک نے تصدیق کی"),
                _ => t("Owner approved", "مالک نے منظور کیا"),
            };
            Some(json!({ "id": r.page_id(), "label": t(en, ur), "amount": pkr(signed), "source": source }))
        })
        .collect();
    let offer = advance_offer(m);
    json!({
        "neutral": neutral, "lastSyncMin": null,
        "period": if neutral { Value::Null } else { json!({ "from": day_string(first), "to": day_string(last), "label": period_label(first, last) }) },
        "answer": if neutral { Value::Null } else { answer(replica) },
        "figures": figures, "lines": lines,
        "advance": { "state": offer.state, "available": offer.available },
        "book": book_rows(m).into_iter().take(3).collect::<Vec<_>>(),
    })
}

/// What the driver is asked to answer now: a payment, then a statement, then an unread deduction notice, else nothing.
fn answer(replica: &DriverReplica) -> Value {
    let m = &replica.money;
    if let Some(row) = pending_payment(m) {
        return json!({ "kind": "payment", "id": row.page_id(), "amount": pkr(row.minor), "method": method(m), "masked": masked(m), "date": date_string(row.at_ms) });
    }
    if let Some(s) = m.statements.iter().find(|s| m.statement_answer(&s.period).is_none()) {
        let Some(first) = parse_month(&s.period) else { return json!({ "kind": "none" }) };
        let (earned, deductions, paid) = month_figures(m, first, month_days(first).1);
        return json!({ "kind": "statement", "id": s.period, "label": statement_label(first), "earned": pkr(earned), "deductions": pkr(deductions), "paid": pkr(paid) });
    }
    if let Some(row) = m.book.iter().find(|r| r.is_live() && r.class == Class::Deduction && !m.notices_seen.contains(&r.page_id())) {
        return json!({ "kind": "notice", "id": row.page_id(), "amount": pkr(row.minor), "title": notice_title(row), "date": date_string(row.at_ms) });
    }
    json!({ "kind": "none" })
}

fn notice_title(row: &BookRow) -> Value {
    let date = date_string(row.at_ms);
    t(&format!("Pay deduction · {date}"), &format!("تنخواہ کی کٹوتی · {date}"))
}

fn pay_notice(replica: &DriverReplica, id: &str) -> Value {
    let m = &replica.money;
    let Some(row) = m.row_by_id(id).filter(|r| r.class == Class::Deduction) else { return Value::Null };
    let withdrawn = row.reversed_by.is_some();
    let seen = m.notices_seen.contains(id);
    let amount = crate::fold_money::whole_or_fraction(row.minor);
    json!({
        "id": id, "state": if withdrawn { "withdrawn" } else { "inForce" }, "amount": pkr(row.minor), "title": notice_title(row), "date": date_string(row.at_ms),
        "rule": t("Confirmed by your owner", "آپ کے مالک نے تصدیق کی"), "evidence": [],
        "explain": t(&format!("Your owner confirmed a deduction of Rs {amount}. Ask your owner if something looks wrong."),
            &format!("آپ کے مالک نے Rs {amount} کی کٹوتی کی تصدیق کی۔ کچھ غلط لگے تو اپنے مالک سے پوچھیں۔")),
        "delivery": if seen { "seen" } else { "delivered" }, "seen": seen,
        "withdrawnNote": if withdrawn { t("Your owner withdrew this deduction. Nothing is taken for it.", "آپ کے مالک نے یہ کٹوتی واپس لے لی۔ اس کی کوئی رقم نہیں کٹے گی۔") } else { Value::Null },
    })
}

fn payment(replica: &DriverReplica, id: &str) -> Value {
    let m = &replica.money;
    let Some(row) = m.row_by_id(id).filter(|r| r.class == Class::Payment(PaymentKind::PayRunPayout)) else { return Value::Null };
    let answer = match m.payment_answers.get(id) {
        None => "pending",
        Some(true) => "received",
        Some(false) => "notReceived",
    };
    json!({
        "id": id, "amount": pkr(row.minor), "method": method(m), "masked": masked(m), "date": date_string(row.at_ms), "ref": null,
        "answer": answer, "queued": false,
    })
}

fn statement(replica: &DriverReplica, id: &str) -> Value {
    let m = &replica.money;
    let (Some(sent), Some(first)) = (m.statement(id), parse_month(id)) else { return Value::Null };
    let (earned, deductions, paid) = month_figures(m, first, month_days(first).1);
    let answer = match m.statement_answer(&sent.period) {
        None => "pending",
        Some(true) => "confirmed",
        Some(false) => "notConfirmed",
    };
    json!({
        "id": id, "label": statement_label(first), "earned": pkr(earned), "deductions": pkr(deductions), "paid": pkr(paid),
        "lines": [
            { "label": t("Earned", "کمائی"), "amount": pkr(earned) },
            { "label": t("Deductions", "کٹوتیاں"), "amount": pkr(-deductions) },
            { "label": t("Paid", "ادا شدہ"), "amount": pkr(paid) },
        ],
        "answer": answer, "queued": false,
    })
}

fn pay_book(replica: &DriverReplica) -> Value {
    let m = &replica.money;
    json!({ "owed": if m.book.is_empty() { Value::Null } else { pkr(m.owed_minor()) }, "rows": book_rows(m) })
}

// ---- me ---------------------------------------------------------------------------------------------------------------------

fn goal_title(metric: u8) -> Value {
    if metric == 1 { t("Clean on-time days", "صاف وقت پر دن") } else { t("Weekly score", "ہفتہ وار سکور") }
}

fn goal_state_name(state: GoalState) -> &'static str {
    match state {
        GoalState::Offered => "offered",
        GoalState::Snoozed => "snoozed",
        GoalState::Accepted => "accepted",
    }
}

fn goal_view(m: &MoneyState) -> Value {
    m.goal.as_ref().map_or(Value::Null, |g| {
        json!({
            "state": goal_state_name(g.state), "id": g.goal.to_string(), "title": goal_title(g.metric),
            "daysTarget": if g.metric == 1 { json!(g.target) } else { Value::Null }, "daysScheduled": null, "reward": null,
        })
    })
}

fn leave_lite(r: &crate::fold_money::LeaveRequest) -> Value {
    json!({ "days": r.days, "kind": r.kind, "status": leave_status(r.status), "queued": false })
}

fn leave_status(status: LeaveStatus) -> &'static str {
    match status {
        LeaveStatus::Waiting => "waiting",
        LeaveStatus::Approved => "approved",
        LeaveStatus::NotApproved => "notApproved",
    }
}

fn me(replica: &DriverReplica) -> Value {
    let m = &replica.money;
    let day = today(replica);
    let accepted = m.goal.as_ref().filter(|g| g.state == GoalState::Accepted);
    let (mut payable_sum, mut payable_n, mut pending_n) = (0i64, 0usize, 0usize);
    for r in &m.rewards {
        match r.state {
            RewardState::Payable => {
                payable_sum += r.amount_minor;
                payable_n += 1;
            }
            RewardState::Pending => pending_n += 1,
            RewardState::Paid => {}
        }
    }
    let set_up = !m.book.is_empty() || !m.own.is_empty();
    json!({
        "goal": goal_view(m),
        "progress": accepted.map(|g| json!({
            "score": null, "baseline": null, "delta": null, "goalDone": null,
            "goalTarget": if g.metric == 1 { json!(g.target) } else { Value::Null }, "goalState": "running",
        })),
        "rewards": if m.rewards.is_empty() && !set_up { Value::Null } else {
            json!({ "count": m.rewards.len(), "payableSum": pkr(payable_sum), "payableN": payable_n, "pendingN": pending_n })
        },
        "leave": {
            "open": m.leave.iter().rev().find(|r| r.status == LeaveStatus::Waiting).map(leave_lite),
            "last": m.leave.iter().rev().find(|r| r.status != LeaveStatus::Waiting).map(leave_lite),
        },
        "driving": null,
        "records": if set_up { json!({ "todayN": m.day_events.iter().filter(|e| day_of(e.at_ms) == day).count() }) } else { Value::Null },
        "details": { "licenceState": null, "daysLeft": null, "expiry": null },
    })
}

fn progress(replica: &DriverReplica) -> Value {
    let m = &replica.money;
    let goal = m.goal.as_ref();
    json!({
        "score": null, "baseline": null, "delta": null,
        "goal": goal.filter(|g| g.state == GoalState::Accepted).map(|g| json!({
            "title": goal_title(g.metric), "daysDone": null, "daysTarget": if g.metric == 1 { json!(g.target) } else { Value::Null },
            "daysScheduled": null, "reward": null, "state": "running",
        })),
        "offered": goal.is_some_and(|g| g.state != GoalState::Accepted), "streak": null,
    })
}

fn rewards(replica: &DriverReplica) -> Value {
    let items: Vec<Value> = replica
        .money
        .rewards
        .iter()
        .map(|r| {
            let state = match r.state {
                RewardState::Pending => "pending",
                RewardState::Payable => "payable",
                RewardState::Paid => "paid",
            };
            let kind = if r.kind == crate::fold_money::RewardKind::Thanks { "thanks" } else { "goal" };
            json!({ "id": r.id, "title": t(&r.title, &r.title), "amount": pkr(r.amount_minor), "state": state, "kind": kind })
        })
        .collect();
    json!({
        "rules": [
            t("The rules were fixed before the period began. You can read them any time.", "اصول مدت شروع ہونے سے پہلے طے ہو گئے تھے۔ آپ کسی وقت بھی پڑھ سکتے ہیں۔"),
            t("A reward is paid in the pay run, after the review window closes.", "انعام ریویو مدت ختم ہونے کے بعد تنخواہ کی ادائیگی میں ملتا ہے۔"),
            t("If a flag is found in the review window, the reward is cancelled and you see why.", "ریویو مدت میں نشان ملے تو انعام منسوخ ہوتا ہے اور وجہ آپ کو نظر آتی ہے۔"),
        ],
        "items": items,
    })
}

fn leave(replica: &DriverReplica) -> Value {
    let day = today(replica);
    let days: Vec<Value> = (1..=LEAVE_AHEAD_DAYS).map(|n| json!({ "date": day_string(day + n), "rest": weekday(day + n) == 0 })).collect();
    let requests: Vec<Value> = replica
        .money
        .leave
        .iter()
        .rev()
        .map(|r| json!({ "id": r.id, "days": r.days, "kind": r.kind, "status": leave_status(r.status), "queued": false }))
        .collect();
    json!({ "days": days, "kinds": ["casual", "sick"], "requests": requests })
}

/// The nine figures of the driving page: key, label, unit and whether a higher value is worse.
const METRICS: [(&str, &str, &str, &str, bool); 9] = [
    ("distance", "Distance", "فاصلہ", "km", false),
    ("moving", "Moving time", "چلنے کا وقت", "", false),
    ("top", "Top speed", "زیادہ سے زیادہ رفتار", "km/h", true),
    ("over", "Over the limit", "حد سے اوپر", "%", true),
    ("episodes", "Speeding episodes", "تیز رفتاری کے واقعات", "", true),
    ("braking", "Harsh braking per 100 km", "سخت بریک فی 100 کلومیٹر", "", true),
    ("accel", "Harsh acceleration per 100 km", "تیز رفتار آغاز فی 100 کلومیٹر", "", true),
    ("cornering", "Harsh cornering per 100 km", "تیز موڑ فی 100 کلومیٹر", "", true),
    ("variation", "Speed variation", "رفتار میں اتار چڑھاؤ", "", true),
];

/// The driving page holds no figure yet: the weekly figures come from the trips the duty half records, so every value is unknown
/// (`null`, never 0) and the page shows its neutral state.
fn driving(replica: &DriverReplica) -> Value {
    let day = today(replica);
    let metrics: Vec<Value> = METRICS
        .iter()
        .map(|(key, en, ur, unit, worse)| json!({ "key": key, "label": t(en, ur), "value": null, "avg4w": null, "unit": unit, "higherIsWorse": worse, "off": null }))
        .collect();
    json!({ "week": { "from": day_string(day - 6), "to": day_string(day) }, "neutral": true, "metrics": metrics })
}

fn clock(unix_ms: i64) -> String {
    let local = unix_ms + 5 * 3_600_000;
    let minutes = local.div_euclid(60_000).rem_euclid(1_440);
    format!("{}T{:02}:{:02}:00+05:00", date_string(unix_ms), minutes / 60, minutes % 60)
}

fn records(replica: &DriverReplica, params: &Value) -> Value {
    let m = &replica.money;
    let day = today(replica);
    let first = day - (RECORD_DAYS - 1);
    let wanted = params.get("date").and_then(Value::as_str).and_then(parse_day).unwrap_or(day).clamp(first, day);
    let events: Vec<Value> = m
        .day_events
        .iter()
        .filter(|e| day_of(e.at_ms) == wanted)
        .map(|e| {
            let mut line = json!({ "time": clock(e.at_ms), "kind": e.kind, "title": t(&e.en, &e.ur), "sub": "", "mark": e.mark.name() });
            if let Some((page, id)) = &e.go {
                line["go"] = json!([page, { "id": id }]);
            }
            line
        })
        .collect();
    json!({
        "date": day_string(wanted), "prev": if wanted > first { json!(day_string(wanted - 1)) } else { Value::Null },
        "next": if wanted < day { json!(day_string(wanted + 1)) } else { Value::Null },
        "range": { "from": day_string(first), "to": day_string(day) }, "events": events,
    })
}

fn consent_purpose(id: &str) -> Value {
    match id {
        "location" => t("Location during duty", "ڈیوٹی کے دوران لوکیشن"),
        "photos" => t("Photos for fuel and expenses", "ایندھن اور اخراجات کی تصاویر"),
        _ => t("Pay records", "تنخواہ کے ریکارڈ"),
    }
}

fn details(replica: &DriverReplica) -> Value {
    let m = &replica.money;
    let consents: Vec<Value> = crate::fold_money::CONSENT_PURPOSES
        .iter()
        .map(|(id, _)| json!({ "id": id, "purpose": consent_purpose(id), "state": m.consents.get(id).copied().unwrap_or(ConsentState::NotGiven).name() }))
        .collect();
    json!({
        // The owner's answer to the profile is the duty half's record; until it is known the page shows the profile as accepted only
        // once the owner has written anything for this driver.
        "profile": { "state": if replica.owner.is_some() { "accepted" } else { "notSent" }, "licence": null },
        "payout": m.payout.as_ref().map(|p| json!({ "method": p.method, "masked": masked(m) })),
        "consents": consents, "phone": null, "owner": { "hasPhone": false, "hasWhatsapp": false },
    })
}
