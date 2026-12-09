//! Owner unit: md-x-core-records. core_records_inv_005 (its md-core siblings 001..004 are in crates/md-core/tests/it/x_core_records.rs).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_core::store::HouseholdStore;
use md_core::x_records::{self as xr, Actor, DeviceRole};
use md_ffi::bindings::*;
use md_ffi::bridge::{ClockFfi, FfiPosition, SecureKeyStoreFfi};
use md_ffi::errors::{ClockFfiError, SecureKeyStoreFfiError};
use md_records::envelope::{AuthorId, KeyId, TimeFields};
use md_records::ports::{Appended, Store, StoreError};
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};

const HOUSE: u128 = 0x40;
const DRIVER: u128 = 0xD1;
const AT: i64 = 1_700_000_000_001;

#[derive(Default)]
struct MapStore(Mutex<BTreeMap<RecordId, Vec<u8>>>);

impl Store for MapStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        self.0.lock().unwrap().insert(id, bytes.to_vec());
        Ok(Appended::New)
    }
    fn get(&self, id: RecordId) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self.0.lock().unwrap().get(&id).cloned())
    }
    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(self.0.lock().unwrap().keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

/// A real P-256 device key, behind both the md-core and the foreign key-store trait.
struct Keys(SigningKey);

impl SecureKeyStore for Keys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(self.0.verifying_key().to_sec1_point(false).as_bytes().to_vec())
    }
    fn sign(&self, message: &[u8], _auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        let sig: Signature = self.0.sign(message);
        Ok(sig.to_bytes().to_vec())
    }
}

impl SecureKeyStoreFfi for Keys {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
        Ok(SecureKeyStore::public_key(self).unwrap())
    }
    fn sign(&self, message: Vec<u8>, auth: bool) -> Result<Vec<u8>, SecureKeyStoreFfiError> {
        Ok(SecureKeyStore::sign(self, &message, auth).unwrap())
    }
}

struct Clock;

impl ClockFfi for Clock {
    fn now_unix_ms(&self) -> Result<i64, ClockFfiError> {
        Ok(AT)
    }
}

/// The md-ffi export for duty started, called as the app would, appends the same record as the md-core function.
#[test]
fn core_records_inv_005() {
    let key = || Keys(SigningKey::from_slice(&[1u8; 32]).unwrap());
    let id = |n: u128| n.to_be_bytes().to_vec();

    // The md-core function, with the same actor, times and duty.
    let mut hs = HouseholdStore::new(MapStore::default(), HouseholdId::from_u128(HOUSE));
    hs.register_device(DeviceId::from_u128(DRIVER), *key().0.verifying_key());
    let actor = Actor {
        role: DeviceRole::Driver,
        device: DeviceId::from_u128(DRIVER),
        household: HouseholdId::from_u128(HOUSE),
        author: AuthorId(0xA0),
        key: KeyId(1),
        rule_version: 1,
    };
    let times = TimeFields { elapsed_realtime_ms: 5_001, boot_id: 0xB007, wall: Timestamp::from_unix_millis(AT), gnss: None, last_anchor: None };
    let pos = LatLon::new(Latitude::from_e7(311_000_000).unwrap(), Longitude::from_e7(743_000_000).unwrap());
    let kind = xr::duty_started_kind(
        Timestamp::from_unix_millis(AT),
        pos,
        Some(Metres::new(12)),
        false,
        Some("aa:bb:0c:0d:0e:0f"),
        Some((Metres::new(400), Metres::new(100))),
    )
    .unwrap();
    xr::duty_started(&actor, &hs, &key(), times, &kind).unwrap();
    let want = hs.store().get(RecordId::new(DeviceId::from_u128(DRIVER), Seq::new(1))).unwrap().unwrap();

    // The export, as the app calls it.
    let store = md_ffi::bindings::Store::new();
    let core = Core::new(Arc::new(Clock), store.clone(), id(HOUSE)).unwrap();
    core.register_device(id(DRIVER), SecureKeyStore::public_key(&key()).unwrap()).unwrap();
    let session = core.session();
    let new = session
        .write_duty_started(
            Arc::new(key()),
            FfiActor { role: FfiDeviceRole::Driver, device: id(DRIVER), household: id(HOUSE), author: id(0xA0), key_id: 1, rule_version: 1 },
            FfiTimes { elapsed_realtime_ms: 5_001, boot_id: id(0xB007), wall_unix_ms: AT },
            FfiDutyStarted {
                at_unix_ms: AT,
                position: FfiPosition { lat_e7: 311_000_000, lon_e7: 743_000_000 },
                accuracy_m: Some(12),
                is_mock: false,
                bssid: Some("aa:bb:0c:0d:0e:0f".to_owned()),
                warning: Some(FfiArrivalWarning { distance_m: 400, radius_m: 100 }),
            },
        )
        .unwrap();
    assert!(new);
    assert_eq!(store.record_count(), 1);
    let up = session.take_uploads();
    assert_eq!(up.len(), 1, "an upload is queued");
    assert_eq!(up[0].bytes, want, "the same record as the md-core function (ECDSA is deterministic)");
}
