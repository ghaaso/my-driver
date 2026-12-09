//! md-driver: the driver's read models (`DriverReplica`) and the two entry points the driver UI calls, `query` (K1) and `handle` (K2).
//! Compiled into the phone library beside md-owner. Skeleton of unit md-x-int-drv-skel (contract K-D6 of docs/plan/INTEGRATION-PLAN.md
//! section 17.2): the API mirrors md-owner's (`crates/md-owner/src/lib.rs`), the view ids are DRIVER-UI K-D1 and the command names K-D2.
//! Every view answers `{"notBuilt":true}` and every command `not_built` until md-x-int-drv-duty and md-x-int-drv-money fill their
//! modules. This file and the module declarations below are fixed here.

use serde_json::{Value, json};

pub mod views {
    pub mod duty;
    pub mod money;
}

pub mod commands {
    pub mod duty;
    pub mod money;
}

pub mod fold_duty;
pub mod fold_money;
pub mod replica;

pub use replica::{CommandCtx, DriverReplica, Feeds, ReplicaError};

/// The 23 view ids the driver pages ask for (DRIVER-UI K-D1, `docs/design/DRIVER-UI.md:103`).
pub const VIEW_IDS: [&str; 23] = [
    "join",
    "profile",
    "status",
    "consent",
    "duty",
    "trip",
    "errand",
    "fuel",
    "checklist",
    "face-check",
    "pay",
    "pay-notice",
    "payment",
    "statement",
    "advance",
    "pay-book",
    "me",
    "progress",
    "rewards",
    "leave",
    "driving",
    "records",
    "details",
];

/// The 28 command names the driver pages send (DRIVER-UI K-D2, `docs/design/DRIVER-UI.md:104`).
pub const COMMAND_NAMES: [&str; 28] = [
    "join",
    "send_profile",
    "permission_answer",
    "consent_decide",
    "contract_sign",
    "face_enrol",
    "duty_start",
    "duty_end",
    "trip_answer",
    "place_add",
    "parking_photo",
    "errand_step",
    "fuel_record",
    "odometer_record",
    "checklist_answer",
    "checklist_finish",
    "face_check",
    "emergency",
    "notice_seen",
    "payment_answer",
    "statement_answer",
    "advance_request",
    "expense_record",
    "goal_answer",
    "leave_request",
    "payout_set",
    "consent_withdraw",
    "export",
];

/// The answer of a command (K2): `{"ok":bool,"error"?:string,"effects":[viewId...],"id"?:string,"queued"?:true}`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CmdResult {
    pub ok: bool,
    pub error: Option<String>,
    /// The view ids whose answers changed.
    pub effects: Vec<String>,
    pub id: Option<String>,
    /// True when the command was saved on the phone to be sent later (K-D2: "answers add `queued: true` when saved offline").
    pub queued: bool,
}

impl CmdResult {
    pub fn ok(effects: Vec<String>) -> Self {
        Self { ok: true, effects, ..Self::default() }
    }

    pub fn refused(error: &str) -> Self {
        Self { error: Some(error.to_owned()), ..Self::default() }
    }

    /// The answer for a command outside the built slice.
    pub fn not_built() -> Self {
        Self::refused("not_built")
    }

    pub fn with_id(mut self, id: &str) -> Self {
        self.id = Some(id.to_owned());
        self
    }

    pub fn with_queued(mut self) -> Self {
        self.queued = true;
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
        if self.queued {
            out["queued"] = json!(true);
        }
        out
    }
}

/// K1: the view object for `view`, `{"notBuilt":true}` for a known view the slice does not build yet, and `None` (the host answers
/// 404 `unknown_view`) for an id outside the 23.
pub fn query(view: &str, params: &Value, replica: &DriverReplica) -> Option<Value> {
    if !VIEW_IDS.contains(&view) {
        return None;
    }
    views::duty::query(view, params, replica)
        .or_else(|| views::money::query(view, params, replica))
        .or_else(|| Some(json!({ "notBuilt": true })))
}

/// K2: the answer of the command `cmd` (`args` is the whole command object as the page sent it): `not_built` for a known command the
/// slice does not build yet, and `None` for a name outside the 28.
pub fn handle(cmd: &str, args: &Value, replica: &DriverReplica, ctx: &mut CommandCtx) -> Option<CmdResult> {
    if !COMMAND_NAMES.contains(&cmd) {
        return None;
    }
    commands::duty::handle(cmd, args, replica, ctx)
        .or_else(|| commands::money::handle(cmd, args, replica, ctx))
        .or_else(|| Some(CmdResult::not_built()))
}

/// The command name inside a command object: the pages put it under `cmd`, `type`, `name` or `command` (in that order of preference).
pub fn command_name(command: &Value) -> Option<&str> {
    ["cmd", "type", "name", "command"].iter().find_map(|key| command.get(*key).and_then(Value::as_str))
}
