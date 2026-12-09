//! Owner unit: md-x-int-maps-pack. Tests int_maps_pack_001 to 004 (FUEL-019, MOV-038, FIND-004, MOV-048).
//!
//! The server side is md-server's own pack routes (`x_packs::routes_for`) answered in process over a folder of pack files built here
//! in the md-maps byte layout; the phone side is the real `Device` and `packs::fetch`. 001 the server serves the folder and answers
//! 404 for what is not there; 002 the fetch stores the packs and a second fetch downloads nothing; 003 place search and reverse
//! lookup answer from the stored files with no transport at all; 004 the tile bytes for a key come from the stored pack (the call
//! the md-ffi export `MapPacks::tile` makes, which has its own unit test in md-ffi).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use md_client::envelope::{Method, NetRequest, NetResponse};
use md_client::packs::{self, PackStore};
use md_client::{ClientError, Device};
use md_core::ports::{NetTransport, NetTransportError, SecureKeyStore, SecureKeyStoreError};
use md_maps::road_pack::RoadTile;
use md_records::chain::sha256;
use md_server::x_packs;
use serde_json::Value;
use tower::ServiceExt;

// ---------------------------------------------------------------------------------------------------------------- pack bytes

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&u16::try_from(s.len()).expect("short text").to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

fn put_points(out: &mut Vec<u8>, points: &[(i32, i32)]) {
    out.extend_from_slice(&u16::try_from(points.len()).expect("few points").to_le_bytes());
    for (lat, lon) in points {
        out.extend_from_slice(&lat.to_le_bytes());
        out.extend_from_slice(&lon.to_le_bytes());
    }
}

/// The 52-byte header and the payload: magic, format 1, level, pad, version, count, payload length, SHA-256 of the payload.
fn pack(magic: &[u8; 4], level: u8, count: u32, payload: &[u8]) -> Vec<u8> {
    let hash = sha256(payload);
    let mut out = magic.to_vec();
    out.extend_from_slice(&1u16.to_le_bytes());
    out.push(level);
    out.push(0);
    out.extend_from_slice(&hash[..4]);
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&u32::try_from(payload.len()).expect("small payload").to_le_bytes());
    out.extend_from_slice(&hash);
    out.extend_from_slice(payload);
    out
}

/// A road tile of `edges` ways, each `points_per_edge` points long, named `name`.
fn tile(level: u8, edges: u32, points_per_edge: i32, name: &str) -> Vec<u8> {
    let mut payload = Vec::new();
    for way in 0..edges {
        payload.extend_from_slice(&(u64::from(way) + 1).to_le_bytes());
        payload.extend_from_slice(&[3, 0]); // secondary, two-way
        payload.extend_from_slice(&50u16.to_le_bytes());
        payload.push(2); // speed limit tagged
        payload.extend_from_slice(&1000u32.to_le_bytes());
        put_str(&mut payload, name);
        let points: Vec<(i32, i32)> = (0..points_per_edge).map(|i| (315_200_000 + i * 10 + i32::try_from(way).expect("small"), 743_500_000 + i * 10)).collect();
        put_points(&mut payload, &points);
    }
    pack(b"MDRP", level, edges, &payload)
}

/// A place index: kind (0 city, 4 road), English name, Urdu name, one point each.
fn places(entries: &[(u8, &str, &str, (i32, i32))]) -> Vec<u8> {
    let mut payload = Vec::new();
    for (kind, en, ur, point) in entries {
        payload.push(*kind);
        put_str(&mut payload, en);
        put_str(&mut payload, ur);
        put_points(&mut payload, &[*point]);
    }
    pack(b"MDPI", 0, u32::try_from(entries.len()).expect("few entries"), &payload)
}

fn lahore_places() -> Vec<u8> {
    places(&[
        (0, "Lahore", "لاہور", (315_204_000, 743_587_000)),
        (0, "Karachi", "کراچی", (248_607_000, 670_011_000)),
        (4, "Mall Road", "مال روڈ", (315_600_000, 743_400_000)),
        (4, "Ferozepur Road", "", (315_000_000, 743_300_000)),
    ])
}

// ------------------------------------------------------------------------------------------------------------------- vehicles

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("md-maps-pack-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        Self(dir)
    }

    fn put(&self, name: &str, bytes: &[u8]) {
        std::fs::write(self.0.join(name), bytes).expect("pack file written");
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct TestKeys;

impl SecureKeyStore for TestKeys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        let mut key = vec![0x04];
        key.extend((0..64u8).map(|i| 9u8.wrapping_add(i)));
        Ok(key)
    }

    fn sign(&self, _message: &[u8], _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(vec![0; 64])
    }
}

/// The phone's transport: every request goes to the router in process; the paths asked are kept.
struct RouterNet {
    router: Router,
    runtime: tokio::runtime::Runtime,
    asked: Arc<Mutex<Vec<String>>>,
}

fn router_net(dir: Option<PathBuf>) -> (RouterNet, Arc<Mutex<Vec<String>>>) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("runtime");
    (RouterNet { router: x_packs::routes_for::<()>(dir), runtime, asked: asked.clone() }, asked)
}

impl RouterNet {
    fn get(&self, path: &str) -> (u16, Vec<u8>) {
        let request = Request::builder().method("GET").uri(path).body(Body::empty()).expect("request");
        self.runtime.block_on(async {
            let response = self.router.clone().oneshot(request).await.expect("the router answers");
            let status = response.status().as_u16();
            (status, to_bytes(response.into_body(), usize::MAX).await.expect("body").to_vec())
        })
    }
}

impl NetTransport for RouterNet {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        let request = NetRequest::from_bytes(request).map_err(|_| NetTransportError::Unavailable)?;
        self.asked.lock().unwrap_or_else(PoisonError::into_inner).push(request.path.clone());
        if request.method != Method::Get {
            return Err(NetTransportError::Unavailable);
        }
        let (status, body) = self.get(&request.path);
        NetResponse::new(status).with_body(&body).to_bytes().map_err(|_| NetTransportError::Unavailable)
    }
}

fn json(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).expect("json answer")
}

fn chunk_requests(asked: &Arc<Mutex<Vec<String>>>) -> usize {
    asked.lock().unwrap_or_else(PoisonError::into_inner).iter().filter(|p| p.contains("?from=")).count()
}

fn phone(net: RouterNet, name: &str) -> (Device<RouterNet, TestKeys>, PackStore, Folder) {
    let folder = Folder::new(name);
    let device = Device::open(folder.path(), net, TestKeys).expect("device opens");
    let store = PackStore::new(folder.path());
    (device, store, folder)
}

/// The folder the server serves: two tiles (one of them spanning two chunks), the place index, a damaged tile and a stray file.
fn served() -> (Folder, Vec<u8>, Vec<u8>) {
    let server = Folder::new("server");
    let small = tile(2, 1, 4, "Mall Road");
    let big = tile(1, 6, 60_000, "Canal Road");
    server.put("2_5_7.mdrp", &small);
    server.put("1_3_4.mdrp", &big);
    server.put("places.mdpi", &lahore_places());
    server.put("0_1_1.mdrp", b"not a pack at all, only text and more text, enough to be longer than a header of fifty-two bytes");
    server.put("notes.txt", b"not a pack name");
    (server, small, big)
}

// ------------------------------------------------------------------------------------------------------------------------ tests

#[test]
fn int_maps_pack_001() {
    let (server, small, big) = served();
    assert!(big.len() > 2 * 1024 * 1024, "the big tile needs more than one chunk");
    let (net, _) = router_net(Some(server.path().to_path_buf()));

    // The manifest lists the three good files, counts the damaged one, and ignores the stray one.
    let (status, body) = net.get("/v1/packs");
    assert_eq!(status, 200);
    let manifest = json(&body);
    let names: Vec<&str> = manifest["files"].as_array().expect("files").iter().filter_map(|f| f["name"].as_str()).collect();
    assert_eq!(names, ["1_3_4.mdrp", "2_5_7.mdrp", "places.mdpi"]);
    assert_eq!(manifest["skipped"], 1);
    assert_eq!(manifest["files"][1]["bytes"], small.len());

    // A file comes back in chunks that join into the file.
    let mut got = Vec::new();
    loop {
        let (status, body) = net.get(&format!("/v1/packs/1_3_4.mdrp?from={}", got.len()));
        assert_eq!(status, 200);
        let chunk = json(&body);
        assert_eq!(chunk["total"], big.len());
        let part = md_wire::codec::b64_decode(chunk["bytes"].as_str().expect("bytes"), "bytes", 4 * 1024 * 1024).expect("base64");
        got.extend_from_slice(&part);
        if got.len() == big.len() {
            break;
        }
    }
    assert_eq!(got, big);

    // What is not there is 404: a pack that is not in the folder, a name that is not a pack name, a server with no folder.
    assert_eq!(net.get("/v1/packs/2_9_9.mdrp").0, 404);
    assert_eq!(net.get("/v1/packs/notes.txt").0, 404);
    assert_eq!(net.get("/v1/packs/..").0, 404);
    assert_eq!(net.get("/v1/packs/2_5_7.mdrp?from=999999999").0, 400);
    let (none, _) = router_net(None);
    assert_eq!(none.get("/v1/packs").0, 404);
    assert_eq!(none.get("/v1/packs/2_5_7.mdrp").0, 404);
    let (gone, _) = router_net(Some(server.path().join("no-such-folder")));
    assert_eq!(gone.get("/v1/packs").0, 404);
}

#[test]
fn int_maps_pack_002() {
    let (server, small, _big) = served();
    let (net, asked) = router_net(Some(server.path().to_path_buf()));
    let (mut device, store, _folder) = phone(net, "phone-002");
    assert_eq!(store.version(), None);

    let first = packs::fetch(&mut device, &store).expect("first fetch");
    assert_eq!((first.downloaded, first.kept, first.removed, first.unchanged), (3, 0, 0, false));
    assert_eq!(first.skipped_by_server, 1);
    assert_eq!(store.version().as_deref(), Some(first.version.as_str()));
    assert!(chunk_requests(&asked) >= 4, "the big tile takes two chunks and the other two files one each");
    assert_eq!(std::fs::read(store.dir().join("2_5_7.mdrp")).expect("stored"), small);

    // The same version again: one manifest request, no download.
    asked.lock().unwrap_or_else(PoisonError::into_inner).clear();
    let second = packs::fetch(&mut device, &store).expect("second fetch");
    assert_eq!((second.downloaded, second.kept, second.removed, second.unchanged), (0, 3, 0, true));
    assert_eq!(second.version, first.version);
    assert_eq!(*asked.lock().unwrap_or_else(PoisonError::into_inner), ["/v1/packs"]);

    // One tile changes and one goes: only the changed one is downloaded, the other is removed from the phone.
    server.put("2_5_7.mdrp", &tile(2, 2, 5, "Mall Road"));
    std::fs::remove_file(server.path().join("1_3_4.mdrp")).expect("removed");
    asked.lock().unwrap_or_else(PoisonError::into_inner).clear();
    let third = packs::fetch(&mut device, &store).expect("third fetch");
    assert_eq!((third.downloaded, third.kept, third.removed, third.unchanged), (1, 1, 1, false));
    assert_ne!(third.version, first.version);
    assert_eq!(chunk_requests(&asked), 1);
    assert!(!store.dir().join("1_3_4.mdrp").exists());
    assert!(RoadTile::from_bytes(&store.tile_bytes("2_5_7").expect("read").expect("held")).expect("parses").edges().len() == 2);

    // A phone with no packs on the server gets an error and keeps what it has.
    let (empty, _) = router_net(None);
    let (mut other, other_store, _other_folder) = phone(empty, "phone-002b");
    assert!(matches!(packs::fetch(&mut other, &other_store), Err(ClientError::Status(404))));
    assert_eq!(other_store.version(), None);
}

#[test]
fn int_maps_pack_003() {
    let (server, ..) = served();
    let (net, asked) = router_net(Some(server.path().to_path_buf()));
    let (mut device, store, _folder) = phone(net, "phone-003");

    // Before the first fetch there is nothing to find, and no error.
    assert!(store.place_search("lah", 10).expect("search").is_empty());
    assert_eq!(store.reverse(315_204_000, 743_587_000).expect("reverse").place, None);

    packs::fetch(&mut device, &store).expect("fetch");
    let requests = asked.lock().unwrap_or_else(PoisonError::into_inner).len();

    // Search by English prefix, by Urdu prefix, case-folded; an empty prefix finds nothing.
    let hits = store.place_search("lah", 10).expect("search");
    assert_eq!(hits.len(), 1);
    assert_eq!((hits[0].kind, hits[0].name_en.as_str(), hits[0].lat_e7, hits[0].lon_e7), ("city", "Lahore", 315_204_000, 743_587_000));
    assert_eq!(store.place_search("کرا", 10).expect("search")[0].name_en, "Karachi");
    assert_eq!(store.place_search("MALL", 10).expect("search")[0].kind, "road");
    assert!(store.place_search("", 10).expect("search").is_empty());
    assert!(store.place_search("zzz", 10).expect("search").is_empty());
    assert_eq!(store.place_search("", 0).expect("search").len(), 0);

    // "Near X, on Y road" for a point near Lahore and Ferozepur Road.
    let near = store.reverse(315_010_000, 743_310_000).expect("reverse");
    assert_eq!(near.place.as_ref().map(|p| p.name_en.as_str()), Some("Lahore"));
    assert_eq!(near.road.as_ref().map(|p| p.name_en.as_str()), Some("Ferozepur Road"));
    assert!(store.reverse(2_000_000_000, 0).is_err(), "a latitude out of range is refused");

    // None of this asked the network (the store holds no transport; the count proves nothing else went out either).
    assert_eq!(asked.lock().unwrap_or_else(PoisonError::into_inner).len(), requests);
}

#[test]
fn int_maps_pack_004() {
    let (server, small, big) = served();
    let (net, _) = router_net(Some(server.path().to_path_buf()));
    let (mut device, store, folder) = phone(net, "phone-004");
    packs::fetch(&mut device, &store).expect("fetch");

    // The tile bytes for a key are the stored pack's, byte for byte, and parse as a road tile.
    assert_eq!(store.tile_bytes("2_5_7").expect("read"), Some(small));
    assert_eq!(store.tile_bytes("1_3_4").expect("read"), Some(big));
    let parsed = RoadTile::from_bytes(&store.tile_bytes("2_5_7").expect("read").expect("held")).expect("parses");
    assert_eq!(parsed.edges().len(), 1);

    // A tile the phone does not hold is `None`; a key that is not a tile key is refused and never names another file.
    assert_eq!(store.tile_bytes("2_9_9").expect("read"), None);
    for bad in ["../device", "device.json", "2_5_7.mdrp", "3_1_1", "2_1", "2__1", "places"] {
        assert!(matches!(store.tile_bytes(bad), Err(ClientError::Refused(_))), "{bad} must be refused");
    }
    assert!(folder.path().join("packs").join("2_5_7.mdrp").is_file());
}
