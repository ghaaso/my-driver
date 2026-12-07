//! Owner unit: md-x-record-kinds
//! Record kind of md-ledger (`TagOwner::Ledger`, tag 0), version 1: final pay (PAY-039), the `FinalInput` the
//! employer's device signed and the `FinalPay` figure it produced, so the server can recompute and compare (ADR-009 AD-8).

use md_records::cbor::{CborError, Reader, Writer};
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_list, get_opt, put_list, put_opt};
use md_types::ids::EventId;
use md_types::money::Money;

use crate::final_pay::{FinalInput, FinalPay, LoanSettlement};
use crate::pay::{Floor, LegalBasis, LineKind, PayLine, Source, TermKind};

/// The signed settlement input and the figure computed from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinalPayRecord {
    pub input: FinalInput,
    pub pay: FinalPay,
}

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

fn money(r: &mut Reader<'_>) -> Result<Money, CborError> {
    r.i64().map(Money::from_minor)
}

fn event(r: &mut Reader<'_>) -> Result<EventId, CborError> {
    r.u128().map(EventId::from_u128)
}

/// `Floor` has no accessor and its owner file is not this unit's, so the amount is read from its derived `Debug`
/// text, `Floor(Money(n))`; a changed format fails the round-trip test loudly (see the hand-back).
fn floor_minor(f: &Floor) -> Result<i64, CborError> {
    let text = format!("{f:?}");
    text.strip_prefix("Floor(Money(")
        .and_then(|t| t.strip_suffix("))"))
        .and_then(|t| t.parse().ok())
        .ok_or(BAD("floor amount unreadable"))
}

fn term_code(k: TermKind) -> u64 {
    match k {
        TermKind::AdvanceRecovery => 0,
        TermKind::LoanInstalment => 1,
        TermKind::ExpenseFloat => 2,
        TermKind::Deduction => 3,
    }
}

fn term_from(c: u64) -> Result<TermKind, CborError> {
    Ok(match c {
        0 => TermKind::AdvanceRecovery,
        1 => TermKind::LoanInstalment,
        2 => TermKind::ExpenseFloat,
        3 => TermKind::Deduction,
        _ => return Err(BAD("unknown term kind")),
    })
}

fn put_line(w: &mut Writer, l: &PayLine) -> Result<(), CborError> {
    w.array(6)?.u64(match l.kind {
        LineKind::Base => 0,
        LineKind::Rewards => 1,
        LineKind::Expenses => 2,
        LineKind::Paid => 3,
        LineKind::Term(t) => 10 + term_code(t),
    })?;
    put_opt(w, l.source.as_ref(), |w, s| {
        let (code, id, version) = match *s {
            Source::Flag(e) => (0, e, 0),
            Source::Grant(e) => (1, e, 0),
            Source::Plan { loan, version } => (2, loan, version),
            Source::Float(e) => (3, e, 0),
            Source::Payment(e) => (4, e, 0),
        };
        w.array(3)?.u64(code)?.u128(id.as_u128())?.u64(u64::from(version)).map(drop)
    })?;
    put_opt(w, l.basis.as_ref(), |w, b| {
        let (code, id) = match *b {
            LegalBasis::Statute => (0, 0),
            LegalBasis::ContractTerm => (1, 0),
            LegalBasis::WrittenConsent => (2, 0),
            LegalBasis::EmployerConfirmation(e) => (3, e.as_u128()),
        };
        w.array(2)?.u64(code)?.u128(id).map(drop)
    })?;
    w.i64(l.amount.minor())?.i64(l.applied.minor())?.i64(l.carried.minor())?;
    Ok(())
}

fn get_line(r: &mut Reader<'_>) -> Result<PayLine, CborError> {
    r.array(6)?;
    let kind = match r.u64()? {
        0 => LineKind::Base,
        1 => LineKind::Rewards,
        2 => LineKind::Expenses,
        3 => LineKind::Paid,
        c @ 10..=13 => LineKind::Term(term_from(c - 10)?),
        _ => return Err(BAD("unknown line kind")),
    };
    let source = get_opt(r, |r| {
        r.array(3)?;
        let code = r.u64()?;
        let id = event(r)?;
        let version = r.u32()?;
        if code != 2 && version != 0 {
            return Err(BAD("a source other than a plan carries no version"));
        }
        Ok(match code {
            0 => Source::Flag(id),
            1 => Source::Grant(id),
            2 => Source::Plan { loan: id, version },
            3 => Source::Float(id),
            4 => Source::Payment(id),
            _ => return Err(BAD("unknown source")),
        })
    })?;
    let basis = get_opt(r, |r| {
        r.array(2)?;
        let code = r.u64()?;
        let id = r.u128()?;
        if code != 3 && id != 0 {
            return Err(BAD("only an employer confirmation carries an id"));
        }
        Ok(match code {
            0 => LegalBasis::Statute,
            1 => LegalBasis::ContractTerm,
            2 => LegalBasis::WrittenConsent,
            3 => LegalBasis::EmployerConfirmation(EventId::from_u128(id)),
            _ => return Err(BAD("unknown legal basis")),
        })
    })?;
    Ok(PayLine { kind, source, basis, amount: money(r)?, applied: money(r)?, carried: money(r)? })
}

fn put_record(rec: &FinalPayRecord, w: &mut Writer) -> Result<(), CborError> {
    let i = &rec.input;
    w.array(2)?.array(12)?.i64(i.salary.minor())?.u64(u64::from(i.period_days))?.u64(u64::from(i.days_employed))?;
    w.i64(i.unpaid_expenses.minor())?.i64(i.float_held.minor())?.i64(i.advance_balance.minor())?;
    w.i64(i.loan_remainder.minor())?;
    // The loan settlement is `[code, amount]`; `Whole` carries amount 0.
    match i.loan {
        LoanSettlement::Whole => w.array(2)?.u64(0)?.i64(0).map(drop)?,
        LoanSettlement::InstalmentsDue(m) => w.array(2)?.u64(1)?.i64(m.minor()).map(drop)?,
    }
    put_opt(w, i.floor.as_ref(), |w, f| w.i64(floor_minor(f)?).map(drop))?;
    w.u128(i.advance_grant.as_u128())?.u128(i.loan_plan.as_u128())?.u128(i.float_funding.as_u128())?;
    let p = &rec.pay;
    w.array(4)?;
    put_list(w, &p.lines, put_line)?;
    w.i64(p.payable.minor())?.i64(p.receivable.minor())?.i64(p.loan_left.minor())?;
    Ok(())
}

fn get_record(r: &mut Reader<'_>) -> Result<FinalPayRecord, CborError> {
    r.array(2)?;
    r.array(12)?;
    let salary = money(r)?;
    let period_days = r.u32()?;
    let days_employed = r.u32()?;
    let unpaid_expenses = money(r)?;
    let float_held = money(r)?;
    let advance_balance = money(r)?;
    let loan_remainder = money(r)?;
    r.array(2)?;
    let loan = match (r.u64()?, money(r)?) {
        (0, m) if m == Money::ZERO => LoanSettlement::Whole,
        (1, m) => LoanSettlement::InstalmentsDue(m),
        _ => return Err(BAD("unknown loan settlement")),
    };
    let floor = get_opt(r, |r| Floor::new(money(r)?).map_err(|_| BAD("floor is negative")))?;
    let input = FinalInput {
        salary,
        period_days,
        days_employed,
        unpaid_expenses,
        float_held,
        advance_balance,
        loan_remainder,
        loan,
        floor,
        advance_grant: event(r)?,
        loan_plan: event(r)?,
        float_funding: event(r)?,
    };
    r.array(4)?;
    let lines = get_list(r, get_line)?;
    let pay = FinalPay { lines, payable: money(r)?, receivable: money(r)?, loan_left: money(r)? };
    Ok(FinalPayRecord { input, pay })
}

// Offset 0 of the Ledger block. No place: PAY-039 settles money, not a position.
record_kind!(FinalPayRecord, owner: TagOwner::Ledger, offset: 0, version: 1, requires_place: false,
    encode: |c: &FinalPayRecord, w: &mut Writer| put_record(c, w),
    decode: |r: &mut Reader<'_>| get_record(r));
