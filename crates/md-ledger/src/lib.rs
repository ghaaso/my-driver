//! md-ledger: module skeleton (md-skeleton). Every module is one file whose header names its owning unit.

pub mod advances;
pub mod book;
pub mod final_pay;
pub mod handover;
pub mod loans;
pub mod pay;
pub mod pay_run;
pub mod ports;
pub mod rounding;
pub mod rules;
#[cfg(feature = "testkit")]
pub mod testkit;
