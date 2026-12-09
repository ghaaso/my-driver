//! Owner unit: md-x-core-pay
//! The server's side of the pay book (PAY-006, PAY-026, PAY-038, PAY-044). It stores pay records like any other and reads
//! three kinds of the household log: the owner device's `PayBookTransaction` chain (hashes recomputed; a break is refused),
//! the driver device's `StatementAnswer` ("Not confirmed" gives one digest item) and `MismatchEvent` (one integrity flag for
//! the owner). A record of a device with the wrong role, or a known kind that does not decode, is skipped and counted, never
//! trusted; a newer version is stored and skipped without a count (the evidence reader's rule).

use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use md_core::x_pay::{PayWriteError, verify_chain};
use md_identity::roles::Role;
use md_ledger::x_record_kinds_2::{MismatchEvent, PayBookTransaction, StatementAnswer};
use md_notify::tiers::Kind;
use md_records::{envelope::Envelope, kind::RecordKind};
use md_types::ids::{DeviceId, RecordId};
use md_wire::codec;

use crate::{
    edge::problem,
    routes::{
        Api, ApiError, Caller,
        flags::{EvidenceNotice, RecordEvidence, Skipped},
    },
};

const MISMATCH_BODY: &str = "The pay check on the driver's phone found a different figure than the signed pay run.";
const STATEMENT_BODY: &str = "The driver did not confirm a period statement.";
const WRONG_ROLE: &str = "signed by a device of the wrong role";
const BAD_PAYLOAD: &str = "the payload does not decode";
const BROKEN: &str = "its pay-book chain is broken";

/// The record's payload as kind `K` when a device of role `want` signed it: `Ok(None)` for a newer version (stored, skipped).
fn take<K: RecordKind>(rec: &Envelope, role: Option<Role>, want: Role) -> Result<Option<K>, &'static str> {
    if role != Some(want) {
        return Err(WRONG_ROLE);
    }
    match rec.schema_version.cmp(&K::SCHEMA_VERSION) {
        std::cmp::Ordering::Greater => Ok(None),
        std::cmp::Ordering::Less => Err("an older version with no reader"),
        std::cmp::Ordering::Equal => rec.payload_as::<K>().map(Some).map_err(|_| BAD_PAYLOAD),
    }
}

/// The pay-book chains of the log, by posting device: `(record, transaction)` sorted by sequence; only owner devices' records.
fn chains(envs: &[Envelope], roles: &HashMap<DeviceId, Role>, skipped: &mut Vec<Skipped>) -> BTreeMap<DeviceId, Vec<(RecordId, PayBookTransaction)>> {
    let mut out: BTreeMap<DeviceId, Vec<(RecordId, PayBookTransaction)>> = BTreeMap::new();
    for rec in envs.iter().filter(|r| r.tag == PayBookTransaction::TAG) {
        match take::<PayBookTransaction>(rec, roles.get(&rec.id.device()).copied(), Role::Owner) {
            Ok(Some(tx)) => out.entry(rec.id.device()).or_default().push((rec.id, tx)),
            Ok(None) => {}
            Err(why) => skipped.push(Skipped { record: rec.id, why }),
        }
    }
    out.values_mut().for_each(|c| c.sort_by_key(|(_, t)| t.sequence));
    out
}

/// Adds what the pay records of `envs` call for to `out` (the flag pass reads it with the rest of the evidence).
pub fn extend_evidence(out: &mut RecordEvidence, envs: &[Envelope], roles: &HashMap<DeviceId, Role>) {
    for rec in envs {
        let role = roles.get(&rec.id.device()).copied();
        let driver = rec.id.device();
        let result = if rec.tag == StatementAnswer::TAG {
            take::<StatementAnswer>(rec, role, Role::Driver).map(|k| {
                if let Some(k) = k.filter(|k| !k.confirmed) {
                    let key = format!("statement:{}:{}:{}:{}", driver.as_u128(), k.period_start.unix_millis(), k.period_end.unix_millis(), k.statement.iter().take(8).map(|b| format!("{b:02x}")).collect::<String>());
                    out.notices.push(EvidenceNotice { kind: Kind::PaymentUnanswered, driver, key, body: STATEMENT_BODY });
                }
            })
        } else if rec.tag == MismatchEvent::TAG {
            take::<MismatchEvent>(rec, role, Role::Driver).map(|k| {
                if let Some(k) = k {
                    let key = format!("paymismatch:{}:{}", driver.as_u128(), k.run.as_u128());
                    out.notices.push(EvidenceNotice { kind: Kind::HardIntegrityFlag, driver, key, body: MISMATCH_BODY });
                }
            })
        } else {
            Ok(())
        };
        if let Err(why) = result {
            out.skipped.push(Skipped { record: rec.id, why });
        }
    }
    let mut skipped = Vec::new();
    for (device, chain) in chains(envs, roles, &mut skipped) {
        let txs: Vec<PayBookTransaction> = chain.iter().map(|(_, t)| t.clone()).collect();
        if let Err(PayWriteError::ChainBroken { sequence, .. }) = verify_chain(device, &txs)
            && let Some((id, _)) = chain.iter().find(|(_, t)| t.sequence == sequence)
        {
            skipped.push(Skipped { record: *id, why: BROKEN });
        }
    }
    out.skipped.extend(skipped);
}

/// `GET /v1/households/{household_id}/pay-book`: the household's pay-book records (the owner device's envelopes, as stored,
/// base64) for an owner or driver device of the household. The chain is recomputed first: a break is refused with 409 and
/// nothing is returned. The driver reads this projection of the log (the pay book), not the rest of it.
pub async fn pay_book(State(api): State<Arc<Api>>, Extension(caller): Extension<Caller>, Path(h): Path<String>) -> Result<Response, ApiError> {
    let Ok(household) = codec::household_id_from_hex(&h) else { return Ok(problem(StatusCode::BAD_REQUEST, "bad-request", "Malformed request")) };
    if household != caller.household {
        return Ok(problem(StatusCode::NOT_FOUND, "not-found", "No such resource"));
    }
    if !matches!(caller.role, Role::Owner | Role::Driver) {
        return Ok(problem(StatusCode::FORBIDDEN, "forbidden", "Not allowed for this caller"));
    }
    let envs = api.state.records(household).await?;
    let mut roles = HashMap::new();
    for device in envs.iter().filter(|e| e.tag == PayBookTransaction::TAG).map(|e| e.id.device()) {
        if let Some(role) = api.directory.device_role(household, device).await {
            roles.insert(device, role);
        }
    }
    let mut skipped = Vec::new();
    let chains = chains(&envs, &roles, &mut skipped);
    for (device, chain) in &chains {
        let txs: Vec<PayBookTransaction> = chain.iter().map(|(_, t)| t.clone()).collect();
        if verify_chain(*device, &txs).is_err() {
            return Ok(problem(StatusCode::CONFLICT, "pay-book-chain-broken", "The pay book's hash chain does not hold"));
        }
    }
    let mut records = Vec::new();
    for (id, _) in chains.values().flatten() {
        if let Some(env) = envs.iter().find(|e| e.id == *id) {
            let Ok(bytes) = env.encode() else { return Ok(problem(StatusCode::INTERNAL_SERVER_ERROR, "internal", "Internal error")) };
            records.push(codec::b64_encode(&bytes));
        }
    }
    Ok(Json(serde_json::json!({ "records": records })).into_response())
}
