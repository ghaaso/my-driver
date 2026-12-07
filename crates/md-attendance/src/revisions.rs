//! Owner unit: md-attendance-hours
//! Module `revisions` of md-attendance: corrections to a day are new events with a reason and never overwrite (MOV-030, WF-04),
//! and an approved hours record changes only by a new numbered revision (WF-14). Time comes from the `Clock` port.

use jiff::civil::Date;
use md_types::ids::EventId;
use md_types::time::Timestamp;

use crate::hours::DayHours;
use crate::ports::{Clock, ClockError};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RevisionError {
    #[error("a correction needs a reason")]
    EmptyReason,
    #[error("the correction names no punch of this log")]
    UnknownTarget,
    #[error("day {day} is outside the pay period {from} to {to}")]
    DayOutsidePeriod { day: Date, from: Date, to: Date },
    #[error("the pay period ends before it starts")]
    BadPeriod,
    #[error("the clock failed: {0}")]
    Clock(ClockError),
}

/// A required, non-blank reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason(String);

impl Reason {
    pub fn new(text: &str) -> Result<Self, RevisionError> {
        let t = text.trim();
        if t.is_empty() { Err(RevisionError::EmptyReason) } else { Ok(Self(t.to_owned())) }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PunchKind {
    DutyStart,
    DutyEnd,
}

/// What a correction does to the punch it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    SetTime(Timestamp),
    Void,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Punch { kind: PunchKind, at: Timestamp },
    Correction { supersedes: EventId, fix: Fix, reason: Reason },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEvent {
    pub id: EventId,
    pub recorded_at: Timestamp,
    pub entry: Entry,
}

/// The append-only event log of one day. Nothing in it is updated or removed.
#[derive(Clone, Debug, Default)]
pub struct DayLog {
    events: Vec<LogEvent>,
}

fn now(clock: &impl Clock) -> Result<Timestamp, RevisionError> {
    clock.now().map_err(RevisionError::Clock)
}

impl DayLog {
    fn push(&mut self, event: LogEvent) -> bool {
        if self.events.iter().any(|e| e.id == event.id) {
            return false;
        }
        self.events.push(event);
        true
    }

    /// Record a punch. `Ok(false)`: the id is already known, nothing changed.
    pub fn punch(&mut self, id: EventId, kind: PunchKind, at: Timestamp, clock: &impl Clock) -> Result<bool, RevisionError> {
        let recorded_at = now(clock)?;
        Ok(self.push(LogEvent { id, recorded_at, entry: Entry::Punch { kind, at } }))
    }

    /// Record a correction of the punch `supersedes`, with its reason. The punch itself stays as it was.
    pub fn correct(
        &mut self,
        id: EventId,
        supersedes: EventId,
        fix: Fix,
        reason: Reason,
        clock: &impl Clock,
    ) -> Result<bool, RevisionError> {
        if !self.events.iter().any(|e| e.id == supersedes && matches!(e.entry, Entry::Punch { .. })) {
            return Err(RevisionError::UnknownTarget);
        }
        let recorded_at = now(clock)?;
        Ok(self.push(LogEvent { id, recorded_at, entry: Entry::Correction { supersedes, fix, reason } }))
    }

    pub fn events(&self) -> &[LogEvent] {
        &self.events
    }

    /// The punches as corrected: the latest correction of each punch wins; a voided punch is dropped.
    pub fn effective(&self) -> Vec<(EventId, PunchKind, Timestamp)> {
        self.events
            .iter()
            .filter_map(|e| {
                let Entry::Punch { kind, at } = e.entry else { return None };
                let latest = self.events.iter().rev().find_map(|c| match &c.entry {
                    Entry::Correction { supersedes, fix, .. } if *supersedes == e.id => Some(*fix),
                    _ => None,
                });
                match latest {
                    None => Some((e.id, kind, at)),
                    Some(Fix::SetTime(t)) => Some((e.id, kind, t)),
                    Some(Fix::Void) => None,
                }
            })
            .collect()
    }
}

/// The days `from..=to` an approval covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PayPeriod {
    from: Date,
    to: Date,
}

impl PayPeriod {
    pub fn new(from: Date, to: Date) -> Result<Self, RevisionError> {
        if to < from { Err(RevisionError::BadPeriod) } else { Ok(Self { from, to }) }
    }
}

/// One numbered revision of an hours record. Revision 1 is the approval; later ones are corrections with a reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revision {
    pub number: u32,
    pub days: Vec<DayHours>,
    pub at: Timestamp,
    pub reason: Option<Reason>,
}

/// The approved hours of a pay period: revisions only ever grow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovedHours {
    period: PayPeriod,
    revisions: Vec<Revision>,
}

fn check_days(period: PayPeriod, days: &[DayHours]) -> Result<(), RevisionError> {
    match days.iter().find(|d| d.day < period.from || d.day > period.to) {
        Some(d) => Err(RevisionError::DayOutsidePeriod { day: d.day, from: period.from, to: period.to }),
        None => Ok(()),
    }
}

impl ApprovedHours {
    /// The employer approves the period's hours: revision 1.
    pub fn approve(period: PayPeriod, days: Vec<DayHours>, clock: &impl Clock) -> Result<Self, RevisionError> {
        check_days(period, &days)?;
        let at = now(clock)?;
        Ok(Self { period, revisions: vec![Revision { number: 1, days, at, reason: None }] })
    }

    /// A correction after approval: revision n+1; revision n is left as it was.
    pub fn correct(&mut self, days: Vec<DayHours>, reason: Reason, clock: &impl Clock) -> Result<u32, RevisionError> {
        check_days(self.period, &days)?;
        let at = now(clock)?;
        let number = u32::try_from(self.revisions.len()).unwrap_or(u32::MAX).saturating_add(1);
        self.revisions.push(Revision { number, days, at, reason: Some(reason) });
        Ok(number)
    }

    pub fn revisions(&self) -> &[Revision] {
        &self.revisions
    }

    /// The latest revision (there is always one).
    pub fn current(&self) -> Option<&Revision> {
        self.revisions.last()
    }
}
