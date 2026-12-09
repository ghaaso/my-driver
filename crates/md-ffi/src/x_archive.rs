//! Owner unit: md-x-int-archive-client
//! Module `x_archive` of md-ffi: the phone's move of records older than 90 days to the household archive and their read-back
//! (RWD-18, PRV-027), over md-client's `archive_move`. The shell lists the records it holds with their ages, calls `move_old` and
//! drops exactly the ids it gets back (the server confirmed those); it calls `read_archived` to fetch one record again.
//!
//! Inputs are untrusted: a path, an id or a list of the wrong shape is `FfiError`, never a panic. Each call opens the device
//! folder afresh, so it sees the tokens and counters the app last saved; the shell runs it between syncs, never at the same time as
//! one (two devices writing one folder at once would overwrite each other's state file).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use md_client::Device;
use md_client::archive_move::{self, Held};
use md_records::chain::Hash;

use crate::bindings::{bad, core_err, lock};
use crate::bridge::{NetTransportBridge, NetTransportFfi, SecureKeyStoreBridge, SecureKeyStoreFfi};
use crate::errors::{FfiError, cap, guard};

const MAX_PATH_BYTES: usize = 1024;
/// The most records one call may list.
const MAX_HELD: usize = 100_000;

/// One record the phone holds: when it was made (unix milliseconds) and its bytes.
#[derive(uniffi::Record)]
pub struct FfiHeldRecord {
    pub created_unix_ms: i64,
    pub bytes: Vec<u8>,
}

/// What one run did: `moved` are the ids (32 bytes, SHA-256 of the record) the server confirmed, which the shell now drops;
/// `stopped` says why the run ended early, empty when it did not.
#[derive(uniffi::Record)]
pub struct FfiArchiveReport {
    pub moved: Vec<Vec<u8>>,
    pub kept: u32,
    pub failed: u32,
    pub stopped: Option<String>,
}

/// The phone's archive client for one device folder.
#[derive(uniffi::Object)]
pub struct ArchiveClient {
    net: Arc<dyn NetTransportFfi>,
    keys: Arc<dyn SecureKeyStoreFfi>,
    data_dir: PathBuf,
    /// One call at a time through this object.
    gate: Mutex<()>,
}

impl ArchiveClient {
    fn open(&self) -> Result<Device<NetTransportBridge, SecureKeyStoreBridge>, FfiError> {
        Device::open(self.data_dir.clone(), NetTransportBridge::new(self.net.clone()), SecureKeyStoreBridge::new(self.keys.clone())).map_err(core_err)
    }
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[uniffi::export]
impl ArchiveClient {
    /// The client for the device folder `data_dir` (the folder the app was opened with).
    #[uniffi::constructor]
    pub fn new(net: Arc<dyn NetTransportFfi>, keys: Arc<dyn SecureKeyStoreFfi>, data_dir: String) -> Result<Arc<Self>, FfiError> {
        guard(|| {
            if data_dir.is_empty() || data_dir.len() > MAX_PATH_BYTES || data_dir.contains('\0') {
                return Err(bad("the data folder path is empty, too long or has a NUL"));
            }
            Ok(Arc::new(Self { net, keys, data_dir: PathBuf::from(data_dir), gate: Mutex::new(()) }))
        })
    }

    /// Offers every record older than 90 days to the household archive; see `FfiArchiveReport`. Not enrolled is an error.
    pub fn move_old(&self, held: Vec<FfiHeldRecord>, now_unix_ms: i64) -> Result<FfiArchiveReport, FfiError> {
        guard(|| {
            if held.len() > MAX_HELD {
                return Err(bad(format!("at most {MAX_HELD} records per call")));
            }
            let _one = lock(&self.gate);
            let mut device = self.open()?;
            let held: Vec<Held> = held.into_iter().map(|h| Held { created_ms: h.created_unix_ms, bytes: h.bytes }).collect();
            let report = archive_move::move_old(&mut device, &held, now_unix_ms);
            // A phone that is not enrolled has nothing to move: say so rather than report "failed" for every record.
            if let Some(md_client::ClientError::Refused(why)) = &report.stopped {
                return Err(core_err(why));
            }
            Ok(FfiArchiveReport {
                moved: report.moved.iter().map(|id| id.to_vec()).collect(),
                kept: count(report.kept),
                failed: count(report.failed),
                stopped: report.stopped.as_ref().map(|e| cap(e.to_string())),
            })
        })
    }

    /// One archived record by its id (32 bytes); `None` when the household's archive holds none by that id.
    pub fn read_archived(&self, id: Vec<u8>) -> Result<Option<Vec<u8>>, FfiError> {
        guard(|| {
            let id: Hash = id.as_slice().try_into().map_err(|_| bad(format!("an archive id is 32 bytes, got {}", id.len())))?;
            let _one = lock(&self.gate);
            let mut device = self.open()?;
            archive_move::read_back(&mut device, &id).map_err(core_err)
        })
    }
}
