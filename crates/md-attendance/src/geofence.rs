//! Owner unit: md-attendance-duty
//! Module `geofence` of md-attendance: fixes, the three-state verdict (D-47), the departure margin, re-registration of OS fences on duty (MOV-019) and the phone-side arrival check (MOV-025, G-40).

use md_types::geometry::{LatLon, Metres};
use md_types::thresholds::THRESHOLDS;
use md_types::time::Timestamp;

use crate::places::{Place, Shape, pt, ring_contains};
use crate::ports::{GeofenceSource, GeofenceSourceError};

/// A fix is judged only when its accuracy is above 0 and at most this many metres.
pub const MAX_CONFIDENT_ACCURACY_M: u32 = THRESHOLDS.arrival_accuracy_max.get();
/// A departure needs the fix beyond max(1.5 r, r + this) from the centre.
pub const DEPARTURE_MARGIN_M: u32 = 40;
/// The arrival check never warns for a fix closer than this to the place (the radius is widened to it).
pub const ARRIVAL_GATE_M: u32 = THRESHOLDS.arrival_distance_min.get();

const EARTH_RADIUS_M: f64 = 6_371_008.8;
const METRES_PER_DEGREE: f64 = 111_319.49;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("not a BSSID (six hex pairs separated by colons): {0:?}")]
pub struct BssidError(String);

/// A Wi-Fi access point address, stored lower case.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Bssid(String);

impl Bssid {
    pub fn parse(text: &str) -> Result<Self, BssidError> {
        let lower = text.trim().to_ascii_lowercase();
        let parts: Vec<&str> = lower.split(':').collect();
        let ok = parts.len() == 6 && parts.iter().all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_hexdigit()));
        if ok { Ok(Self(lower)) } else { Err(BssidError(text.to_owned())) }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One position reading with what the verdict needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub at: Timestamp,
    pub pos: LatLon,
    /// `None` when the platform gave no accuracy; `Some(0)` is also unusable.
    pub accuracy: Option<Metres>,
    pub is_mock: bool,
    pub bssid: Option<Bssid>,
}

impl Fix {
    fn usable_accuracy(&self) -> Option<f64> {
        match self.accuracy {
            Some(a) if !self.is_mock && a.get() > 0 && a.get() <= MAX_CONFIDENT_ACCURACY_M => Some(f64::from(a.get())),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Verdict {
    Inside,
    Outside,
    Unknown,
}

fn deg(e7: i32) -> f64 {
    f64::from(e7) / 1e7
}

/// Great-circle distance in metres.
pub fn distance_m(a: LatLon, b: LatLon) -> f64 {
    let (la, lb) = (deg(a.lat().e7()).to_radians(), deg(b.lat().e7()).to_radians());
    let dlon = (deg(b.lon().e7()) - deg(a.lon().e7())).to_radians();
    let h = ((lb - la) / 2.0).sin().powi(2) + la.cos() * lb.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().min(1.0).asin()
}

/// Metres east and north of `origin`.
fn project(origin: LatLon, p: LatLon) -> (f64, f64) {
    let lat0 = deg(origin.lat().e7()).to_radians();
    (
        (deg(p.lon().e7()) - deg(origin.lon().e7())) * lat0.cos() * METRES_PER_DEGREE,
        (deg(p.lat().e7()) - deg(origin.lat().e7())) * METRES_PER_DEGREE,
    )
}

/// Distance from the origin to the segment a-b.
fn origin_to_segment(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 { 0.0 } else { (-(a.0 * dx + a.1 * dy) / len2).clamp(0.0, 1.0) };
    (a.0 + t * dx).hypot(a.1 + t * dy)
}

fn boundary_distance(ring: &[LatLon], p: LatLon) -> f64 {
    let flat: Vec<(f64, f64)> = ring.iter().map(|v| project(p, *v)).collect();
    flat.iter().enumerate().map(|(i, &a)| origin_to_segment(a, flat[(i + 1) % flat.len()])).fold(f64::INFINITY, f64::min)
}

/// Metres from the place edge to `p`: negative inside, positive outside (a hole is outside).
pub fn signed_distance(shape: &Shape, p: LatLon) -> f64 {
    match shape {
        Shape::Circle { centre, radius } => distance_m(*centre, p) - f64::from(radius.get().get()),
        Shape::Polygon(poly) => {
            let ring = |r: &[LatLon]| r.iter().copied().map(pt).collect::<Vec<_>>();
            let inside = ring_contains(&ring(poly.outer()), pt(p)) && !poly.holes().iter().any(|h| ring_contains(&ring(h), pt(p)));
            let edge = poly.holes().iter().map(|h| boundary_distance(h, p)).fold(boundary_distance(poly.outer(), p), f64::min);
            if inside { -edge } else { edge }
        }
    }
}

/// The one rule (INT-21): `sd` is metres from the place edge (negative inside); inside when d + a <= r, outside when d - a > r, else unknown.
pub fn verdict_by_signed_distance(sd: f64, accuracy_m: f64) -> Verdict {
    if sd <= -accuracy_m {
        Verdict::Inside
    } else if sd > accuracy_m {
        Verdict::Outside
    } else {
        Verdict::Unknown
    }
}

/// The rule for a circle given the distance to its centre; unknown for accuracy 0 or above `MAX_CONFIDENT_ACCURACY_M`.
pub fn verdict_by_distance(distance_m: f64, accuracy_m: u32, radius_m: u32) -> Verdict {
    if accuracy_m == 0 || accuracy_m > MAX_CONFIDENT_ACCURACY_M {
        return Verdict::Unknown;
    }
    verdict_by_signed_distance(distance_m - f64::from(radius_m), f64::from(accuracy_m))
}

/// Test vectors shared with every runtime: (distance cm, accuracy m, radius m, verdict) (INT-21).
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

/// Inside when d + a <= r, outside when d - a > r, otherwise unknown; unknown without a usable accuracy or for a mock fix.
/// On a crossing, a BSSID in the place's list promotes unknown to inside (never for a mock fix).
pub fn judge(place: &Place, fix: &Fix, on_crossing: bool) -> Verdict {
    let verdict = match fix.usable_accuracy() {
        None => Verdict::Unknown,
        Some(a) => verdict_by_signed_distance(signed_distance(place.shape(), fix.pos), a),
    };
    let promoted = on_crossing
        && verdict == Verdict::Unknown
        && !fix.is_mock
        && fix.bssid.as_ref().is_some_and(|b| place.bssids().contains(b));
    if promoted { Verdict::Inside } else { verdict }
}

/// A departure needs the fix beyond max(1.5 r, r + 40 m) of a circle (beyond 40 m of a polygon edge) and an outside verdict.
pub fn departure_confirmed(place: &Place, fix: &Fix) -> bool {
    let margin = match place.shape() {
        Shape::Circle { radius, .. } => (f64::from(radius.get().get()) / 2.0).max(f64::from(DEPARTURE_MARGIN_M)),
        Shape::Polygon(_) => f64::from(DEPARTURE_MARGIN_M),
    };
    judge(place, fix, false) == Verdict::Outside && signed_distance(place.shape(), fix.pos) > margin
}

/// Why an OS fence was (re)registered, or that the duty stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistrationEvent {
    DutyStart,
    DutyStop,
    Reboot,
    DataClear,
    GeofenceNotAvailable,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RegistrationError {
    #[error("the OS refused a fence: {0}")]
    Source(GeofenceSourceError),
}

/// Registers the places with the OS only while on duty, again at every duty start, reboot, data clear and GEOFENCE_NOT_AVAILABLE (MOV-019).
#[derive(Clone, Copy, Debug, Default)]
pub struct Registrar {
    on_duty: bool,
}

impl Registrar {
    /// Returns how many fences were registered; off duty it registers none, whatever the event.
    pub fn on_event<S: GeofenceSource>(&mut self, event: RegistrationEvent, places: &[Place], src: &S) -> Result<usize, RegistrationError> {
        match event {
            RegistrationEvent::DutyStop => {
                self.on_duty = false;
                return Ok(0);
            }
            RegistrationEvent::DutyStart => self.on_duty = true,
            RegistrationEvent::Reboot | RegistrationEvent::DataClear | RegistrationEvent::GeofenceNotAvailable => {}
        }
        if !self.on_duty {
            return Ok(0);
        }
        for place in places {
            src.register(place.fence()).map_err(RegistrationError::Source)?;
        }
        Ok(places.len())
    }
}

/// What the arrival check tells the driver: how far away the fix is and the radius it was held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrivalWarning {
    pub distance: Metres,
    pub radius: Metres,
}

/// A confident fix farther from the place than max(its radius, 250 m) gives a warning with the distance. It never blocks: the result has no way to say stop.
pub fn arrival_check(place: &Place, fix: &Fix) -> Option<ArrivalWarning> {
    fix.usable_accuracy()?;
    let (distance, radius) = match place.shape() {
        Shape::Circle { centre, radius } => (distance_m(*centre, fix.pos), radius.get().get()),
        Shape::Polygon(_) => (signed_distance(place.shape(), fix.pos).max(0.0), 0),
    };
    let limit = radius.max(ARRIVAL_GATE_M);
    if distance > f64::from(limit) {
        Some(ArrivalWarning { distance: Metres::new(distance.round() as u32), radius: Metres::new(limit) })
    } else {
        None
    }
}
