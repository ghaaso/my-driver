//! Owner unit: md-c-ports
//! Module `testkit` of md-records (feature `testkit`, additive): in-memory fakes of `Store`, `MediaStore` and `ServerSigner`, with contract functions.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use md_types::ids::{DeviceId, RecordId, Seq};

use crate::chain::{Hash, sha256};
use crate::merkle::TreeHead;
use crate::ports::*;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Debug, Default)]
pub struct FakeStore(Mutex<BTreeMap<RecordId, Vec<u8>>>);

impl Store for FakeStore {
    fn append(&self, id: RecordId, bytes: &[u8]) -> Result<Appended, StoreError> {
        let mut map = lock(&self.0);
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
        Ok(lock(&self.0).get(&id).cloned())
    }

    fn last_seq(&self, device: DeviceId) -> Result<Option<Seq>, StoreError> {
        Ok(lock(&self.0).keys().filter(|k| k.device() == device).map(|k| k.seq()).max())
    }
}

#[derive(Debug, Default)]
pub struct FakeMediaStore(Mutex<BTreeMap<Hash, Vec<u8>>>);

impl MediaStore for FakeMediaStore {
    fn put(&self, bytes: &[u8]) -> Result<Hash, MediaStoreError> {
        let id = sha256(bytes);
        lock(&self.0).insert(id, bytes.to_vec());
        Ok(id)
    }

    fn get(&self, id: &Hash) -> Result<Option<Vec<u8>>, MediaStoreError> {
        Ok(lock(&self.0).get(id).cloned())
    }
}

/// "Signs" with deterministic bytes (size then root); not cryptography.
#[derive(Debug, Default)]
pub struct FakeServerSigner;

impl ServerSigner for FakeServerSigner {
    fn sign_tree_head(&self, head: &TreeHead) -> Result<Vec<u8>, ServerSignerError> {
        let mut sig = head.size.to_be_bytes().to_vec();
        sig.extend_from_slice(&head.root);
        Ok(sig)
    }
}

pub fn contract_store<S: Store>(store: &S) {
    let dev = DeviceId::from_u128(1);
    let id1 = RecordId::new(dev, Seq::FIRST);
    let id2 = RecordId::new(dev, Seq::new(2));
    assert_eq!(store.last_seq(dev), Ok(None));
    assert_eq!(store.get(id1), Ok(None));
    assert_eq!(store.append(id1, b"a"), Ok(Appended::New));
    assert_eq!(store.append(id1, b"a"), Ok(Appended::Duplicate));
    assert_eq!(store.append(id1, b"b"), Err(StoreError::Conflict(id1)));
    assert_eq!(store.get(id1), Ok(Some(b"a".to_vec())));
    assert_eq!(store.append(id2, b"c"), Ok(Appended::New));
    assert_eq!(store.last_seq(dev), Ok(Some(Seq::new(2))));
    assert_eq!(store.last_seq(DeviceId::from_u128(2)), Ok(None));
}

pub fn contract_media_store<S: MediaStore>(store: &S) {
    let id = store.put(b"selfie").expect("put");
    assert_eq!(id, sha256(b"selfie"));
    assert_eq!(store.put(b"selfie"), Ok(id));
    assert_eq!(store.get(&id), Ok(Some(b"selfie".to_vec())));
    assert_eq!(store.get(&sha256(b"other")), Ok(None));
}

pub fn contract_server_signer<S: ServerSigner>(signer: &S) {
    let a = TreeHead { size: 1, root: [1; 32] };
    let b = TreeHead { size: 2, root: [1; 32] };
    assert_eq!(signer.sign_tree_head(&a), signer.sign_tree_head(&a));
    assert_ne!(signer.sign_tree_head(&a), signer.sign_tree_head(&b));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fakes_pass_their_contracts() {
        contract_store(&FakeStore::default());
        contract_media_store(&FakeMediaStore::default());
        contract_server_signer(&FakeServerSigner);
    }
}
