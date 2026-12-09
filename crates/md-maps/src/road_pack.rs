//! Owner unit: md-maps-pack
//! Module `road_pack` of md-maps: reads one road-pack tile (ADR-003 D4) from bytes or from disk.
//!
//! Tile layout (little-endian): header of 52 bytes, then the payload.
//! Header: magic `MDRP`, format u16 (1), level u8 (0..=2), pad u8 (0), tile version u32,
//! edge count u32, payload length u32, SHA-256 of the payload (32 bytes).
//! Edge: way id u64, class u8, oneway u8, speed km/h u16 (0 = none), speed confidence u8,
//! length m u32, name length u16 + UTF-8 name, point count u16 (>= 2), points (lat e7 i32, lon e7 i32).
//! Nothing is trusted before the magic, format, sizes and hash have been checked.
//! Not read in this version: turn restrictions (ADR-003 D4), added with a format bump when the matcher needs them.

use std::io::Read;
use std::path::Path;

use md_types::geometry::{GeoError, LatLon, Latitude, Longitude, Metres};
use sha2::{Digest, Sha256};

/// Largest pack file accepted from disk (a local-level tile is far smaller).
pub const MAX_PACK_BYTES: u64 = 64 * 1024 * 1024;
pub const ROAD_MAGIC: [u8; 4] = *b"MDRP";
pub const FORMAT_VERSION: u16 = 1;
pub(crate) const HEADER_LEN: usize = 52;

#[derive(Debug, thiserror::Error)]
pub enum PackError {
    #[error("pack file could not be read: {0}")]
    Io(#[from] std::io::Error),
    #[error("pack file is {0} bytes, over the {MAX_PACK_BYTES}-byte limit")]
    TooLarge(u64),
    #[error("pack ends before its header or a record is complete")]
    Truncated,
    #[error("not a pack of this kind (bad magic)")]
    BadMagic,
    #[error("pack format {0} is not supported")]
    UnsupportedFormat(u16),
    #[error("pack header is invalid: {0}")]
    BadHeader(&'static str),
    #[error("header declares {declared} payload bytes but {actual} follow")]
    LengthMismatch { declared: u32, actual: usize },
    #[error("payload hash does not match the header")]
    HashMismatch,
    #[error("pack record is invalid: {0}")]
    Invalid(&'static str),
    #[error("pack holds an impossible coordinate: {0}")]
    Coordinate(#[from] GeoError),
}

/// Tile level on Valhalla's grid: 4, 1 and 0.25 degrees.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TileLevel {
    Country,
    Regional,
    Local,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HighwayClass {
    Motorway,
    Trunk,
    Primary,
    Secondary,
    Tertiary,
    Residential,
    Service,
    Track,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OneWay {
    No,
    Forward,
    Backward,
}

/// How much the stored speed limit can be trusted (ADR-003 D6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SpeedConfidence {
    Default,
    Inferred,
    Tagged,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    way_id: u64,
    class: HighwayClass,
    oneway: OneWay,
    speed_kmh: Option<u16>,
    confidence: SpeedConfidence,
    length: Metres,
    name: String,
    points: Vec<LatLon>,
    bbox: (LatLon, LatLon),
}

impl Edge {
    pub fn way_id(&self) -> u64 {
        self.way_id
    }
    pub fn class(&self) -> HighwayClass {
        self.class
    }
    pub fn oneway(&self) -> OneWay {
        self.oneway
    }
    pub fn speed_limit_kmh(&self) -> Option<u16> {
        self.speed_kmh
    }
    pub fn speed_confidence(&self) -> SpeedConfidence {
        self.confidence
    }
    pub fn length(&self) -> Metres {
        self.length
    }
    /// Empty when the way has no name.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// At least two points.
    pub fn points(&self) -> &[LatLon] {
        &self.points
    }
    /// South-west and north-east corners of the edge's bounding box.
    pub fn bbox(&self) -> (LatLon, LatLon) {
        self.bbox
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoadTile {
    level: TileLevel,
    version: u32,
    edges: Vec<Edge>,
}

/// Header fields shared by the road pack and the place index.
pub(crate) struct Header<'a> {
    pub level_byte: u8,
    pub version: u32,
    pub count: u32,
    pub payload: &'a [u8],
}

/// Checks magic, format, sizes and hash; returns the verified payload.
pub(crate) fn open_pack<'a>(bytes: &'a [u8], magic: [u8; 4]) -> Result<Header<'a>, PackError> {
    if bytes.len() as u64 > MAX_PACK_BYTES {
        return Err(PackError::TooLarge(bytes.len() as u64));
    }
    let mut r = Reader::new(bytes.get(..HEADER_LEN).ok_or(PackError::Truncated)?);
    if r.take(4)? != magic {
        return Err(PackError::BadMagic);
    }
    let format = r.u16()?;
    if format != FORMAT_VERSION {
        return Err(PackError::UnsupportedFormat(format));
    }
    let level_byte = r.u8()?;
    if r.u8()? != 0 {
        return Err(PackError::BadHeader("reserved byte is not zero"));
    }
    let version = r.u32()?;
    let count = r.u32()?;
    let declared = r.u32()?;
    let hash = r.take(32)?;
    let payload = &bytes[HEADER_LEN..];
    if payload.len() != declared as usize {
        return Err(PackError::LengthMismatch { declared, actual: payload.len() });
    }
    if Sha256::digest(payload).as_slice() != hash {
        return Err(PackError::HashMismatch);
    }
    Ok(Header { level_byte, version, count, payload })
}

/// Reads a whole pack file, refusing one over [`MAX_PACK_BYTES`].
pub(crate) fn read_capped(path: &Path) -> Result<Vec<u8>, PackError> {
    let mut buf = Vec::new();
    std::fs::File::open(path)?.take(MAX_PACK_BYTES + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_PACK_BYTES {
        return Err(PackError::TooLarge(buf.len() as u64));
    }
    Ok(buf)
}

pub(crate) struct Reader<'a> {
    buf: &'a [u8],
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf }
    }
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], PackError> {
        if self.buf.len() < n {
            return Err(PackError::Truncated);
        }
        let (head, rest) = self.buf.split_at(n);
        self.buf = rest;
        Ok(head)
    }
    pub fn u8(&mut self) -> Result<u8, PackError> {
        Ok(self.take(1)?[0])
    }
    pub fn u16(&mut self) -> Result<u16, PackError> {
        Ok(u16::from_le_bytes(self.array()?))
    }
    pub fn u32(&mut self) -> Result<u32, PackError> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    pub fn u64(&mut self) -> Result<u64, PackError> {
        Ok(u64::from_le_bytes(self.array()?))
    }
    pub fn i32(&mut self) -> Result<i32, PackError> {
        Ok(i32::from_le_bytes(self.array()?))
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], PackError> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }
    /// A u16-length-prefixed UTF-8 string.
    pub fn string(&mut self) -> Result<String, PackError> {
        let n = usize::from(self.u16()?);
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| PackError::Invalid("text is not UTF-8"))
    }
    pub fn point(&mut self) -> Result<LatLon, PackError> {
        let lat = Latitude::from_e7(self.i32()?)?;
        let lon = Longitude::from_e7(self.i32()?)?;
        Ok(LatLon::new(lat, lon))
    }
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }
}

impl RoadTile {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, PackError> {
        let h = open_pack(bytes, ROAD_MAGIC)?;
        let level = match h.level_byte {
            0 => TileLevel::Country,
            1 => TileLevel::Regional,
            2 => TileLevel::Local,
            _ => return Err(PackError::BadHeader("unknown tile level")),
        };
        let mut r = Reader::new(h.payload);
        let mut edges = Vec::new();
        for _ in 0..h.count {
            edges.push(read_edge(&mut r)?);
        }
        if !r.is_empty() {
            return Err(PackError::Invalid("bytes after the last edge"));
        }
        Ok(Self { level, version: h.version, edges })
    }

    pub fn from_path(path: &Path) -> Result<Self, PackError> {
        Self::from_bytes(&read_capped(path)?)
    }

    pub fn level(&self) -> TileLevel {
        self.level
    }
    /// Each tile carries its own version (ADR-003 MAP-03).
    pub fn version(&self) -> u32 {
        self.version
    }
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// Edges whose bounding box meets the box `sw`..`ne` (filter step of filter-then-refine).
    /// shortcut: linear scan, no R-tree yet; upgrade when the matcher shows tiles too slow to scan.
    pub fn edges_in_bbox(&self, sw: LatLon, ne: LatLon) -> impl Iterator<Item = &Edge> {
        self.edges.iter().filter(move |e| {
            let (lo, hi) = e.bbox;
            lo.lat().e7() <= ne.lat().e7()
                && hi.lat().e7() >= sw.lat().e7()
                && lo.lon().e7() <= ne.lon().e7()
                && hi.lon().e7() >= sw.lon().e7()
        })
    }
}

fn read_edge(r: &mut Reader<'_>) -> Result<Edge, PackError> {
    let way_id = r.u64()?;
    let class = match r.u8()? {
        0 => HighwayClass::Motorway,
        1 => HighwayClass::Trunk,
        2 => HighwayClass::Primary,
        3 => HighwayClass::Secondary,
        4 => HighwayClass::Tertiary,
        5 => HighwayClass::Residential,
        6 => HighwayClass::Service,
        7 => HighwayClass::Track,
        _ => return Err(PackError::Invalid("unknown highway class")),
    };
    let oneway = match r.u8()? {
        0 => OneWay::No,
        1 => OneWay::Forward,
        2 => OneWay::Backward,
        _ => return Err(PackError::Invalid("unknown oneway code")),
    };
    let speed_kmh = match r.u16()? {
        0 => None,
        s => Some(s),
    };
    let confidence = match r.u8()? {
        0 => SpeedConfidence::Default,
        1 => SpeedConfidence::Inferred,
        2 => SpeedConfidence::Tagged,
        _ => return Err(PackError::Invalid("unknown speed confidence")),
    };
    let length = Metres::new(r.u32()?);
    let name = r.string()?;
    let n = usize::from(r.u16()?);
    if n < 2 {
        return Err(PackError::Invalid("edge has fewer than two points"));
    }
    let mut points = Vec::new();
    for _ in 0..n {
        points.push(r.point()?);
    }
    let lat = points.iter().map(|p| p.lat().e7());
    let lon = points.iter().map(|p| p.lon().e7());
    let bbox = (
        LatLon::new(Latitude::from_e7(lat.clone().min().unwrap_or(0))?, Longitude::from_e7(lon.clone().min().unwrap_or(0))?),
        LatLon::new(Latitude::from_e7(lat.max().unwrap_or(0))?, Longitude::from_e7(lon.max().unwrap_or(0))?),
    );
    Ok(Edge { way_id, class, oneway, speed_kmh, confidence, length, name, points, bbox })
}
