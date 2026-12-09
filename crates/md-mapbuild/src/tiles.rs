//! Owner unit: md-mapbuild
//! Module `tiles` of md-mapbuild: the tile grid, the build from a PBF stream or file, and writing the packs to disk.
//! Grid (Valhalla levels): country 4 degrees, regional 1 degree, local 0.25 degree; an edge lives once, in the tile of its
//! first point at the level of its class. A tile's version is the first four bytes of its payload hash, so a changed tile
//! changes only its own version (ADR-003 MAP-03). No input but the file given; nothing is fetched.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use crate::pbf::{self, BuildError};
use crate::place_index;
use crate::road_pack::{self, Edge};

/// Cell size in degrees x 10^7 per level 0, 1, 2.
const CELL_E7: [i32; 3] = [40_000_000, 10_000_000, 2_500_000];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TileId {
    pub level: u8,
    pub row: u32,
    pub col: u32,
}

impl TileId {
    pub fn of(level: u8, lat_e7: i32, lon_e7: i32) -> Self {
        let cell = i64::from(CELL_E7[usize::from(level.min(2))]);
        // Coordinates were validated, so the shifted values are not negative.
        let cell_of = |v: i32, shift: i64| u32::try_from((i64::from(v) + shift).div_euclid(cell)).unwrap_or(0);
        Self { level, row: cell_of(lat_e7, 900_000_000), col: cell_of(lon_e7, 1_800_000_000) }
    }

    pub fn file_name(self) -> String {
        format!("{}_{}_{}.mdrp", self.level, self.row, self.col)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub nodes: usize,
    pub edges: usize,
    pub tiles: usize,
    pub places: usize,
}

#[derive(Debug)]
pub struct Built {
    pub tiles: BTreeMap<TileId, Vec<u8>>,
    pub places: Vec<u8>,
    pub stats: Stats,
}

pub fn build<R: Read + Send>(input: R) -> Result<Built, BuildError> {
    let osm = pbf::read(input)?;
    let set = road_pack::build_edges(&osm)?;
    let mut by_tile: BTreeMap<TileId, Vec<Edge>> = BTreeMap::new();
    for e in set.edges {
        let (lat, lon) = e.first_point();
        by_tile.entry(TileId::of(e.class.level(), lat, lon)).or_default().push(e);
    }
    let edges = by_tile.values().map(Vec::len).sum();
    let mut tiles = BTreeMap::new();
    for (id, list) in by_tile {
        tiles.insert(id, road_pack::tile_bytes(id.level, &list)?);
    }
    let entries = place_index::build_entries(&osm)?;
    let places = place_index::index_bytes(&entries)?;
    let stats = Stats { nodes: set.nodes, edges, tiles: tiles.len(), places: entries.len() };
    Ok(Built { tiles, places, stats })
}

/// Reads the PBF at `pbf_path` and writes one `.mdrp` file per tile plus `places.mdpi` into `out_dir`.
pub fn build_file(pbf_path: &Path, out_dir: &Path) -> Result<Stats, BuildError> {
    let built = build(std::fs::File::open(pbf_path)?)?;
    std::fs::create_dir_all(out_dir)?;
    for (id, bytes) in &built.tiles {
        std::fs::write(out_dir.join(id.file_name()), bytes)?;
    }
    std::fs::write(out_dir.join("places.mdpi"), &built.places)?;
    Ok(built.stats)
}
