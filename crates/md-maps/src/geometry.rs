//! Owner unit: md-maps-match
//! Module `geometry` of md-maps: distance and bearing on the earth. Never planar degrees (ADR-003 D7).
//! `haversine_m` is the cheap sphere distance for path-sums; `geodesic` is Vincenty on WGS84 for "find my driver" (FIND-001).

use md_types::geometry::{LatLon, Latitude, Longitude};

const EARTH_RADIUS_M: f64 = 6_371_008.8;
const WGS84_A: f64 = 6_378_137.0;
const WGS84_F: f64 = 1.0 / 298.257_223_563;

/// Degrees from the e7 integer form.
pub fn lat_deg(p: LatLon) -> f64 {
    f64::from(p.lat().e7()) / 1e7
}
pub fn lon_deg(p: LatLon) -> f64 {
    f64::from(p.lon().e7()) / 1e7
}

/// `p` moved by the given e7 offsets, clamped into the valid range (so a search box near the poles cannot fail).
pub fn offset_e7(p: LatLon, dlat_e7: i64, dlon_e7: i64) -> LatLon {
    let lat = (i64::from(p.lat().e7()) + dlat_e7).clamp(-900_000_000, 900_000_000) as i32;
    let lon = (i64::from(p.lon().e7()) + dlon_e7).clamp(-1_800_000_000, 1_800_000_000) as i32;
    match (Latitude::from_e7(lat), Longitude::from_e7(lon)) {
        (Ok(la), Ok(lo)) => LatLon::new(la, lo),
        _ => p, // unreachable after the clamp; keeping `p` is the safe answer
    }
}

/// Great-circle distance in metres on a sphere of mean earth radius.
pub fn haversine_m(a: LatLon, b: LatLon) -> f64 {
    let (la, lb) = (lat_deg(a).to_radians(), lat_deg(b).to_radians());
    let dlat = lb - la;
    let dlon = (lon_deg(b) - lon_deg(a)).to_radians();
    let h = (dlat / 2.0).sin().powi(2) + la.cos() * lb.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().min(1.0).asin()
}

/// Initial bearing from `a` to `b` on a sphere, degrees clockwise from north, in 0..360.
pub fn spherical_bearing(a: LatLon, b: LatLon) -> f64 {
    let (la, lb) = (lat_deg(a).to_radians(), lat_deg(b).to_radians());
    let dlon = (lon_deg(b) - lon_deg(a)).to_radians();
    let y = dlon.sin() * lb.cos();
    let x = la.cos() * lb.sin() - la.sin() * lb.cos() * dlon.cos();
    normalize_deg(y.atan2(x).to_degrees())
}

pub fn normalize_deg(d: f64) -> f64 {
    d.rem_euclid(360.0)
}

/// Distance and initial bearing between two points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geodesic {
    pub distance_m: f64,
    pub bearing_deg: f64,
}

/// Vincenty's inverse formula on WGS84. Falls back to the sphere for the rare near-antipodal pair
/// where the iteration does not converge (a find session never spans half the earth).
pub fn geodesic(a: LatLon, b: LatLon) -> Geodesic {
    let sphere = Geodesic { distance_m: haversine_m(a, b), bearing_deg: spherical_bearing(a, b) };
    if a == b {
        return Geodesic { distance_m: 0.0, bearing_deg: 0.0 };
    }
    let b_ax = WGS84_A * (1.0 - WGS84_F);
    let l = (lon_deg(b) - lon_deg(a)).to_radians();
    let u1 = ((1.0 - WGS84_F) * lat_deg(a).to_radians().tan()).atan();
    let u2 = ((1.0 - WGS84_F) * lat_deg(b).to_radians().tan()).atan();
    let (su1, cu1, su2, cu2) = (u1.sin(), u1.cos(), u2.sin(), u2.cos());
    let mut lambda = l;
    for _ in 0..200 {
        let (sl, cl) = (lambda.sin(), lambda.cos());
        let sin_sigma = ((cu2 * sl).powi(2) + (cu1 * su2 - su1 * cu2 * cl).powi(2)).sqrt();
        if sin_sigma == 0.0 {
            return Geodesic { distance_m: 0.0, bearing_deg: 0.0 };
        }
        let cos_sigma = su1 * su2 + cu1 * cu2 * cl;
        let sigma = sin_sigma.atan2(cos_sigma);
        let sin_alpha = cu1 * cu2 * sl / sin_sigma;
        let cos2_alpha = 1.0 - sin_alpha * sin_alpha;
        let cos_2sm = if cos2_alpha == 0.0 { 0.0 } else { cos_sigma - 2.0 * su1 * su2 / cos2_alpha };
        let c = WGS84_F / 16.0 * cos2_alpha * (4.0 + WGS84_F * (4.0 - 3.0 * cos2_alpha));
        let next = l
            + (1.0 - c) * WGS84_F * sin_alpha * (sigma + c * sin_sigma * (cos_2sm + c * cos_sigma * (-1.0 + 2.0 * cos_2sm * cos_2sm)));
        if (next - lambda).abs() < 1e-12 {
            let u_sq = cos2_alpha * (WGS84_A * WGS84_A - b_ax * b_ax) / (b_ax * b_ax);
            let big_a = 1.0 + u_sq / 16384.0 * (4096.0 + u_sq * (-768.0 + u_sq * (320.0 - 175.0 * u_sq)));
            let big_b = u_sq / 1024.0 * (256.0 + u_sq * (-128.0 + u_sq * (74.0 - 47.0 * u_sq)));
            let d_sigma = big_b
                * sin_sigma
                * (cos_2sm
                    + big_b / 4.0
                        * (cos_sigma * (-1.0 + 2.0 * cos_2sm * cos_2sm)
                            - big_b / 6.0 * cos_2sm * (-3.0 + 4.0 * sin_sigma * sin_sigma) * (-3.0 + 4.0 * cos_2sm * cos_2sm)));
            let (sl, cl) = (next.sin(), next.cos());
            let azimuth = (cu2 * sl).atan2(cu1 * su2 - su1 * cu2 * cl).to_degrees();
            return Geodesic { distance_m: b_ax * big_a * (sigma - d_sigma), bearing_deg: normalize_deg(azimuth) };
        }
        lambda = next;
    }
    sphere
}

/// Where the other point lies relative to the way a phone points: -180..180, positive to the right.
pub fn relative_bearing(bearing_deg: f64, heading_deg: f64) -> f64 {
    let d = normalize_deg(bearing_deg - heading_deg);
    if d > 180.0 { d - 360.0 } else { d }
}

/// Nearest point of a polyline to `p`, in a local flat frame around `p` (fine for the 100 m search radius).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projection {
    /// Distance from `p` to the polyline, metres.
    pub distance_m: f64,
    /// Fraction 0..=1 of the polyline's flat length at the nearest point.
    pub fraction: f64,
}

pub fn project_onto(p: LatLon, line: &[LatLon]) -> Option<Projection> {
    let kx = lat_deg(p).to_radians().cos() * 111_319.49;
    let ky = 110_574.0;
    let xy = |q: LatLon| ((lon_deg(q) - lon_deg(p)) * kx, (lat_deg(q) - lat_deg(p)) * ky);
    let pts: Vec<(f64, f64)> = line.iter().map(|&q| xy(q)).collect();
    let total: f64 = pts.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
    let mut best: Option<Projection> = None;
    let mut before = 0.0;
    for w in pts.windows(2) {
        let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let len2 = dx * dx + dy * dy;
        let t = if len2 == 0.0 { 0.0 } else { (-(w[0].0 * dx + w[0].1 * dy) / len2).clamp(0.0, 1.0) };
        let d = (w[0].0 + t * dx).hypot(w[0].1 + t * dy);
        let seg = len2.sqrt();
        if best.is_none_or(|b| d < b.distance_m) {
            let fraction = if total == 0.0 { 0.0 } else { (before + t * seg) / total };
            best = Some(Projection { distance_m: d, fraction });
        }
        before += seg;
    }
    best
}

// ---- trace distance: the haversine path-sum (FUEL-005, FUEL-024, MOV-012) ----

/// Least trusted samples a path-sum needs to give a distance.
pub const MIN_TRUSTED_SAMPLES: usize = 5;
/// Fixes with a worse accuracy radius are not trusted (metres).
pub const MAX_FIX_ACCURACY_M: u32 = 50;
/// Segments shorter than this are parked jitter (metres).
pub const MIN_SEGMENT_M: f64 = 10.0;
/// Segments implying more than this are "teleports" (metres per second).
pub const MAX_SPEED_MPS: f64 = 35.0;
/// Doppler speed under this means the car is stationary (metres per second).
pub const STATIONARY_MPS: f64 = 0.5;

/// One position fix of a trace. `elapsed_ms` is the monotonic elapsed-realtime clock, not wall time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceFix {
    pub pos: LatLon,
    pub accuracy: md_types::geometry::Metres,
    pub elapsed_ms: i64,
    /// Doppler speed when the provider gave one.
    pub speed_mps: Option<f64>,
    pub mock: bool,
}

/// Why a fix or a segment is left out of the distance. Every one stays in the trace as evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exclusion {
    Mock,
    Inaccurate,
    OutOfOrder,
    Stationary,
    TooShort,
    Teleport,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PathSum {
    /// Fixes that passed the mock, accuracy and ordering gates.
    pub trusted_samples: usize,
    /// `None` when fewer than the required trusted samples.
    pub metres: Option<f64>,
    /// Half-width of the uncertainty band: per used segment, the two accuracy radii capped at the segment.
    /// shortcut: not calibrated; D2 leaves the band unparameterised until the field test.
    pub band_m: f64,
    /// Share (0..=1) of the trace's time span covered by valid segments.
    pub coverage: f64,
    /// (index of the fix, reason): a fix gate, or the segment ending at that fix.
    pub excluded: Vec<(usize, Exclusion)>,
}

/// The haversine path-sum over `fixes`, which must be in trace order. Needs `min_samples` trusted fixes.
pub fn path_sum(fixes: &[TraceFix], min_samples: usize) -> PathSum {
    let mut excluded = Vec::new();
    let mut trusted: Vec<usize> = Vec::new();
    for (i, f) in fixes.iter().enumerate() {
        if f.mock {
            excluded.push((i, Exclusion::Mock));
        } else if f.accuracy.get() > MAX_FIX_ACCURACY_M {
            excluded.push((i, Exclusion::Inaccurate));
        } else if trusted.last().is_some_and(|&p| f.elapsed_ms <= fixes[p].elapsed_ms) {
            excluded.push((i, Exclusion::OutOfOrder));
        } else {
            trusted.push(i);
        }
    }
    let (mut metres, mut band, mut covered_ms) = (0.0, 0.0, 0_i64);
    for w in trusted.windows(2) {
        let (a, b) = (&fixes[w[0]], &fixes[w[1]]);
        let len = haversine_m(a.pos, b.pos);
        let dt_ms = b.elapsed_ms - a.elapsed_ms;
        if len / (dt_ms as f64 / 1000.0) > MAX_SPEED_MPS {
            excluded.push((w[1], Exclusion::Teleport));
            continue;
        }
        covered_ms += dt_ms;
        if b.speed_mps.is_some_and(|s| s < STATIONARY_MPS) {
            excluded.push((w[1], Exclusion::Stationary));
        } else if len < MIN_SEGMENT_M {
            excluded.push((w[1], Exclusion::TooShort));
        } else {
            metres += len;
            band += (f64::from(a.accuracy.get()) + f64::from(b.accuracy.get())).min(len);
        }
    }
    let span = match (fixes.first(), fixes.last()) {
        (Some(a), Some(b)) => (b.elapsed_ms - a.elapsed_ms).max(0),
        _ => 0,
    };
    excluded.sort_by_key(|&(i, _)| i);
    PathSum {
        trusted_samples: trusted.len(),
        metres: (trusted.len() >= min_samples).then_some(metres),
        band_m: band,
        coverage: if span == 0 { 0.0 } else { (covered_ms as f64 / span as f64).min(1.0) },
        excluded,
    }
}

/// Number of sampling gaps over twice the cadence (MOV-013); the trip's distance is partial when it is not zero.
pub fn gap_count(fixes: &[TraceFix], cadence_ms: i64) -> u32 {
    let n = fixes.windows(2).filter(|w| w[1].elapsed_ms - w[0].elapsed_ms > 2 * cadence_ms).count();
    u32::try_from(n).unwrap_or(u32::MAX)
}
