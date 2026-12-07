//! Owner unit: md-consent
//! The monitoring clause in the driver's contract record, and the consent gates built on it (PRV-006, PRV-024, FACE-02).

use crate::log::{ConsentError, ConsentLog, ConsentState, Decision};
use crate::notices::Purpose;
use md_types::time::Timestamp;

pub const CLAUSE_VERSION: u32 = 1;

/// The clause text; it must say flags and face checks are evidence, never an automatic decision.
pub const CLAUSE_TEXT: &str = "While on duty, location, motion and face checks are recorded for the employer. Flags and face checks are evidence, never an automatic decision.";

/// The contract record: the clause version accepted and when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContractRecord {
    pub clause_version: u32,
    pub accepted_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DutyRefusal {
    #[error("no contract record with the monitoring clause")]
    NoContract,
    #[error("the contract record carries an old clause version")]
    OldClause,
    #[error("the contract was accepted after the duty start")]
    AcceptedLate,
    #[error("monitoring consent is not given")]
    NoConsent,
}

/// Duty may start only with the current clause accepted before the start, and monitoring consent given.
pub fn may_start_duty(contract: Option<&ContractRecord>, log: &ConsentLog, now: Timestamp) -> Result<(), DutyRefusal> {
    let c = contract.ok_or(DutyRefusal::NoContract)?;
    if c.clause_version != CLAUSE_VERSION {
        return Err(DutyRefusal::OldClause);
    }
    if c.accepted_at > now {
        return Err(DutyRefusal::AcceptedLate);
    }
    match log.state(Purpose::Monitoring) {
        ConsentState::Granted => Ok(()),
        ConsentState::NotGranted => Err(DutyRefusal::NoConsent),
    }
}

/// The employer flag raised by a monitoring withdrawal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WithdrawalFlag {
    pub purpose: Purpose,
    pub at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonitoringWithdrawal {
    pub flag: WithdrawalFlag,
    /// Capture keeps running until this duty ends; false when no duty is active.
    pub capture_until_duty_end: bool,
}

/// Withdraw monitoring consent: log it, flag the employer; it takes effect at the next duty end.
pub fn withdraw_monitoring(log: &mut ConsentLog, at: Timestamp, event_no: u64, duty_active: bool) -> Result<MonitoringWithdrawal, ConsentError> {
    log.append(Purpose::Monitoring, Decision::Withdrawn, at, event_no)?;
    Ok(MonitoringWithdrawal { flag: WithdrawalFlag { purpose: Purpose::Monitoring, at }, capture_until_duty_end: duty_active })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("face-check consent is not given: enrolment cannot start")]
pub struct NoFaceConsent;

/// Enrolment cannot start without a face-check consent record.
pub fn may_enrol_face(log: &ConsentLog) -> Result<(), NoFaceConsent> {
    match log.state(Purpose::FaceCheck) {
        ConsentState::Granted => Ok(()),
        ConsentState::NotGranted => Err(NoFaceConsent),
    }
}

/// What a face-check withdrawal does: delete the template, move to employer-confirmed manual check-in, no cost or penalty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FaceWithdrawal {
    pub delete_template: bool,
    pub manual_checkin: bool,
    pub penalty: bool,
}

pub fn withdraw_face_check(log: &mut ConsentLog, at: Timestamp, event_no: u64) -> Result<FaceWithdrawal, ConsentError> {
    log.append(Purpose::FaceCheck, Decision::Withdrawn, at, event_no)?;
    Ok(FaceWithdrawal { delete_template: true, manual_checkin: true, penalty: false })
}
