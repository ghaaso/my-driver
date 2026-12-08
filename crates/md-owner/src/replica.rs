//! Owner unit: md-x-int-owner-core
//! `Replica`: the owner's read models, built from the household's records. The fields below are what the day and money views read
//! (declared by md-x-int-skel so those units build `Replica` values directly); md-x-int-owner-core adds the rest and the builder.

use std::collections::BTreeMap;

use jiff::civil::Date;
use md_attendance::hours::{DayOff, Session};
use md_attendance::rules::RuleBook;
use md_attendance::trips::Trip;
use md_core::x_pay::PayReplica;
use md_core::x_workflow::WorkflowBook;
use serde_json::Value;

#[derive(Default)]
pub struct Replica {
    pub rules: RuleBook,
    pub sessions: Vec<Session>,
    pub trips: Vec<Trip>,
    /// Holidays and leave by day; a day not listed is an ordinary day.
    pub off: BTreeMap<Date, DayOff>,
    /// The pay book: one posting device's chain.
    pub pay: Option<PayReplica>,
    pub workflow: Option<WorkflowBook>,
}

/// What a command may use besides the replica: the time and the record writes it asks the host to apply.
#[derive(Clone, Debug, Default)]
pub struct CommandCtx {
    pub now_ms: i64,
    /// Record writes the command requests, as JSON, in order.
    pub writes: Vec<Value>,
}
