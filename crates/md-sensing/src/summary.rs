//! Owner unit: md-sensing-score
//! Module `summary` of md-sensing: the per-trip driving summary (DRIVE-003, ADR-008 D6). Pure: it takes the trip's 1 Hz speeds, the
//! matched distance and the detected events; no clock, no store.

use crate::harsh::{HarshEvent, HarshKind};
use crate::speeding::{Kmh, SpeedingConfig, SpeedingEpisode};

/// A fix at this speed or more counts as moving (ADR-008 D6, choice).
pub const MOVING_KMH: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TripDrivingSummary {
    /// Matched edge lengths (ADR-003 D7), in metres; supplied by the caller.
    pub distance_m: u32,
    /// Seconds from the first to the last fix.
    pub duration_s: u32,
    pub moving_s: u32,
    pub top_speed: Kmh,
    /// Seconds in speeding episodes over moving seconds, in percent (0 when never moving).
    pub over_limit_pct: f64,
    pub speeding_episodes: u32,
    pub speeding_flags: u32,
    pub harsh_acceleration: u32,
    pub harsh_braking: u32,
    pub harsh_cornering: u32,
    pub severe_events: u32,
    /// Population standard deviation of fix speed over the moving fixes, km/h.
    pub speed_variation: f64,
}

impl TripDrivingSummary {
    /// `speeds` are the trip's fixes at 1 Hz, in order.
    pub fn compute(
        speeds: &[Kmh],
        distance_m: u32,
        episodes: &[SpeedingEpisode],
        events: &[HarshEvent],
        cfg: &SpeedingConfig,
    ) -> Self {
        let moving: Vec<f64> = speeds.iter().filter(|s| s.0 >= MOVING_KMH).map(|s| f64::from(s.0)).collect();
        let moving_s = moving.len() as u32;
        let speeding_ms: u64 = episodes.iter().map(|e| u64::from(e.duration_ms)).sum();
        let over_limit_pct = if moving_s == 0 { 0.0 } else { (100.0 * speeding_ms as f64 / (f64::from(moving_s) * 1000.0)).min(100.0) };
        let speed_variation = if moving.is_empty() {
            0.0
        } else {
            let mean = moving.iter().sum::<f64>() / moving.len() as f64;
            (moving.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / moving.len() as f64).sqrt()
        };
        let count = |k: HarshKind| events.iter().filter(|e| e.kind == k).count() as u32;
        Self {
            distance_m,
            duration_s: speeds.len().saturating_sub(1) as u32,
            moving_s,
            top_speed: top_speed(speeds),
            over_limit_pct,
            speeding_episodes: episodes.len() as u32,
            speeding_flags: episodes.iter().filter(|e| e.raises_flag(cfg)).count() as u32,
            harsh_acceleration: count(HarshKind::Acceleration),
            harsh_braking: count(HarshKind::Braking),
            harsh_cornering: count(HarshKind::Cornering),
            severe_events: events.iter().filter(|e| e.raises_flag()).count() as u32,
            speed_variation,
        }
    }

    pub fn harsh_total(&self) -> u32 {
        self.harsh_acceleration + self.harsh_braking + self.harsh_cornering
    }

    /// Count per 100 km; 0 for a trip with no distance.
    pub fn per_100km(&self, count: u32) -> f64 {
        if self.distance_m == 0 { 0.0 } else { f64::from(count) * 100_000.0 / f64::from(self.distance_m) }
    }
}

/// The highest 3 s rolling median of fix speed, so one bad fix cannot set it (ADR-008 D6). Under 3 fixes: the maximum.
fn top_speed(speeds: &[Kmh]) -> Kmh {
    if speeds.len() < 3 {
        return speeds.iter().copied().max().unwrap_or_default();
    }
    speeds
        .windows(3)
        .map(|w| {
            let mut v = [w[0], w[1], w[2]];
            v.sort();
            v[1]
        })
        .max()
        .unwrap_or_default()
}
