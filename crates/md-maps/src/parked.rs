//! Owner unit: md-maps-match
//! Module `parked` of md-maps: the parked fix saved at a trip's last stop (FIND-006, D-46) and the "find my driver"
//! guidance computed on the phones from their own fixes (FIND-001, FIND-005). Pure arithmetic: no network, no map API (FIND-004).

use md_types::geometry::{LatLon, Metres};

use crate::geometry::{TraceFix, geodesic, relative_bearing};

/// The parked fix is the best-accuracy fix of the stop's first three minutes.
pub const PARKED_WINDOW_MS: i64 = 3 * 60 * 1000;
/// Within this the guidance switches to "close" (metres).
pub const CLOSE_M: f64 = 50.0;
/// When either accuracy is worse than this the guidance says so (metres).
pub const LOW_ACCURACY_M: u32 = 30;

/// The saved parked position, with the optional one-tap photo of the level or pillar sign.
#[derive(Clone, Debug, PartialEq)]
pub struct ParkedFix {
    pub pos: LatLon,
    pub accuracy: Metres,
    pub photo: Option<String>,
}

impl ParkedFix {
    /// One tap adds the photo; nothing is required of the driver.
    pub fn with_photo(mut self, photo_ref: impl Into<String>) -> Self {
        self.photo = Some(photo_ref.into());
        self
    }
}

/// Picks the parked fix from the fixes of a stop that began at `stop_start_elapsed_ms`: the best accuracy within the
/// first three minutes, the earliest among equals. `None` when the stop has no usable fix. Mock fixes are never used.
pub fn parked_fix(fixes: &[TraceFix], stop_start_elapsed_ms: i64) -> Option<ParkedFix> {
    fixes
        .iter()
        .filter(|f| !f.mock && f.elapsed_ms >= stop_start_elapsed_ms && f.elapsed_ms - stop_start_elapsed_ms <= PARKED_WINDOW_MS)
        .min_by_key(|f| (f.accuracy, f.elapsed_ms))
        .map(|f| ParkedFix { pos: f.pos, accuracy: f.accuracy, photo: None })
}

/// A position with its accuracy radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub pos: LatLon,
    pub accuracy: Metres,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuidanceMode {
    Far,
    /// Within about 50 m or the radii overlap: show the parked fix, offer call and WhatsApp.
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guidance {
    /// Central distance in metres (geodesic).
    pub distance_m: f64,
    /// The range from both accuracy radii; the low end never goes below 0.
    pub range_m: (f64, f64),
    /// Bearing from the employer to the driver, degrees clockwise from north.
    pub bearing_deg: f64,
    /// The same bearing relative to where the employer's phone points, -180..180.
    pub relative_deg: f64,
    pub mode: GuidanceMode,
    /// The parked fix is the target (better accuracy than the live fix, or no live fix).
    pub used_parked: bool,
    /// Show the parked fix (close mode, when one exists).
    pub show_parked: bool,
    pub low_accuracy_notice: bool,
}

/// Guidance from the employer's reading and compass heading to the driver, on or off duty.
/// The parked fix is the target whenever the driver's live fix is missing or less accurate than it.
/// `None` when the driver has neither a live nor a parked fix.
pub fn guide(employer: Reading, heading_deg: f64, live: Option<Reading>, parked: Option<&ParkedFix>) -> Option<Guidance> {
    let parked_r = parked.map(|p| Reading { pos: p.pos, accuracy: p.accuracy });
    let (target, used_parked) = match (live, parked_r) {
        (Some(l), Some(p)) if l.accuracy > p.accuracy => (p, true),
        (Some(l), _) => (l, false),
        (None, Some(p)) => (p, true),
        (None, None) => return None,
    };
    let g = geodesic(employer.pos, target.pos);
    let radii = f64::from(employer.accuracy.get()) + f64::from(target.accuracy.get());
    let range_m = ((g.distance_m - radii).max(0.0), g.distance_m + radii);
    let mode = if g.distance_m <= CLOSE_M || g.distance_m <= radii { GuidanceMode::Close } else { GuidanceMode::Far };
    let worst = [Some(employer.accuracy), live.map(|l| l.accuracy), parked_r.map(|p| p.accuracy)]
        .into_iter()
        .flatten()
        .max()
        .unwrap_or_default();
    Some(Guidance {
        distance_m: g.distance_m,
        range_m,
        bearing_deg: g.bearing_deg,
        relative_deg: relative_bearing(g.bearing_deg, heading_deg),
        mode,
        used_parked,
        show_parked: mode == GuidanceMode::Close && parked.is_some(),
        low_accuracy_notice: worst.get() > LOW_ACCURACY_M,
    })
}
