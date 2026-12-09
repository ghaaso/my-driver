//! Owner unit: md-attendance-duty
//! Module `presence` of md-attendance: OS crossings confirmed by a fresh fix into presence events (MOV-020 part, MOV-022, MOV-023, MOV-043), trip prompts (MOV-016) and the crossing-versus-punch variance (INT-25).

use std::collections::HashMap;

use md_types::time::{Minutes, Timestamp};

use crate::geofence::{Fix, Verdict, departure_confirmed, judge};
use crate::places::{Place, PlaceId, PlaceKind};
use crate::ports::GeofenceEvent;

/// Repeat events of one kind for one place inside this window collapse into the first (MOV-022).
pub const DEBOUNCE_MS: i64 = 3 * 60_000;
/// One re-check this long after the first fix precedes a contradiction (MOV-022).
pub const RECHECK_AFTER_SECS: u32 = 20;
/// A trip-start prompt is not repeated within this many minutes (MOV-016).
pub const START_PROMPT_DEBOUNCE: Minutes = Minutes::new(60);
/// A return prompt is not repeated within this many minutes (MOV-016).
pub const RETURN_PROMPT_DEBOUNCE: Minutes = Minutes::new(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PresenceKind {
    Arrive,
    Depart,
}

/// What the OS said; its time is the alert time, never the event time (MOV-023).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OsCrossing {
    pub place: PlaceId,
    pub kind: PresenceKind,
    pub alert_at: Timestamp,
}

impl From<GeofenceEvent> for OsCrossing {
    fn from(e: GeofenceEvent) -> Self {
        Self {
            place: PlaceId::new(e.fence_id),
            kind: if e.entered { PresenceKind::Arrive } else { PresenceKind::Depart },
            alert_at: e.at,
        }
    }
}

/// A stored presence event: arrive or depart with `confirmed` (MOV-043).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresenceEvent {
    pub place: PlaceId,
    pub kind: PresenceKind,
    pub verdict: Verdict,
    pub confirmed: bool,
    pub confirming_fix: Fix,
    /// The first fix, kept as evidence when only the re-check settled the crossing.
    pub earlier_fix: Option<Fix>,
    /// The time of the confirming fix (MOV-023).
    pub fix_time: Timestamp,
    pub alert_time: Timestamp,
}

/// A crossing whose first fix did not confirm it; ask for one more fix `RECHECK_AFTER_SECS` later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingCrossing {
    crossing: OsCrossing,
    first_fix: Fix,
}

impl PendingCrossing {
    pub fn crossing(&self) -> OsCrossing {
        self.crossing
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// A repeat of the same kind inside the debounce window.
    Debounced,
    Stored(PresenceEvent),
    Recheck(PendingCrossing),
}

/// Keeps the debounce state and the log of every stored event, punched or not (INT-25).
#[derive(Debug, Default)]
pub struct PresenceEngine {
    last: HashMap<(PlaceId, PresenceKind), Timestamp>,
    log: Vec<PresenceEvent>,
}

fn evaluate(place: &Place, kind: PresenceKind, fix: &Fix) -> (Verdict, bool) {
    let verdict = judge(place, fix, true);
    let confirmed = match kind {
        PresenceKind::Arrive => verdict == Verdict::Inside,
        PresenceKind::Depart => departure_confirmed(place, fix),
    };
    (verdict, confirmed)
}

fn event(c: OsCrossing, fix: Fix, verdict: Verdict, confirmed: bool) -> PresenceEvent {
    PresenceEvent { place: c.place, kind: c.kind, verdict, confirmed, fix_time: fix.at, confirming_fix: fix, earlier_fix: None, alert_time: c.alert_at }
}

impl PresenceEngine {
    /// Judges the first fresh fix of a crossing. A confirmed crossing is stored at once; an unconfirmed one waits for the re-check.
    pub fn on_crossing(&mut self, place: &Place, crossing: OsCrossing, fix: Fix) -> Step {
        let key = (crossing.place, crossing.kind);
        let repeat = self.last.get(&key).is_some_and(|prev| crossing.alert_at.unix_millis().saturating_sub(prev.unix_millis()) < DEBOUNCE_MS);
        if repeat {
            return Step::Debounced;
        }
        self.last.insert(key, crossing.alert_at);
        match evaluate(place, crossing.kind, &fix) {
            (verdict, true) => Step::Stored(self.store(event(crossing, fix, verdict, true))),
            (_, false) => Step::Recheck(PendingCrossing { crossing, first_fix: fix }),
        }
    }

    /// The re-check fix settles it: confirmed by it, or stored with `confirmed = false` as evidence (no notification).
    pub fn on_recheck(&mut self, place: &Place, pending: PendingCrossing, fix: Fix) -> PresenceEvent {
        let (verdict, confirmed) = evaluate(place, pending.crossing.kind, &fix);
        let ev = PresenceEvent { earlier_fix: Some(pending.first_fix), ..event(pending.crossing, fix, verdict, confirmed) };
        self.store(ev)
    }

    fn store(&mut self, ev: PresenceEvent) -> PresenceEvent {
        self.log.push(ev.clone());
        ev
    }

    pub fn log(&self) -> &[PresenceEvent] {
        &self.log
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prompt {
    StartTrip,
    Return,
}

/// Local-notification prompts: leaving a place on duty (debounced 1 h) and entering home (debounced 10 min).
#[derive(Clone, Copy, Debug, Default)]
pub struct PromptGate {
    last_start: Option<Timestamp>,
    last_return: Option<Timestamp>,
}

fn quiet(last: Option<Timestamp>, now: Timestamp, window: Minutes) -> bool {
    last.is_none_or(|t| now.unix_millis().saturating_sub(t.unix_millis()) >= i64::from(window.get()) * 60_000)
}

impl PromptGate {
    /// Only confirmed events prompt; a contradicted crossing is stored without a notification.
    pub fn on_event(&mut self, ev: &PresenceEvent, place_kind: PlaceKind, on_duty: bool) -> Option<Prompt> {
        if !ev.confirmed {
            return None;
        }
        match ev.kind {
            PresenceKind::Depart if on_duty && quiet(self.last_start, ev.fix_time, START_PROMPT_DEBOUNCE) => {
                self.last_start = Some(ev.fix_time);
                Some(Prompt::StartTrip)
            }
            PresenceKind::Arrive if place_kind == PlaceKind::Home && quiet(self.last_return, ev.fix_time, RETURN_PROMPT_DEBOUNCE) => {
                self.last_return = Some(ev.fix_time);
                Some(Prompt::Return)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PunchKind {
    Start,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Punch {
    pub at: Timestamp,
    pub kind: PunchKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment {
    NoPunch,
    /// The nearest punch within tolerance and how far (signed, millis) it is from the crossing's fix time.
    Punched { punch: Punch, offset_ms: i64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VarianceRow {
    pub event: PresenceEvent,
    pub alignment: Alignment,
}

/// Lines every logged crossing up against the punches: the nearest punch within `tolerance`, else `NoPunch` (INT-25).
pub fn variance(events: &[PresenceEvent], punches: &[Punch], tolerance: Minutes) -> Vec<VarianceRow> {
    let tol_ms = i64::from(tolerance.get()) * 60_000;
    events
        .iter()
        .map(|ev| {
            let nearest = punches
                .iter()
                .map(|p| (*p, p.at.unix_millis() - ev.fix_time.unix_millis()))
                .filter(|(_, off)| off.abs() <= tol_ms)
                .min_by_key(|(_, off)| off.abs());
            let alignment = nearest.map_or(Alignment::NoPunch, |(punch, offset_ms)| Alignment::Punched { punch, offset_ms });
            VarianceRow { event: ev.clone(), alignment }
        })
        .collect()
}
