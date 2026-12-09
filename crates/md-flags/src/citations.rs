//! Owner unit: md-flags-evidence
//! Citations kept (WF-32): evidence cited by a flag cannot be deleted by either party.
//! The one exception is a face-check photo, deletable 30 days after every flag citing it has closed (UR-4);
//! selfies are kept (OA-10), so they take the normal path.

use std::collections::BTreeMap;

use md_types::ids::{EventId, RecordId};
use md_types::time::{Minutes, Timestamp};

use crate::evidence_gap::Party;

const FACE_PHOTO_RETENTION_DAYS: u32 = 30;

/// Why a delete was refused or a citation could not be changed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CitationError {
    #[error("the evidence is cited by a flag and cannot be deleted")]
    Cited,
    #[error("the flag is unknown")]
    UnknownFlag,
    #[error("time arithmetic overflowed")]
    Overflow,
}

/// What kind of media a delete targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceKind {
    FaceCheckPhoto,
    Other,
}

#[derive(Debug)]
struct Cited {
    cites: Vec<RecordId>,
    closed_at: Option<Timestamp>,
}

/// Which flags cite which records.
#[derive(Debug, Default)]
pub struct Citations {
    flags: BTreeMap<EventId, Cited>,
}

impl Citations {
    pub fn new() -> Self {
        Self::default()
    }

    /// A flag cites its evidence from the moment it is raised.
    pub fn cite(&mut self, flag: EventId, records: &[RecordId]) {
        self.flags.entry(flag).or_insert(Cited { cites: Vec::new(), closed_at: None }).cites.extend_from_slice(records);
    }

    /// The flag closes; its citations stay, only the face-photo clock starts.
    pub fn close(&mut self, flag: EventId, at: Timestamp) -> Result<(), CitationError> {
        let f = self.flags.get_mut(&flag).ok_or(CitationError::UnknownFlag)?;
        f.closed_at.get_or_insert(at);
        Ok(())
    }

    /// Whether `party` may delete `record` at `now`. The rule is the same for both parties.
    pub fn check_delete(
        &self,
        _party: Party,
        record: RecordId,
        kind: EvidenceKind,
        now: Timestamp,
    ) -> Result<(), CitationError> {
        for f in self.flags.values().filter(|f| f.cites.contains(&record)) {
            let released = match (kind, f.closed_at) {
                (EvidenceKind::FaceCheckPhoto, Some(closed)) => {
                    let due = closed
                        .checked_add(Minutes::new(FACE_PHOTO_RETENTION_DAYS * 24 * 60))
                        .map_err(|_| CitationError::Overflow)?;
                    now >= due
                }
                _ => false,
            };
            if !released {
                return Err(CitationError::Cited);
            }
        }
        Ok(())
    }
}
