//! Owner unit: md-integrity
//! The three-state geofence verdict (MOV-020, INT-21, INT-23, INT-27) and coverage honesty (INT-28).
//! One implementation; the rule itself is integer arithmetic in centimetres so every runtime agrees.

use md_types::geometry::{LatLon, Metres};
use md_types::thresholds::THRESHOLDS;
use md_types::time::Timestamp;

const EARTH_RADIUS_M: f64 = 6_371_000.0;
const CM_PER_M: u64 = 100;
const E7: f64 = 1e7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Inside,
    Outside,
    Unknown,
}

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

/// Great-circle distance in centimetres, as (floor, ceil). Haversine; the pair lets the rule round against the claim.
pub fn distance_cm(a: LatLon, b: LatLon) -> (u64, u64) {
    let rad = |e7: i32| f64::from(e7) / E7 * std::f64::consts::PI / 180.0;
    let (la1, la2) = (rad(a.lat().e7()), rad(b.lat().e7()));
    let (dla, dlo) = (la2 - la1, rad(b.lon().e7()) - rad(a.lon().e7()));
    let h = (dla / 2.0).sin().powi(2) + la1.cos() * la2.cos() * (dlo / 2.0).sin().powi(2);
    let cm = 2.0 * EARTH_RADIUS_M * h.sqrt().min(1.0).asin() * 100.0;
    // Finite and below 2.1e9 (half the earth's circumference in cm), so the casts are exact.
    if !cm.is_finite() {
        return (u64::MAX, u64::MAX);
    }
    (cm.floor() as u64, cm.ceil() as u64)
}

/// The shared rule: inside if d + a <= r, outside if d - a > r, else unknown (INT-21).
/// `accuracy_m == 0` and accuracy above the shared ceiling are unknown (INT-23). Distance in cm, metres otherwise.
pub fn verdict_by_distance(distance_floor_cm: u64, distance_ceil_cm: u64, accuracy_m: u32, radius_m: u32) -> Verdict {
    if accuracy_m == 0 || !THRESHOLDS.accuracy_acceptable(Metres::new(accuracy_m)) {
        return Verdict::Unknown;
    }
    let a = u64::from(accuracy_m).saturating_mul(CM_PER_M);
    let r = u64::from(radius_m).saturating_mul(CM_PER_M);
    if distance_ceil_cm.saturating_add(a) <= r {
        Verdict::Inside
    } else if distance_floor_cm.saturating_sub(a) > r {
        Verdict::Outside
    } else {
        Verdict::Unknown
    }
}

/// Test vectors shared with every runtime: (distance cm, accuracy m, radius m, verdict).
pub const TEST_VECTORS: &[(u64, u32, u32, Verdict)] = &[
    (0, 10, 100, Verdict::Inside),
    (9_000, 10, 100, Verdict::Inside),
    (9_001, 10, 100, Verdict::Unknown),
    (11_000, 10, 100, Verdict::Unknown),
    (11_001, 10, 100, Verdict::Outside),
    (50_000, 100, 100, Verdict::Outside),
    (50_000, 101, 100, Verdict::Unknown),
    (5_000, 0, 100, Verdict::Unknown),
];

/// Judges one fix. A mock fix, a missing accuracy, accuracy 0 or above 100 m is `Unknown` (MOV-020, INT-27).
pub fn judge(fix: &Fix, fence: &Fence) -> Verdict {
    let Some(acc) = fix.accuracy else {
        return Verdict::Unknown;
    };
    if fix.mock {
        return Verdict::Unknown;
    }
    let (lo, hi) = distance_cm(fix.point, fence.center);
    verdict_by_distance(lo, hi, acc.get(), fence.radius.get())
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
