//! Owner unit: md-x-core-consent. The md-ffi consent exports, called as the app would: each write queues an upload, duty start
//! is checked, a withdrawal gives two records, the exports are for the right person only and the age check refuses under 18.

use std::sync::Arc;

use md_core::ports::{SecureKeyStore, SecureKeyStoreError};
use md_ffi::bindings::*;
use md_ffi::bridge::{ClockFfi, SecureKeyStoreFfi};
use md_ffi::errors::{ClockFfiError, FfiError, SecureKeyStoreFfiError};
use md_ffi::x_consent::*;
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

/// The consent exports of md-ffi write the records, gate duty start, give a withdrawal two records, and export for the right person only.
#[test]
fn core_consent_ffi() {
    let (s, k) = session();
    let driver = || actor(FfiDeviceRole::Driver);
    assert!(matches!(duty_start_check(s.clone(), driver(), AT), Err(FfiError::Core(_))), "no consent, no contract, no terms");
    assert!(consent_decide(s.clone(), k.clone(), driver(), times(1), 6, true, AT).unwrap());
    assert!(contract_sign(s.clone(), k.clone(), driver(), times(2), AT).unwrap());
    assert!(matches!(duty_start_check(s.clone(), driver(), AT + 5), Err(FfiError::Core(_))), "terms still missing");
    assert!(terms_accept(s.clone(), k.clone(), driver(), times(3), AT).unwrap());
    duty_start_check(s.clone(), driver(), AT + 5).expect("duty may start");
    assert_eq!(s.take_uploads().len(), 3, "each write queued an upload");

    assert!(matches!(consent_decide(s.clone(), k.clone(), driver(), times(4), 7, true, AT), Err(FfiError::InvalidInput(_))), "purpose codes are 0..=6");
    assert!(matches!(consent_decide(s.clone(), k.clone(), actor(FfiDeviceRole::Owner), times(4), 6, true, AT), Err(FfiError::Core(_))), "an owner device writes no consent");

    assert!(monitoring_withdraw(s.clone(), k.clone(), driver(), times(5), AT + 10, true).unwrap());
    let ups = s.take_uploads();
    assert_eq!(ups.len(), 2, "the entry and the flag record");
    assert!(matches!(duty_start_check(s.clone(), driver(), AT + 20), Err(FfiError::Core(_))), "withdrawn");

    let bytes: Vec<Vec<u8>> = ups.into_iter().map(|u| u.bytes).collect();
    assert_eq!(driver_export(id(0xD1), bytes.clone()).unwrap().summary, "2 records");
    assert!(matches!(driver_export(id(0xD2), bytes.clone()), Err(FfiError::Core(_))), "another device's records are not a driver export");
    assert_eq!(household_export(id(0x40), bytes.clone()).unwrap().summary, "2 records");
    assert_eq!(household_export(id(0x41), bytes).unwrap().summary, "0 records", "another household's records are left out");

    assert!(breach_record(s.clone(), k.clone(), driver(), times(6), AT, None).is_err(), "a driver device writes no breach record");
    assert!(breach_record(s.clone(), k, actor(FfiDeviceRole::Owner), times(7), AT, None).unwrap());
    assert_eq!(s.take_uploads().len(), 1);

    join_age_check(2005, 11, 14, AT).expect("18 today");
    assert!(join_age_check(2006, 11, 15, AT).is_err(), "under 18");
    assert!(matches!(join_age_check(2001, 2, 29, AT), Err(FfiError::InvalidInput(_))));
}
