//! Owner unit: md-core-session
//! Module `store` of md-core: the household's record store as the core uses it. Wraps the `EventLog` over a `Store`
//! port with the device keys; this is where the real signature and chain checks live (md-sync is handed them as a closure).

use std::collections::BTreeMap;

use md_records::chain::GENESIS;
use md_records::envelope::Envelope;
use md_records::log::EventLog;
use md_records::ports::{Appended, Store};
use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use p256::ecdsa::VerifyingKey;

use crate::session::SessionError;

/// One record that went through `apply`.
#[derive(Clone, Debug)]
pub struct Committed {
    pub env: Envelope,
    pub bytes: Vec<u8>,
    pub outcome: Appended,
}

pub struct HouseholdStore<S: Store> {
    log: EventLog<S>,
    household: HouseholdId,
    keys: BTreeMap<DeviceId, VerifyingKey>,
}

impl<S: Store> HouseholdStore<S> {
    pub fn new(store: S, household: HouseholdId) -> Self {
        Self { log: EventLog::new(store, household), household, keys: BTreeMap::new() }
    }

    pub fn register_device(&mut self, device: DeviceId, key: VerifyingKey) {
        self.keys.insert(device, key);
    }

    pub fn store(&self) -> &S {
        self.log.store()
    }

    fn key_of(&self, device: DeviceId) -> Result<&VerifyingKey, SessionError> {
        self.keys.get(&device).ok_or(SessionError::UnknownDevice(device))
    }

    /// Everything that can be checked without writing: household, device signature, canonical form,
    /// the record id's existing bytes, and the chain link to the predecessor (found in `preds` or the store).
    pub fn check(&self, bytes: &[u8], preds: &BTreeMap<RecordId, Vec<u8>>) -> Result<Envelope, SessionError> {
        let env = Envelope::decode(bytes).map_err(SessionError::Envelope)?;
        if env.household != self.household {
            return Err(SessionError::WrongHousehold);
        }
        env.verify(self.key_of(env.id.device())?).map_err(SessionError::Envelope)?;
        if env.encode().map_err(SessionError::Cbor)? != bytes {
            return Err(SessionError::NonCanonical);
        }
        if let Some(old) = self.store().get(env.id).map_err(SessionError::Store)? {
            return if old == bytes { Ok(env) } else { Err(SessionError::Immutable(env.id)) };
        }
        let prev_seq = match env.id.seq().get() {
            0 => return Err(SessionError::BrokenLink(env.id)),
            1 => {
                return if env.prev_hash == GENESIS { Ok(env) } else { Err(SessionError::BrokenLink(env.id)) };
            }
            n => Seq::new(n - 1),
        };
        let prev_id = RecordId::new(env.id.device(), prev_seq);
        let prev_bytes = match preds.get(&prev_id) {
            Some(b) => b.clone(),
            None => self
                .store()
                .get(prev_id)
                .map_err(SessionError::Store)?
                .ok_or(SessionError::MissingPredecessor(env.id))?,
        };
        let prev = Envelope::decode(&prev_bytes).map_err(SessionError::Envelope)?;
        if prev.hash().map_err(SessionError::Cbor)? != env.prev_hash {
            return Err(SessionError::BrokenLink(env.id));
        }
        Ok(env)
    }

    /// Validates (through the log, which checks again) and stores one record; a repeat is `Duplicate`.
    pub fn apply(&self, bytes: &[u8]) -> Result<Committed, SessionError> {
        let env = Envelope::decode(bytes).map_err(SessionError::Envelope)?;
        let outcome = self.log.append(bytes, self.key_of(env.id.device())?).map_err(SessionError::Log)?;
        Ok(Committed { env, bytes: bytes.to_vec(), outcome })
    }
}
