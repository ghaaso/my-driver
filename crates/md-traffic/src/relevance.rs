//! Owner unit: md-traffic
//! Which households an item reaches (TRAF-002): within 2 km of a relevant place, on a corridor edge, or city-only at record tier.

use crate::expiry::{EdgeId, ItemLocation, TrafficItem};
use md_types::geometry::{LatLon, Metres};

pub const RELEVANT_RADIUS: Metres = Metres::new(2_000);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarContext {
    pub city: String,
    /// Trip destination, today's errand and checklist places, the driver's position, named places.
    pub places: Vec<LatLon>,
    /// Edges of the car's recent matched trips (ADR-003 D8).
    pub corridor: Vec<EdgeId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relevance {
    No,
    Alert,
    /// City-only item: record tier, no alert.
    Record,
}

/// Great-circle distance in whole metres (haversine; ample for a 2 km test).
pub fn distance(a: LatLon, b: LatLon) -> Metres {
    let deg = |e7: i32| f64::from(e7) / 1e7_f64;
    let (la1, lo1, la2, lo2) = (deg(a.lat().e7()), deg(a.lon().e7()), deg(b.lat().e7()), deg(b.lon().e7()));
    let (p1, p2) = (la1.to_radians(), la2.to_radians());
    let (dp, dl) = ((la2 - la1).to_radians(), (lo2 - lo1).to_radians());
    let h = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    let m = 2.0 * 6_371_000.0 * h.sqrt().asin();
    Metres::new(m.round() as u32)
}

pub fn relevance(item: &TrafficItem, car: &CarContext) -> Relevance {
    let near = |p: LatLon, radius: u32| {
        car.places.iter().any(|&q| distance(p, q).get() <= RELEVANT_RADIUS.get().saturating_add(radius))
    };
    let hit = match &item.location {
        ItemLocation::Point(p) => near(*p, 0),
        ItemLocation::Area(p, r) => near(*p, r.get()),
        ItemLocation::Edge(e) => car.corridor.contains(e),
        ItemLocation::CityOnly => {
            return if item.city == car.city { Relevance::Record } else { Relevance::No };
        }
    };
    if hit { Relevance::Alert } else { Relevance::No }
}
