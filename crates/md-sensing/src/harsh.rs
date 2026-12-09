//! Owner unit: md-sensing-detect
//! Module `harsh` of md-sensing: harsh acceleration, braking and cornering from car-axis motion, the capture gate (DRIVE-005) and
//! the severe level that raises a flag (DRIVE-004). Pure state machine; time comes in on each sample.

use crate::align::CarMotion;
use crate::ports::{MotionSample, MotionSensorSource, MotionSensorSourceError};
use md_types::time::Timestamp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HarshKind {
    Acceleration,
    Braking,
    Cornering,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HarshLevel {
    Harsh,
    Severe,
}

/// A detected harsh event. The trip and the place are attached by the caller from its trip and fix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HarshEvent {
    pub kind: HarshKind,
    pub level: HarshLevel,
    pub start: Timestamp,
    pub duration_ms: u32,
    pub peak_mg: u32,
}

impl HarshEvent {
    /// DRIVE-004: only the severe level raises a flag; every other harsh event is a metric.
    pub fn raises_flag(&self) -> bool {
        self.level == HarshLevel::Severe
    }
}

/// Thresholds in milli-g. The values are a starting point; the labelled reference drive set (DRIVE-001, evidence row) tunes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HarshConfig {
    pub accel_mg: u32,
    pub brake_mg: u32,
    pub corner_mg: u32,
    pub severe_accel_mg: u32,
    pub severe_brake_mg: u32,
    pub severe_corner_mg: u32,
    /// An exceedance shorter than this is a bump, not an event.
    pub min_duration_ms: u32,
}

impl Default for HarshConfig {
    fn default() -> Self {
        Self {
            accel_mg: 300,
            brake_mg: 350,
            corner_mg: 350,
            severe_accel_mg: 500,
            severe_brake_mg: 600,
            severe_corner_mg: 600,
            min_duration_ms: 300,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum HarshError {
    #[error("sample is not later than the previous one")]
    OutOfOrder,
}

#[derive(Clone, Copy, Debug)]
struct Run {
    start: Timestamp,
    peak: u32,
}

/// Detects events one sample at a time.
#[derive(Debug)]
pub struct HarshDetector {
    cfg: HarshConfig,
    last: Option<Timestamp>,
    runs: [Option<Run>; 3],
}

const KINDS: [HarshKind; 3] = [HarshKind::Acceleration, HarshKind::Braking, HarshKind::Cornering];

impl HarshDetector {
    pub fn new(cfg: HarshConfig) -> Self {
        Self { cfg, last: None, runs: [None; 3] }
    }

    fn limits(&self, i: usize) -> (u32, u32) {
        let c = &self.cfg;
        [(c.accel_mg, c.severe_accel_mg), (c.brake_mg, c.severe_brake_mg), (c.corner_mg, c.severe_corner_mg)][i]
    }

    fn close(&mut self, i: usize, end: Timestamp) -> Option<HarshEvent> {
        let run = self.runs[i].take()?;
        let ms = u32::try_from(end.unix_millis().saturating_sub(run.start.unix_millis())).unwrap_or(u32::MAX);
        if ms < self.cfg.min_duration_ms {
            return None;
        }
        let (_, severe) = self.limits(i);
        let level = if run.peak >= severe { HarshLevel::Severe } else { HarshLevel::Harsh };
        Some(HarshEvent { kind: KINDS[i], level, start: run.start, duration_ms: ms, peak_mg: run.peak })
    }

    /// Feed one car-axis sample; returns the events that ended with it (an event ends at the first sample back under its threshold).
    pub fn feed(&mut self, m: CarMotion) -> Result<Vec<HarshEvent>, HarshError> {
        if self.last.is_some_and(|l| m.at <= l) {
            return Err(HarshError::OutOfOrder);
        }
        self.last = Some(m.at);
        let magnitudes = [
            m.longitudinal_mg.max(0).unsigned_abs(),
            m.longitudinal_mg.min(0).unsigned_abs(),
            m.lateral_mg.unsigned_abs(),
        ];
        let mut out = Vec::new();
        for (i, mag) in magnitudes.into_iter().enumerate() {
            if mag >= self.limits(i).0 {
                let run = self.runs[i].get_or_insert(Run { start: m.at, peak: 0 });
                run.peak = run.peak.max(mag);
            } else if let Some(e) = self.close(i, m.at) {
                out.push(e);
            }
        }
        Ok(out)
    }

    /// End of the trip: events still running end at the last sample time.
    pub fn finish(&mut self) -> Vec<HarshEvent> {
        let end = self.last.unwrap_or(Timestamp::from_unix_millis(0));
        (0..3).filter_map(|i| self.close(i, end)).collect()
    }

    /// Drop running candidates (capture stopped); nothing is emitted for them.
    pub fn reset(&mut self) {
        self.runs = [None; 3];
        self.last = None;
    }
}

/// DRIVE-005: motion capture runs only on duty while moving, and never in the stop state (MOV-008).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureGate {
    pub on_duty: bool,
    pub moving: bool,
    pub stop_state: bool,
}

impl CaptureGate {
    pub fn is_open(&self) -> bool {
        self.on_duty && self.moving && !self.stop_state
    }

    /// Reads the sensor only when the gate is open; closed, the sensor is not touched at all.
    pub fn poll<S: MotionSensorSource>(&self, src: &S) -> Result<Option<MotionSample>, MotionSensorSourceError> {
        if self.is_open() {
            src.poll()
        } else {
            Ok(None)
        }
    }
}
