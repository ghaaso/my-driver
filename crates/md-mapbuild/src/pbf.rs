//! Owner unit: md-mapbuild
//! Module `pbf` of md-mapbuild: reads an OSM PBF stream into plain nodes, ways and tags. Reads only the reader it is given.
//! shortcut: every node position is held in memory (a country extract fits); upgrade to a two-pass id filter for a planet file.

use std::collections::HashMap;
use std::io::Read;

use md_types::geometry::GeoError;
use osmpbf::{Element, ElementReader};

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("PBF input could not be read: {0}")]
    Pbf(#[from] osmpbf::Error),
    #[error("output could not be written: {0}")]
    Io(#[from] std::io::Error),
    #[error("the input holds an impossible coordinate: {0}")]
    Geo(#[from] GeoError),
    #[error("a pack would be {0} bytes, over the reader's limit")]
    TooLarge(u64),
    #[error("the input is not usable: {0}")]
    Invalid(&'static str),
}

#[derive(Clone, Debug, Default)]
pub struct Tags(Vec<(String, String)>);

impl Tags {
    fn collect<'a>(it: impl Iterator<Item = (&'a str, &'a str)>) -> Self {
        Self(it.map(|(k, v)| (k.to_owned(), v.to_owned())).collect())
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
}

#[derive(Clone, Debug)]
pub struct RawWay {
    pub id: i64,
    pub refs: Vec<i64>,
    pub tags: Tags,
}

#[derive(Clone, Debug)]
pub struct TaggedNode {
    pub id: i64,
    pub lat_e7: i32,
    pub lon_e7: i32,
    pub tags: Tags,
}

#[derive(Debug, Default)]
pub struct Osm {
    /// Node id to (lat e7, lon e7).
    pub nodes: HashMap<i64, (i32, i32)>,
    /// Nodes carrying a `place` or `amenity` tag.
    pub tagged: Vec<TaggedNode>,
    /// Ways carrying a `highway` tag.
    pub ways: Vec<RawWay>,
}

impl Osm {
    fn add_node<'a>(&mut self, id: i64, lat_e7: i32, lon_e7: i32, tags: impl Iterator<Item = (&'a str, &'a str)>) {
        self.nodes.insert(id, (lat_e7, lon_e7));
        let tags = Tags::collect(tags);
        if tags.get("place").is_some() || tags.get("amenity").is_some() {
            self.tagged.push(TaggedNode { id, lat_e7, lon_e7, tags });
        }
    }
}

pub fn read<R: Read + Send>(input: R) -> Result<Osm, BuildError> {
    let mut osm = Osm::default();
    ElementReader::new(input).for_each(|e| match e {
        Element::Node(n) => osm.add_node(n.id(), n.decimicro_lat(), n.decimicro_lon(), n.tags()),
        Element::DenseNode(n) => osm.add_node(n.id(), n.decimicro_lat(), n.decimicro_lon(), n.tags()),
        Element::Way(w) => {
            let tags = Tags::collect(w.tags());
            if tags.get("highway").is_some() {
                osm.ways.push(RawWay { id: w.id(), refs: w.refs().collect(), tags });
            }
        }
        Element::Relation(_) => {}
    })?;
    Ok(osm)
}
