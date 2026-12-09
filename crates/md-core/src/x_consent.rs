//! Owner unit: md-x-core-consent
//! Module `x_consent` of md-core: the phone's consent, contract, terms, withdrawal and breach records (PRV-005, PRV-006,
//! PRV-019, PRV-024, PROF-002), the duty-start gate that reads them (`may_start_duty` plus the accepted terms), and the
//! exports and the under-18 admission check (PRV-017, PRV-018, PRV-025). Every `build_*` builds, signs through the
//! `SecureKeyStore` and encodes the next record of this device's chain and writes nothing; the caller applies the bytes
//! (`HouseholdStore::apply` here, `Session::apply` in md-ffi, so an upload is queued). Role rule, before anything is
//! signed: consent, contract, terms and withdrawal are the driver's own (an owner device is refused); a breach record is the
//! owner's (a driver device is refused).

use md_consent::exports::{driver_export, household_export};
use md_consent::log::{ConsentLog, ConsentState};
pub use md_consent::log::Decision;
use md_consent::minors::{DriverAgeError, admit_driver};
pub use md_consent::minors::Date;
use md_consent::monitoring::{ContractRecord, DutyRefusal, MonitoringWithdrawal, WithdrawalFlag, may_start_duty};
pub use md_consent::notices::Purpose;
pub use md_consent::retention::BreachRecord;
pub use md_consent::x_consent::purpose_of;
use md_consent::x_consent::{self as wire, BreachNoticeRecord, ConvError};
use md_consent::x_record_kinds::{ConsentEntryRecord, ConsentWithdrawal, MonitoringContractSigned};
use md_identity::profile::{JoinItems, JoinRequest, ProfileError};
use md_identity::x_record_kinds::TermsAccepted;
use md_records::cbor::CborError;
use md_records::chain::GENESIS;
use md_records::envelope::{Envelope, TimeFields};
use md_records::kind::RecordKind;
use md_records::ports::Store;
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;

use crate::ports::SecureKeyStore;
use crate::session::SessionError;
use crate::store::HouseholdStore;
use crate::x_records::{Actor, DeviceRole, RecordWriteError};
use md_attendance::duty::DutyStarted;

pub use md_consent::exports::{Export, ExportRecord};

/// The terms of use a driver accepts at joining (PROF-002); bump the version when the text changes.
pub const TERMS_VERSION: u32 = 1;
pub const TERMS_TEXT: &str = "My Driver is used on the household's phones. You accept that your employer's household sees the records your phone writes while you are on duty.";

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConsentWriteError {
    #[error("{0}")]
    Write(RecordWriteError),
    #[error("this device's consent records are not valid: {0}")]
    Chain(ConvError),
    #[error("monitoring consent is not withdrawn on this device")]
    NotWithdrawn,
}

/// Why duty may not start.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DutyStartRefused {
    #[error("consent or contract: {0}")]
    Consent(DutyRefusal),
    #[error("the current terms are not accepted")]
    NoTerms,
    #[error("this device's records could not be read: {0}")]
    Unreadable(ConsentWriteError),
    #[error("{0}")]
    Write(RecordWriteError),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ExportError {
    #[error("a record could not be read: {0}")]
    Record(String),
    #[error("a driver export holds the driver's own records only")]
    NotOwn,
}

fn log_err(e: SessionError) -> ConsentWriteError {
    ConsentWriteError::Write(RecordWriteError::Log(Box::new(e)))
}

fn refuse(a: &Actor, role: DeviceRole, what: &'static str) -> Result<(), ConsentWriteError> {
    if a.role == role { Ok(()) } else { Err(ConsentWriteError::Write(RecordWriteError::RoleRefused { role: a.role, what })) }
}

/// Builds, signs and encodes the next record of this device's chain; nothing is written.
fn build<S: Store, K: SecureKeyStore, R: RecordKind>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, kind: &R) -> Result<Vec<u8>, ConsentWriteError> {
    let w = ConsentWriteError::Write;
    let raw = store.store();
    let (seq, prev_hash, lamport) = match raw.last_seq(a.device).map_err(|e| log_err(SessionError::Store(e)))? {
        None => (Seq::new(1), GENESIS, 1),
        Some(last) => {
            let id = RecordId::new(a.device, last);
            let bytes = raw.get(id).map_err(|e| log_err(SessionError::Store(e)))?.ok_or(w(RecordWriteError::MissingLast(id)))?;
            let prev = Envelope::decode(&bytes).map_err(|e| w(RecordWriteError::Envelope(e)))?;
            (Seq::new(last.get() + 1), prev.hash().map_err(|e: CborError| w(RecordWriteError::Cbor(e)))?, prev.lamport + 1)
        }
    };
    let mut env = Envelope::new(RecordId::new(a.device, seq), lamport, prev_hash, a.household, a.author, a.key, a.rule_version, times, None, None, kind)
        .map_err(|e| w(RecordWriteError::Envelope(e)))?;
    env.signature = keys.sign(&env.signing_bytes().map_err(|e| w(RecordWriteError::Cbor(e)))?, false).map_err(|e| w(RecordWriteError::Key(e)))?;
    env.encode().map_err(|e| w(RecordWriteError::Cbor(e)))
}

/// This device's own chain, oldest first (shortcut: a full read per call; index it when a chain grows past a few thousand records).
fn own_chain<S: Store>(a: &Actor, store: &HouseholdStore<S>) -> Result<Vec<Envelope>, ConsentWriteError> {
    let raw = store.store();
    let Some(last) = raw.last_seq(a.device).map_err(|e| log_err(SessionError::Store(e)))? else { return Ok(Vec::new()) };
    (1..=last.get())
        .map(|n| {
            let id = RecordId::new(a.device, Seq::new(n));
            let bytes = raw.get(id).map_err(|e| log_err(SessionError::Store(e)))?.ok_or(ConsentWriteError::Write(RecordWriteError::MissingLast(id)))?;
            Envelope::decode(&bytes).map_err(|e| ConsentWriteError::Write(RecordWriteError::Envelope(e)))
        })
        .collect()
}

/// What this device's chain says about consent: the log, the newest signed contract and whether the current terms are accepted.
pub struct DeviceConsent {
    pub log: ConsentLog,
    pub contract: Option<ContractRecord>,
    pub terms_accepted: bool,
}

pub fn consent_state<S: Store>(a: &Actor, store: &HouseholdStore<S>) -> Result<DeviceConsent, ConsentWriteError> {
    consent_of(&own_chain(a, store)?)
}

/// What a device's chain (oldest first) says about consent; the server reads the stored chain through this too (md-x-server-access).
pub fn consent_of(chain: &[Envelope]) -> Result<DeviceConsent, ConsentWriteError> {
    let (mut entries, mut contract, mut terms_accepted) = (Vec::new(), None, false);
    for env in chain {
        let bad = |_| ConsentWriteError::Chain(ConvError::Chain(0));
        if env.tag == ConsentEntryRecord::TAG {
            entries.push(env.payload_as::<ConsentEntryRecord>().map_err(bad)?);
        } else if env.tag == MonitoringContractSigned::TAG {
            contract = Some(wire::contract_of(&env.payload_as::<MonitoringContractSigned>().map_err(bad)?).map_err(ConsentWriteError::Chain)?);
        } else if env.tag == TermsAccepted::TAG {
            let t = env.payload_as::<TermsAccepted>().map_err(bad)?;
            terms_accepted |= t.version == TERMS_VERSION && t.text_hash == wire::text_hash(TERMS_TEXT);
        }
    }
    Ok(DeviceConsent { log: wire::log_from_records(&entries).map_err(ConsentWriteError::Chain)?, contract, terms_accepted })
}

/// Driver: a consent decision for one purpose, with the next event number of that purpose.
pub fn build_consent<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, purpose: Purpose, decision: Decision, at: Timestamp) -> Result<Vec<u8>, ConsentWriteError> {
    refuse(a, DeviceRole::Driver, "a consent decision")?;
    let mut log = consent_state(a, store)?.log;
    let event_no = log.entries().iter().rev().find(|e| e.purpose() == purpose).map_or(1, |e| e.event_no() + 1);
    log.append(purpose, decision, at, event_no).map_err(|e| ConsentWriteError::Chain(ConvError::Consent(e)))?;
    let rec = wire::entry_record(&log).ok_or(ConsentWriteError::Chain(ConvError::Chain(0)))?;
    build(a, store, keys, times, &rec)
}

/// Driver: signs the monitoring contract of the current clause.
pub fn build_contract<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, at: Timestamp) -> Result<Vec<u8>, ConsentWriteError> {
    refuse(a, DeviceRole::Driver, "a contract")?;
    build(a, store, keys, times, &wire::contract_signed(at))
}

/// Driver: accepts the current terms.
pub fn build_terms<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, at: Timestamp) -> Result<Vec<u8>, ConsentWriteError> {
    refuse(a, DeviceRole::Driver, "accepted terms")?;
    build(a, store, keys, times, &TermsAccepted { version: TERMS_VERSION, text_hash: wire::text_hash(TERMS_TEXT), at })
}

/// Driver, second record of a monitoring withdrawal (the first is `build_consent` with `Decision::Withdrawn` for
/// `Purpose::Monitoring`, applied before this is built): the owner-visible flag (PRV-006). Refused while consent is still given.
pub fn build_withdrawal_flag<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, at: Timestamp, duty_active: bool) -> Result<Vec<u8>, ConsentWriteError> {
    refuse(a, DeviceRole::Driver, "a withdrawal")?;
    if consent_state(a, store)?.log.state(Purpose::Monitoring) == ConsentState::Granted {
        return Err(ConsentWriteError::NotWithdrawn);
    }
    let w = MonitoringWithdrawal { flag: WithdrawalFlag { purpose: Purpose::Monitoring, at }, capture_until_duty_end: duty_active };
    build(a, store, keys, times, &wire::withdrawal_record(&w))
}

/// Both records of a monitoring withdrawal, applied one after the other (a phone without a session queue).
pub fn withdraw_monitoring<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, at: Timestamp, duty_active: bool) -> Result<(), ConsentWriteError> {
    let entry = build_consent(a, store, keys, times, Purpose::Monitoring, Decision::Withdrawn, at)?;
    store.apply(&entry).map_err(log_err)?;
    let flag = build_withdrawal_flag(a, store, keys, times, at, duty_active)?;
    store.apply(&flag).map_err(log_err)?;
    Ok(())
}

/// Owner: a breach record, opened at detection or updated with the time the notices went out (PRV-019).
pub fn build_breach<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, breach: &BreachRecord) -> Result<Vec<u8>, ConsentWriteError> {
    refuse(a, DeviceRole::Owner, "a breach record")?;
    build(a, store, keys, times, &wire::breach_record(breach))
}

/// PRV-024, PROF-002: duty starts only with monitoring consent given, the current contract signed before the start and the
/// current terms accepted. Anything unreadable refuses.
pub fn check_duty_start<S: Store>(a: &Actor, store: &HouseholdStore<S>, now: Timestamp) -> Result<(), DutyStartRefused> {
    check_consent(&consent_state(a, store).map_err(DutyStartRefused::Unreadable)?, now)
}

/// The same rule over what a chain says (`consent_of`).
pub fn check_consent(s: &DeviceConsent, now: Timestamp) -> Result<(), DutyStartRefused> {
    may_start_duty(s.contract.as_ref(), &s.log, now).map_err(DutyStartRefused::Consent)?;
    if s.terms_accepted { Ok(()) } else { Err(DutyStartRefused::NoTerms) }
}

/// Driver: the duty-start record, built only when `check_duty_start` passes.
pub fn build_duty_started_checked<S: Store, K: SecureKeyStore>(a: &Actor, store: &HouseholdStore<S>, keys: &K, times: TimeFields, duty: &DutyStarted) -> Result<Vec<u8>, DutyStartRefused> {
    check_duty_start(a, store, duty.record.at)?;
    crate::x_records::build_duty_started(a, store, keys, times, duty).map_err(DutyStartRefused::Write)
}

/// A driver's join request with the date of birth it carries; built only for a driver of 18 or older on `today` (PRV-025).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedJoinRequest {
    pub request: JoinRequest,
    pub date_of_birth: Date,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum JoinError {
    #[error("{0}")]
    Age(DriverAgeError),
    #[error("{0}")]
    Profile(ProfileError),
}

/// Calendar date (UTC) of an instant.
// shortcut: the age check uses the UTC date; the household's zone differs by hours, so the birthday itself can be a day early or late.
pub fn date_of(at: Timestamp) -> Result<Date, DriverAgeError> {
    let z = jiff::tz::Offset::UTC.to_datetime(jiff::Timestamp::from_millisecond(at.unix_millis()).map_err(|_| DriverAgeError::BadDate)?);
    Date::new(u16::try_from(z.year()).map_err(|_| DriverAgeError::BadDate)?, u8::try_from(z.month()).map_err(|_| DriverAgeError::BadDate)?, u8::try_from(z.day()).map_err(|_| DriverAgeError::BadDate)?)
}

/// PRV-025: a driver is admitted only if 18 or older on the day of `now`.
pub fn check_age(date_of_birth: Date, now: Timestamp) -> Result<(), DriverAgeError> {
    admit_driver(date_of_birth, date_of(now)?)
}

pub fn join_request(items: JoinItems, date_of_birth: Date, now: Timestamp) -> Result<DatedJoinRequest, JoinError> {
    check_age(date_of_birth, now).map_err(JoinError::Age)?;
    Ok(DatedJoinRequest { request: JoinRequest::new(items).map_err(JoinError::Profile)?, date_of_birth })
}

fn rows(records: &[Vec<u8>]) -> Result<Vec<Envelope>, ExportError> {
    records.iter().map(|b| Envelope::decode(b).map_err(|e| ExportError::Record(e.to_string()))).collect()
}

/// PRV-017: the driver's own export of the records of `device`; a record of another device is refused, never exported.
pub fn export_for_driver(device: DeviceId, records: &[Vec<u8>]) -> Result<Export, ExportError> {
    let envs = rows(records)?;
    if envs.iter().any(|e| e.id.device() != device) {
        return Err(ExportError::NotOwn);
    }
    Ok(driver_export(&envs.iter().map(wire::export_record).collect::<Vec<_>>()))
}

/// PRV-018: the employer's export of one household's records (records of another household are left out).
pub fn export_for_household(household: HouseholdId, records: &[Vec<u8>]) -> Result<Export, ExportError> {
    Ok(household_export(household, &rows(records)?.iter().map(wire::export_record).collect::<Vec<_>>()))
}

/// The breach records among `envs`, newest per detection time, as domain records (an undecodable or mis-dated one is skipped).
pub fn breaches(envs: &[Envelope]) -> Vec<BreachRecord> {
    let mut out: Vec<BreachRecord> = Vec::new();
    for e in envs.iter().filter(|e| e.tag == BreachNoticeRecord::TAG) {
        let Some(b) = e.payload_as::<BreachNoticeRecord>().ok().and_then(|r| wire::breach_of(&r).ok()) else { continue };
        match out.iter_mut().find(|o| o.detected_at == b.detected_at) {
            Some(o) => *o = b,
            None => out.push(b),
        }
    }
    out
}

/// Withdrawal records among `envs` that are monitoring withdrawals.
pub fn withdrawals(envs: &[Envelope]) -> Vec<(RecordId, MonitoringWithdrawal)> {
    envs.iter()
        .filter(|e| e.tag == ConsentWithdrawal::TAG)
        .filter_map(|e| Some((e.id, wire::withdrawal_of(&e.payload_as::<ConsentWithdrawal>().ok()?).ok()?)))
        .filter(|(_, w)| w.flag.purpose == Purpose::Monitoring)
        .collect()
}
