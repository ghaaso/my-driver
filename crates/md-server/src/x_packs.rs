//! Owner unit: md-x-int-maps-pack
//! FUEL-019, MOV-038, MOV-048: serves the road and tile packs and the place index from a folder (`MD_PACK_DIR`, the folder
//! `md-mapbuild`'s `build_file` writes: `<level>_<row>_<col>.mdrp` tiles and `places.mdpi`). Nothing here parses a pack: the header's
//! SHA-256 of the payload is the file's content hash and the phone checks the whole file against it (md-maps) before it keeps it.
//!
//! `GET /v1/packs` answers `{version, files: [{name, bytes, sha256}], skipped}`; `version` changes when any file changes, so a phone
//! that holds the same version downloads nothing. `GET /v1/packs/{name}?from=N` answers one chunk of at most [`CHUNK_BYTES`]:
//! `{name, total, from, bytes}` (base64), so no answer is larger than a chunk whatever the file. A name that is not a pack name, a
//! file that is not there and a server with no pack folder all answer 404. Files with a bad header or over [`MAX_FILE_BYTES`] are
//! left out of the manifest and counted in `skipped` (nothing is dropped silently).

use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::Arc,
};

use axum::{
    Extension, Json, Router,
    extract::{Path as UrlPath, Query},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use md_records::chain::sha256;
use md_wire::codec;
use serde::{Deserialize, Serialize};

use crate::edge::problem;

/// The environment variable that names the pack folder; unset means this server serves no packs.
pub const PACK_DIR_ENV: &str = "MD_PACK_DIR";
/// One answer carries at most this many file bytes.
pub const CHUNK_BYTES: u64 = 2 * 1024 * 1024;
/// The largest file served (the md-maps reader refuses more).
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// The most files one manifest lists.
pub const MAX_FILES: usize = 20_000;
const HEADER_LEN: usize = 52;
const ROAD_MAGIC: &[u8; 4] = b"MDRP";
const PLACE_MAGIC: &[u8; 4] = b"MDPI";
const PLACES_FILE: &str = "places.mdpi";

/// The folder served, or none.
struct PackDir(Option<PathBuf>);

#[derive(Serialize)]
struct Entry {
    name: String,
    bytes: u64,
    sha256: String,
}

#[derive(Serialize)]
struct Manifest {
    version: String,
    files: Vec<Entry>,
    skipped: usize,
}

#[derive(Deserialize)]
struct FromQuery {
    from: Option<u64>,
}

#[derive(Serialize)]
struct Chunk {
    name: String,
    total: u64,
    from: u64,
    bytes: String,
}

/// The pack routes for the folder named by `MD_PACK_DIR` (read once, when the router is built); merged into the authenticated router.
pub fn routes<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    routes_for(std::env::var_os(PACK_DIR_ENV).filter(|v| !v.is_empty()).map(PathBuf::from))
}

/// The pack routes for an explicit folder (`None`: every route answers 404).
pub fn routes_for<S>(dir: Option<PathBuf>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/v1/packs", get(manifest))
        .route("/v1/packs/{name}", get(chunk))
        .layer(Extension(Arc::new(PackDir(dir))))
}

/// A pack file name: `places.mdpi`, or `<level 0-2>_<row>_<col>.mdrp` with numeric row and column (what `TileId::file_name` writes).
pub fn is_pack_name(name: &str) -> bool {
    if name == PLACES_FILE {
        return true;
    }
    let Some(stem) = name.strip_suffix(".mdrp") else { return false };
    let parts: Vec<&str> = stem.split('_').collect();
    let numeric = |s: &&str| !s.is_empty() && s.len() <= 10 && s.bytes().all(|b| b.is_ascii_digit());
    matches!(parts.as_slice(), [level, row, col] if matches!(*level, "0" | "1" | "2") && numeric(row) && numeric(col))
}

fn not_found() -> Response {
    problem(StatusCode::NOT_FOUND, "not-found", "No such pack")
}

fn internal() -> Response {
    problem(StatusCode::INTERNAL_SERVER_ERROR, "internal", "Internal error")
}

enum Outcome {
    Missing,
    Failed,
}

fn read_header(path: &Path, magic: &[u8; 4]) -> Option<[u8; 32]> {
    let mut head = [0u8; HEADER_LEN];
    File::open(path).ok()?.read_exact(&mut head).ok()?;
    if head.get(..4)? != magic {
        return None;
    }
    head.get(20..HEADER_LEN)?.try_into().ok()
}

fn build_manifest(root: &Path) -> Result<Manifest, Outcome> {
    let listing = std::fs::read_dir(root).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { Outcome::Missing } else { Outcome::Failed })?;
    let mut names: Vec<String> = listing.filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|n| is_pack_name(n)).collect();
    names.sort();
    let mut files = Vec::new();
    let mut skipped = 0usize;
    for name in names {
        let path = root.join(&name);
        let magic = if name == PLACES_FILE { PLACE_MAGIC } else { ROAD_MAGIC };
        let len = std::fs::metadata(&path).ok().filter(|m| m.is_file()).map(|m| m.len());
        match (len, read_header(&path, magic)) {
            (Some(len), Some(hash)) if len <= MAX_FILE_BYTES && files.len() < MAX_FILES => {
                files.push(Entry { name, bytes: len, sha256: codec::hash_to_hex(&hash) });
            }
            _ => skipped += 1,
        }
    }
    let listing_text: String = files.iter().map(|f| format!("{}:{}:{}\n", f.name, f.bytes, f.sha256)).collect();
    let version = codec::hash_to_hex(&sha256(listing_text.as_bytes())).chars().take(16).collect();
    Ok(Manifest { version, files, skipped })
}

async fn manifest(Extension(dir): Extension<Arc<PackDir>>) -> Response {
    let Some(root) = dir.0.clone() else { return not_found() };
    match tokio::task::spawn_blocking(move || build_manifest(&root)).await {
        Ok(Ok(m)) => Json(m).into_response(),
        Ok(Err(Outcome::Missing)) => not_found(),
        _ => internal(),
    }
}

fn read_chunk(path: &Path, from: u64) -> Result<Option<(u64, Vec<u8>)>, Outcome> {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(Outcome::Missing),
        Err(_) => return Err(Outcome::Failed),
    };
    let total = file.metadata().map_err(|_| Outcome::Failed)?.len();
    if total > MAX_FILE_BYTES {
        return Err(Outcome::Missing);
    }
    if from > total || (from == total && total > 0) {
        return Ok(None);
    }
    let want = usize::try_from((total - from).min(CHUNK_BYTES)).map_err(|_| Outcome::Failed)?;
    file.seek(SeekFrom::Start(from)).map_err(|_| Outcome::Failed)?;
    let mut buf = vec![0u8; want];
    file.read_exact(&mut buf).map_err(|_| Outcome::Failed)?;
    Ok(Some((total, buf)))
}

async fn chunk(Extension(dir): Extension<Arc<PackDir>>, UrlPath(name): UrlPath<String>, Query(q): Query<FromQuery>) -> Response {
    let Some(root) = dir.0.clone() else { return not_found() };
    if !is_pack_name(&name) {
        return not_found();
    }
    let from = q.from.unwrap_or(0);
    let path = root.join(&name);
    match tokio::task::spawn_blocking(move || read_chunk(&path, from)).await {
        Ok(Ok(Some((total, bytes)))) => Json(Chunk { name, total, from, bytes: codec::b64_encode(&bytes) }).into_response(),
        Ok(Ok(None)) => problem(StatusCode::BAD_REQUEST, "bad-request", "The offset is past the end of the file"),
        Ok(Err(Outcome::Missing)) => not_found(),
        _ => internal(),
    }
}
