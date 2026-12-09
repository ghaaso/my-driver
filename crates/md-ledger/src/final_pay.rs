//! Owner unit: md-ledger-pay
//! Final settlement on leaving (PAY-039): the same pay function with salary pro-rated to the last day, then the float, the advance balance and the loan taken within the floor.

use md_types::ids::EventId;
use md_types::money::Money;

use crate::pay::{
    Floor, Gross, PayError, PayInput, PayLine, Source, Term, TermKind, compute, prorate,
};

/// How much of the loan the employer takes at settlement (the employer's choice).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoanSettlement {
    /// The whole remainder (the default).
    Whole,
    /// Only the instalments due now.
    InstalmentsDue(Money),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FinalInput {
    pub salary: Money,
    pub period_days: u32,
    pub days_employed: u32,
    pub unpaid_expenses: Money,
    /// Expense float still held by the driver; zero when returned.
    pub float_held: Money,
    pub advance_balance: Money,
    pub loan_remainder: Money,
    pub loan: LoanSettlement,
    pub floor: Option<Floor>,
    /// The ids the terms report as their source.
    pub advance_grant: EventId,
    pub loan_plan: EventId,
    pub float_funding: EventId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinalPay {
    pub lines: Vec<PayLine>,
    /// Paid out; never negative.
    pub payable: Money,
    /// Still owed by the driver: a receivable the employer settles outside the app.
    pub receivable: Money,
    pub loan_left: Money,
}

pub fn settle(f: &FinalInput) -> Result<FinalPay, PayError> {
    let base = prorate(f.salary, f.days_employed, f.period_days)?;
    let loan_due = match f.loan {
        LoanSettlement::Whole => f.loan_remainder,
        LoanSettlement::InstalmentsDue(due) => due.min(f.loan_remainder),
    };
    let term = |kind, source, amount| Term { kind, source, amount, basis: None };
    let result = compute(&PayInput {
        gross: Gross { base, rewards: Money::ZERO, expenses: f.unpaid_expenses },
        terms: vec![
            term(TermKind::AdvanceRecovery, Source::Grant(f.advance_grant), f.advance_balance),
            term(TermKind::LoanInstalment, Source::Plan { loan: f.loan_plan, version: 1 }, loan_due),
            term(TermKind::ExpenseFloat, Source::Float(f.float_funding), f.float_held),
        ],
        deductions: Vec::new(),
        paid: Vec::new(),
        floor: f.floor,
    })?;
    let receivable = result.carry.iter().try_fold(Money::ZERO, |acc, t| acc.checked_add(t.amount))?;
    let loan_taken = result
        .lines
        .iter()
        .filter(|l| l.kind == crate::pay::LineKind::Term(TermKind::LoanInstalment))
        .try_fold(Money::ZERO, |acc, l| acc.checked_add(l.applied))?;
    Ok(FinalPay {
        payable: result.due.max(Money::ZERO),
        receivable,
        loan_left: f.loan_remainder.checked_sub(loan_taken)?,
        lines: result.lines,
    })
}
