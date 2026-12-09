//! Owner unit: md-x-int-maps-pack
//! FUEL-019, MOV-038, FIND-004, MOV-048: the phone keeps the road tiles and the place index on its own disk, so a map and a place
//! search work with no network.
//!
//! `fetch` asks the server for its manifest (`GET /v1/packs`), downloads only the files the phone does not already hold (same name,
//! size and hash), checks every file against its manifest hash and md-maps' reader before keeping it, removes files the server no
//! longer lists, and writes the phone's own manifest last, so a run cut short is simply done again. Nothing the server sends is
//! trusted: names are checked before they reach a path, sizes are bounded and a file that does not parse is refused.
//!
//! Reads (`tile_bytes`, `place_search`, `reverse`) touch the disk only. The store sits in `<device folder>/packs/`.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use md_core::ports::{NetTransport, SecureKeyStore};
use md_maps::place_index::{PlaceEntry, PlaceIndex, PlaceKind};
use md_maps::road_pack::{MAX_PACK_BYTES, RoadTile};
use md_types::geometry::{LatLon, Latitude, Longitude};
use md_wire::codec;
use serde::{Deserialize, Serialize};

use crate::device::Device;
use crate::error::ClientError;

/// The folder inside the device folder.
pub const PACKS_DIR: &str = "packs";
/// The phone's own copy of the manifest of what it holds.
pub const MANIFEST_FILE: &str = "manifest.json";
/// The place index's file name (the server and md-mapbuild use the same).
pub const PLACES_FILE: &str = "places.mdpi";
/// The most files a manifest may list.
pub const MAX_FILES: usize = 20_000;
/// The most hits a search returns.
pub const MAX_HITS: usize = 50;
const MAX_CHUNK_BYTES: usize = 4 * 1024 * 1024;
const MAX_MANIFEST_FILE_BYTES: u64 = 8 * 1024 * 1024;
const HEADER_LEN: usize = 52;
const MIN_FILE_BYTES: u64 = 52;

/// One file the server offers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackFile {
    pub name: String,
    pub bytes: u64,
    /// The payload hash in the file's header, 64 lower-case hex digits.
    pub sha256: String,
}

/// What the server offers, or what the phone holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: String,
    pub files: Vec<PackFile>,
    /// Files the server could not offer (bad header, too large); said, never dropped silently.
    #[serde(default)]
    pub skipped: usize,
}

/// What one `fetch` did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchReport {
    pub version: String,
    /// Files downloaded in this run.
    pub downloaded: usize,
    /// Files already held and left alone.
    pub kept: usize,
    /// Files the server no longer lists, removed from the phone.
    pub removed: usize,
    /// True when nothing was downloaded or removed.
    pub unchanged: bool,
    pub skipped_by_server: usize,
}

#[derive(Deserialize)]
struct Chunk {
    name: String,
    total: u64,
    from: u64,
    bytes: String,
}

/// One place or road from the index, with its first point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PlaceHit {
    pub kind: &'static str,
    pub name_en: String,
    pub name_ur: String,
    pub lat_e7: i32,
    pub lon_e7: i32,
}

/// "Near X, on Y road".
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReverseHit {
    pub road: Option<PlaceHit>,
    pub place: Option<PlaceHit>,
}

/// A pack file name: `places.mdpi`, or `<level 0-2>_<row>_<col>.mdrp` with numeric row and column.
pub fn is_pack_name(name: &str) -> bool {
    if name == PLACES_FILE {
        return true;
    }
    let Some(stem) = name.strip_suffix(".mdrp") else { return false };
    let parts: Vec<&str> = stem.split('_').collect();
    let numeric = |s: &&str| !s.is_empty() && s.len() <= 10 && s.bytes().all(|b| b.is_ascii_digit());
    matches!(parts.as_slice(), [level, row, col] if matches!(*level, "0" | "1" | "2") && numeric(row) && numeric(col))
}

fn folder_err(what: &str, e: impl std::fmt::Display) -> ClientError {
    ClientError::Folder(format!("{what}: {e}"))
}

fn malformed(what: &str, e: impl std::fmt::Display) -> ClientError {
    ClientError::Malformed(format!("{what}: {e}"))
}

fn check_manifest(m: &Manifest) -> Result<(), ClientError> {
    if m.version.is_empty() || m.version.len() > 64 || !m.version.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(ClientError::Malformed("the pack version is not a short alphanumeric text".to_owned()));
    }
    if m.files.len() > MAX_FILES {
        return Err(ClientError::Malformed("the pack manifest lists too many files".to_owned()));
    }
    let mut seen = std::collections::BTreeSet::new();
    for f in &m.files {
        if !is_pack_name(&f.name) || f.bytes > MAX_PACK_BYTES || f.bytes < MIN_FILE_BYTES || codec::hash_from_hex(&f.sha256).is_err() {
            return Err(ClientError::Malformed("the pack manifest names a file this client does not accept".to_owned()));
        }
        if !seen.insert(f.name.as_str()) {
            return Err(ClientError::Malformed("the pack manifest names a file twice".to_owned()));
        }
    }
    Ok(())
}

/// The local pack store of one device folder.
#[derive(Clone, Debug)]
pub struct PackStore {
    dir: PathBuf,
}

impl PackStore {
    /// The store inside `device_folder`.
    pub fn new(device_folder: &Path) -> Self {
        Self { dir: device_folder.join(PACKS_DIR) }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// What the phone holds; `None` before the first fetch or when the phone's copy cannot be read.
    pub fn manifest(&self) -> Option<Manifest> {
        let file = fs::File::open(self.dir.join(MANIFEST_FILE)).ok()?;
        let mut bytes = Vec::new();
        file.take(MAX_MANIFEST_FILE_BYTES + 1).read_to_end(&mut bytes).ok()?;
        if u64::try_from(bytes.len()).ok()? > MAX_MANIFEST_FILE_BYTES {
            return None;
        }
        let m: Manifest = serde_json::from_slice(&bytes).ok()?;
        check_manifest(&m).ok()?;
        Some(m)
    }

    /// The version of the pack the phone holds.
    pub fn version(&self) -> Option<String> {
        self.manifest().map(|m| m.version)
    }

    fn read_file(&self, name: &str) -> Result<Option<Vec<u8>>, ClientError> {
        let file = match fs::File::open(self.dir.join(name)) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(folder_err(name, e)),
        };
        let mut bytes = Vec::new();
        file.take(MAX_PACK_BYTES + 1).read_to_end(&mut bytes).map_err(|e| folder_err(name, e))?;
        if u64::try_from(bytes.len()).map_or(true, |n| n > MAX_PACK_BYTES) {
            return Err(ClientError::Folder(format!("{name} is larger than any pack file")));
        }
        Ok(Some(bytes))
    }

    /// The bytes of one road tile by its key (`<level>_<row>_<col>`, the file name without `.mdrp`); `None` when the phone holds none.
    pub fn tile_bytes(&self, key: &str) -> Result<Option<Vec<u8>>, ClientError> {
        let name = format!("{key}.mdrp");
        if !is_pack_name(&name) {
            return Err(ClientError::Refused("a tile key is <level>_<row>_<col>".to_owned()));
        }
        self.read_file(&name)
    }

    fn places(&self) -> Result<Option<PlaceIndex>, ClientError> {
        let Some(bytes) = self.read_file(PLACES_FILE)? else { return Ok(None) };
        PlaceIndex::from_bytes(&bytes).map(Some).map_err(|e| malformed("the place index", e))
    }

    /// Places and roads whose English or Urdu name starts with `prefix`, at most `limit` (and [`MAX_HITS`]); none before a fetch.
    pub fn place_search(&self, prefix: &str, limit: usize) -> Result<Vec<PlaceHit>, ClientError> {
        let Some(index) = self.places()? else { return Ok(Vec::new()) };
        Ok(index.prefix_search(prefix).into_iter().take(limit.min(MAX_HITS)).filter_map(hit).collect())
    }

    /// The nearest named road and nearest place to a point (degrees x 10^7); both `None` before a fetch.
    pub fn reverse(&self, lat_e7: i32, lon_e7: i32) -> Result<ReverseHit, ClientError> {
        let at = LatLon::new(
            Latitude::from_e7(lat_e7).map_err(|e| ClientError::Refused(format!("latitude: {e}")))?,
            Longitude::from_e7(lon_e7).map_err(|e| ClientError::Refused(format!("longitude: {e}")))?,
        );
        let Some(index) = self.places()? else { return Ok(ReverseHit { road: None, place: None }) };
        let found = index.reverse(at);
        Ok(ReverseHit { road: found.road.and_then(hit), place: found.place.and_then(hit) })
    }

    fn write_atomic(&self, name: &str, bytes: &[u8]) -> Result<(), ClientError> {
        let tmp = self.dir.join(format!("{name}.tmp"));
        let mut file = fs::File::create(&tmp).map_err(|e| folder_err(name, e))?;
        file.write_all(bytes).and_then(|()| file.sync_all()).map_err(|e| folder_err(name, e))?;
        drop(file);
        fs::rename(&tmp, self.dir.join(name)).map_err(|e| folder_err(name, e))
    }

    /// True when the phone holds this exact file: listed in its own manifest with the same size and hash, and present at that size.
    fn holds(&self, held: Option<&Manifest>, file: &PackFile) -> bool {
        held.is_some_and(|m| m.files.contains(file))
            && fs::metadata(self.dir.join(&file.name)).is_ok_and(|md| md.is_file() && md.len() == file.bytes)
    }
}

fn hit(entry: &PlaceEntry) -> Option<PlaceHit> {
    let p = entry.points().first()?;
    let kind = match entry.kind() {
        PlaceKind::City => "city",
        PlaceKind::Town => "town",
        PlaceKind::Village => "village",
        PlaceKind::Hamlet => "hamlet",
        PlaceKind::Road => "road",
        PlaceKind::Poi => "poi",
    };
    Some(PlaceHit { kind, name_en: entry.name_en().to_owned(), name_ur: entry.name_ur().to_owned(), lat_e7: p.lat().e7(), lon_e7: p.lon().e7() })
}

/// Checks one downloaded file: its size, the payload hash in its header against the manifest, and md-maps' reader (magic, format,
/// sizes, hash of the payload, records).
fn verify(file: &PackFile, bytes: &[u8]) -> Result<(), ClientError> {
    let wanted = codec::hash_from_hex(&file.sha256).map_err(|e| malformed("manifest hash", e))?;
    if u64::try_from(bytes.len()).ok() != Some(file.bytes) || bytes.get(20..HEADER_LEN) != Some(wanted.as_slice()) {
        return Err(ClientError::Malformed(format!("{} is not the file the manifest names", file.name)));
    }
    if file.name == PLACES_FILE {
        PlaceIndex::from_bytes(bytes).map(drop).map_err(|e| malformed(&file.name, e))
    } else {
        RoadTile::from_bytes(bytes).map(drop).map_err(|e| malformed(&file.name, e))
    }
}

fn download<T: NetTransport, K: SecureKeyStore>(device: &mut Device<T, K>, file: &PackFile) -> Result<Vec<u8>, ClientError> {
    let mut buf: Vec<u8> = Vec::new();
    while u64::try_from(buf.len()).map_err(|_| ClientError::Malformed("file size".to_owned()))? < file.bytes {
        let from = u64::try_from(buf.len()).map_err(|_| ClientError::Malformed("file size".to_owned()))?;
        let answer = device.get_json(&format!("/v1/packs/{}?from={from}", file.name))?;
        let chunk: Chunk = serde_json::from_value(answer).map_err(|e| malformed("pack chunk", e))?;
        if chunk.name != file.name || chunk.total != file.bytes || chunk.from != from {
            return Err(ClientError::Malformed("the server answered another chunk than the one asked for".to_owned()));
        }
        let part = codec::b64_decode(&chunk.bytes, "bytes", MAX_CHUNK_BYTES).map_err(|e| malformed("pack chunk bytes", e))?;
        let after = u64::try_from(buf.len().saturating_add(part.len())).map_err(|_| ClientError::Malformed("file size".to_owned()))?;
        if part.is_empty() || after > file.bytes {
            return Err(ClientError::Malformed("the server sent an empty or overlong chunk".to_owned()));
        }
        buf.extend_from_slice(&part);
    }
    verify(file, &buf)?;
    Ok(buf)
}

/// Brings the phone's packs in line with the server's. Downloads only what is missing or changed; a second call with nothing new
/// downloads nothing (one small manifest request). Needs the access token only as far as the server asks for it.
pub fn fetch<T: NetTransport, K: SecureKeyStore>(device: &mut Device<T, K>, store: &PackStore) -> Result<FetchReport, ClientError> {
    let answer = device.get_json("/v1/packs")?;
    let offered: Manifest = serde_json::from_value(answer).map_err(|e| malformed("pack manifest", e))?;
    check_manifest(&offered)?;
    fs::create_dir_all(store.dir()).map_err(|e| folder_err(PACKS_DIR, e))?;
    let held = store.manifest();
    let (mut downloaded, mut kept) = (0usize, 0usize);
    for file in &offered.files {
        if store.holds(held.as_ref(), file) {
            kept += 1;
            continue;
        }
        let bytes = download(device, file)?;
        store.write_atomic(&file.name, &bytes)?;
        downloaded += 1;
    }
    let mut removed = 0usize;
    let listed: std::collections::BTreeSet<&str> = offered.files.iter().map(|f| f.name.as_str()).collect();
    for entry in fs::read_dir(store.dir()).map_err(|e| folder_err(PACKS_DIR, e))?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_pack_name(&name) && !listed.contains(name.as_str()) && fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    if downloaded > 0 || removed > 0 || held.as_ref() != Some(&offered) {
        let text = serde_json::to_vec(&offered).map_err(|e| malformed("pack manifest", e))?;
        store.write_atomic(MANIFEST_FILE, &text)?;
    }
    Ok(FetchReport {
        version: offered.version,
        downloaded,
        kept,
        removed,
        unchanged: downloaded == 0 && removed == 0,
        skipped_by_server: offered.skipped,
    })
}
