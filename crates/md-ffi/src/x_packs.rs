//! Owner unit: md-x-int-maps-pack
//! Module `x_packs` of md-ffi: the phone's offline map data (FUEL-019, MOV-038, FIND-004, MOV-048) over md-client's `packs`. The
//! shell calls `fetch` now and then (on wifi, after sign-in), and the owner pages read what is on the disk: `tile` gives the bytes
//! of one road tile by its key (`<level>_<row>_<col>`), `search` and `reverse` answer a place name or a point from the stored place
//! index, as JSON text, with no network.
//!
//! Inputs are untrusted: a path, key or coordinate of the wrong shape is `FfiError`, never a panic. Reads open nothing but the pack
//! files; `fetch` opens the device folder afresh (see `ArchiveClient`: not at the same time as a sync on the same folder).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use md_client::Device;
use md_client::packs::{self, PackStore};

use crate::bindings::{bad, core_err, lock};
use crate::bridge::{NetTransportBridge, NetTransportFfi, SecureKeyStoreBridge, SecureKeyStoreFfi};
use crate::errors::{FfiError, guard};

const MAX_PATH_BYTES: usize = 1024;
const MAX_QUERY_CHARS: usize = 100;

/// What one `fetch` did.
#[derive(uniffi::Record)]
pub struct FfiPackReport {
    pub version: String,
    pub downloaded: u32,
    pub kept: u32,
    pub removed: u32,
    pub unchanged: bool,
}

/// The phone's map packs for one device folder.
#[derive(uniffi::Object)]
pub struct MapPacks {
    net: Arc<dyn NetTransportFfi>,
    keys: Arc<dyn SecureKeyStoreFfi>,
    data_dir: PathBuf,
    store: PackStore,
    /// One fetch at a time through this object.
    gate: Mutex<()>,
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[uniffi::export]
impl MapPacks {
    /// The packs of the device folder `data_dir` (the folder the app was opened with).
    #[uniffi::constructor]
    pub fn new(net: Arc<dyn NetTransportFfi>, keys: Arc<dyn SecureKeyStoreFfi>, data_dir: String) -> Result<Arc<Self>, FfiError> {
        guard(|| {
            if data_dir.is_empty() || data_dir.len() > MAX_PATH_BYTES || data_dir.contains('\0') {
                return Err(bad("the data folder path is empty, too long or has a NUL"));
            }
            let data_dir = PathBuf::from(data_dir);
            let store = PackStore::new(&data_dir);
            Ok(Arc::new(Self { net, keys, data_dir, store, gate: Mutex::new(()) }))
        })
    }

    /// Downloads the packs the phone does not hold yet (nothing when it is up to date). A server with no packs is an error.
    pub fn fetch(&self) -> Result<FfiPackReport, FfiError> {
        guard(|| {
            let _one = lock(&self.gate);
            let mut device = Device::open(self.data_dir.clone(), NetTransportBridge::new(self.net.clone()), SecureKeyStoreBridge::new(self.keys.clone()))
                .map_err(core_err)?;
            let r = packs::fetch(&mut device, &self.store).map_err(core_err)?;
            Ok(FfiPackReport { version: r.version, downloaded: count(r.downloaded), kept: count(r.kept), removed: count(r.removed), unchanged: r.unchanged })
        })
    }

    /// The version of the packs on the phone; `None` before the first fetch.
    pub fn version(&self) -> Option<String> {
        self.store.version()
    }

    /// The bytes of one road tile by its key, from the stored packs; `None` when the phone holds none by that key.
    pub fn tile(&self, key: String) -> Result<Option<Vec<u8>>, FfiError> {
        guard(|| self.store.tile_bytes(&key).map_err(core_err))
    }

    /// Places and roads whose name starts with `prefix` (English or Urdu), at most `limit`, as a JSON array of
    /// `{kind, name_en, name_ur, lat_e7, lon_e7}`. Empty before the first fetch.
    pub fn search(&self, prefix: String, limit: u32) -> Result<String, FfiError> {
        guard(|| {
            if prefix.chars().count() > MAX_QUERY_CHARS {
                return Err(bad(format!("a search is at most {MAX_QUERY_CHARS} characters")));
            }
            let hits = self.store.place_search(&prefix, usize::try_from(limit).unwrap_or(usize::MAX)).map_err(core_err)?;
            serde_json::to_string(&hits).map_err(core_err)
        })
    }

    /// The nearest named road and place to a point (degrees x 10^7) as JSON `{road, place}`, each a hit or null.
    pub fn reverse(&self, lat_e7: i32, lon_e7: i32) -> Result<String, FfiError> {
        guard(|| {
            let found = self.store.reverse(lat_e7, lon_e7).map_err(core_err)?;
            serde_json::to_string(&found).map_err(core_err)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::{NetTransportFfiError, SecureKeyStoreFfiError};

    struct NoNet;
    impl NetTransportFfi for NoNet {
        fn send(&self, _request: Vec<u8>) -> Result<Vec<u8>, NetTransportFfiError> {
            Err(NetTransportFfiError::Unavailable)
        }
    }

    struct NoKeys;
    impl SecureKeyStoreFfi for NoKeys {
        fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
            Err(SecureKeyStoreFfiError::Unavailable)
        }
        fn sign(&self, _message: Vec<u8>, _require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
            Err(SecureKeyStoreFfiError::Unavailable)
        }
    }

    /// The export returns the stored bytes of a tile by key, nothing for a tile the phone does not hold, and refuses a key that is
    /// not a tile key (so it can never name another file).
    #[test]
    fn tile_returns_the_stored_bytes_by_key() -> Result<(), FfiError> {
        let dir = std::env::temp_dir().join(format!("md-ffi-packs-{}", std::process::id()));
        let packs_dir = dir.join(packs::PACKS_DIR);
        std::fs::create_dir_all(&packs_dir).map_err(core_err)?;
        std::fs::write(packs_dir.join("2_5_7.mdrp"), b"tile bytes").map_err(core_err)?;
        let reader = MapPacks::new(Arc::new(NoNet), Arc::new(NoKeys), dir.to_string_lossy().into_owned())?;
        assert_eq!(reader.tile("2_5_7".to_owned())?, Some(b"tile bytes".to_vec()));
        assert_eq!(reader.tile("2_5_8".to_owned())?, None);
        assert!(reader.tile("../device".to_owned()).is_err());
        assert_eq!(reader.version(), None);
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }
}
