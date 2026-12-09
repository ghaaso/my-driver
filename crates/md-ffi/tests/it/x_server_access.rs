//! Owner unit: md-x-server-access. The md-ffi exports of the access rules, called as the app would: the join path refuses an
//! under-18 driver, an owner device approves a new phone (the approval, then the chain link, both queued for upload), a driver
//! device cannot, and the driver export covers a replaced phone.

use std::sync::Arc;

use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_ffi::bindings::*;
use md_ffi::bridge::{ClockFfi, SecureKeyStoreFfi};
use md_ffi::errors::{ClockFfiError, FfiError, SecureKeyStoreFfiError};
use md_ffi::x_server_access::*;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};

const AT: i64 = 1_700_000_000_000;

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

fn id(n: u128) -> Vec<u8> {
    n.to_be_bytes().to_vec()
}

fn actor(role: FfiDeviceRole) -> FfiActor {
    FfiActor { role, device: id(0xD1), household: id(0x40), author: id(0xA0), key_id: 1, rule_version: 1 }
}

fn times(n: u64) -> FfiTimes {
    FfiTimes { elapsed_realtime_ms: 5_000 + n, boot_id: id(0xB007), wall_unix_ms: AT + i64::try_from(n).unwrap() }
}

fn session() -> (Arc<Session>, Arc<Keys>) {
    let key = Arc::new(Keys(SigningKey::from_slice(&[1u8; 32]).unwrap()));
    let core = Core::new(Arc::new(Clock), Store::new(), id(0x40)).unwrap();
    core.register_device(id(0xD1), SecureKeyStore::public_key(&*key).unwrap()).unwrap();
    (core.session(), key)
}

/// The join path, the approval and the export, through the exports.
#[test]
fn server_access_ffi() {
    let new_key = SecureKeyStore::public_key(&Keys(SigningKey::from_slice(&[2u8; 32]).unwrap())).unwrap();
    assert!(matches!(join_driver(id(0xD9), new_key.clone(), "code".into(), 2005, 11, 15, AT), Err(FfiError::Core(_))), "17 years, 364 days");
    assert_eq!(join_driver(id(0xD9), new_key.clone(), "code".into(), 2005, 11, 14, AT).unwrap().date_of_birth, "2005-11-14");

    let (s, k) = session();
    let owner = || actor(FfiDeviceRole::Owner);
    assert!(matches!(new_device_approve(s.clone(), k.clone(), actor(FfiDeviceRole::Driver), times(1), id(0xD9), new_key.clone(), None, AT), Err(FfiError::Core(_))), "a driver device approves nobody");
    assert!(matches!(new_device_approve(s.clone(), k.clone(), owner(), times(1), id(0xD9), vec![1, 2, 3], None, AT), Err(FfiError::Core(_))), "not a P-256 key");
    assert!(matches!(new_device_approve(s.clone(), k.clone(), owner(), times(1), id(0xD9), new_key.clone(), Some(id(0xD9)), AT), Err(FfiError::Core(_))), "no self replacement");
    assert!(matches!(new_device_approve(s.clone(), k.clone(), owner(), times(1), vec![1; 3], new_key.clone(), None, AT), Err(FfiError::InvalidInput(_))), "ids are 16 bytes");
    assert_eq!(s.take_uploads().len(), 0, "every refusal wrote nothing");
    assert!(new_device_approve(s.clone(), k.clone(), owner(), times(2), id(0xD9), new_key.clone(), None, AT).unwrap());
    assert_eq!(s.take_uploads().len(), 1, "no replaced phone: the approval alone");
    assert!(new_device_approve(s.clone(), k, owner(), times(3), id(0xDA), new_key, Some(id(0xD8)), AT).unwrap());
    let ups = s.take_uploads();
    assert_eq!(ups.len(), 2, "the approval, then the chain link");

    let bytes: Vec<Vec<u8>> = ups.into_iter().map(|u| u.bytes).collect();
    assert_eq!(driver_export_all(id(0xDA), vec![id(0xD1)], bytes.clone()).unwrap().summary, "0 records", "the owner's records are not the driver's");
    assert!(matches!(driver_export_all(vec![1; 3], vec![], bytes.clone()), Err(FfiError::InvalidInput(_))));
    assert!(matches!(driver_export_all(id(0xDA), vec![id(1); 65], bytes), Err(FfiError::InvalidInput(_))));
}
