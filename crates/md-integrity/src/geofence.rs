//! Owner unit: md-integrity
//! The three-state geofence verdict (MOV-020, INT-21, INT-23, INT-27) and coverage honesty (INT-28).
//! The rule and distance are md-attendance's (INT-21, WF-27); this module only adapts its types and keeps the coverage-honesty helpers.

use md_attendance::geofence::distance_m;
use md_types::geometry::{LatLon, Metres};
use md_types::time::Timestamp;

pub use md_attendance::geofence::{TEST_VECTORS, Verdict, verdict_by_distance};

/// A circular place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fence {
    pub center: LatLon,
    pub radius: Metres,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fix {
    pub point: LatLon,
    /// Reported accuracy radius; `None` when the platform gave none.
    pub accuracy: Option<Metres>,
    pub mock: bool,
    pub at: Timestamp,
}

/// Judges one fix. A mock fix, a missing accuracy, accuracy 0 or above 100 m is `Unknown` (MOV-020, INT-27).
pub fn judge(fix: &Fix, fence: &Fence) -> Verdict {
    let Some(acc) = fix.accuracy else {
        return Verdict::Unknown;
    };
    if fix.mock {
        return Verdict::Unknown;
    }
    verdict_by_distance(distance_m(fix.point, fence.center), acc.get(), fence.radius.get())
}

/// A fix with `mock` set is left out of fuel path-sums (INT-27).
pub fn counts_for_path_sum(fix: &Fix) -> bool {
    !fix.mock
}

/// What a period reads as: no data, or a verdict (INT-28).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judged {
    NoData,
    Verdict(Verdict),
}

/// No fix at all is `NoData`; a fix that cannot be judged is `Unknown`.
pub fn judge_optional(fix: Option<&Fix>, fence: &Fence) -> Judged {
    fix.map_or(Judged::NoData, |f| Judged::Verdict(judge(f, fence)))
}

/// Gaps longer than `max_gap_ms` between consecutive fixes, as `(from, to)`. `times` need not be sorted.
pub fn no_data_gaps(times: &[Timestamp], max_gap_ms: i64) -> Vec<(Timestamp, Timestamp)> {
    let mut sorted: Vec<i64> = times.iter().map(|t| t.unix_millis()).collect();
    sorted.sort_unstable();
    sorted
        .windows(2)
        .filter_map(|w| match w {
            [a, b] if b.saturating_sub(*a) > max_gap_ms => Some((Timestamp::from_unix_millis(*a), Timestamp::from_unix_millis(*b))),
            _ => None,
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sampler {
    Live,
    /// Last fix older than the stale limit.
    Stale,
    /// No fix ever seen.
    Silent,
}

pub fn sampler_status(last_fix: Option<Timestamp>, now: Timestamp, stale_after_ms: i64) -> Sampler {
    match last_fix {
        None => Sampler::Silent,
        Some(t) if now.unix_millis().saturating_sub(t.unix_millis()) > stale_after_ms => Sampler::Stale,
        Some(_) => Sampler::Live,
    }
}
