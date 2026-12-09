//! Owner unit: md-x-server-access
//! What the server enforces where the phone app cannot skip it:
//! - PRV-024: a driver's `DutyStarted` is refused, with the whole upload refused and nothing stored, unless that driver
//!   device's own chain holds monitoring consent given, the signed contract and the accepted terms before it (records
//!   earlier in the same upload count);
//! - PRV-025: a driver enrolment carries a date of birth and is refused for a driver under 18 on the UTC date, before the
//!   invite is spent;
//! - PROF-010, UR-28, INT-16: an owner device's `NewDeviceApproval` adds the new device key to the household's devices and
//!   revokes the phone it replaces, but only with the owner's matching `NewDeviceChain` record (old device, new device, the
//!   head of the old chain as stored here) in the same upload or already stored; every check runs before anything is stored,
//!   the effect after the records are stored (the signature was verified by the log), and both are safe to repeat;
//! - PRV-017: the driver export covers the driver's replaced phones too, linked by owner-signed chain records only.

use std::collections::HashSet;

use axum::{http::StatusCode, response::Response};
use md_attendance::duty::DutyStarted;
use md_core::x_access::{DriverAgeError, DutyRefusal, driver_export_with_history};
use md_core::x_consent::{Date, DutyStartRefused, check_age, check_consent, consent_of};
use md_identity::{roles::Role, x_record_kinds::NewDeviceApproval};
use md_integrity::x_record_kinds::NewDeviceChain;
use md_records::{chain::GENESIS, envelope::Envelope, kind::RecordKind};
use md_store_pg::store::PgStore;
use md_types::{
    ids::{DeviceId, HouseholdId, RecordId},
    time::Timestamp,
};
use p256::ecdsa::VerifyingKey;

use crate::edge::problem;
use crate::routes::{Api, ApiError, Caller};

const BAD_RECORD: ApiError = ApiError(StatusCode::UNPROCESSABLE_ENTITY, "bad-record", "Record refused");
const APPROVAL_REFUSED: ApiError = ApiError(StatusCode::FORBIDDEN, "approval-refused", "A new phone can only be approved by an owner device of this household");
const DEVICE_CONFLICT: ApiError = ApiError(StatusCode::CONFLICT, "device-conflict", "The new phone cannot be added to this household");
const CHAIN_MISMATCH: ApiError = ApiError(
    StatusCode::CONFLICT,
    "chain-mismatch",
    "A phone replacement needs the matching chain record for the old phone's newest record; sync and approve again",
);
const UNREADABLE: ApiError = ApiError(StatusCode::FORBIDDEN, "consent-required", "Duty cannot start: consent, contract and terms cannot be confirmed");
const UNDER_18: ApiError = ApiError(StatusCode::FORBIDDEN, "driver-under-18", "A driver must be 18 or older to join");
const BAD_DATE: ApiError = ApiError(StatusCode::BAD_REQUEST, "bad-request", "Malformed request");

/// A new device an upload approved: its key, and the phone it replaces.
pub(crate) struct Approved {
    new: DeviceId,
    key: VerifyingKey,
    old: Option<DeviceId>,
}

fn why(e: &DutyStartRefused) -> ApiError {
    use DutyRefusal as R;
    let m = match e {
        DutyStartRefused::Consent(R::NoContract) => "Duty cannot start: the monitoring contract is not signed",
        DutyStartRefused::Consent(R::OldClause) => "Duty cannot start: the signed contract is an old version of the clause",
        DutyStartRefused::Consent(R::AcceptedLate) => "Duty cannot start: the contract was signed after the duty start",
        DutyStartRefused::Consent(R::NoConsent) => "Duty cannot start: monitoring consent is not given",
        DutyStartRefused::NoTerms => "Duty cannot start: the terms of use are not accepted",
        _ => "Duty cannot start: consent, contract and terms cannot be confirmed",
    };
    ApiError(StatusCode::FORBIDDEN, "consent-required", m)
}

/// Checks `records` (the upload of `caller`) before anything is stored. Returns the devices to add after the store.
pub(crate) async fn check_upload(api: &Api, household: HouseholdId, caller: &Caller, records: &[Envelope]) -> Result<Vec<Approved>, ApiError> {
    let duty = caller.role == Role::Driver && records.iter().any(|r| r.tag == DutyStarted::TAG);
    let approval = records.iter().any(|r| r.tag == NewDeviceApproval::TAG);
    if !duty && !approval {
        return Ok(Vec::new());
    }
    let stored = api.state.records(household).await?;
    let known: HashSet<RecordId> = stored.iter().map(|e| e.id).collect();
    if duty {
        duty_gate(&stored, &known, caller, records)?;
    }
    if approval { approvals(api, household, caller, &stored, &known, records).await } else { Ok(Vec::new()) }
}

/// PRV-024: every new `DutyStarted` has consent, contract and terms before it in the same device's chain.
fn duty_gate(stored: &[Envelope], known: &HashSet<RecordId>, caller: &Caller, records: &[Envelope]) -> Result<(), ApiError> {
    let mut chain: Vec<&Envelope> = stored.iter().filter(|e| e.id.device() == caller.device).collect();
    chain.extend(records.iter().filter(|r| r.id.device() == caller.device && !known.contains(&r.id)));
    chain.sort_by_key(|e| e.id.seq());
    for (i, env) in chain.iter().enumerate().filter(|(_, e)| e.tag == DutyStarted::TAG && !known.contains(&e.id)) {
        let started = env.payload_as::<DutyStarted>().map_err(|_| BAD_RECORD)?;
        let before: Vec<Envelope> = chain.iter().take(i).map(|e| (*e).clone()).collect();
        let state = consent_of(&before).map_err(|_| UNREADABLE)?;
        check_consent(&state, started.record.at).map_err(|e| why(&e))?;
    }
    Ok(())
}

/// The hash of the newest stored record of `device`; `GENESIS` when it has none.
fn stored_head(stored: &[Envelope], device: DeviceId) -> Result<[u8; 32], ApiError> {
    match stored.iter().filter(|e| e.id.device() == device).max_by_key(|e| e.id.seq()) {
        Some(last) => last.hash().map_err(|_| BAD_RECORD),
        None => Ok(GENESIS),
    }
}

async fn approvals(api: &Api, household: HouseholdId, caller: &Caller, stored: &[Envelope], known: &HashSet<RecordId>, records: &[Envelope]) -> Result<Vec<Approved>, ApiError> {
    let mut out = Vec::new();
    for env in records.iter().filter(|r| r.tag == NewDeviceApproval::TAG && !known.contains(&r.id)) {
        if caller.role != Role::Owner || env.household != household {
            return Err(APPROVAL_REFUSED);
        }
        let a = env.payload_as::<NewDeviceApproval>().map_err(|_| BAD_RECORD)?;
        let key = VerifyingKey::from_sec1_bytes(&a.new_device_key).map_err(|_| BAD_RECORD)?;
        let new = DeviceId::from_u128(a.new_device);
        // A device the household already has is accepted only with the very key the approval names (it enrolled by invite).
        if api.directory.device_role(household, new).await.is_some() && api.directory.device_key(household, new).await != Some(key) {
            return Err(DEVICE_CONFLICT);
        }
        let old = a.old_device.map(DeviceId::from_u128);
        if let Some(old) = old {
            if api.directory.device_role(household, old).await != Some(Role::Driver) || api.directory.device_key(household, old).await.is_none() {
                return Err(DEVICE_CONFLICT);
            }
            let head = stored_head(stored, old)?;
            let linked = |e: &Envelope| {
                e.tag == NewDeviceChain::TAG
                    && e.id.device() == caller.device
                    && e.payload_as::<NewDeviceChain>().is_ok_and(|c| c.old_device == old.as_u128() && c.new_device == new.as_u128() && c.old_head == head)
            };
            if !records.iter().chain(stored.iter()).any(linked) {
                return Err(CHAIN_MISMATCH);
            }
        }
        out.push(Approved { new, key, old });
    }
    Ok(out)
}

/// After the records are stored: the new devices join the household and the replaced phones are revoked. Repeating it changes nothing.
pub(crate) async fn apply_approvals(api: &Api, household: HouseholdId, approved: &[Approved]) -> Result<(), ApiError> {
    for a in approved {
        if !api.directory.add_device(household, a.new, a.key).await {
            return Err(DEVICE_CONFLICT);
        }
        if let Some(old) = a.old {
            api.directory.revoke(household, old).await; // false when it was already revoked: a repeat
        }
    }
    Ok(())
}

/// PostgreSQL side of `Directory::add_device`: enrols a driver device; true when it is now an active device with this key.
pub(crate) async fn pg_add_device(store: &PgStore, household: HouseholdId, device: DeviceId, key: &VerifyingKey) -> bool {
    let sec1 = key.to_sec1_bytes();
    if let Ok(Some(row)) = store.active_device(household, device).await {
        return row.role == "driver" && row.public_key == sec1.as_ref();
    }
    store.enrol_device(household, device, "driver", &sec1).await.is_ok()
}

fn digits(s: &str) -> Option<u32> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) { None } else { s.parse().ok() }
}

/// PRV-025: `dob` is `YYYY-MM-DD`; refused for a driver under 18 on the UTC date of `now_ms`, or for a text that is no date.
pub fn check_driver_age(dob: &str, now_ms: i64) -> Result<(), ApiError> {
    let (y, m, d) = (dob.get(0..4).and_then(digits), dob.get(5..7).and_then(digits), dob.get(8..10).and_then(digits));
    let shaped = dob.len() == 10 && dob.get(4..5) == Some("-") && dob.get(7..8) == Some("-");
    let (Some(y), Some(m), Some(d), true) = (y, m, d, shaped) else { return Err(BAD_DATE) };
    let date = Date::new(u16::try_from(y).map_err(|_| BAD_DATE)?, u8::try_from(m).map_err(|_| BAD_DATE)?, u8::try_from(d).map_err(|_| BAD_DATE)?).map_err(|_| BAD_DATE)?;
    check_age(date, Timestamp::from_unix_millis(now_ms)).map_err(|e| match e {
        DriverAgeError::Under18 => UNDER_18,
        _ => BAD_DATE,
    })
}

/// PRV-017: the driver's export over the whole log: the device's own records and those of the phones it replaced.
pub(crate) async fn driver_export(api: &Api, household: HouseholdId, device: DeviceId, envs: &[Envelope]) -> Result<md_core::x_consent::Export, Response> {
    let internal = || problem(StatusCode::INTERNAL_SERVER_ERROR, "internal", "Internal error");
    let mut owners = Vec::new();
    for d in envs.iter().map(|e| e.id.device()).collect::<std::collections::BTreeSet<_>>() {
        if api.directory.device_role(household, d).await == Some(Role::Owner) {
            owners.push(d);
        }
    }
    let encoded: Vec<Vec<u8>> = envs.iter().map(Envelope::encode).collect::<Result<_, _>>().map_err(|_| internal())?;
    driver_export_with_history(device, &owners, &encoded).map_err(|_| internal())
}
