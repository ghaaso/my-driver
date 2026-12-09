//! Owner unit: md-maps-pack
//! Module `place_index` of md-maps: reads the small offline place index (ADR-003 D11, MOV-048).
//!
//! Layout: the same 52-byte header as the road pack with magic `MDPI` and level byte 0, then entries:
//! kind u8 (0 city, 1 town, 2 village, 3 hamlet, 4 road, 5 poi), English name and Urdu name (each u16 length +
//! UTF-8, at least one non-empty), point count u16 (>= 1), points (lat e7 i32, lon e7 i32).
//! Reverse lookup and prefix search work on the loaded index only, with no network.

use std::path::Path;

use md_types::geometry::LatLon;

use crate::road_pack::{PackError, Reader, open_pack, read_capped};

pub const PLACE_MAGIC: [u8; 4] = *b"MDPI";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlaceKind {
    City,
    Town,
    Village,
    Hamlet,
    Road,
    Poi,
}

impl PlaceKind {
    fn is_settlement(self) -> bool {
        matches!(self, Self::City | Self::Town | Self::Village | Self::Hamlet)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceEntry {
    kind: PlaceKind,
    name_en: String,
    name_ur: String,
    points: Vec<LatLon>,
}

impl PlaceEntry {
    pub fn kind(&self) -> PlaceKind {
        self.kind
    }
    /// Empty when the entry has no English name.
    pub fn name_en(&self) -> &str {
        &self.name_en
    }
    /// Empty when the entry has no Urdu name.
    pub fn name_ur(&self) -> &str {
        &self.name_ur
    }
    pub fn points(&self) -> &[LatLon] {
        &self.points
    }
}

/// "Near X, on Y road": the nearest named road and the nearest place node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reverse<'a> {
    pub road: Option<&'a PlaceEntry>,
    pub place: Option<&'a PlaceEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceIndex {
    version: u32,
    entries: Vec<PlaceEntry>,
}

impl PlaceIndex {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, PackError> {
        let h = open_pack(bytes, PLACE_MAGIC)?;
        if h.level_byte != 0 {
            return Err(PackError::BadHeader("place index level byte is not zero"));
        }
        let mut r = Reader::new(h.payload);
        let mut entries = Vec::new();
        for _ in 0..h.count {
            entries.push(read_entry(&mut r)?);
        }
        if !r.is_empty() {
            return Err(PackError::Invalid("bytes after the last entry"));
        }
        Ok(Self { version: h.version, entries })
    }

    pub fn from_path(path: &Path) -> Result<Self, PackError> {
        Self::from_bytes(&read_capped(path)?)
    }

    pub fn version(&self) -> u32 {
        self.version
    }
    pub fn entries(&self) -> &[PlaceEntry] {
        &self.entries
    }

    /// Nearest named road and nearest place node to `at`.
    /// shortcut: a place node stands for "containing" (no boundary polygons in the pack), linear scan.
    pub fn reverse(&self, at: LatLon) -> Reverse<'_> {
        let nearest = |want: &dyn Fn(PlaceKind) -> bool| {
            self.entries
                .iter()
                .filter(|e| want(e.kind))
                .map(|e| (distance_m(at, &e.points), e))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, e)| e)
        };
        Reverse { road: nearest(&|k| k == PlaceKind::Road), place: nearest(&PlaceKind::is_settlement) }
    }

    /// Entries whose English or Urdu name starts with `prefix` (case-folded), in file order; empty prefix finds none.
    pub fn prefix_search(&self, prefix: &str) -> Vec<&PlaceEntry> {
        let p = prefix.trim().to_lowercase();
        if p.is_empty() {
            return Vec::new();
        }
        self.entries
            .iter()
            .filter(|e| e.name_en.to_lowercase().starts_with(&p) || e.name_ur.to_lowercase().starts_with(&p))
            .collect()
    }
}

fn read_entry(r: &mut Reader<'_>) -> Result<PlaceEntry, PackError> {
    let kind = match r.u8()? {
        0 => PlaceKind::City,
        1 => PlaceKind::Town,
        2 => PlaceKind::Village,
        3 => PlaceKind::Hamlet,
        4 => PlaceKind::Road,
        5 => PlaceKind::Poi,
        _ => return Err(PackError::Invalid("unknown place kind")),
    };
    let name_en = r.string()?;
    let name_ur = r.string()?;
    if name_en.is_empty() && name_ur.is_empty() {
        return Err(PackError::Invalid("entry has no name"));
    }
    let n = usize::from(r.u16()?);
    if n == 0 {
        return Err(PackError::Invalid("entry has no point"));
    }
    let mut points = Vec::new();
    for _ in 0..n {
        points.push(r.point()?);
    }
    Ok(PlaceEntry { kind, name_en, name_ur, points })
}

/// Distance in metres from `at` to the nearest point or segment of `points`, on a local flat plane
/// (accurate to well under a percent over the few kilometres a lookup spans).
fn distance_m(at: LatLon, points: &[LatLon]) -> f64 {
    let (lat0, lon0) = (f64::from(at.lat().e7()) * 1e-7, f64::from(at.lon().e7()) * 1e-7);
    let kx = 111_320.0 * lat0.to_radians().cos();
    let xy = |p: &LatLon| ((f64::from(p.lon().e7()) * 1e-7 - lon0) * kx, (f64::from(p.lat().e7()) * 1e-7 - lat0) * 110_540.0);
    let pts: Vec<(f64, f64)> = points.iter().map(xy).collect();
    let point_d = |p: (f64, f64)| p.0.hypot(p.1);
    if pts.len() == 1 {
        return point_d(pts[0]);
    }
    pts.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len2 = dx * dx + dy * dy;
            let t = if len2 == 0.0 { 0.0 } else { ((-a.0 * dx - a.1 * dy) / len2).clamp(0.0, 1.0) };
            point_d((a.0 + t * dx, a.1 + t * dy))
        })
        .fold(f64::INFINITY, f64::min)
}
