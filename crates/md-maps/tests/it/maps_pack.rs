//! Owner unit: md-maps-pack. R1 tests MOV-038 and MOV-048 for the pack readers.

use std::path::PathBuf;

use md_maps::place_index::{PlaceIndex, PlaceKind};
use md_maps::road_pack::{HighwayClass, PackError, RoadTile, SpeedConfidence, TileLevel};
use md_types::geometry::{LatLon, Latitude, Longitude};
use sha2::{Digest, Sha256};

fn pt(lat: f64, lon: f64) -> LatLon {
    LatLon::new(Latitude::from_e7((lat * 1e7) as i32).unwrap(), Longitude::from_e7((lon * 1e7) as i32).unwrap())
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend((s.len() as u16).to_le_bytes());
    out.extend(s.as_bytes());
}

fn put_points(out: &mut Vec<u8>, pts: &[(f64, f64)]) {
    out.extend((pts.len() as u16).to_le_bytes());
    for (lat, lon) in pts {
        out.extend(((lat * 1e7) as i32).to_le_bytes());
        out.extend(((lon * 1e7) as i32).to_le_bytes());
    }
}

fn pack(magic: &[u8; 4], level: u8, version: u32, count: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = magic.to_vec();
    out.extend(1u16.to_le_bytes());
    out.extend([level, 0]);
    out.extend(version.to_le_bytes());
    out.extend(count.to_le_bytes());
    out.extend((payload.len() as u32).to_le_bytes());
    out.extend(Sha256::digest(payload));
    out.extend(payload);
    out
}

fn road_tile(version: u32) -> Vec<u8> {
    let mut p = Vec::new();
    // Edge 1: Canal Road, tagged 60 km/h, two-way.
    p.extend(1001u64.to_le_bytes());
    p.extend([2, 0]);
    p.extend(60u16.to_le_bytes());
    p.push(2);
    p.extend(500u32.to_le_bytes());
    put_str(&mut p, "Canal Road");
    put_points(&mut p, &[(31.50, 74.30), (31.50, 74.31)]);
    // Edge 2: unnamed one-way service road, no limit.
    p.extend(1002u64.to_le_bytes());
    p.extend([6, 1]);
    p.extend(0u16.to_le_bytes());
    p.push(0);
    p.extend(200u32.to_le_bytes());
    put_str(&mut p, "");
    put_points(&mut p, &[(31.60, 74.40), (31.61, 74.40), (31.61, 74.41)]);
    pack(b"MDRP", 2, version, 2, &p)
}

fn place_index() -> Vec<u8> {
    let mut p = Vec::new();
    let mut entry = |kind: u8, en: &str, ur: &str, pts: &[(f64, f64)]| {
        p.push(kind);
        put_str(&mut p, en);
        put_str(&mut p, ur);
        put_points(&mut p, pts);
    };
    entry(0, "Lahore", "لاہور", &[(31.5497, 74.3436)]);
    entry(2, "Raiwind", "رائیونڈ", &[(31.2490, 74.2150)]);
    entry(4, "Canal Road", "نہر روڈ", &[(31.50, 74.30), (31.50, 74.40)]);
    entry(4, "Mall Road", "مال روڈ", &[(31.56, 74.32), (31.56, 74.36)]);
    entry(5, "Gaddafi Stadium", "قذافی اسٹیڈیم", &[(31.5135, 74.3330)]);
    pack(b"MDPI", 0, 7, 5, &p)
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("maps_pack");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

/// Map tiles come from a self-hosted or bundled offline source: a tile is read from a local file only,
/// its header, sizes and hash are checked first, and each tile carries its own version. (The network
/// capture part of the criterion is a device check; this tests the reader, which has no network code.)
#[test]
fn mov_038() {
    let path = scratch("tile.mdrp");
    std::fs::write(&path, road_tile(9)).unwrap();
    let tile = RoadTile::from_path(&path).unwrap();
    assert_eq!((tile.level(), tile.version(), tile.edges().len()), (TileLevel::Local, 9, 2));
    let e = &tile.edges()[0];
    assert_eq!((e.way_id(), e.class(), e.name(), e.speed_limit_kmh()), (1001, HighwayClass::Primary, "Canal Road", Some(60)));
    assert_eq!((e.speed_confidence(), e.length().get()), (SpeedConfidence::Tagged, 500));
    assert_eq!(tile.edges()[1].speed_limit_kmh(), None);
    assert_eq!(RoadTile::from_bytes(&road_tile(10)).unwrap().version(), 10);

    // Candidate search box around edge 2 only.
    let near: Vec<u64> = tile.edges_in_bbox(pt(31.605, 74.399), pt(31.606, 74.401)).map(|e| e.way_id()).collect();
    assert_eq!(near, [1002]);

    // A damaged or foreign file is refused before any use.
    let good = road_tile(9);
    let mut flipped = good.clone();
    *flipped.last_mut().unwrap() ^= 1;
    assert!(matches!(RoadTile::from_bytes(&flipped), Err(PackError::HashMismatch)));
    assert!(matches!(RoadTile::from_bytes(&good[..good.len() - 1]), Err(PackError::LengthMismatch { .. })));
    assert!(matches!(RoadTile::from_bytes(&good[..10]), Err(PackError::Truncated)));
    assert!(matches!(RoadTile::from_bytes(&place_index()), Err(PackError::BadMagic)));
    let mut format2 = good.clone();
    format2[4] = 2;
    assert!(matches!(RoadTile::from_bytes(&format2), Err(PackError::UnsupportedFormat(2))));
    let mut level9 = good.clone();
    level9[6] = 9;
    assert!(matches!(RoadTile::from_bytes(&level9), Err(PackError::BadHeader(_))));
    // Right hash, but the record count promises more edges than the payload holds.
    let lying = pack(b"MDRP", 2, 1, 5, &good[52..]);
    assert!(matches!(RoadTile::from_bytes(&lying), Err(PackError::Truncated)));
    // Right hash, impossible latitude.
    let mut p = Vec::new();
    p.extend(1u64.to_le_bytes());
    p.extend([0, 0]);
    p.extend(0u16.to_le_bytes());
    p.push(0);
    p.extend(1u32.to_le_bytes());
    put_str(&mut p, "x");
    p.extend(2u16.to_le_bytes());
    for v in [1_000_000_000i32, 0, 0, 0] {
        p.extend(v.to_le_bytes());
    }
    assert!(matches!(RoadTile::from_bytes(&pack(b"MDRP", 0, 1, 1, &p)), Err(PackError::Coordinate(_))));
    assert!(matches!(RoadTile::from_path(&scratch("missing.mdrp")), Err(PackError::Io(_))));
}

/// A small offline place index (English and Urdu names, shipped with the road pack) gives reverse lookup
/// (nearest named road, containing or nearest place) and name-prefix search, with no network.
#[test]
fn mov_048() {
    let path = scratch("places.mdpi");
    std::fs::write(&path, place_index()).unwrap();
    let idx = PlaceIndex::from_path(&path).unwrap();
    assert_eq!((idx.version(), idx.entries().len()), (7, 5));

    // A fix just north of Canal Road, near Lahore.
    let r = idx.reverse(pt(31.5005, 74.35));
    assert_eq!(r.road.unwrap().name_en(), "Canal Road");
    assert_eq!(r.road.unwrap().name_ur(), "نہر روڈ");
    assert_eq!(r.place.unwrap().name_en(), "Lahore");
    // Far south, the nearest place is the village.
    assert_eq!(idx.reverse(pt(31.25, 74.21)).place.unwrap().name_en(), "Raiwind");
    // A POI is never returned as a road or a place.
    assert_eq!(idx.reverse(pt(31.5135, 74.3330)).road.unwrap().kind(), PlaceKind::Road);

    // Prefix search in English (case-folded) and in Urdu.
    let en: Vec<&str> = idx.prefix_search("laho").iter().map(|e| e.name_en()).collect();
    assert_eq!(en, ["Lahore"]);
    assert_eq!(idx.prefix_search("GADD")[0].kind(), PlaceKind::Poi);
    let ur = idx.prefix_search("لاہ");
    assert_eq!((ur.len(), ur[0].name_en()), (1, "Lahore"));
    assert_eq!(idx.prefix_search("نہر")[0].name_en(), "Canal Road");
    assert!(idx.prefix_search("").is_empty());
    assert!(idx.prefix_search("zzz").is_empty());

    // Damage and bad records are refused.
    let good = place_index();
    let mut flipped = good.clone();
    flipped[60] ^= 1;
    assert!(matches!(PlaceIndex::from_bytes(&flipped), Err(PackError::HashMismatch)));
    assert!(matches!(PlaceIndex::from_bytes(&road_tile(1)), Err(PackError::BadMagic)));
    let mut nameless = vec![0u8];
    put_str(&mut nameless, "");
    put_str(&mut nameless, "");
    put_points(&mut nameless, &[(31.0, 74.0)]);
    assert!(matches!(PlaceIndex::from_bytes(&pack(b"MDPI", 0, 1, 1, &nameless)), Err(PackError::Invalid(_))));
    let bad_utf8 = [vec![0u8, 1, 0, 0xff, 0, 0, 1, 0], vec![0; 8]].concat();
    assert!(matches!(PlaceIndex::from_bytes(&pack(b"MDPI", 0, 1, 1, &bad_utf8)), Err(PackError::Invalid(_))));
}
