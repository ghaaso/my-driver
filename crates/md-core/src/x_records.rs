//! Owner unit: md-x-core-records
//! Module `x_records` of md-core: writes the domain records of md-x-record-kinds at the moment the action happens.
//! Each function builds the kind's envelope with the device's next sequence and previous hash, signs it through the
//! `SecureKeyStore` port and applies it through `HouseholdStore::apply`, so it is in the local log and goes out with the next sync.
//! Role rule (ARCH item 11, ADR-009 AD-8 conflicts 5 and 7): a driver device writes only its own evidence; the owner-only
//! kinds are refused on a driver device, and duty and face-check records on an owner device, before anything is signed. Final pay is computed here by `settle`, never taken as a figure.

use md_attendance::duty::{DutyKind, DutyRecord, DutyStarted};
use md_attendance::geofence::{ArrivalWarning, Bssid, Fix as DutyFix};
use md_attendance::rules::RuleSet;
use md_attendance::x_record_kinds::{DutyEnded, ShiftPlanPublished};
use md_face::x_record_kinds::FaceCheckResult;
use md_flags::packages::EvidencePackage;
use md_flags::x_record_kinds::{FlagClosed, FlagRaised};
use md_ledger::final_pay::{FinalInput, settle};
use md_ledger::pay::PayError;
use md_ledger::x_record_kinds::FinalPayRecord;
use md_records::cbor::CborError;
use md_records::chain::GENESIS;
use md_records::envelope::{AuthorId, Envelope, EnvelopeError, Fix, KeyId, TimeFields};
use md_records::kind::RecordKind;
use md_records::ports::Store;
use md_types::geometry::{LatLon, Metres};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;

use crate::ports::{SecureKeyStore, SecureKeyStoreError};
use crate::session::SessionError;
use crate::store::{Committed, HouseholdStore};

/// Which kind of phone this is; it decides which records the device may write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceRole {
    Driver,
    Owner,
}

/// Who writes: the device, its household, its author and key, and the role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Actor {
    pub role: DeviceRole,
    pub device: DeviceId,
    pub household: HouseholdId,
    pub author: AuthorId,
    pub key: KeyId,
    pub rule_version: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RecordWriteError {
    #[error("a {role:?} device may not write {what}")]
    RoleRefused { role: DeviceRole, what: &'static str },
    #[error("the key store refused: {0}")]
    Key(SecureKeyStoreError),
    #[error("the record is invalid: {0}")]
    Envelope(EnvelopeError),
    #[error("the record could not be encoded: {0}")]
    Cbor(CborError),
    #[error("the final pay could not be computed: {0}")]
    Pay(PayError),
    #[error("the log refused: {0}")]
    Log(Box<SessionError>),
    #[error("the device's last record {0:?} is missing from the store")]
    MissingLast(RecordId),
    #[error("a duty bssid is not valid")]
    Bssid,
}

/// Accuracy written when a duty fix has none: a worst-case 65 km, so a missing figure never claims precision.
/// shortcut: a fixed worst case, replace if the wire form gains an optional accuracy.
const UNKNOWN_ACCURACY_M: u32 = 65_535;

pub(crate) fn log(e: SessionError) -> RecordWriteError {
    RecordWriteError::Log(Box::new(e))
}

/// Builds, signs and encodes the next record of this device's chain; nothing is written.
pub(crate) fn build<S: Store, K: SecureKeyStore, R: RecordKind>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    place: Option<Fix>,
    kind: &R,
    user_auth: bool,
) -> Result<Vec<u8>, RecordWriteError> {
    let raw = store.store();
    let (seq, prev_hash, lamport) = match raw.last_seq(a.device).map_err(|e| log(SessionError::Store(e)))? {
        None => (Seq::new(1), GENESIS, 1),
        Some(last) => {
            let id = RecordId::new(a.device, last);
            let bytes = raw.get(id).map_err(|e| log(SessionError::Store(e)))?.ok_or(RecordWriteError::MissingLast(id))?;
            let prev = Envelope::decode(&bytes).map_err(RecordWriteError::Envelope)?;
            (Seq::new(last.get() + 1), prev.hash().map_err(RecordWriteError::Cbor)?, prev.lamport + 1)
        }
    };
    let mut env = Envelope::new(RecordId::new(a.device, seq), lamport, prev_hash, a.household, a.author, a.key, a.rule_version, times, place, None, kind)
        .map_err(RecordWriteError::Envelope)?;
    env.signature = keys.sign(&env.signing_bytes().map_err(RecordWriteError::Cbor)?, user_auth).map_err(RecordWriteError::Key)?;
    env.encode().map_err(RecordWriteError::Cbor)
}

pub(crate) fn refuse_unless(a: &Actor, allowed: bool, what: &'static str) -> Result<(), RecordWriteError> {
    if allowed || a.role == DeviceRole::Owner { Ok(()) } else { Err(RecordWriteError::RoleRefused { role: a.role, what }) }
}

/// Mirror rule: duty and face-check records are the driver's own evidence (MOV-001, FACE-11), so an owner device is refused.
pub(crate) fn refuse_owner(a: &Actor, what: &'static str) -> Result<(), RecordWriteError> {
    if a.role == DeviceRole::Owner { Err(RecordWriteError::RoleRefused { role: a.role, what }) } else { Ok(()) }
}

fn place_of(f: &DutyFix) -> Fix {
    Fix { position: f.pos, accuracy: f.accuracy.unwrap_or(Metres::new(UNKNOWN_ACCURACY_M)) }
}

pub(crate) fn write<S: Store, K: SecureKeyStore, R: RecordKind>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    place: Option<Fix>,
    kind: &R,
    user_auth: bool,
) -> Result<Committed, RecordWriteError> {
    let bytes = build(a, store, keys, times, place, kind, user_auth)?;
    store.apply(&bytes).map_err(log)
}

/// The kind of a duty start from plain parts (what the phone shell hands over); `warning` is (distance, radius); the bssid is six colon-separated hex pairs.
pub fn duty_started_kind(
    at: Timestamp,
    pos: LatLon,
    accuracy: Option<Metres>,
    is_mock: bool,
    bssid: Option<&str>,
    warning: Option<(Metres, Metres)>,
) -> Result<DutyStarted, RecordWriteError> {
    let bssid = bssid.map(|b| Bssid::parse(b).map_err(|_| RecordWriteError::Bssid)).transpose()?;
    Ok(DutyStarted { record: DutyRecord { kind: DutyKind::Start, at, fix: DutyFix { at, pos, accuracy, is_mock, bssid } }, warning: warning.map(|(distance, radius)| ArrivalWarning { distance, radius }) })
}

/// Driver: duty started. Builds and signs only; the caller applies the bytes (the phone app applies them through its session so an upload is queued).
pub fn build_duty_started<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    duty: &DutyStarted,
) -> Result<Vec<u8>, RecordWriteError> {
    refuse_owner(a, "duty started")?;
    build(a, store, keys, times, Some(place_of(&duty.record.fix)), duty, false)
}

/// Driver: duty started.
pub fn duty_started<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    duty: &DutyStarted,
) -> Result<Committed, RecordWriteError> {
    refuse_owner(a, "duty started")?;
    write(a, store, keys, times, Some(place_of(&duty.record.fix)), duty, false)
}

/// Driver: duty ended.
pub fn duty_ended<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    ended: &DutyEnded,
) -> Result<Committed, RecordWriteError> {
    refuse_owner(a, "duty ended")?;
    write(a, store, keys, times, Some(place_of(&ended.record.fix)), ended, false)
}

/// Driver: the result of a face check.
pub fn face_check_result<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    result: &FaceCheckResult,
) -> Result<Committed, RecordWriteError> {
    refuse_owner(a, "a face-check result")?;
    write(a, store, keys, times, None, result, false)
}

/// Owner: the shift plan published.
pub fn shift_plan_published<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    rules: RuleSet,
) -> Result<Committed, RecordWriteError> {
    refuse_unless(a, false, "a shift plan")?;
    write(a, store, keys, times, None, &ShiftPlanPublished(rules), false)
}

/// Owner: a flag raised.
pub fn flag_raised<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    flag: &FlagRaised,
) -> Result<Committed, RecordWriteError> {
    refuse_unless(a, false, "a raised flag")?;
    write(a, store, keys, times, None, flag, false)
}

/// Owner: a flag closed (a flag confirmation: the key store asks for user authentication).
pub fn flag_closed<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    flag: &FlagClosed,
) -> Result<Committed, RecordWriteError> {
    refuse_unless(a, false, "a closed flag")?;
    write(a, store, keys, times, None, flag, true)
}

/// Owner: the evidence package of a flag.
pub fn evidence_package<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    package: &EvidencePackage,
) -> Result<Committed, RecordWriteError> {
    refuse_unless(a, false, "an evidence package")?;
    write(a, store, keys, times, None, package, false)
}

/// Owner: final pay. The figure is `settle(input)`, never a caller's number; money asks for user authentication.
pub fn final_pay<S: Store, K: SecureKeyStore>(
    a: &Actor,
    store: &HouseholdStore<S>,
    keys: &K,
    times: TimeFields,
    input: FinalInput,
) -> Result<Committed, RecordWriteError> {
    refuse_unless(a, false, "final pay")?;
    let pay = settle(&input).map_err(RecordWriteError::Pay)?;
    write(a, store, keys, times, None, &FinalPayRecord { input, pay }, true)
}
