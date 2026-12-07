//! Owner unit: md-sensing-score
//! Module `score` of md-sensing: the weekly driving score 0-100 (DRIVE-007, ADR-008 D6, OR-9) and the week's metrics beside the
//! driver's previous-4-week average (DRIVE-003). A pure function of trip summaries. Only employer-role use cases and the server
//! call it; the driver role never does, and nothing here feeds pay, rewards or goals in R1.

use crate::summary::TripDrivingSummary;

/// A trip under 2 km or 3 minutes gets metrics but does not count in the score (ADR-008 D6).
pub const MIN_TRIP_M: u32 = 2_000;
pub const MIN_TRIP_S: u32 = 180;
/// A week with less scored driving shows "not enough driving" instead of a score.
pub const MIN_WEEK_M: u32 = 50_000;

/// A whole-number score, 0 to 100 by construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Score(u8);

impl Score {
    pub fn new(v: u8) -> Option<Self> {
        (v <= 100).then_some(Self(v))
    }
    pub fn get(self) -> u8 {
        self.0
    }
    pub fn band(self) -> Band {
        match self.0 {
            90..=100 => Band::Low,
            75..=89 => Band::Mild,
            60..=74 => Band::Medium,
            _ => Band::High,
        }
    }
}

/// Risk band (Geotab's, ADR-008 D6); a score on a boundary takes the better band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    Low,
    Mild,
    Medium,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeeklyScore {
    NotEnoughDriving,
    Scored(Score),
}

/// Whether a trip counts in the weekly score.
pub fn counts_in_score(t: &TripDrivingSummary) -> bool {
    t.distance_m >= MIN_TRIP_M && t.duration_s >= MIN_TRIP_S
}

/// Week figures, distance-weighted from the week's trips (all trips for the metrics, scored trips for the score inputs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeekMetrics {
    pub distance_m: u32,
    pub moving_s: u32,
    pub top_speed_kmh: u32,
    pub over_limit_pct: f64,
    pub speeding_episodes: u32,
    pub harsh_acceleration_per_100km: f64,
    pub harsh_braking_per_100km: f64,
    pub harsh_cornering_per_100km: f64,
    pub speed_variation: f64,
}

pub fn week_metrics(trips: &[TripDrivingSummary]) -> WeekMetrics {
    let dist: u64 = trips.iter().map(|t| u64::from(t.distance_m)).sum();
    let moving: u64 = trips.iter().map(|t| u64::from(t.moving_s)).sum();
    let per100 = |f: fn(&TripDrivingSummary) -> u32| {
        if dist == 0 { 0.0 } else { trips.iter().map(|t| u64::from(f(t))).sum::<u64>() as f64 * 100_000.0 / dist as f64 }
    };
    // Over-limit share is moving-time weighted; speed variation is distance weighted.
    let over = if moving == 0 { 0.0 } else { trips.iter().map(|t| t.over_limit_pct * f64::from(t.moving_s)).sum::<f64>() / moving as f64 };
    let var = if dist == 0 { 0.0 } else { trips.iter().map(|t| t.speed_variation * f64::from(t.distance_m)).sum::<f64>() / dist as f64 };
    WeekMetrics {
        distance_m: dist.min(u64::from(u32::MAX)) as u32,
        moving_s: moving.min(u64::from(u32::MAX)) as u32,
        top_speed_kmh: trips.iter().map(|t| t.top_speed.0).max().unwrap_or(0),
        over_limit_pct: over,
        speeding_episodes: trips.iter().map(|t| t.speeding_episodes).sum(),
        harsh_acceleration_per_100km: per100(|t| t.harsh_acceleration),
        harsh_braking_per_100km: per100(|t| t.harsh_braking),
        harsh_cornering_per_100km: per100(|t| t.harsh_cornering),
        speed_variation: var,
    }
}

/// The driver's own average of the previous weeks (the caller passes at most the last 4); `None` when there are none.
pub fn previous_average(weeks: &[WeekMetrics]) -> Option<WeekMetrics> {
    if weeks.is_empty() {
        return None;
    }
    let n = weeks.len() as f64;
    let mean = |f: fn(&WeekMetrics) -> f64| weeks.iter().map(f).sum::<f64>() / n;
    Some(WeekMetrics {
        distance_m: mean(|w| f64::from(w.distance_m)).round() as u32,
        moving_s: mean(|w| f64::from(w.moving_s)).round() as u32,
        top_speed_kmh: mean(|w| f64::from(w.top_speed_kmh)).round() as u32,
        over_limit_pct: mean(|w| w.over_limit_pct),
        speeding_episodes: mean(|w| f64::from(w.speeding_episodes)).round() as u32,
        harsh_acceleration_per_100km: mean(|w| w.harsh_acceleration_per_100km),
        harsh_braking_per_100km: mean(|w| w.harsh_braking_per_100km),
        harsh_cornering_per_100km: mean(|w| w.harsh_cornering_per_100km),
        speed_variation: mean(|w| w.speed_variation),
    })
}

/// ADR-008 D6: S = 100 - 4 x over-limit % - 10 x speeding flags per 100 km; H = 100 - 5 x harsh per 100 km - 15 x severe per 100 km
/// (each part not below 0); score = round(0.6 S + 0.4 H). The coefficients are starting values to be tuned on real driving.
pub fn weekly_score(trips: &[TripDrivingSummary]) -> WeeklyScore {
    let scored: Vec<TripDrivingSummary> = trips.iter().copied().filter(counts_in_score).collect();
    let dist: u64 = scored.iter().map(|t| u64::from(t.distance_m)).sum();
    if dist < u64::from(MIN_WEEK_M) {
        return WeeklyScore::NotEnoughDriving;
    }
    let sum = |f: fn(&TripDrivingSummary) -> u32| scored.iter().map(|t| u64::from(f(t))).sum::<u64>() as f64 * 100_000.0 / dist as f64;
    let moving: u64 = scored.iter().map(|t| u64::from(t.moving_s)).sum();
    let over = if moving == 0 { 0.0 } else { scored.iter().map(|t| t.over_limit_pct * f64::from(t.moving_s)).sum::<f64>() / moving as f64 };
    let s = (100.0 - 4.0 * over - 10.0 * sum(|t| t.speeding_flags)).max(0.0);
    let h = (100.0 - 5.0 * sum(TripDrivingSummary::harsh_total) - 15.0 * sum(|t| t.severe_events)).max(0.0);
    let v = (0.6 * s + 0.4 * h).round().clamp(0.0, 100.0) as u8;
    Score::new(v).map_or(WeeklyScore::NotEnoughDriving, WeeklyScore::Scored)
}
