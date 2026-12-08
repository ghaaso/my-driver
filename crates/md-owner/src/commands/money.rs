//! Owner unit: md-x-int-views-money
//! The money commands (K2). Skeleton: answers nothing, so `md_owner::handle` answers `not_built`.

use serde_json::Value;

use crate::CmdResult;
use crate::replica::{CommandCtx, Replica};

/// The answer of command `cmd` when this area handles it, else `None`.
pub fn handle(_cmd: &str, _args: &Value, _replica: &Replica, _ctx: &mut CommandCtx) -> Option<CmdResult> {
    None
}
