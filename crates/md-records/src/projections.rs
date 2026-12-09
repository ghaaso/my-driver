//! Owner unit: md-records-log
//! Read models rebuilt by replay. `CorrectionIndex` answers "which record corrects this one"
//! (WF-04, INT-29); apply is idempotent on the record id and a conflicting duplicate is an error (WF-02).

use std::collections::BTreeMap;

use md_types::ids::RecordId;

use crate::chain::Hash;
use crate::envelope::{Envelope, EnvelopeError};
use crate::kind::RecordKind;
use crate::log::Correction;
use crate::project::{Applied, Projection};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProjectionError {
    #[error("record {0:?} was applied before with different bytes")]
    Conflict(RecordId),
    #[error(transparent)]
    Envelope(#[from] EnvelopeError),
    #[error(transparent)]
    Cbor(#[from] crate::cbor::CborError),
}

#[derive(Debug, Default)]
pub struct CorrectionIndex {
    applied: BTreeMap<RecordId, Hash>,
    /// superseded id -> (lamport, id) of the latest correction.
    corrected_by: BTreeMap<RecordId, (u64, RecordId)>,
}

impl CorrectionIndex {
    /// The latest correction of `id`, if any; the corrected record itself stays in the log.
    pub fn correction_of(&self, id: RecordId) -> Option<RecordId> {
        self.corrected_by.get(&id).map(|&(_, by)| by)
    }

    pub fn len(&self) -> usize {
        self.applied.len()
    }

    pub fn is_empty(&self) -> bool {
        self.applied.is_empty()
    }

    pub fn contains(&self, id: RecordId) -> bool {
        self.applied.contains_key(&id)
    }
}

impl Projection for CorrectionIndex {
    type Error = ProjectionError;

    fn apply(&mut self, record: &Envelope) -> Result<Applied, ProjectionError> {
        let hash = record.hash()?;
        if let Some(old) = self.applied.get(&record.id) {
            return if *old == hash {
                Ok(Applied::Duplicate)
            } else {
                Err(ProjectionError::Conflict(record.id))
            };
        }
        if record.tag == Correction::TAG {
            let c = record.payload_as::<Correction>()?;
            let key = (record.lamport, record.id);
            let slot = self.corrected_by.entry(c.superseded()).or_insert(key);
            if key > *slot {
                *slot = key;
            }
        }
        self.applied.insert(record.id, hash);
        Ok(Applied::New)
    }
}
