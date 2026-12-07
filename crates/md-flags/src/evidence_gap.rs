//! Owner unit: md-flags-evidence
//! Offline day close (WF-30) and the evidence-gap report (WF-31). Pure and sans-IO: the caller supplies `now`
//! (md-flags has no `Clock` port, so time is a parameter, as in the engine).

use md_types::ids::EventId;
use md_types::time::Timestamp;

/// Default N of WF-31: days after close before pending evidence shows in the report.
pub const DEFAULT_GAP_DAYS: u32 = 2;

const DAY_MILLIS: i64 = 86_400_000;

/// The two parties who both see the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Party {
    Employer,
    Driver,
}

/// What was closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    Day(EventId),
    Instance(EventId),
    Errand(EventId),
}

/// The event stored when a day, instance or errand is closed, possibly offline (WF-30).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseEvent {
    pub subject: Subject,
    pub closed_at: Timestamp,
    /// Evidence still pending on the device at close.
    pub pending: Vec<EventId>,
}

impl CloseEvent {
    /// Closing never waits for evidence: pending items are listed, not required.
    pub fn close(subject: Subject, closed_at: Timestamp, pending: Vec<EventId>) -> Self {
        Self { subject, closed_at, pending }
    }

    /// The same close with `arrived` evidence removed (the shell calls this as uploads land).
    pub fn without(mut self, arrived: &[EventId]) -> Self {
        self.pending.retain(|p| !arrived.contains(p));
        self
    }
}

/// One line of the report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    pub subject: Subject,
    pub closed_at: Timestamp,
    pub pending: Vec<EventId>,
}

/// The evidence-gap report; both parties see the same list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GapReport {
    gaps: Vec<Gap>,
}

impl GapReport {
    pub fn gaps(&self) -> &[Gap] {
        &self.gaps
    }

    /// Employer and driver see the same lines.
    pub fn visible_to(&self, _party: Party) -> &[Gap] {
        &self.gaps
    }
}

/// Every closed item whose evidence is still pending strictly more than `n_days` after close.
pub fn gap_report(closed: &[CloseEvent], now: Timestamp, n_days: u32) -> GapReport {
    let limit = i64::from(n_days).saturating_mul(DAY_MILLIS);
    let mut gaps: Vec<Gap> = closed
        .iter()
        .filter(|c| !c.pending.is_empty())
        .filter(|c| now.unix_millis().saturating_sub(c.closed_at.unix_millis()) > limit)
        .map(|c| Gap { subject: c.subject, closed_at: c.closed_at, pending: c.pending.clone() })
        .collect();
    gaps.sort_by_key(|g| (g.closed_at, g.subject));
    GapReport { gaps }
}
