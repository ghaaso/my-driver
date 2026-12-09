//! Owner unit: md-attendance-duty
//! Module `places` of md-attendance: the employer's named places (circles and polygons with holes), validated at entry (MOV-017, MOV-018, MOV-024, MOV-047).

use md_types::geometry::{LatLon, Latitude, Longitude, Metres};

use crate::geofence::Bssid;
use crate::ports::Fence;

/// Radius given to a place when the editor is not told one (MOV-024).
pub const DEFAULT_RADIUS_M: u32 = 150;
/// The editor refuses a smaller radius (MOV-047).
pub const MIN_RADIUS_M: u32 = 100;

/// The id of a place; it is also the id of the OS fence that wakes the app for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlaceId(u32);

impl PlaceId {
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlaceKind {
    Home,
    Parking,
    Office,
    School,
    Frequent,
}

/// A circle radius of at least `MIN_RADIUS_M`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlaceRadius(Metres);

impl PlaceRadius {
    pub fn new(radius: Metres) -> Result<Self, PlaceError> {
        if radius.get() < MIN_RADIUS_M {
            Err(PlaceError::RadiusTooSmall { given: radius, min: Metres::new(MIN_RADIUS_M) })
        } else {
            Ok(Self(radius))
        }
    }

    pub const fn get(self) -> Metres {
        self.0
    }
}

impl Default for PlaceRadius {
    fn default() -> Self {
        Self(Metres::new(DEFAULT_RADIUS_M))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PlaceError {
    #[error("radius {given:?} is under the minimum {min:?}")]
    RadiusTooSmall { given: Metres, min: Metres },
    #[error("a place needs a name")]
    EmptyName,
    #[error("a polygon ring needs at least 3 vertices")]
    TooFewVertices,
    #[error("a polygon ring crosses or touches itself")]
    SelfIntersecting,
    #[error("a hole is not inside the outer ring, or touches it or another hole")]
    BadHole,
    #[error("no place has id {0}")]
    UnknownPlace(u32),
    #[error("place ids are used up")]
    IdsExhausted,
}

/// A planar point (lon, lat in degrees x 10^7); exact integer geometry for validation.
pub(crate) type P = (i64, i64);

pub(crate) fn pt(p: LatLon) -> P {
    (i64::from(p.lon().e7()), i64::from(p.lat().e7()))
}

fn cross(o: P, a: P, b: P) -> i128 {
    i128::from(a.0 - o.0) * i128::from(b.1 - o.1) - i128::from(a.1 - o.1) * i128::from(b.0 - o.0)
}

fn dot(o: P, a: P, b: P) -> i128 {
    i128::from(a.0 - o.0) * i128::from(b.0 - o.0) + i128::from(a.1 - o.1) * i128::from(b.1 - o.1)
}

fn within_box(a: P, b: P, p: P) -> bool {
    p.0 >= a.0.min(b.0) && p.0 <= a.0.max(b.0) && p.1 >= a.1.min(b.1) && p.1 <= a.1.max(b.1)
}

/// True when the closed segments share any point (touching counts).
fn segments_touch(a: P, b: P, c: P, d: P) -> bool {
    let (d1, d2, d3, d4) = (cross(a, b, c), cross(a, b, d), cross(c, d, a), cross(c, d, b));
    if ((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0)) && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0)) {
        return true;
    }
    (d1 == 0 && within_box(a, b, c))
        || (d2 == 0 && within_box(a, b, d))
        || (d3 == 0 && within_box(c, d, a))
        || (d4 == 0 && within_box(c, d, b))
}

fn edges(ring: &[P]) -> impl Iterator<Item = (P, P)> + '_ {
    ring.iter().enumerate().map(|(i, &a)| (a, ring[(i + 1) % ring.len()]))
}

fn ring_is_simple(ring: &[P]) -> bool {
    let n = ring.len();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        if a == b {
            return false;
        }
        for j in (i + 1)..n {
            let (c, d) = (ring[j], ring[(j + 1) % n]);
            let adjacent = j == i + 1 || (i == 0 && j == n - 1);
            if adjacent {
                // The shared vertex is allowed; folding back along the same line is not.
                let (shared, p, q) = if j == i + 1 { (b, a, d) } else { (a, b, c) };
                if cross(shared, p, q) == 0 && dot(shared, p, q) > 0 {
                    return false;
                }
            } else if segments_touch(a, b, c, d) {
                return false;
            }
        }
    }
    true
}

/// Even-odd point in ring, exact; a point on the edge may fall either way.
pub(crate) fn ring_contains(ring: &[P], p: P) -> bool {
    let mut inside = false;
    for (a, b) in edges(ring) {
        if (a.1 > p.1) != (b.1 > p.1) {
            // p is left of the edge at height p.1 exactly when this sign test holds.
            let lhs = i128::from(p.0 - a.0) * i128::from(b.1 - a.1);
            let rhs = i128::from(b.0 - a.0) * i128::from(p.1 - a.1);
            if (b.1 > a.1 && lhs < rhs) || (b.1 < a.1 && lhs > rhs) {
                inside = !inside;
            }
        }
    }
    inside
}

/// A simple polygon with optional holes. Rings are open (the last vertex joins the first).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Polygon {
    outer: Vec<LatLon>,
    holes: Vec<Vec<LatLon>>,
}

impl Polygon {
    /// Validates at entry: every ring simple, every hole strictly inside the outer ring and clear of the other holes.
    /// shortcut: planar test on degrees, no antimeridian wrap; upgrade if a place ever spans 180 degrees longitude.
    pub fn new(outer: Vec<LatLon>, holes: Vec<Vec<LatLon>>) -> Result<Self, PlaceError> {
        let planar = |r: &[LatLon]| r.iter().copied().map(pt).collect::<Vec<P>>();
        let outer_p = planar(&outer);
        let holes_p: Vec<Vec<P>> = holes.iter().map(|h| planar(h)).collect();
        if outer_p.len() < 3 || holes_p.iter().any(|h| h.len() < 3) {
            return Err(PlaceError::TooFewVertices);
        }
        if !ring_is_simple(&outer_p) || !holes_p.iter().all(|h| ring_is_simple(h)) {
            return Err(PlaceError::SelfIntersecting);
        }
        for (i, hole) in holes_p.iter().enumerate() {
            let clear = |other: &[P]| !edges(hole).any(|(a, b)| edges(other).any(|(c, d)| segments_touch(a, b, c, d)));
            let nested = |other: &[P]| ring_contains(other, hole[0]);
            let ok = ring_contains(&outer_p, hole[0])
                && clear(&outer_p)
                && holes_p.iter().enumerate().all(|(j, o)| j == i || (clear(o) && !nested(o)));
            if !ok {
                return Err(PlaceError::BadHole);
            }
        }
        Ok(Self { outer, holes })
    }

    pub fn outer(&self) -> &[LatLon] {
        &self.outer
    }

    pub fn holes(&self) -> &[Vec<LatLon>] {
        &self.holes
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    Circle { centre: LatLon, radius: PlaceRadius },
    Polygon(Polygon),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    id: PlaceId,
    name: String,
    kind: PlaceKind,
    shape: Shape,
    bssids: Vec<Bssid>,
}

impl Place {
    pub fn id(&self) -> PlaceId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> PlaceKind {
        self.kind
    }

    pub fn shape(&self) -> &Shape {
        &self.shape
    }

    /// The optional list of Wi-Fi access points that promote an unknown verdict to inside on a crossing.
    pub fn bssids(&self) -> &[Bssid] {
        &self.bssids
    }

    /// The circle the OS watches for this place; for a polygon, a circle around its outer vertices (the OS only wakes the app).
    pub fn fence(&self) -> Fence {
        match &self.shape {
            Shape::Circle { centre, radius } => Fence { id: self.id.get(), centre: *centre, radius: radius.get() },
            Shape::Polygon(poly) => {
                let outer = poly.outer();
                let n = i64::try_from(outer.len()).unwrap_or(1).max(1);
                let mean = |f: fn(LatLon) -> i32| i32::try_from(outer.iter().map(|p| i64::from(f(*p))).sum::<i64>() / n).unwrap_or(0);
                let centre = match (Latitude::from_e7(mean(|p| p.lat().e7())), Longitude::from_e7(mean(|p| p.lon().e7()))) {
                    (Ok(lat), Ok(lon)) => LatLon::new(lat, lon),
                    _ => outer[0],
                };
                let far = outer.iter().map(|p| crate::geofence::distance_m(centre, *p)).fold(0.0_f64, f64::max);
                Fence { id: self.id.get(), centre, radius: Metres::new(far.ceil() as u32) }
            }
        }
    }
}

/// The employer's places, one list per household.
#[derive(Clone, Debug, Default)]
pub struct PlaceBook {
    places: Vec<Place>,
}

impl PlaceBook {
    fn push(&mut self, name: &str, kind: PlaceKind, shape: Shape) -> Result<PlaceId, PlaceError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(PlaceError::EmptyName);
        }
        let next = self.places.iter().map(|p| p.id.get()).max().map_or(Some(1), |m| m.checked_add(1)).ok_or(PlaceError::IdsExhausted)?;
        let id = PlaceId::new(next);
        self.places.push(Place { id, name: name.to_owned(), kind, shape, bssids: Vec::new() });
        Ok(id)
    }

    /// A circle place; without a radius it gets `DEFAULT_RADIUS_M` (MOV-024). A given radius was validated when it was made (MOV-047).
    pub fn add_circle(&mut self, name: &str, kind: PlaceKind, centre: LatLon, radius: Option<PlaceRadius>) -> Result<PlaceId, PlaceError> {
        self.push(name, kind, Shape::Circle { centre, radius: radius.unwrap_or_default() })
    }

    pub fn add_polygon(&mut self, name: &str, kind: PlaceKind, polygon: Polygon) -> Result<PlaceId, PlaceError> {
        self.push(name, kind, Shape::Polygon(polygon))
    }

    pub fn set_bssids(&mut self, id: PlaceId, bssids: Vec<Bssid>) -> Result<(), PlaceError> {
        let place = self.places.iter_mut().find(|p| p.id == id).ok_or(PlaceError::UnknownPlace(id.get()))?;
        place.bssids = bssids;
        Ok(())
    }

    pub fn get(&self, id: PlaceId) -> Option<&Place> {
        self.places.iter().find(|p| p.id == id)
    }

    pub fn list(&self) -> &[Place] {
        &self.places
    }
}
