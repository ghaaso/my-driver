//! Owner unit: md-attendance-duty
//! Module `stops` of md-attendance: stop detection (MOV-009) and the "waiting" state (MOV-011).

use md_types::time::{Minutes, Timestamp};

use crate::geofence::{Fix, Verdict, distance_m, judge};
use crate::places::Place;

/// A stay within this many metres counts as one place (MOV-009).
pub const STOP_RADIUS_M: f64 = 100.0;
/// Default stop timer (MOV-009).
pub const DEFAULT_STOP_TIMER: Minutes = Minutes::new(5);

/// One recorded stop: where it began and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub started_at: Timestamp,
    /// The first fix of the stay.
    pub fix: Fix,
}

#[derive(Clone, Debug)]
pub struct StopDetector {
    timer_ms: i64,
    anchor: Option<Fix>,
    emitted: bool,
}

impl Default for StopDetector {
    fn default() -> Self {
        Self::new(DEFAULT_STOP_TIMER)
    }
}

impl StopDetector {
    pub fn new(timer: Minutes) -> Self {
        Self { timer_ms: i64::from(timer.get()) * 60_000, anchor: None, emitted: false }
    }

    /// Feed fixes in time order. A stop is written once per stay: after the timer inside ~100 m, or when the activity has been STILL
    /// (since `still_since`) for the timer. Mock fixes are ignored.
    pub fn observe(&mut self, fix: &Fix, still_since: Option<Timestamp>) -> Option<Stop> {
        if fix.is_mock {
            return None;
        }
        let moved = self.anchor.as_ref().is_none_or(|a| distance_m(a.pos, fix.pos) > STOP_RADIUS_M);
        if moved {
            self.anchor = Some(fix.clone());
            self.emitted = false;
        }
        if self.emitted {
            return None;
        }
        let anchor = self.anchor.as_ref()?;
        let by_stay = (fix.at.unix_millis() - anchor.at.unix_millis() >= self.timer_ms).then(|| anchor.clone());
        let by_still = still_since
            .filter(|t| fix.at.unix_millis() - t.unix_millis() >= self.timer_ms)
            .map(|t| Fix { at: t, ..anchor.clone() });
        let stop = by_stay.or(by_still).map(|f| Stop { started_at: f.at, fix: f });
        self.emitted |= stop.is_some();
        stop
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverState {
    OffDuty,
    Moving,
    Stopped,
    Waiting,
}

/// Waiting is a stop away from home while on duty; a stop whose verdict at home is inside or unknown is plain stopped.
pub fn driver_state(on_duty: bool, current_stop: Option<&Stop>, home: &Place) -> DriverState {
    match (on_duty, current_stop) {
        (false, _) => DriverState::OffDuty,
        (true, None) => DriverState::Moving,
        (true, Some(stop)) if judge(home, &stop.fix, false) == Verdict::Outside => DriverState::Waiting,
        (true, Some(_)) => DriverState::Stopped,
    }
}
