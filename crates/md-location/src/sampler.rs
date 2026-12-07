//! Owner unit: md-location
//! Module `sampler`: sampler state (moving, stopped, waiting), the location request for each state, the find-session exception, and the whole-shift trace total.

use crate::clean::{Fix, distance_m};
use md_types::geometry::LatLon;

/// Stop timer: still for this long means stopped (MOV-008).
pub const STOP_TIMER_MS: u64 = 300_000;
/// A stopped phone that moves further than this from its stop point is moving again (MOV-008).
pub const EXIT_CHECK_M: u32 = 200;
/// Moving on duty: HIGH priority, one request a second (MOV-006 as changed by OA-11).
pub const FAST_INTERVAL_MS: u64 = 1_000;
/// The stored trail keeps one fix about this often (MOV-006 as changed by OA-11).
pub const TRAIL_INTERVAL_MS: u64 = 5_000;
/// A find session asks about every 5 s (FIND-002).
pub const FIND_INTERVAL_MS: u64 = 5_000;
/// Slow cadence (MOV-007).
pub const SLOW_INTERVAL_MS: u64 = 300_000;
/// A find session ends by itself after this long (FIND-002).
pub const FIND_MAX_MS: u64 = 900_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplerState {
    Moving,
    Stopped,
    /// Stopped away from the employer's home while on duty (set by the attendance logic).
    Waiting,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    High,
    Balanced,
}

/// What the shell asks the platform for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SamplerRequest {
    pub priority: Priority,
    pub interval_ms: u64,
    pub batching_allowed: bool,
}

/// Activity Recognition transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    InVehicle,
    Still,
}

/// What the request depends on besides the state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Context {
    pub on_duty: bool,
    pub employer_watching_live: bool,
    /// Elapsed time at which the employer opened a find session; `None` when none is open.
    pub find_open_since_ms: Option<u64>,
}

#[derive(Clone, Copy, Debug)]
pub struct Sampler {
    state: SamplerState,
    still_since_ms: Option<u64>,
    last_position: Option<LatLon>,
    stop_point: Option<LatLon>,
}

impl Sampler {
    pub fn new(state: SamplerState) -> Self {
        Self { state, still_since_ms: None, last_position: None, stop_point: None }
    }

    pub fn state(&self) -> SamplerState {
        self.state
    }

    pub fn on_activity(&mut self, activity: Activity, elapsed_ms: u64) {
        match activity {
            Activity::InVehicle => self.go_moving(),
            Activity::Still => {
                self.still_since_ms.get_or_insert(elapsed_ms);
            }
        }
    }

    /// Feeds a fix: remembers the position and applies the exit check.
    pub fn on_fix(&mut self, fix: &Fix) {
        self.last_position = Some(fix.position);
        let away = self.stop_point.is_some_and(|p| distance_m(p, fix.position).get() > EXIT_CHECK_M);
        if self.state != SamplerState::Moving && away {
            self.go_moving();
        }
    }

    /// Advances the stop timer.
    pub fn tick(&mut self, elapsed_ms: u64) {
        let timed_out = self.still_since_ms.is_some_and(|s| elapsed_ms.saturating_sub(s) >= STOP_TIMER_MS);
        if self.state == SamplerState::Moving && timed_out {
            self.state = SamplerState::Stopped;
            self.stop_point = self.last_position;
        }
    }

    /// Stopped becomes waiting; any other state is unchanged.
    pub fn mark_waiting(&mut self) {
        if self.state == SamplerState::Stopped {
            self.state = SamplerState::Waiting;
        }
    }

    fn go_moving(&mut self) {
        self.state = SamplerState::Moving;
        self.still_since_ms = None;
        self.stop_point = None;
    }

    /// The request now, or `None` when nothing should be sampled (off duty with no find session).
    pub fn request(&self, ctx: Context, elapsed_ms: u64) -> Option<SamplerRequest> {
        let find_open = ctx.find_open_since_ms.is_some_and(|s| elapsed_ms.saturating_sub(s) < FIND_MAX_MS);
        let fast = |batching_allowed| SamplerRequest { priority: Priority::High, interval_ms: FAST_INTERVAL_MS, batching_allowed };
        if find_open {
            return Some(SamplerRequest { priority: Priority::High, interval_ms: FIND_INTERVAL_MS, batching_allowed: false });
        }
        if !ctx.on_duty {
            return None;
        }
        Some(match self.state {
            SamplerState::Moving => fast(!ctx.employer_watching_live),
            SamplerState::Stopped | SamplerState::Waiting => SamplerRequest {
                priority: Priority::Balanced,
                interval_ms: SLOW_INTERVAL_MS,
                batching_allowed: true,
            },
        })
    }
}

/// Running totals of a shift's trace. There is no cap on the shift length (FUEL-025).
#[derive(Clone, Copy, Debug, Default)]
pub struct ShiftTrace {
    samples: u64,
    distance_m: u64,
    last: Option<LatLon>,
}

impl ShiftTrace {
    pub fn add(&mut self, fix: &Fix) {
        if let Some(prev) = self.last {
            self.distance_m += u64::from(distance_m(prev, fix.position).get());
        }
        self.last = Some(fix.position);
        self.samples += 1;
    }

    pub fn samples(&self) -> u64 {
        self.samples
    }

    /// Raw path-sum in metres; the filtered trip distance (MOV-012) is md-maps' job. It feeds the odometer cross-check.
    pub fn distance_m(&self) -> u64 {
        self.distance_m
    }
}
