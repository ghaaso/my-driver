//! Owner unit: md-mapbuild
//! Module `road_pack` of md-mapbuild: turns OSM highway ways into road-pack tiles in the MDRP format that
//! md-maps (`road_pack` module header) reads: 52-byte header, then edges, little-endian, payload hashed with SHA-256.
//! shortcut: one edge per way (not split at junctions), unclassified roads count as residential; upgrade when the router needs a graph.

use std::collections::HashSet;

use md_types::geometry::{Latitude, Longitude};
use sha2::{Digest, Sha256};

use crate::pbf::{BuildError, Osm, RawWay};
use crate::speed_limits;

pub const ROAD_MAGIC: [u8; 4] = *b"MDRP";
const FORMAT_VERSION: u16 = 1;
const HEADER_LEN: u64 = 52;
/// The reader's file limit (md-maps `MAX_PACK_BYTES`).
const MAX_PACK_BYTES: u64 = 64 * 1024 * 1024;
const MAX_NAME_BYTES: usize = 255;

/// Class codes as stored in the pack (the md-maps `HighwayClass` order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Class {
    Motorway = 0,
    Trunk = 1,
    Primary = 2,
    Secondary = 3,
    Tertiary = 4,
    Residential = 5,
    Service = 6,
    Track = 7,
}

impl Class {
    pub fn from_tag(highway: &str) -> Option<Self> {
        Some(match highway {
            "motorway" | "motorway_link" => Self::Motorway,
            "trunk" | "trunk_link" => Self::Trunk,
            "primary" | "primary_link" => Self::Primary,
            "secondary" | "secondary_link" => Self::Secondary,
            "tertiary" | "tertiary_link" => Self::Tertiary,
            "residential" | "unclassified" | "living_street" => Self::Residential,
            "service" => Self::Service,
            "track" => Self::Track,
            _ => return None,
        })
    }

    /// Tile level: highways 0, arterials 1, local roads 2.
    pub fn level(self) -> u8 {
        match self {
            Self::Motorway | Self::Trunk | Self::Primary => 0,
            Self::Secondary | Self::Tertiary => 1,
            _ => 2,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub way_id: u64,
    pub class: Class,
    oneway: u8,
    speed_kmh: u16,
    confidence: u8,
    length_m: u32,
    name: String,
    points: Vec<(i32, i32)>,
}

impl Edge {
    pub fn first_point(&self) -> (i32, i32) {
        self.points[0]
    }
}

#[derive(Debug)]
pub struct EdgeSet {
    pub edges: Vec<Edge>,
    /// Distinct nodes used by the edges.
    pub nodes: usize,
}

pub fn clip_name(s: &str) -> &str {
    let mut end = s.len().min(MAX_NAME_BYTES);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Resolved points of a way: missing nodes dropped, repeated neighbours merged, every coordinate validated.
pub fn way_points(osm: &Osm, way: &RawWay) -> Result<Vec<(i32, i32)>, BuildError> {
    let mut pts: Vec<(i32, i32)> = Vec::new();
    for p in way.refs.iter().filter_map(|r| osm.nodes.get(r)) {
        Latitude::from_e7(p.0)?;
        Longitude::from_e7(p.1)?;
        if pts.last() != Some(p) {
            pts.push(*p);
        }
    }
    Ok(pts)
}

fn length_m(points: &[(i32, i32)]) -> u32 {
    let deg = |v: i32| f64::from(v) * 1e-7;
    let total: f64 = points
        .windows(2)
        .map(|w| {
            let (la1, la2) = (deg(w[0].0).to_radians(), deg(w[1].0).to_radians());
            let dlon = (deg(w[1].1) - deg(w[0].1)).to_radians();
            let a = ((la2 - la1) / 2.0).sin().powi(2) + la1.cos() * la2.cos() * (dlon / 2.0).sin().powi(2);
            2.0 * 6_371_000.0 * a.sqrt().asin()
        })
        .sum();
    total.round() as u32
}

fn oneway_code(way: &RawWay) -> u8 {
    match way.tags.get("oneway") {
        Some("yes" | "1" | "true") => 1,
        Some("-1" | "reverse") => 2,
        _ if way.tags.get("junction") == Some("roundabout") => 1,
        _ => 0,
    }
}

pub fn build_edges(osm: &Osm) -> Result<EdgeSet, BuildError> {
    let mut ways: Vec<&RawWay> = osm.ways.iter().collect();
    ways.sort_by_key(|w| w.id);
    let mut edges = Vec::new();
    let mut used: HashSet<i64> = HashSet::new();
    for w in ways {
        let Some(class) = w.tags.get("highway").and_then(Class::from_tag) else { continue };
        let way_id = u64::try_from(w.id).map_err(|_| BuildError::Invalid("negative way id"))?;
        let points = way_points(osm, w)?;
        if points.len() < 2 {
            continue;
        }
        if points.len() > usize::from(u16::MAX) {
            return Err(BuildError::Invalid("way has more than 65535 points"));
        }
        used.extend(w.refs.iter().copied().filter(|r| osm.nodes.contains_key(r)));
        let (speed_kmh, conf) = speed_limits::limit_for(class, w.tags.get("maxspeed"));
        edges.push(Edge {
            way_id,
            class,
            oneway: oneway_code(w),
            speed_kmh,
            confidence: conf as u8,
            length_m: length_m(&points),
            name: clip_name(w.tags.get("name").unwrap_or("")).to_owned(),
            points,
        });
    }
    Ok(EdgeSet { edges, nodes: used.len() })
}

pub fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend((s.len() as u16).to_le_bytes());
    out.extend(s.as_bytes());
}

pub fn put_points(out: &mut Vec<u8>, pts: &[(i32, i32)]) {
    out.extend((pts.len() as u16).to_le_bytes());
    for (lat, lon) in pts {
        out.extend(lat.to_le_bytes());
        out.extend(lon.to_le_bytes());
    }
}

/// Header plus payload. The version is the first four bytes of the payload hash, so equal tiles get equal versions.
pub fn pack_bytes(magic: [u8; 4], level: u8, count: usize, payload: &[u8]) -> Result<Vec<u8>, BuildError> {
    let total = HEADER_LEN + payload.len() as u64;
    let count = u32::try_from(count).map_err(|_| BuildError::TooLarge(total))?;
    let len = u32::try_from(payload.len()).map_err(|_| BuildError::TooLarge(total))?;
    if total > MAX_PACK_BYTES {
        return Err(BuildError::TooLarge(total));
    }
    let hash = Sha256::digest(payload);
    let mut out = magic.to_vec();
    out.extend(FORMAT_VERSION.to_le_bytes());
    out.extend([level, 0]);
    out.extend(&hash[..4]);
    out.extend(count.to_le_bytes());
    out.extend(len.to_le_bytes());
    out.extend(hash);
    out.extend(payload);
    Ok(out)
}

pub fn tile_bytes(level: u8, edges: &[Edge]) -> Result<Vec<u8>, BuildError> {
    let mut p = Vec::new();
    for e in edges {
        p.extend(e.way_id.to_le_bytes());
        p.extend([e.class as u8, e.oneway]);
        p.extend(e.speed_kmh.to_le_bytes());
        p.push(e.confidence);
        p.extend(e.length_m.to_le_bytes());
        put_str(&mut p, &e.name);
        put_points(&mut p, &e.points);
    }
    pack_bytes(ROAD_MAGIC, level, edges.len(), &p)
}
