//! Owner unit: md-x-core-consent
//! The consent exports of md-ffi (PRV-005, PRV-006, PRV-017..019, PRV-024, PRV-025, PROF-002): thin calls into
//! `md_core::x_consent`. Each write builds the record (next sequence, previous hash, signed by the shell's key store) from the
//! session's store and applies it through the session, so an upload is queued; `true` when it was new. Every input is
//! untrusted: ids are 16 big-endian bytes, codes are range-checked, byte lists are capped, and a refusal is an error value.

use std::sync::Arc;

use md_core::x_consent::{self as cx, BreachRecord, Date, Decision, Purpose};
use md_core::x_records::{Actor, DeviceRole};
use md_records::envelope::{AuthorId, KeyId, TimeFields};
use md_types::ids::{DeviceId, HouseholdId};
use md_types::time::Timestamp;

use crate::bindings::{FfiActor, FfiDeviceRole, FfiTimes, MAX_RECORD_BYTES, MAX_REPLAY_RECORDS, Session};
use crate::bridge::{SecureKeyStoreBridge, SecureKeyStoreFfi};
use crate::errors::{FfiError, cap, guard};

pub(crate) fn bad(msg: impl std::fmt::Display) -> FfiError {
    FfiError::InvalidInput(msg.to_string())
}

pub(crate) fn core_err(e: impl std::fmt::Display) -> FfiError {
    FfiError::Core(cap(e.to_string()))
}

pub(crate) fn id128(bytes: &[u8]) -> Result<u128, FfiError> {
    let b: [u8; 16] = bytes.try_into().map_err(|_| bad(format!("an id is 16 bytes, got {}", bytes.len())))?;
    Ok(u128::from_be_bytes(b))
}

pub(crate) fn actor(a: &FfiActor) -> Result<Actor, FfiError> {
    Ok(Actor {
        role: match a.role {
            FfiDeviceRole::Driver => DeviceRole::Driver,
            FfiDeviceRole::Owner => DeviceRole::Owner,
        },
        device: DeviceId::from_u128(id128(&a.device)?),
        household: HouseholdId::from_u128(id128(&a.household)?),
        author: AuthorId(id128(&a.author)?),
        key: KeyId(a.key_id),
        rule_version: a.rule_version,
    })
}

pub(crate) fn times(t: &FfiTimes) -> Result<TimeFields, FfiError> {
    Ok(TimeFields { elapsed_realtime_ms: t.elapsed_realtime_ms, boot_id: id128(&t.boot_id)?, wall: Timestamp::from_unix_millis(t.wall_unix_ms), gnss: None, last_anchor: None })
}

pub(crate) fn records_in(records: &[Vec<u8>]) -> Result<(), FfiError> {
    if records.len() > MAX_REPLAY_RECORDS {
        return Err(bad(format!("at most {MAX_REPLAY_RECORDS} records")));
    }
    if records.iter().any(|r| r.len() > MAX_RECORD_BYTES) {
        return Err(bad(format!("a record is at most {MAX_RECORD_BYTES} bytes")));
    }
    Ok(())
}

/// What an export holds, as text.
#[derive(uniffi::Record)]
pub struct FfiExport {
    pub json: String,
    pub csv: String,
    pub summary: String,
}

pub(crate) fn out(e: cx::Export) -> FfiExport {
    FfiExport { json: e.json, csv: e.csv, summary: e.summary }
}

/// Builds with `f`, then applies the bytes through the session.
pub(crate) fn write(
    session: &Session,
    keys: Arc<dyn SecureKeyStoreFfi>,
    actor_of: &FfiActor,
    times_of: &FfiTimes,
    f: impl FnOnce(&Actor, &md_core::store::HouseholdStore<crate::bindings::SharedStore>, &SecureKeyStoreBridge, TimeFields) -> Result<Vec<u8>, FfiError>,
) -> Result<bool, FfiError> {
    let (a, t) = (actor(actor_of)?, times(times_of)?);
    let bytes = session.with_store(|store| f(&a, store, &SecureKeyStoreBridge::new(keys), t))?;
    session.apply(bytes)
}

/// Driver: a consent decision for a purpose (code 0 location .. 6 monitoring); `given` false withdraws it.
#[uniffi::export]
pub fn consent_decide(session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times_of: FfiTimes, purpose: u8, given: bool, at_unix_ms: i64) -> Result<bool, FfiError> {
    guard(|| {
        let p: Purpose = cx::purpose_of(purpose).map_err(bad)?;
        let d = if given { Decision::Given } else { Decision::Withdrawn };
        write(&session, keys, &actor_of, &times_of, |a, s, k, t| cx::build_consent(a, s, k, t, p, d, Timestamp::from_unix_millis(at_unix_ms)).map_err(core_err))
    })
}

/// Driver: signs the monitoring contract.
#[uniffi::export]
pub fn contract_sign(session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times_of: FfiTimes, at_unix_ms: i64) -> Result<bool, FfiError> {
    guard(|| write(&session, keys, &actor_of, &times_of, |a, s, k, t| cx::build_contract(a, s, k, t, Timestamp::from_unix_millis(at_unix_ms)).map_err(core_err)))
}

/// Driver: accepts the current terms.
#[uniffi::export]
pub fn terms_accept(session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times_of: FfiTimes, at_unix_ms: i64) -> Result<bool, FfiError> {
    guard(|| write(&session, keys, &actor_of, &times_of, |a, s, k, t| cx::build_terms(a, s, k, t, Timestamp::from_unix_millis(at_unix_ms)).map_err(core_err)))
}

/// Driver: withdraws monitoring consent: the entry, then the flag record the owner sees. `true` when both were new.
#[uniffi::export]
pub fn monitoring_withdraw(session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times_of: FfiTimes, at_unix_ms: i64, duty_active: bool) -> Result<bool, FfiError> {
    guard(|| {
        let at = Timestamp::from_unix_millis(at_unix_ms);
        let first = write(&session, keys.clone(), &actor_of, &times_of, |a, s, k, t| cx::build_consent(a, s, k, t, Purpose::Monitoring, Decision::Withdrawn, at).map_err(core_err))?;
        let second = write(&session, keys, &actor_of, &times_of, |a, s, k, t| cx::build_withdrawal_flag(a, s, k, t, at, duty_active).map_err(core_err))?;
        Ok(first && second)
    })
}

/// Driver: `Ok` when duty may start (consent given, contract signed, terms accepted); otherwise the refusal. Call before `write_duty_started`.
#[uniffi::export]
pub fn duty_start_check(session: Arc<Session>, actor_of: FfiActor, now_unix_ms: i64) -> Result<(), FfiError> {
    guard(|| {
        let a = actor(&actor_of)?;
        session.with_store(|s| cx::check_duty_start(&a, s, Timestamp::from_unix_millis(now_unix_ms))).map_err(core_err)
    })
}

/// Owner: records a breach detected at `detected_unix_ms`, with the time the notices went out once they have.
#[uniffi::export]
pub fn breach_record(session: Arc<Session>, keys: Arc<dyn SecureKeyStoreFfi>, actor_of: FfiActor, times_of: FfiTimes, detected_unix_ms: i64, notified_unix_ms: Option<i64>) -> Result<bool, FfiError> {
    guard(|| {
        let mut b = BreachRecord::open(Timestamp::from_unix_millis(detected_unix_ms)).map_err(bad)?;
        b.notified_at = notified_unix_ms.map(Timestamp::from_unix_millis);
        write(&session, keys, &actor_of, &times_of, |a, s, k, t| cx::build_breach(a, s, k, t, &b).map_err(core_err))
    })
}

/// The driver's own export (PRV-017): `records` are the device's own records; another device's record is refused.
#[uniffi::export]
pub fn driver_export(device: Vec<u8>, records: Vec<Vec<u8>>) -> Result<FfiExport, FfiError> {
    guard(|| {
        records_in(&records)?;
        cx::export_for_driver(DeviceId::from_u128(id128(&device)?), &records).map(out).map_err(core_err)
    })
}

/// The employer's household export (PRV-018): one household's records.
#[uniffi::export]
pub fn household_export(household: Vec<u8>, records: Vec<Vec<u8>>) -> Result<FfiExport, FfiError> {
    guard(|| {
        records_in(&records)?;
        cx::export_for_household(HouseholdId::from_u128(id128(&household)?), &records).map(out).map_err(core_err)
    })
}

/// Joining: `Ok` only for a date of birth that makes the driver 18 or older on `now_unix_ms` (PRV-025).
#[uniffi::export]
pub fn join_age_check(year: u16, month: u8, day: u8, now_unix_ms: i64) -> Result<(), FfiError> {
    guard(|| {
        let dob = Date::new(year, month, day).map_err(bad)?;
        cx::check_age(dob, Timestamp::from_unix_millis(now_unix_ms)).map_err(core_err)
    })
}
