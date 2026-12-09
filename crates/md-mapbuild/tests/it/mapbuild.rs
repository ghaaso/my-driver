//! Owner unit: md-mapbuild. Invariant tests of the OSM PBF to road pack and place index build (MODULE-MAP §5).
//! The fixture PBF is written here by hand (uncompressed blobs), so the tests need no file and no network.

use std::io::Cursor;
use std::path::PathBuf;

use md_mapbuild::speed_limits::{self, Confidence};
use md_mapbuild::tiles::{self, Built};
use md_maps::place_index::{PlaceIndex, PlaceKind};
use md_maps::road_pack::{RoadTile, SpeedConfidence, TileLevel};

type Tags<'a> = Vec<(&'a str, &'a str)>;

fn varint(mut v: u64, out: &mut Vec<u8>) {
    while v >= 0x80 {
        out.push((v & 0x7f) as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn zigzag(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

fn ld(field: u32, bytes: &[u8], out: &mut Vec<u8>) {
    varint(u64::from(field << 3 | 2), out);
    varint(bytes.len() as u64, out);
    out.extend(bytes);
}

fn vint(field: u32, v: u64, out: &mut Vec<u8>) {
    varint(u64::from(field << 3), out);
    varint(v, out);
}

fn packed(field: u32, vals: &[u64], out: &mut Vec<u8>) {
    let mut b = Vec::new();
    vals.iter().for_each(|v| varint(*v, &mut b));
    ld(field, &b, out);
}

fn file_block(kind: &str, body: &[u8]) -> Vec<u8> {
    let mut blob = Vec::new();
    ld(1, body, &mut blob);
    let mut header = Vec::new();
    ld(1, kind.as_bytes(), &mut header);
    vint(3, blob.len() as u64, &mut header);
    let mut out = (header.len() as u32).to_be_bytes().to_vec();
    out.extend(header);
    out.extend(blob);
    out
}

struct Strings(Vec<String>);

impl Strings {
    fn id(&mut self, s: &str) -> u64 {
        let i = self.0.iter().position(|x| x == s).unwrap_or_else(|| {
            self.0.push(s.to_owned());
            self.0.len() - 1
        });
        i as u64
    }
    fn tags(&mut self, tags: &Tags<'_>) -> (Vec<u64>, Vec<u64>) {
        (tags.iter().map(|t| self.id(t.0)).collect(), tags.iter().map(|t| self.id(t.1)).collect())
    }
}

type NodeRow<'a> = (i64, i32, i32, Tags<'a>);
type WayRow<'a> = (i64, Vec<i64>, Tags<'a>);

/// A one-block PBF: header block, then nodes and ways in the given order.
fn pbf(nodes: &[NodeRow<'_>], ways: &[WayRow<'_>]) -> Vec<u8> {
    let mut st = Strings(vec![String::new()]);
    let mut group = Vec::new();
    for (id, lat, lon, tags) in nodes {
        let (k, v) = st.tags(tags);
        let mut n = Vec::new();
        varint(1 << 3, &mut n);
        varint(zigzag(*id), &mut n);
        packed(2, &k, &mut n);
        packed(3, &v, &mut n);
        varint(8 << 3, &mut n);
        varint(zigzag(i64::from(*lat)), &mut n);
        varint(9 << 3, &mut n);
        varint(zigzag(i64::from(*lon)), &mut n);
        ld(1, &n, &mut group);
    }
    for (id, refs, tags) in ways {
        let (k, v) = st.tags(tags);
        let mut w = Vec::new();
        vint(1, *id as u64, &mut w);
        packed(2, &k, &mut w);
        packed(3, &v, &mut w);
        let mut prev = 0i64;
        let deltas: Vec<u64> = refs
            .iter()
            .map(|r| {
                let d = zigzag(r - prev);
                prev = *r;
                d
            })
            .collect();
        packed(8, &deltas, &mut w);
        ld(3, &w, &mut group);
    }
    let mut table = Vec::new();
    st.0.iter().for_each(|s| ld(1, s.as_bytes(), &mut table));
    let mut block = Vec::new();
    ld(1, &table, &mut block);
    ld(2, &group, &mut block);
    let mut header = Vec::new();
    ld(4, b"OsmSchema-V0.6", &mut header);
    let mut out = file_block("OSMHeader", &header);
    out.extend(file_block("OSMData", &block));
    out
}

const E7: f64 = 1e7;

fn e7(deg: f64) -> i32 {
    (deg * E7).round() as i32
}

/// Lahore-ish roads (one primary, two local), an Islamabad-ish tertiary road, a footway, a city and a cafe.
fn fixture(local_maxspeed: Option<&str>, reverse: bool) -> Vec<u8> {
    let mut nodes: Vec<NodeRow<'_>> = vec![
        (1, e7(31.5000), e7(74.3000), vec![]),
        (2, e7(31.5010), e7(74.3010), vec![]),
        (3, e7(31.5020), e7(74.3020), vec![]),
        (4, e7(31.5030), e7(74.3030), vec![]),
        (5, e7(31.5040), e7(74.3040), vec![]),
        (7, e7(33.7000), e7(73.0000), vec![]),
        (8, e7(33.7010), e7(73.0010), vec![]),
        (9, e7(31.5200), e7(74.3500), vec![("place", "city"), ("name", "Lahore"), ("name:ur", "لاہور")]),
        (10, e7(31.5050), e7(74.3050), vec![("amenity", "cafe"), ("name", "Tea Corner")]),
    ];
    let mut local: Tags<'_> = vec![("highway", "residential")];
    if let Some(m) = local_maxspeed {
        local.push(("maxspeed", m));
    }
    let mut ways: Vec<WayRow<'_>> = vec![
        (100, vec![1, 2, 3], vec![("highway", "primary"), ("maxspeed", "50"), ("name", "Mall Road"), ("name:ur", "مال روڈ")]),
        (101, vec![3, 4], local),
        (102, vec![4, 5], vec![("highway", "service"), ("oneway", "yes")]),
        (103, vec![1, 5], vec![("highway", "footway")]),
        (104, vec![7, 8], vec![("highway", "tertiary")]),
    ];
    if reverse {
        nodes.reverse();
        ways.reverse();
    }
    pbf(&nodes, &ways)
}

fn build(bytes: Vec<u8>) -> Built {
    tiles::build(Cursor::new(bytes)).unwrap()
}

fn tile_for(b: &Built, level: u8) -> Vec<RoadTile> {
    b.tiles.iter().filter(|(id, _)| id.level == level).map(|(_, bytes)| RoadTile::from_bytes(bytes).unwrap()).collect()
}

/// A small fixture PBF builds a road pack with the expected node, edge and tile counts
#[test]
fn mapbuild_inv_001() {
    let b = build(fixture(None, false));
    assert_eq!((b.stats.nodes, b.stats.edges, b.stats.tiles), (7, 4, 3));
    let (country, regional, local) = (tile_for(&b, 0), tile_for(&b, 1), tile_for(&b, 2));
    assert_eq!((country.len(), regional.len(), local.len()), (1, 1, 1));
    assert_eq!(country[0].level(), TileLevel::Country);
    assert_eq!(country[0].edges().len(), 1);
    assert_eq!(country[0].edges()[0].name(), "Mall Road");
    assert_eq!(country[0].edges()[0].points().len(), 3);
    assert!(country[0].edges()[0].length().get() > 200);
    assert_eq!(regional[0].edges()[0].way_id(), 104);
    let ids: Vec<u64> = local[0].edges().iter().map(|e| e.way_id()).collect();
    assert_eq!(ids, [101, 102]);
    // the footway (103) is not a road for this pack
    assert!(b.tiles.values().all(|t| RoadTile::from_bytes(t).unwrap().edges().iter().all(|e| e.way_id() != 103)));
    // written to disk and read back by path, the same
    let dir: PathBuf = std::env::temp_dir().join(format!("md-mapbuild-001-{}", std::process::id()));
    let pbf_path = dir.join("in.pbf");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&pbf_path, fixture(None, false)).unwrap();
    let out = dir.join("out");
    assert_eq!(tiles::build_file(&pbf_path, &out).unwrap(), b.stats);
    for (id, bytes) in &b.tiles {
        assert_eq!(&std::fs::read(out.join(id.file_name())).unwrap(), bytes);
        RoadTile::from_path(&out.join(id.file_name())).unwrap();
    }
    PlaceIndex::from_path(&out.join("places.mdpi")).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The same PBF built twice gives byte-identical output
#[test]
fn mapbuild_inv_002() {
    let a = build(fixture(None, false));
    let b = build(fixture(None, false));
    assert_eq!(a.tiles, b.tiles);
    assert_eq!(a.places, b.places);
    // the order of elements in the input does not change the output either
    let c = build(fixture(None, true));
    assert_eq!(a.tiles, c.tiles);
    assert_eq!(a.places, c.places);
}

/// The place index holds English and Urdu names for the fixture's places
#[test]
fn mapbuild_inv_003() {
    let idx = PlaceIndex::from_bytes(&build(fixture(None, false)).places).unwrap();
    let city = idx.entries().iter().find(|e| e.kind() == PlaceKind::City).unwrap();
    assert_eq!((city.name_en(), city.name_ur()), ("Lahore", "لاہور"));
    let road = idx.entries().iter().find(|e| e.kind() == PlaceKind::Road).unwrap();
    assert_eq!((road.name_en(), road.name_ur()), ("Mall Road", "مال روڈ"));
    assert!(idx.entries().iter().any(|e| e.kind() == PlaceKind::Poi && e.name_en() == "Tea Corner"));
    assert_eq!(idx.prefix_search("lah").len(), 1);
    assert_eq!(idx.prefix_search("لاہ").len(), 1);
}

/// The speed-limit defaults table carries a confidence level and uses the OSM `maxspeed` tag where present
#[test]
fn mapbuild_inv_004() {
    assert_eq!(speed_limits::DEFAULTS.len(), 8);
    assert!(speed_limits::DEFAULTS.iter().all(|(_, kmh, c)| *kmh > 0 && *c == Confidence::Default));
    assert_eq!(speed_limits::parse_maxspeed("50"), Some(50));
    assert_eq!(speed_limits::parse_maxspeed("50 km/h"), Some(50));
    assert_eq!(speed_limits::parse_maxspeed("30 mph"), Some(48));
    assert_eq!(speed_limits::parse_maxspeed("signals"), None);
    assert_eq!(speed_limits::parse_maxspeed("0"), None);
    let b = build(fixture(Some("30"), false));
    let (country, local) = (tile_for(&b, 0), tile_for(&b, 2));
    let primary = &country[0].edges()[0];
    assert_eq!((primary.speed_limit_kmh(), primary.speed_confidence()), (Some(50), SpeedConfidence::Tagged));
    let tagged = &local[0].edges()[0];
    assert_eq!((tagged.speed_limit_kmh(), tagged.speed_confidence()), (Some(30), SpeedConfidence::Tagged));
    let defaulted = &local[0].edges()[1];
    assert_eq!((defaulted.speed_limit_kmh(), defaulted.speed_confidence()), (Some(20), SpeedConfidence::Default));
}

/// Each tile carries a version; a changed tile changes only its own version
#[test]
fn mapbuild_inv_005() {
    let a = build(fixture(None, false));
    let b = build(fixture(Some("30"), false));
    assert_eq!(a.tiles.keys().collect::<Vec<_>>(), b.tiles.keys().collect::<Vec<_>>());
    for (id, bytes) in &a.tiles {
        let (va, vb) = (RoadTile::from_bytes(bytes).unwrap().version(), RoadTile::from_bytes(&b.tiles[id]).unwrap().version());
        if id.level == 2 {
            assert_ne!(va, vb, "the changed tile keeps its version");
        } else {
            assert_eq!(va, vb, "an untouched tile changed its version");
        }
    }
}

/// The build reads only the file it is given: no network, no Google Maps call
#[test]
fn mapbuild_inv_006() {
    // Tripwire, not proof: it lists the forms it knows (sockets, HTTP clients, Google, URLs) and misses others.
    let sources = [
        include_str!("../../src/pbf.rs"),
        include_str!("../../src/place_index.rs"),
        include_str!("../../src/road_pack.rs"),
        include_str!("../../src/speed_limits.rs"),
        include_str!("../../src/tiles.rs"),
        include_str!("../../Cargo.toml"),
    ];
    for s in sources {
        for banned in ["std::net", "TcpStream", "UdpSocket", "reqwest", "hyper", "ureq", "tokio", "google", "http://", "https://"] {
            assert!(!s.contains(banned), "found {banned}");
        }
    }
    // A missing input file is an error, never a fallback fetch.
    let missing = std::env::temp_dir().join("md-mapbuild-006-does-not-exist.pbf");
    assert!(tiles::build_file(&missing, &std::env::temp_dir().join("md-mapbuild-006-out")).is_err());
    // Garbage that is not a PBF is an error too.
    assert!(tiles::build(Cursor::new(b"not a pbf".to_vec())).is_err());
}
