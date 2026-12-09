//! Owner unit: md-x-int-drv-skel
//! The duty-side driver commands (K-D2): join (answered by the host, which calls `enrol`), send_profile, permission_answer,
//! consent_decide, contract_sign, face_enrol, duty_start, duty_end, trip_answer, place_add, parking_photo, errand_step, fuel_record,
//! odometer_record, checklist_answer, checklist_finish, face_check, emergency. Skeleton: answers `None` so `handle` falls through to
//! `not_built`. md-x-int-drv-duty fills it.

use serde_json::Value;

use crate::CmdResult;
use crate::replica::{CommandCtx, DriverReplica};

/// The answer of `cmd` when this module builds it, `None` otherwise.
pub fn handle(_cmd: &str, _args: &Value, _replica: &DriverReplica, _ctx: &mut CommandCtx) -> Option<CmdResult> {
    None
}
