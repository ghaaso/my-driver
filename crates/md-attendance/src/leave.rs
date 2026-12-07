//! Owner unit: md-attendance-hours
//! Module `leave` of md-attendance: the driver requests leave, the employer decides (WF-15). Approved leave and rest days
//! suppress duty-bound checklist instances; the workflow crate asks `suppresses_duty_checklists`.

use jiff::civil::Date;

use crate::rules::RuleBook;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LeaveId(u32);

impl LeaveId {
    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaveStatus {
    Requested,
    Approved,
    Declined,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LeaveError {
    #[error("leave ends ({to}) before it starts ({from})")]
    EndsBeforeStart { from: Date, to: Date },
    #[error("no leave request with id {0}")]
    Unknown(u32),
    #[error("leave request {0} was already decided")]
    AlreadyDecided(u32),
}

/// A request for the days `from..=to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeaveRequest {
    pub id: LeaveId,
    pub from: Date,
    pub to: Date,
    pub status: LeaveStatus,
}

#[derive(Clone, Debug, Default)]
pub struct LeaveBook {
    requests: Vec<LeaveRequest>,
}

impl LeaveBook {
    /// The driver asks for the days `from..=to`.
    pub fn request(&mut self, from: Date, to: Date) -> Result<LeaveId, LeaveError> {
        if to < from {
            return Err(LeaveError::EndsBeforeStart { from, to });
        }
        let id = LeaveId(u32::try_from(self.requests.len()).unwrap_or(u32::MAX).saturating_add(1));
        self.requests.push(LeaveRequest { id, from, to, status: LeaveStatus::Requested });
        Ok(id)
    }

    fn decide(&mut self, id: LeaveId, status: LeaveStatus) -> Result<(), LeaveError> {
        let r = self.requests.iter_mut().find(|r| r.id == id).ok_or(LeaveError::Unknown(id.0))?;
        if r.status != LeaveStatus::Requested {
            return Err(LeaveError::AlreadyDecided(id.0));
        }
        r.status = status;
        Ok(())
    }

    /// The employer approves.
    pub fn approve(&mut self, id: LeaveId) -> Result<(), LeaveError> {
        self.decide(id, LeaveStatus::Approved)
    }

    pub fn decline(&mut self, id: LeaveId) -> Result<(), LeaveError> {
        self.decide(id, LeaveStatus::Declined)
    }

    pub fn requests(&self) -> &[LeaveRequest] {
        &self.requests
    }

    /// Only approved leave counts; a request or a decline does not.
    pub fn is_leave_day(&self, day: Date) -> bool {
        self.requests.iter().any(|r| r.status == LeaveStatus::Approved && r.from <= day && day <= r.to)
    }

    /// WF-15: no duty-bound checklist instance is made on an approved leave day or a rest day of the rule version in force.
    pub fn suppresses_duty_checklists(&self, rules: &RuleBook, day: Date) -> bool {
        self.is_leave_day(day) || rules.in_force(day).is_some_and(|r| !r.works_on(day))
    }
}
