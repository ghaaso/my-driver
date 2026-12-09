//! Owner unit: md-mapbuild
//! Module `place_index` of md-mapbuild: builds the small offline place index in the MDPI format that md-maps
//! (`place_index` module header) reads: same 52-byte header with level 0, then entries of kind, English and Urdu name, points.
//! Names: `name:en` (or an ASCII `name`) and `name:ur`; an entry with neither is left out.

use md_types::geometry::{Latitude, Longitude};

use crate::pbf::{BuildError, Osm, Tags};
use crate::road_pack::{clip_name, pack_bytes, put_points, put_str, way_points};

pub const PLACE_MAGIC: [u8; 4] = *b"MDPI";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    kind: u8,
    name_en: String,
    name_ur: String,
    points: Vec<(i32, i32)>,
}

fn names(tags: &Tags) -> (String, String) {
    let en = tags.get("name:en").or_else(|| tags.get("name").filter(|n| n.is_ascii())).unwrap_or("");
    (clip_name(en).to_owned(), clip_name(tags.get("name:ur").unwrap_or("")).to_owned())
}

fn kind_of(tags: &Tags) -> Option<u8> {
    match tags.get("place") {
        Some("city") => Some(0),
        Some("town") => Some(1),
        Some("village") => Some(2),
        Some("hamlet") => Some(3),
        Some(_) => None,
        None => tags.get("amenity").map(|_| 5),
    }
}

/// Entries sorted by kind, names and position, so the output does not depend on input order.
pub fn build_entries(osm: &Osm) -> Result<Vec<Entry>, BuildError> {
    let mut out = Vec::new();
    for n in &osm.tagged {
        Latitude::from_e7(n.lat_e7)?;
        Longitude::from_e7(n.lon_e7)?;
        let (name_en, name_ur) = names(&n.tags);
        match kind_of(&n.tags) {
            Some(kind) if !(name_en.is_empty() && name_ur.is_empty()) => {
                out.push(Entry { kind, name_en, name_ur, points: vec![(n.lat_e7, n.lon_e7)] });
            }
            _ => {}
        }
    }
    for w in &osm.ways {
        let (name_en, name_ur) = names(&w.tags);
        let points = way_points(osm, w)?;
        let is_road = w.tags.get("highway").is_some_and(|h| crate::road_pack::Class::from_tag(h).is_some());
        if is_road && !points.is_empty() && !(name_en.is_empty() && name_ur.is_empty()) {
            out.push(Entry { kind: 4, name_en, name_ur, points });
        }
    }
    out.sort();
    Ok(out)
}

pub fn index_bytes(entries: &[Entry]) -> Result<Vec<u8>, BuildError> {
    let mut p = Vec::new();
    for e in entries {
        if e.points.len() > usize::from(u16::MAX) {
            return Err(BuildError::Invalid("place has more than 65535 points"));
        }
        p.push(e.kind);
        put_str(&mut p, &e.name_en);
        put_str(&mut p, &e.name_ur);
        put_points(&mut p, &e.points);
    }
    pack_bytes(PLACE_MAGIC, 0, entries.len(), &p)
}
