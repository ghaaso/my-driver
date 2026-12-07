//! Owner unit: md-attendance-duty
//! Module `duty` of md-attendance: explicit duty start and stop by tap (MOV-001), no location off duty (MOV-002, PRV-007), the shift cap (MOV-003), `duty_intervals` and `sampler_state` (MOV-031).

use md_types::time::{Minutes, TimeError, Timestamp};

use crate::geofence::{ArrivalWarning, Fix, Verdict, arrival_check};
use crate::places::Place;
use crate::ports::{Clock, ClockError};

/// Default shift cap: 14 hours (MOV-003); the employer configures it.
pub const DEFAULT_SHIFT_CAP: Minutes = Minutes::new(14 * 60);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DutyError {
    #[error("duty is already on")]
    AlreadyOn,
    #[error("duty is not on")]
    NotOn,
    #[error("a fix is stored only on duty or in a find session")]
    NotOnDuty,
    #[error("the fix is older than the duty start")]
    BeforeDutyStart,
    #[error("the clock failed: {0}")]
    Clock(ClockError),
    #[error("time arithmetic failed: {0}")]
    Time(TimeError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TapOrigin {
    Live,
    Queued,
}

/// The driver's tap. Duty records are made only from a `Tap`, so none exists without one (MOV-001).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tap {
    at: Timestamp,
    origin: TapOrigin,
}

impl Tap {
    /// A tap happening now, timed by the clock port.
    pub fn now<C: Clock>(clock: &C) -> Result<Self, DutyError> {
        Ok(Self { at: clock.now().map_err(DutyError::Clock)?, origin: TapOrigin::Live })
    }

    /// A tap that was queued offline and is replayed at its original time; the arrival check does not apply to it (G-40).
    pub const fn replay(at: Timestamp) -> Self {
        Self { at, origin: TapOrigin::Queued }
    }

    pub const fn at(self) -> Timestamp {
        self.at
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DutyKind {
    Start,
    Stop,
}

/// One duty start or stop: the fix with its accuracy, isMock and BSSID, and the tap time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DutyRecord {
    pub kind: DutyKind,
    pub at: Timestamp,
    pub fix: Fix,
}

/// What a duty start gives back: the record, and the arrival warning if the check had one. The start never waits on the warning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DutyStarted {
    pub record: DutyRecord,
    pub warning: Option<ArrivalWarning>,
}

/// Raised once when a duty is still open at the cap; the duty stays open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShiftCapFlag {
    pub duty_started: Timestamp,
    pub cap_at: Timestamp,
}

/// The one duty authority on the phone. There is no pause: on duty means sampling.
#[derive(Clone, Debug)]
pub struct DutySession {
    cap: Minutes,
    open_since: Option<Timestamp>,
    cap_flagged: bool,
    find_session: bool,
    records: Vec<DutyRecord>,
    fixes: Vec<Fix>,
}

impl Default for DutySession {
    fn default() -> Self {
        Self::new(DEFAULT_SHIFT_CAP)
    }
}

impl DutySession {
    pub fn new(cap: Minutes) -> Self {
        Self { cap, open_since: None, cap_flagged: false, find_session: false, records: Vec::new(), fixes: Vec::new() }
    }

    /// Starts duty at the tap. `arrival_place` is the place the arrival check holds a live tap against, if any.
    pub fn start(&mut self, tap: Tap, fix: Fix, arrival_place: Option<&Place>) -> Result<DutyStarted, DutyError> {
        if self.open_since.is_some() {
            return Err(DutyError::AlreadyOn);
        }
        let warning = match (tap.origin, arrival_place) {
            (TapOrigin::Live, Some(place)) => arrival_check(place, &fix),
            _ => None,
        };
        let record = DutyRecord { kind: DutyKind::Start, at: tap.at, fix };
        self.open_since = Some(tap.at);
        self.cap_flagged = false;
        self.records.push(record.clone());
        Ok(DutyStarted { record, warning })
    }

    pub fn stop(&mut self, tap: Tap, fix: Fix) -> Result<DutyRecord, DutyError> {
        if self.open_since.take().is_none() {
            return Err(DutyError::NotOn);
        }
        let record = DutyRecord { kind: DutyKind::Stop, at: tap.at, fix };
        self.records.push(record.clone());
        Ok(record)
    }

    pub fn open_since(&self) -> Option<Timestamp> {
        self.open_since
    }

    pub fn cap(&self) -> Minutes {
        self.cap
    }

    pub fn records(&self) -> &[DutyRecord] {
        &self.records
    }

    /// The employer's find session (FIND-003) is the one exception to "no location off duty".
    pub fn begin_find_session(&mut self) {
        self.find_session = true;
    }

    pub fn end_find_session(&mut self) {
        self.find_session = false;
    }

    /// Whether any position may be requested now: on duty, or in a find session. There is no "locate now".
    pub fn sampling_allowed(&self) -> bool {
        self.open_since.is_some() || self.find_session
    }

    /// Stores a fix only while sampling is allowed (and, on duty, not from before the duty start).
    pub fn accept_fix(&mut self, fix: Fix) -> Result<(), DutyError> {
        if !self.sampling_allowed() {
            return Err(DutyError::NotOnDuty);
        }
        if let (Some(since), false) = (self.open_since, self.find_session)
            && fix.at < since
        {
            return Err(DutyError::BeforeDutyStart);
        }
        self.fixes.push(fix);
        Ok(())
    }

    pub fn fixes(&self) -> &[Fix] {
        &self.fixes
    }

    /// True when a duty has been open longer than the cap.
    pub fn is_expired(&self, now: Timestamp) -> Result<bool, DutyError> {
        match self.open_since {
            None => Ok(false),
            Some(since) => Ok(now > since.checked_add(self.cap).map_err(DutyError::Time)?),
        }
    }

    /// Never closes the duty: a duty open past the cap raises one flag (and `sampler_state` says expired).
    pub fn check_cap<C: Clock>(&mut self, clock: &C) -> Result<Option<ShiftCapFlag>, DutyError> {
        let now = clock.now().map_err(DutyError::Clock)?;
        let Some(duty_started) = self.open_since else { return Ok(None) };
        if self.cap_flagged || !self.is_expired(now)? {
            return Ok(None);
        }
        self.cap_flagged = true;
        Ok(Some(ShiftCapFlag { duty_started, cap_at: duty_started.checked_add(self.cap).map_err(DutyError::Time)? }))
    }
}

/// The expected gap between fixes in a state; a gap over twice this is "no data".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cadence {
    millis: i64,
}

impl Cadence {
    pub const fn from_secs(secs: u32) -> Self {
        Self { millis: secs as i64 * 1_000 }
    }

    fn limit(self) -> i64 {
        self.millis * 2
    }
}

/// A fix on duty with its verdict; `None` when the sample was not judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub at: Timestamp,
    pub verdict: Option<Verdict>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    Inside,
    Outside,
    NoData,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    pub from: Timestamp,
    pub to: Timestamp,
    pub state: Coverage,
}

fn push_interval(out: &mut Vec<Interval>, from: i64, to: i64, state: Coverage) {
    if from >= to {
        return;
    }
    match out.last_mut() {
        Some(last) if last.state == state && last.to.unix_millis() == from => last.to = Timestamp::from_unix_millis(to),
        _ => out.push(Interval { from: Timestamp::from_unix_millis(from), to: Timestamp::from_unix_millis(to), state }),
    }
}

/// Splits `[start, end)` into inside, outside, no-data (a gap over 2x cadence) and unknown spans. A sample covers up to 2x cadence;
/// an unjudged sample inherits the last inside/outside verdict only while that verdict is at most 2x cadence old.
pub fn duty_intervals(start: Timestamp, end: Timestamp, samples: &[Sample], cadence: Cadence) -> Vec<Interval> {
    let (start, end, limit) = (start.unix_millis(), end.unix_millis(), cadence.limit());
    let mut sorted: Vec<Sample> = samples.iter().copied().filter(|s| (start..end).contains(&s.at.unix_millis())).collect();
    sorted.sort_by_key(|s| s.at);
    let mut out = Vec::new();
    let (mut cursor, mut last_judged) = (start, None::<(i64, Verdict)>);
    for (i, s) in sorted.iter().enumerate() {
        let at = s.at.unix_millis();
        push_interval(&mut out, cursor, at, Coverage::NoData);
        let judged = |v: Verdict| match v {
            Verdict::Inside => Coverage::Inside,
            Verdict::Outside => Coverage::Outside,
            Verdict::Unknown => Coverage::Unknown,
        };
        let state = match (s.verdict, last_judged) {
            (Some(v), _) => judged(v),
            (None, Some((t, v))) if at - t <= limit => judged(v),
            (None, _) => Coverage::Unknown,
        };
        if let Some(v @ (Verdict::Inside | Verdict::Outside)) = s.verdict {
            last_judged = Some((at, v));
        }
        let next = sorted.get(i + 1).map_or(end, |n| n.at.unix_millis()).min(end);
        cursor = next.min(at + limit);
        push_interval(&mut out, at, cursor, state);
    }
    push_interval(&mut out, cursor, end, Coverage::NoData);
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplerState {
    NotExpected,
    Expired,
    UnknownFence,
    Pending,
    Ok,
    Stale,
    Silent,
}

/// Coverage of the open duty. `Ok` only with positive evidence: a judged inside or outside fix no older than 2x cadence.
/// A fix that is fresh but unjudged or unknown is `Pending`, an old last fix is `Stale`, no fix after 2x cadence is `Silent`.
pub fn sampler_state(duty: &DutySession, now: Timestamp, fences_known: bool, samples: &[Sample], cadence: Cadence) -> Result<SamplerState, DutyError> {
    let Some(since) = duty.open_since() else { return Ok(SamplerState::NotExpected) };
    if duty.is_expired(now)? {
        return Ok(SamplerState::Expired);
    }
    if !fences_known {
        return Ok(SamplerState::UnknownFence);
    }
    let (now, limit) = (now.unix_millis(), cadence.limit());
    let mine = samples.iter().filter(|s| s.at >= since && s.at.unix_millis() <= now);
    let Some(latest) = mine.clone().map(|s| s.at.unix_millis()).max() else {
        return Ok(if now - since.unix_millis() <= limit { SamplerState::Pending } else { SamplerState::Silent });
    };
    if now - latest > limit {
        return Ok(SamplerState::Stale);
    }
    let positive = mine.clone().any(|s| now - s.at.unix_millis() <= limit && matches!(s.verdict, Some(Verdict::Inside | Verdict::Outside)));
    Ok(if positive { SamplerState::Ok } else { SamplerState::Pending })
}
