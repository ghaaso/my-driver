//! Owner unit: md-x-core-workflow. core_workflow_inv_005 (its siblings 001..004 are in crates/md-server/tests/it/x_core_workflow.rs).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_core::store::HouseholdStore;
use md_core::x_records::{Actor, DeviceRole};
use md_core::x_workflow::{self as xw, WorkflowBook, WorkflowConfig};
use md_ffi::bindings::*;
use md_ffi::bridge::{ClockFfi, SecureKeyStoreFfi};
use md_ffi::x_workflow::{FfiTemplateStep, Workflow};
use md_ffi::errors::{ClockFfiError, SecureKeyStoreFfiError};
use md_records::envelope::{AuthorId, KeyId, TimeFields};
use md_records::ports::{Appended, Store, StoreError};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};

const HOUSE: u128 = 0x40;
const DRIVER: u128 = 0xD1;
const OWNER: u128 = 0xD0;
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

/// The md-ffi export for an instance answer, called as the app would, appends the same record as the md-core function.
#[test]
fn core_workflow_inv_005() {
    let key = |n: u8| Keys(SigningKey::from_slice(&[n; 32]).unwrap());
    let id = |n: u128| n.to_be_bytes().to_vec();
    let (owner_key, driver_key) = (key(2), key(1));
    let actor = |role, device, author| Actor { role, device: DeviceId::from_u128(device), household: HouseholdId::from_u128(HOUSE), author: AuthorId(author), key: KeyId(1), rule_version: 1 };
    let times = |n: u64| TimeFields { elapsed_realtime_ms: 5_000 + n, boot_id: 0xB007, wall: Timestamp::from_unix_millis(AT), gnss: None, last_anchor: None };
    let cfg = || WorkflowConfig { zone: "Asia/Karachi".to_owned(), at: xw::Time::new(8, 0, 0, 0).unwrap(), horizon_days: 3 };
    let steps = vec![(0u8, "Lights work".to_owned()), (4u8, "Time of start".to_owned())];
    let at = Timestamp::from_unix_millis(AT);

    // The owner's template record, from md-core.
    let mut ohs = HouseholdStore::new(MapStore::default(), HouseholdId::from_u128(HOUSE));
    ohs.register_device(DeviceId::from_u128(OWNER), *owner_key.0.verifying_key());
    let template = xw::build_template_from_parts(&actor(DeviceRole::Owner, OWNER, 0xB0), &ohs, &owner_key, times(1), &WorkflowBook::new(cfg()), md_types::ids::EventId::from_u128(0x71), "Morning check", &steps, at).unwrap();

    // The md-core function on a driver phone that merged the template.
    let mut hs = HouseholdStore::new(MapStore::default(), HouseholdId::from_u128(HOUSE));
    for (d, k) in [(OWNER, &owner_key), (DRIVER, &driver_key)] {
        hs.register_device(DeviceId::from_u128(d), *k.0.verifying_key());
    }
    let mut book = WorkflowBook::new(cfg());
    book.set_role(DeviceId::from_u128(OWNER), DeviceRole::Owner);
    book.set_role(DeviceId::from_u128(DRIVER), DeviceRole::Driver);
    book.merge(&hs, &template).unwrap();
    let made = book.materialise_with_leave(at, &[]).unwrap();
    let first = made[0];
    xw::instance_answer(&actor(DeviceRole::Driver, DRIVER, 0xA0), &hs, &driver_key, times(2), &mut book, first, 0, &xw::answer_from_parts(0, 1).unwrap(), at).unwrap();
    let want = hs.store().get(RecordId::new(DeviceId::from_u128(DRIVER), Seq::new(1))).unwrap().unwrap();

    // The exports, as the app calls them.
    let store = md_ffi::bindings::Store::new();
    let core = Core::new(Arc::new(Clock), store.clone(), id(HOUSE)).unwrap();
    core.register_device(id(OWNER), SecureKeyStore::public_key(&owner_key).unwrap()).unwrap();
    core.register_device(id(DRIVER), SecureKeyStore::public_key(&driver_key).unwrap()).unwrap();
    let session = core.session();
    let wf = Workflow::new("Asia/Karachi".to_owned(), 8, 0, 3).unwrap();
    wf.set_role(id(OWNER), FfiDeviceRole::Owner).unwrap();
    wf.set_role(id(DRIVER), FfiDeviceRole::Driver).unwrap();
    assert!(wf.merge(session.clone(), template).unwrap());
    let ids = wf.materialise(AT, vec![]).unwrap();
    assert_eq!(ids.len(), made.len());
    assert_eq!(ids[0], first.as_u128().to_be_bytes().to_vec(), "the same instance ids");
    let ffi_actor = FfiActor { role: FfiDeviceRole::Driver, device: id(DRIVER), household: id(HOUSE), author: id(0xA0), key_id: 1, rule_version: 1 };
    let ffi_times = FfiTimes { elapsed_realtime_ms: 5_002, boot_id: id(0xB007), wall_unix_ms: AT };
    let new = wf.write_instance_answer(session.clone(), Arc::new(driver_key), ffi_actor, ffi_times, ids[0].clone(), 0, 0, 1, AT).unwrap();
    assert!(new);
    let up = session.take_uploads();
    assert_eq!(up.len(), 1, "an upload is queued");
    assert_eq!(up[0].bytes, want, "the same record as the md-core function (ECDSA is deterministic)");
    // The role rule holds at the export: the owner role may not answer.
    let owner_actor = FfiActor { role: FfiDeviceRole::Owner, device: id(OWNER), household: id(HOUSE), author: id(0xB0), key_id: 1, rule_version: 1 };
    let t2 = FfiTimes { elapsed_realtime_ms: 5_003, boot_id: id(0xB007), wall_unix_ms: AT };
    assert!(wf.write_instance_answer(session, Arc::new(owner_key), owner_actor, t2, ids[0].clone(), 1, 4, AT, AT).is_err());
    let _ = FfiTemplateStep { kind: 0, label: String::new() };
}
