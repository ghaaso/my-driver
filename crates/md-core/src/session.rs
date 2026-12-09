//! Owner unit: md-core-session
//! Module `session` of md-core: `Core` owns the clock, the household store and the read models; a `Session`
//! is one synchronous run of calls on it that collects `Effect` values for the shell. No async runtime (ARCH §8 item 18).
//! Failures are `SessionError` values, never panics; no `From` impl from a foreign error type (ARCH §8 item 7).

use std::collections::BTreeMap;

use md_records::cbor::CborError;
use md_records::envelope::{Envelope, EnvelopeError};
use md_records::log::LogError;
use md_records::ports::{Appended, Store, StoreError};
use md_records::project::{Projection, replay};
use md_records::projections::{CorrectionIndex, ProjectionError};
use md_sync::cursor::{Cursor, Page, PullError};
use md_types::ids::{DeviceId, RecordId};

use crate::effects::Effect;
use crate::ports::{Clock, ClockError};
use crate::store::{Committed, HouseholdStore};
use crate::transaction::Transaction;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SessionError {
    #[error("the clock failed: {0}")]
    Clock(ClockError),
    #[error("the record log refused: {0}")]
    Log(LogError),
    #[error("the store failed: {0}")]
    Store(StoreError),
    #[error("the record is invalid: {0}")]
    Envelope(EnvelopeError),
    #[error("the record could not be encoded: {0}")]
    Cbor(CborError),
    #[error("a read model refused the record: {0}")]
    Projection(ProjectionError),
    #[error("the page was refused: {0}")]
    Pull(PullError),
    #[error("no key is registered for device {0:?}")]
    UnknownDevice(DeviceId),
    #[error("the record belongs to another household")]
    WrongHousehold,
    #[error("the record is not in its canonical encoding")]
    NonCanonical,
    #[error("record {0:?} already exists with different bytes")]
    Immutable(RecordId),
    #[error("the predecessor of record {0:?} is not known")]
    MissingPredecessor(RecordId),
    #[error("record {0:?} does not hold the hash of its predecessor")]
    BrokenLink(RecordId),
    #[error("step {index} was refused, nothing was written: {reason}")]
    Rejected { index: usize, reason: Box<SessionError> },
}

pub struct Core<C: Clock, S: Store> {
    clock: C,
    store: HouseholdStore<S>,
    corrections: CorrectionIndex,
}

impl<C: Clock, S: Store> Core<C, S> {
    pub fn new(clock: C, store: HouseholdStore<S>) -> Self {
        Self { clock, store, corrections: CorrectionIndex::default() }
    }

    pub fn store(&self) -> &HouseholdStore<S> {
        &self.store
    }

    pub fn store_mut(&mut self) -> &mut HouseholdStore<S> {
        &mut self.store
    }

    pub fn corrections(&self) -> &CorrectionIndex {
        &self.corrections
    }

    pub fn session(&mut self) -> Session<'_, C, S> {
        Session { core: self, effects: Vec::new() }
    }
}

pub struct Session<'a, C: Clock, S: Store> {
    core: &'a mut Core<C, S>,
    effects: Vec<Effect>,
}

impl<C: Clock, S: Store> Session<'_, C, S> {
    fn commit(&mut self, tx: Transaction) -> Result<Vec<Committed>, SessionError> {
        let done = tx.commit(&self.core.store)?;
        for c in &done {
            self.core.corrections.apply(&c.env).map_err(SessionError::Projection)?;
        }
        Ok(done)
    }

    /// Applies one of this device's records. A new record queues an `Upload`; a repeat of the same
    /// `(device_id, seq)` changes nothing and queues nothing.
    pub fn apply(&mut self, bytes: &[u8]) -> Result<Appended, SessionError> {
        let queued_at = self.core.clock.now().map_err(SessionError::Clock)?;
        let mut tx = Transaction::new();
        tx.push(bytes.to_vec());
        let done = self.commit(tx)?;
        let Some(c) = done.into_iter().next() else { return Ok(Appended::Duplicate) };
        if c.outcome == Appended::New {
            self.effects.push(Effect::Upload { id: c.env.id, bytes: c.bytes, queued_at });
        }
        Ok(c.outcome)
    }

    /// Takes a pulled page (untrusted): md-sync checks its shape and calls the real signature and chain
    /// check on each item; the items are then applied as one transaction. Returns the advanced cursor.
    pub fn pull(&mut self, cursor: Cursor, page: Page) -> Result<Cursor, SessionError> {
        let in_page: BTreeMap<RecordId, Vec<u8>> = page.items.iter().map(|i| (i.id, i.bytes.clone())).collect();
        let store = &self.core.store;
        let (next, items) = cursor
            .accept(page, |item| {
                let env = store.check(&item.bytes, &in_page).map_err(|e| e.to_string())?;
                if env.id == item.id { Ok(()) } else { Err("item id differs from the record's own id".to_owned()) }
            })
            .map_err(SessionError::Pull)?;
        let mut tx = Transaction::new();
        for item in items {
            tx.push(item.bytes);
        }
        self.commit(tx)?;
        Ok(next)
    }

    /// Rebuilds the read models from records already in the log: no writes, no effects, no port calls.
    pub fn replay(&mut self, records: &[Vec<u8>]) -> Result<usize, SessionError> {
        let envs = records
            .iter()
            .map(|b| Envelope::decode(b).map_err(SessionError::Envelope))
            .collect::<Result<Vec<_>, _>>()?;
        replay(&mut self.core.corrections, &envs).map_err(SessionError::Projection)
    }

    /// The effects the shell must now carry out.
    pub fn finish(self) -> Vec<Effect> {
        self.effects
    }
}
