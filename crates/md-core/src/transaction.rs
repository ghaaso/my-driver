//! Owner unit: md-core-session
//! Module `transaction` of md-core: a batch of records applied all or none. Every step is checked
//! before the first is written, so a refused step leaves the `Store` untouched.
//! shortcut: the `Store` port has no rollback, so a store fault in the middle of the writes can leave a prefix;
//! appends are idempotent, so the retry completes it; upgrade when the port gains transactions.

use std::collections::BTreeMap;

use md_records::ports::{Appended, Store};
use md_types::ids::RecordId;

use crate::session::SessionError;
use crate::store::{Committed, HouseholdStore};

#[derive(Debug, Default)]
pub struct Transaction {
    steps: Vec<Vec<u8>>,
}

impl Transaction {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one encoded record, in the order it must be applied.
    pub fn push(&mut self, bytes: Vec<u8>) {
        self.steps.push(bytes);
    }

    pub fn len(&self) -> usize {
        self.steps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    pub fn commit<S: Store>(self, store: &HouseholdStore<S>) -> Result<Vec<Committed>, SessionError> {
        let mut staged: BTreeMap<RecordId, Vec<u8>> = BTreeMap::new();
        for (index, bytes) in self.steps.iter().enumerate() {
            let rejected = |reason| SessionError::Rejected { index, reason: Box::new(reason) };
            let env = store.check(bytes, &staged).map_err(rejected)?;
            match staged.get(&env.id) {
                Some(old) if old != bytes => return Err(rejected(SessionError::Immutable(env.id))),
                _ => {
                    staged.insert(env.id, bytes.clone());
                }
            }
        }
        let mut done = Vec::with_capacity(self.steps.len());
        for bytes in &self.steps {
            let committed = store.apply(bytes)?;
            if done.iter().any(|c: &Committed| c.env.id == committed.env.id) {
                continue; // the same record twice in one batch: already counted
            }
            done.push(committed);
        }
        debug_assert!(done.iter().all(|c| matches!(c.outcome, Appended::New | Appended::Duplicate)));
        Ok(done)
    }
}
