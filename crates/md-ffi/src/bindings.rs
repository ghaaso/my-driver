//! Owner unit: md-ffi
//! Module `bindings` of md-ffi: the exported objects `Core`, `Session` and `Store`, and the driver and employer use
//! cases. Every input is untrusted: ids are exactly 16 bytes, byte strings are capped, and md-core only sees checked values.
//! The 128-bit ids cross as 16 big-endian bytes: uniffi 0.33 has no `u128` type (the documented fallback, `ffi_inv_001`).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use md_core::driver::{self, Platform};
use md_core::employer::{self, PhoneNumber};
use md_core::effects::Effect;
use md_core::session as core_session;
use md_core::store::HouseholdStore;
use md_records::ports::{Appended, Store as RecordStore, StoreError};
use md_types::geometry::{LatLon, Latitude, Longitude};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use p256::ecdsa::VerifyingKey;

use crate::bridge::{ClockBridge, ClockFfi, TelephonyBridge, TelephonyFfi};
use crate::errors::{FfiError, guard};

/// One record is at most this many bytes when it comes from the shell.
pub const MAX_RECORD_BYTES: usize = 1024 * 1024;
/// A replay call carries at most this many records.
pub const MAX_REPLAY_RECORDS: usize = 100_000;
/// A SEC1-encoded P-256 public key is 33 or 65 bytes.
const MAX_KEY_BYTES: usize = 65;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn bad(msg: impl std::fmt::Display) -> FfiError {
    FfiError::InvalidInput(msg.to_string())
}

fn id128(bytes: &[u8]) -> Result<u128, FfiError> {
    let b: [u8; 16] = bytes.try_into().map_err(|_| bad(format!("an id is 16 bytes, got {}", bytes.len())))?;
    Ok(u128::from_be_bytes(b))
}

fn core_err(e: impl std::fmt::Display) -> FfiError {
    FfiError::Core(crate::errors::cap(e.to_string()))
}

fn bounded_record(bytes: &[u8]) -> Result<(), FfiError> {
    if bytes.len() > MAX_RECORD_BYTES { Err(bad(format!("a record is at most {MAX_RECORD_BYTES} bytes"))) } else { Ok(()) }
}

/// The 128-bit round trip used to show the boundary form: 16 big-endian bytes in, the same 16 bytes out.
#[uniffi::export]
pub fn echo_id128(id: Vec<u8>) -> Result<Vec<u8>, FfiError> {
    guard(|| Ok(id128(&id)?.to_be_bytes().to_vec()))
}

#[derive(uniffi::Enum)]
pub enum FfiPlatform {
    Android,
    Iphone,
}

/// Driver: the map intent for a destination, or `None` where no maps app is installed.
#[uniffi::export]
pub fn driver_navigate_intent(lat_e7: i32, lon_e7: i32, platform: FfiPlatform, maps_app_installed: bool) -> Result<Option<String>, FfiError> {
    guard(|| {
        let dest = LatLon::new(Latitude::from_e7(lat_e7).map_err(bad)?, Longitude::from_e7(lon_e7).map_err(bad)?);
        let platform = match platform {
            FfiPlatform::Android => Platform::Android,
            FfiPlatform::Iphone => Platform::Iphone,
        };
        Ok(driver::navigate_intent(dest, platform, maps_app_installed))
    })
}

/// Employer: the WhatsApp link for a phone number (`None` where WhatsApp is not installed).
#[uniffi::export]
pub fn employer_whatsapp_link(number: String, installed: bool) -> Result<Option<String>, FfiError> {
    guard(|| Ok(employer::whatsapp_link(&PhoneNumber::new(&number).map_err(bad)?, installed)))
}

/// Employer: one-tap call through the shell's `Telephony`.
#[uniffi::export]
pub fn employer_call(phone: Arc<dyn TelephonyFfi>, number: String) -> Result<(), FfiError> {
    guard(|| {
        let n = PhoneNumber::new(&number).map_err(bad)?;
        employer::call(&TelephonyBridge::new(phone), &n).map_err(core_err)
    })
}

/// The record store the core appends to. In memory: the SQLite adapter (md-store-sqlite) replaces it in the shell build.
#[derive(Default, uniffi::Object)]
pub struct Store(Mutex<BTreeMap<RecordId, Vec<u8>>>);

#[uniffi::export]
impl Store {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::default()
    }

    pub fn record_count(&self) -> u64 {
        u64::try_from(lock(&self.0).len()).unwrap_or(u64::MAX)
    }
}

struct SharedStore(Arc<Store>);

impl RecordStore for SharedStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut map = lock(&(self.0).0);
        match map.get(&id) {
            Some(old) if old == bytes => Ok(Appended::Duplicate),
            Some(_) => Err(StoreError::Conflict(id)),
            None => {
                map.insert(id, bytes.to_vec());
                Ok(Appended::New)
            }
        }
    }

    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(lock(&(self.0).0).get(&id).cloned())
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(lock(&(self.0).0).keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

type InnerCore = core_session::Core<ClockBridge, SharedStore>;

#[derive(uniffi::Object)]
pub struct Core(Mutex<InnerCore>);

#[uniffi::export]
impl Core {
    /// `household` is the 16-byte household id.
    #[uniffi::constructor]
    pub fn new(clock: Arc<dyn ClockFfi>, store: Arc<Store>, household: Vec<u8>) -> Result<Arc<Self>, FfiError> {
        guard(|| {
            let hid = HouseholdId::from_u128(id128(&household)?);
            let hs = HouseholdStore::new(SharedStore(store), hid);
            Ok(Arc::new(Self(Mutex::new(core_session::Core::new(ClockBridge::new(clock), hs)))))
        })
    }

    /// Registers a device's SEC1-encoded P-256 public key; records from a device with no key are refused.
    pub fn register_device(&self, device: Vec<u8>, public_key: Vec<u8>) -> Result<(), FfiError> {
        guard(|| {
            let device = DeviceId::from_u128(id128(&device)?);
            if public_key.len() > MAX_KEY_BYTES {
                return Err(bad("a public key is at most 65 bytes"));
            }
            let key = VerifyingKey::from_sec1_bytes(&public_key).map_err(bad)?;
            lock(&self.0).store_mut().register_device(device, key);
            Ok(())
        })
    }

    pub fn session(self: Arc<Self>) -> Arc<Session> {
        Arc::new(Session { core: self, effects: Mutex::new(Vec::new()) })
    }
}

/// What the shell must carry out after a call.
#[derive(uniffi::Record)]
pub struct FfiUpload {
    pub device: Vec<u8>,
    pub seq: u64,
    pub bytes: Vec<u8>,
    pub queued_at_unix_ms: i64,
}

#[derive(uniffi::Object)]
pub struct Session {
    core: Arc<Core>,
    effects: Mutex<Vec<FfiUpload>>,
}

#[uniffi::export]
impl Session {
    /// Applies one of this device's records; `true` when it was new (an upload is then queued).
    pub fn apply(&self, record: Vec<u8>) -> Result<bool, FfiError> {
        guard(|| {
            bounded_record(&record)?;
            let mut core = lock(&self.core.0);
            let mut s = core.session();
            let outcome = s.apply(&record).map_err(core_err)?;
            let mut out = lock(&self.effects);
            for e in s.finish() {
                match e {
                    Effect::Upload { id, bytes, queued_at } => out.push(FfiUpload {
                        device: id.device().as_u128().to_be_bytes().to_vec(),
                        seq: id.seq().get(),
                        bytes,
                        queued_at_unix_ms: queued_at.unix_millis(),
                    }),
                    _ => return Err(FfiError::Core("the core produced an effect this binding does not know".to_owned())),
                }
            }
            Ok(outcome == Appended::New)
        })
    }

    /// Rebuilds the read models from records already in the log; returns how many were replayed.
    pub fn replay(&self, records: Vec<Vec<u8>>) -> Result<u64, FfiError> {
        guard(|| {
            if records.len() > MAX_REPLAY_RECORDS {
                return Err(bad(format!("a replay is at most {MAX_REPLAY_RECORDS} records")));
            }
            records.iter().try_for_each(|r| bounded_record(r))?;
            let n = lock(&self.core.0).session().replay(&records).map_err(core_err)?;
            Ok(u64::try_from(n).unwrap_or(u64::MAX))
        })
    }

    /// Takes the uploads queued so far.
    pub fn take_uploads(&self) -> Vec<FfiUpload> {
        std::mem::take(&mut *lock(&self.effects))
    }
}
