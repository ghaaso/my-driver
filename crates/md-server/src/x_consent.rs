//! Owner unit: md-x-core-consent
//! The server's consent routes, read from the stored household log (the server writes no household record):
//! `GET .../consent-flags` (owner only): one flag per monitoring withdrawal a driver device signed (PRV-006);
//! `GET .../exports/driver` (driver only): the export of the caller device's own records (PRV-017, no approval);
//! `GET .../exports/household` (owner only): the export of the household's records (PRV-018);
//! `GET .../breaches` (owner only): the breach records with their 72-hour deadline and whether it passed (PRV-019).
//! Role rules are deny by default: another role, another household or an unknown device is refused (403), and a withdrawal
//! signed by a device that is not a driver of the household is not a flag. Reads only, so the `Idempotency-Key` is not needed.

use std::sync::Arc;

use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use md_core::x_consent::{breaches, export_for_driver, export_for_household, withdrawals};
use md_identity::roles::Role;
use md_records::envelope::Envelope;
use md_types::ids::HouseholdId;
use md_wire::codec;

use crate::edge::problem;
use crate::routes::{Api, Caller};

type Res<T> = Result<T, Response>;

fn refused() -> Response {
    problem(StatusCode::FORBIDDEN, "forbidden", "Not allowed for this caller")
}

/// The household of the path if it is the caller's own and the caller has `role`.
fn household_for(caller: &Caller, hex: &str, role: Role) -> Res<HouseholdId> {
    let household = codec::household_id_from_hex(hex).map_err(|_| problem(StatusCode::BAD_REQUEST, "bad-request", "Malformed request"))?;
    if household != caller.household {
        return Err(problem(StatusCode::NOT_FOUND, "not-found", "No such resource"));
    }
    if caller.role == role { Ok(household) } else { Err(refused()) }
}

async fn log(api: &Api, household: HouseholdId) -> Res<Vec<Envelope>> {
    api.state.records(household).await.map_err(IntoResponse::into_response)
}

fn encoded(envs: &[&Envelope]) -> Res<Vec<Vec<u8>>> {
    envs.iter().map(|e| e.encode().map_err(|_| problem(StatusCode::INTERNAL_SERVER_ERROR, "internal", "Internal error"))).collect()
}

fn export_json(e: md_core::x_consent::Export) -> Response {
    Json(serde_json::json!({ "json": e.json, "csv": e.csv, "summary": e.summary })).into_response()
}

async fn consent_flags(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> Res<Response> {
    let household = household_for(&caller, &h, Role::Owner)?;
    let envs = log(&api, household).await?;
    let mut flags = Vec::new();
    for (id, w) in withdrawals(&envs) {
        if api.directory.device_role(household, id.device()).await == Some(Role::Driver) {
            flags.push(serde_json::json!({
                "record": format!("{}:{}", codec::id_to_hex(id.device().as_u128()), id.seq().get()),
                "driver": codec::id_to_hex(id.device().as_u128()),
                "purpose": "monitoring",
                "at_ms": w.flag.at.unix_millis(),
                "capture_until_duty_end": w.capture_until_duty_end,
            }));
        }
    }
    Ok(Json(serde_json::json!({ "flags": flags })).into_response())
}

async fn export_driver(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> Res<Response> {
    let household = household_for(&caller, &h, Role::Driver)?;
    let envs = log(&api, household).await?;
    let own: Vec<&Envelope> = envs.iter().filter(|e| e.id.device() == caller.device).collect();
    let out = export_for_driver(caller.device, &encoded(&own)?).map_err(|_| refused())?;
    Ok(export_json(out))
}

async fn export_household(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> Res<Response> {
    let household = household_for(&caller, &h, Role::Owner)?;
    let envs = log(&api, household).await?;
    let all: Vec<&Envelope> = envs.iter().collect();
    let out = export_for_household(household, &encoded(&all)?).map_err(|_| refused())?;
    Ok(export_json(out))
}

async fn breach_list(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> Res<Response> {
    let household = household_for(&caller, &h, Role::Owner)?;
    let now = (api.clock)();
    // Only the owner's devices write a breach record.
    let mut owner_envs = Vec::new();
    for e in log(&api, household).await? {
        if api.directory.device_role(household, e.id.device()).await == Some(Role::Owner) {
            owner_envs.push(e);
        }
    }
    let list: Vec<_> = breaches(&owner_envs)
        .into_iter()
        .map(|b| {
            serde_json::json!({
                "detected_at_ms": b.detected_at.unix_millis(),
                "notify_by_ms": b.notify_by.unix_millis(),
                "notified_at_ms": b.notified_at.map(|t| t.unix_millis()),
                "notified_in_time": b.notified_in_time(),
                "overdue": b.overdue(now),
            })
        })
        .collect();
    Ok(Json(serde_json::json!({ "breaches": list })).into_response())
}

/// The consent routes; merged into the authenticated router (bearer, caller and idempotency layers wrap them).
pub fn routes() -> Router<Arc<Api>> {
    Router::new()
        .route("/v1/households/{household_id}/consent-flags", get(consent_flags))
        .route("/v1/households/{household_id}/exports/driver", get(export_driver))
        .route("/v1/households/{household_id}/exports/household", get(export_household))
        .route("/v1/households/{household_id}/breaches", get(breach_list))
}
