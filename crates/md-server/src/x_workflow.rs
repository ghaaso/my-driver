//! Owner unit: md-x-core-workflow
//! The server's reader of the household's workflow records (WF-01, WF-22). It stores every workflow record and skips what it
//! cannot use (an unknown version, an undecodable payload, a device of the wrong role: counted, never refused), like the
//! evidence reader. One thing is refused at upload: an errand move that `check_errand_history` (`replay_errand` and the reason
//! rule) refuses against the errand's stored history, so nothing of that upload is stored. The owner reads answers and errand
//! states on `GET /v1/households/{id}/workflow`; the driver gets only the template and errand records (signed bytes) to merge.

use std::{collections::HashMap, sync::Arc};

use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use md_core::x_workflow::{check_errand_history, errand_from_record, errand_owner};
use md_core::x_records::DeviceRole;
use md_identity::roles::Role;
use md_records::{envelope::Envelope, kind::RecordKind};
use md_types::ids::{DeviceId, HouseholdId, RecordId};
use md_wire::codec;
use md_workflow::errands::{ErrandState, Reason};
use md_workflow::x_record_kinds::{ErrandTransition, InstanceAnswer, InstanceFinished, TemplatePublished};
use serde::Serialize;

use crate::edge::problem;
use crate::routes::{Api, Caller, ServerState};

#[derive(Serialize, Default)]
pub struct WorkflowView {
    pub templates: Vec<TemplateView>,
    pub answers: Vec<AnswerView>,
    pub finished: Vec<FinishedView>,
    pub errands: Vec<ErrandView>,
    /// Stored records the reader skipped and counts.
    pub skipped: usize,
}

#[derive(Serialize)]
pub struct TemplateView {
    pub template: String,
    pub version: u32,
    pub title: String,
    pub steps: usize,
}

#[derive(Serialize)]
pub struct AnswerView {
    pub instance: String,
    pub step: u32,
    pub kind: u8,
    pub value: i64,
}

#[derive(Serialize)]
pub struct FinishedView {
    pub instance: String,
    pub status: u8,
}

#[derive(Serialize)]
pub struct ErrandView {
    pub errand: String,
    pub state: u8,
    pub reason: Option<u8>,
}

#[derive(Serialize)]
struct DriverView {
    records: Vec<String>,
}

fn role_ok(role: Option<Role>, want: DeviceRole) -> bool {
    role == Some(if want == DeviceRole::Owner { Role::Owner } else { Role::Driver })
}

fn decoded<K: RecordKind>(env: &Envelope) -> Option<Result<K, ()>> {
    // A newer or older version is stored and skipped without a count.
    (env.schema_version == K::SCHEMA_VERSION).then(|| env.payload_as::<K>().map_err(drop))
}

/// What the household's stored log says about its workflow; `roles` holds the household's devices.
pub fn read_workflow(envs: &[Envelope], roles: &HashMap<DeviceId, Role>) -> WorkflowView {
    let mut out = WorkflowView::default();
    let mut histories: HashMap<u128, Vec<(ErrandState, Option<Reason>)>> = HashMap::new();
    let hex = |n: u128| codec::id_to_hex(n);
    for env in envs {
        let role = roles.get(&env.id.device()).copied();
        let mut skip = || out.skipped += 1;
        if env.tag == TemplatePublished::TAG {
            match decoded::<TemplatePublished>(env) {
                Some(Ok(t)) if role_ok(role, DeviceRole::Owner) => out.templates.push(TemplateView { template: hex(t.template.as_u128()), version: t.version, title: t.title, steps: t.steps.len() }),
                Some(_) => skip(),
                None => {}
            }
        } else if env.tag == InstanceAnswer::TAG {
            match decoded::<InstanceAnswer>(env) {
                Some(Ok(a)) if role_ok(role, DeviceRole::Driver) => out.answers.push(AnswerView { instance: hex(a.instance.as_u128()), step: a.step, kind: a.kind, value: a.value }),
                Some(_) => skip(),
                None => {}
            }
        } else if env.tag == InstanceFinished::TAG {
            match decoded::<InstanceFinished>(env) {
                Some(Ok(f)) if role_ok(role, DeviceRole::Driver) => out.finished.push(FinishedView { instance: hex(f.instance.as_u128()), status: f.status }),
                Some(_) => skip(),
                None => {}
            }
        } else if env.tag == ErrandTransition::TAG {
            match decoded::<ErrandTransition>(env) {
                Some(Ok(t)) => {
                    let ok = role_ok(role, errand_owner(t.state));
                    let moved = errand_from_record(&t).ok().filter(|_| ok).and_then(|(id, e)| {
                        let h = histories.entry(id.as_u128()).or_default();
                        h.push((e.state, e.reason));
                        if check_errand_history(h).is_ok() { Some(()) } else { h.pop(); None }
                    });
                    if moved.is_none() {
                        skip();
                    }
                }
                Some(Err(())) => skip(),
                None => {}
            }
        }
    }
    for (errand, h) in &histories {
        if let Some((state, reason)) = h.last() {
            out.errands.push(ErrandView { errand: hex(*errand), state: state_number(*state), reason: reason.map(reason_number) });
        }
    }
    out.errands.sort_by(|a, b| a.errand.cmp(&b.errand));
    out
}

fn state_number(s: ErrandState) -> u8 {
    md_core::x_workflow::state_code(s)
}

fn reason_number(r: Reason) -> u8 {
    md_core::x_workflow::reason_code(r)
}

/// True when an upload carries an errand move the stored history refuses (the whole upload is then refused, nothing stored).
/// A record already stored (a retry) is not checked again.
pub async fn errand_refused(state: &dyn ServerState, household: HouseholdId, upload: &[Envelope]) -> Result<bool, crate::routes::ApiError> {
    if !upload.iter().any(|r| r.tag == ErrandTransition::TAG) {
        return Ok(false);
    }
    let stored = state.records(household).await?;
    let known: std::collections::HashSet<RecordId> = stored.iter().map(|e| e.id).collect();
    let mut histories: HashMap<u128, Vec<(ErrandState, Option<Reason>)>> = HashMap::new();
    for env in stored.iter().chain(upload.iter().filter(|r| !known.contains(&r.id))).filter(|e| e.tag == ErrandTransition::TAG) {
        let fresh = !known.contains(&env.id);
        let Some(decoded) = decoded::<ErrandTransition>(env) else { continue };
        let Ok(rec) = decoded else {
            if fresh { return Ok(true) } else { continue }
        };
        let Ok((id, e)) = errand_from_record(&rec) else {
            if fresh { return Ok(true) } else { continue }
        };
        let h = histories.entry(id.as_u128()).or_default();
        h.push((e.state, e.reason));
        if check_errand_history(h).is_err() {
            if fresh {
                return Ok(true);
            }
            h.pop();
        }
    }
    Ok(false)
}

/// `GET /v1/households/{id}/workflow`: the owner reads answers and errand states; a driver device gets the template and errand
/// records to merge on its phone. Anyone else is refused.
pub async fn workflow(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> Response {
    let Ok(household) = codec::household_id_from_hex(&h) else { return problem(StatusCode::BAD_REQUEST, "bad-request", "Malformed household id") };
    if household != caller.household {
        return problem(StatusCode::FORBIDDEN, "forbidden", "Not allowed for this caller");
    }
    let envs = match api.state.records(household).await {
        Ok(e) => e,
        Err(e) => return e.into_response(),
    };
    let mut roles = HashMap::new();
    for d in envs.iter().map(|e| e.id.device()).collect::<std::collections::BTreeSet<_>>() {
        if let Some(r) = api.directory.device_role(household, d).await {
            roles.insert(d, r);
        }
    }
    match caller.role {
        Role::Owner => Json(read_workflow(&envs, &roles)).into_response(),
        Role::Driver => {
            let records = envs
                .iter()
                .filter(|e| e.tag == TemplatePublished::TAG || e.tag == ErrandTransition::TAG)
                .filter_map(|e| e.encode().ok())
                .map(|b| codec::b64_encode(&b))
                .collect();
            Json(DriverView { records }).into_response()
        }
        _ => problem(StatusCode::FORBIDDEN, "forbidden", "Not allowed for this caller"),
    }
}
