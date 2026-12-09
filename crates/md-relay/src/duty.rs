//! Owner unit: md-relay
//! Module `duty` of md-relay: when a car's position may be relayed (MOV-035, FIND-003). Pure state; time is passed in.

use md_types::time::Timestamp;

/// A find session lasts at most 15 minutes (FIND-003).
pub const FIND_SESSION_MS: i64 = 15 * 60 * 1000;

/// Who asks for a find session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caller {
    Employer,
    Driver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FindError {
    #[error("only the employer starts a find session")]
    NotEmployer,
}

/// Whether the driver is on duty and whether an employer find session is open, for one car.
#[derive(Clone, Copy, Debug, Default)]
pub struct DutyGate {
    on_duty: bool,
    find_started: Option<Timestamp>,
}

impl DutyGate {
    pub fn start_duty(&mut self) {
        self.on_duty = true;
    }

    pub fn stop_duty(&mut self) {
        self.on_duty = false;
    }

    /// Opens (or restarts) the find session; the driver's own app cannot (FIND-003).
    pub fn start_find(&mut self, by: Caller, now: Timestamp) -> Result<(), FindError> {
        if by != Caller::Employer {
            return Err(FindError::NotEmployer);
        }
        self.find_started = Some(now);
        Ok(())
    }

    pub fn close_find(&mut self) {
        self.find_started = None;
    }

    /// True from the start up to, not including, 15 minutes later. The driver's phone shows its notification while this holds.
    pub fn find_open(&self, now: Timestamp) -> bool {
        self.find_started.is_some_and(|start| {
            let elapsed = now.unix_millis().saturating_sub(start.unix_millis());
            (0..FIND_SESSION_MS).contains(&elapsed)
        })
    }

    /// A position may be relayed only on duty or in an open find session (MOV-035).
    pub fn open(&self, now: Timestamp) -> bool {
        self.on_duty || self.find_open(now)
    }
}
