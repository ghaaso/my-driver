//! Owner unit: md-location
//! Module `clean`: the raw fix (every signal of INTEGRITY 2.7, no verdict field) and trail cleaning (monotonic order, no duplicates).

use md_types::geometry::{LatLon, Metres};
use md_types::time::Timestamp;

/// Where a fix came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Fused,
    Gps,
    Network,
    Other,
}

/// GNSS measurements, where the chipset supports them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gnss {
    pub satellites: u8,
    /// Bit set of constellations in view.
    pub constellations: u8,
    /// Spread of carrier-to-noise density, in tenths of dB-Hz.
    pub cn0_spread_dbhz_x10: u16,
    /// Automatic gain control level, in tenths of dB.
    pub agc_db_x10: i16,
    /// Multipath indicator, parts per thousand.
    pub multipath_permille: u16,
}

/// One position ping with the raw signals the flag engine needs. It carries evidence only: no verdict field (INT-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fix {
    /// Wall-clock claim of the phone.
    pub captured_at: Timestamp,
    /// When the product received it.
    pub received_at: Timestamp,
    /// Monotonic milliseconds since boot: the ordering key (MOV-037).
    pub elapsed_ms: u64,
    pub position: LatLon,
    pub accuracy: Metres,
    pub provider: Provider,
    pub speed_cm_s: Option<u32>,
    pub speed_accuracy_cm_s: Option<u32>,
    pub is_mock: bool,
    /// Age of the fix at capture (`elapsedRealtime` age), in milliseconds.
    pub age_ms: u32,
    pub clock_discontinuities: u32,
    pub gnss: Option<Gnss>,
    /// shortcut: the integrity level of INTEGRITY 2.2 is an opaque code here (md-location does not depend on md-integrity), type it when the shell wires both.
    pub integrity_level: Option<u8>,
}

/// Orders by monotonic elapsed time (never by the wall clock) and drops a repeated elapsed time, keeping the first.
pub fn clean(mut fixes: Vec<Fix>) -> Vec<Fix> {
    fixes.sort_by_key(|f| f.elapsed_ms);
    fixes.dedup_by_key(|f| f.elapsed_ms);
    fixes
}

/// Great-circle distance in whole metres (mean earth radius).
pub fn distance_m(a: LatLon, b: LatLon) -> Metres {
    const EARTH_M: f64 = 6_371_000.0;
    let rad = |e7: i32| (f64::from(e7) / 1e7).to_radians();
    let (la, lb) = (rad(a.lat().e7()), rad(b.lat().e7()));
    let dlat = lb - la;
    let dlon = rad(b.lon().e7()) - rad(a.lon().e7());
    let h = (dlat / 2.0).sin().powi(2) + la.cos() * lb.cos() * (dlon / 2.0).sin().powi(2);
    let metres = 2.0 * EARTH_M * h.sqrt().min(1.0).asin();
    // The value is finite and at most half the earth's circumference, so it fits a u32.
    Metres::new(metres.round() as u32)
}
