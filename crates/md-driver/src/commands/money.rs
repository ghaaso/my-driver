//! Owner unit: md-x-int-drv-skel
//! The money-side driver commands (K-D2): notice_seen, payment_answer, statement_answer, advance_request, expense_record (K-D4),
//! goal_answer, leave_request, payout_set, consent_withdraw, export. Skeleton: answers `None` so `handle` falls through to
//! `not_built`. md-x-int-drv-money fills it.

use serde_json::Value;

use crate::CmdResult;
use crate::replica::{CommandCtx, DriverReplica};

/// The answer of `cmd` when this module builds it, `None` otherwise.
pub fn handle(_cmd: &str, _args: &Value, _replica: &DriverReplica, _ctx: &mut CommandCtx) -> Option<CmdResult> {
    None
}
