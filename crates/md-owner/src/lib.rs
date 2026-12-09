//! md-owner: the owner's read models (`Replica`) and the two entry points the owner UI calls, `query` (K1) and `handle` (K2).
//! Compiled into the phone library and used by the test vehicle. Skeleton of unit md-x-int-skel (contract K6 of
//! docs/plan/INTEGRATION-PLAN.md section 3.1 as amended in section 0.2): every view answers `{"notBuilt":true}` and every command
//! answers `not_built` until the area unit fills its module. This file and the module declarations below are fixed here.

use serde_json::{Value, json};

pub mod views {
    pub mod day;
    pub mod home;
    // md-x-int-own-household
    pub mod household;
    pub mod money;
}

pub mod commands {
    pub mod day;
    pub mod home;
    // md-x-int-own-household
    pub mod household;
    pub mod money;
}

pub mod replica;

pub use replica::{CommandCtx, Replica};

/// The 34 view ids the owner pages ask for (docs/plan/INTEGRATION-PLAN.md section 2a of the UI read-out).
pub const VIEW_IDS: [&str; 34] = [
    "home",
    "setup",
    "inbox",
    "flag",
    "evidence",
    "decision",
    "find",
    "errand",
    "day",
    "month",
    "trip",
    "live",
    "driving",
    "face-checks",
    "checklist-run",
    "money",
    "payrun",
    "payments",
    "payment",
    "record-payment",
    "balances",
    "loan",
    "rewards",
    "ledger",
    "household",
    "hh-driver",
    "hh-places",
    "hh-car",
    "vehicle",
    "hh-rules",
    "delegates",
    "export",
    "end-employment",
    "spot-check",
];

/// The 29 command names the owner pages send.
pub const COMMAND_NAMES: [&str; 29] = [
    "sign_up",
    "invite_driver",
    "accept_profile",
    "confirm_deduction",
    "dismiss_flag",
    "decide",
    "start_find",
    "request_errand",
    "cancel_errand",
    "approve_hours",
    "run_pay",
    "release_pay",
    "post_without_ack",
    "void_payment",
    "record_payment",
    "change_loan_plan",
    "withdraw_deduction",
    "save_place",
    "save_shift",
    "save_checklist",
    "save_vehicle",
    "save_rule",
    "add_service",
    "set_delegate_access",
    "revoke_delegate",
    "invite_delegate",
    "export_records",
    "end_employment",
    "save_spot_check",
];

/// Commands added after the 29 (md-x-int-own-home2: the owner's day correction, WF-04; md-x-int-w3-owner: the four money commands
/// that commands::money already answers). `handle` answers them like the 29.
pub const EXTRA_COMMAND_NAMES: [&str; 5] = ["correct_day", "approve_reward", "propose_goal", "send_statement", "send_thanks"];

/// The answer of a command (K2): `{"ok":bool,"error"?:string,"effects":[viewId...],"id"?:string}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CmdResult {
    pub ok: bool,
    pub error: Option<String>,
    /// The view ids whose answers changed.
    pub effects: Vec<String>,
    pub id: Option<String>,
}

impl CmdResult {
    pub fn ok(effects: Vec<String>) -> Self {
        Self { ok: true, error: None, effects, id: None }
    }

    pub fn refused(error: &str) -> Self {
        Self { ok: false, error: Some(error.to_owned()), effects: Vec::new(), id: None }
    }

    /// The answer for a command outside the built slice.
    pub fn not_built() -> Self {
        Self::refused("not_built")
    }

    pub fn with_id(mut self, id: &str) -> Self {
        self.id = Some(id.to_owned());
        self
    }

    pub fn to_json(&self) -> Value {
        let mut out = json!({ "ok": self.ok, "effects": self.effects });
        if let Some(error) = &self.error {
            out["error"] = json!(error);
        }
        if let Some(id) = &self.id {
            out["id"] = json!(id);
        }
        out
    }
}

/// K1: the view object for `view`, `{"notBuilt":true}` for a known view the slice does not build yet, and `None` (the host answers
/// 404 `unknown_view`) for an id outside the 34.
pub fn query(view: &str, params: &Value, replica: &Replica) -> Option<Value> {
    if !VIEW_IDS.contains(&view) {
        return None;
    }
    views::home::query(view, params, replica)
        .or_else(|| views::day::query(view, params, replica))
        .or_else(|| views::money::query(view, params, replica))
        .or_else(|| views::household::query(view, params, replica)) // md-x-int-own-household
        .or_else(|| Some(json!({ "notBuilt": true })))
}

/// K2: the answer of the command `cmd` (`args` is the whole command object as the page sent it): `not_built` for a known command the
/// slice does not build yet, and `None` for a name outside the 29.
pub fn handle(cmd: &str, args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Option<CmdResult> {
    if !COMMAND_NAMES.contains(&cmd) && !EXTRA_COMMAND_NAMES.contains(&cmd) {
        return None;
    }
    commands::home::handle(cmd, args, replica, ctx)
        .or_else(|| commands::day::handle(cmd, args, replica, ctx))
        .or_else(|| commands::money::handle(cmd, args, replica, ctx))
        .or_else(|| commands::household::handle(cmd, args, replica, ctx)) // md-x-int-own-household
        .or_else(|| Some(CmdResult::not_built()))
}

/// The command name inside a command object: the pages put it under `cmd`, `type`, `name` or `command` (in that order of preference).
pub fn command_name(command: &Value) -> Option<&str> {
    ["cmd", "type", "name", "command"].iter().find_map(|key| command.get(*key).and_then(Value::as_str))
}
pub mod cycle;
