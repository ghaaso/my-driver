//! Owner unit: md-consent
//! Granular, append-only, hash-chained consent log with an ordering guard (PRV-005, PRV-029).

use crate::notices::{Hash, Purpose};
use md_types::time::Timestamp;
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Given,
    Withdrawn,
}

/// Consent state of one purpose. Absent means withdrawn: consent is never assumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsentState {
    Granted,
    NotGranted,
}

/// One entry. Fields are private and there is no mutator: an entry cannot be edited.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsentEntry {
    purpose: Purpose,
    decision: Decision,
    at: Timestamp,
    /// The device's per-purpose event number; strictly rising, the ordering guard compares it.
    event_no: u64,
    prev: Hash,
    hash: Hash,
}

impl ConsentEntry {
    pub fn purpose(&self) -> Purpose {
        self.purpose
    }
    pub fn decision(&self) -> Decision {
        self.decision
    }
    pub fn at(&self) -> Timestamp {
        self.at
    }
    pub fn event_no(&self) -> u64 {
        self.event_no
    }
    pub fn hash(&self) -> Hash {
        self.hash
    }

    fn compute(purpose: Purpose, decision: Decision, at: Timestamp, event_no: u64, prev: &Hash) -> Hash {
        let mut h = Sha256::new();
        h.update(prev);
        h.update([purpose.tag(), decision as u8]);
        h.update(at.unix_millis().to_be_bytes());
        h.update(event_no.to_be_bytes());
        h.finalize().into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConsentError {
    /// Out-of-order or replayed event: the log and the state are unchanged.
    #[error("stale consent event {event_no}: the log already holds {latest} for this purpose")]
    Stale { event_no: u64, latest: u64 },
    #[error("consent log chain broken at entry {0}")]
    ChainBroken(usize),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConsentLog {
    entries: Vec<ConsentEntry>,
}

impl ConsentLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn entries(&self) -> &[ConsentEntry] {
        &self.entries
    }

    pub fn head(&self) -> Hash {
        self.entries.last().map_or([0; 32], |e| e.hash)
    }

    /// Append an event. An event number not above the latest for that purpose is refused, so an old "given" never re-grants.
    pub fn append(&mut self, purpose: Purpose, decision: Decision, at: Timestamp, event_no: u64) -> Result<&ConsentEntry, ConsentError> {
        if let Some(latest) = self.latest(purpose)
            && event_no <= latest.event_no
        {
            return Err(ConsentError::Stale { event_no, latest: latest.event_no });
        }
        let prev = self.head();
        let hash = ConsentEntry::compute(purpose, decision, at, event_no, &prev);
        self.entries.push(ConsentEntry { purpose, decision, at, event_no, prev, hash });
        Ok(&self.entries[self.entries.len() - 1])
    }

    fn latest(&self, purpose: Purpose) -> Option<&ConsentEntry> {
        self.entries.iter().rev().find(|e| e.purpose == purpose)
    }

    /// Granted only when the latest entry for the purpose is a "given".
    pub fn state(&self, purpose: Purpose) -> ConsentState {
        match self.latest(purpose) {
            Some(e) if e.decision == Decision::Given => ConsentState::Granted,
            _ => ConsentState::NotGranted,
        }
    }

    /// Recompute the whole chain.
    pub fn verify(&self) -> Result<(), ConsentError> {
        let mut prev = [0; 32];
        for (i, e) in self.entries.iter().enumerate() {
            if e.prev != prev || e.hash != ConsentEntry::compute(e.purpose, e.decision, e.at, e.event_no, &prev) {
                return Err(ConsentError::ChainBroken(i));
            }
            prev = e.hash;
        }
        Ok(())
    }

    /// A copy for the other phone; both hold the same chain and the same head.
    pub fn replicate(&self) -> ConsentLog {
        self.clone()
    }

    /// Test seam for tamper checks: not public API.
    #[cfg(test)]
    pub(crate) fn entries_mut(&mut self) -> &mut Vec<ConsentEntry> {
        &mut self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editing_an_entry_breaks_the_chain() {
        let mut log = ConsentLog::new();
        log.append(Purpose::Location, Decision::Withdrawn, Timestamp::from_unix_millis(1), 1).unwrap();
        log.append(Purpose::Camera, Decision::Given, Timestamp::from_unix_millis(2), 1).unwrap();
        log.entries_mut()[0].decision = Decision::Given;
        assert_eq!(log.verify(), Err(ConsentError::ChainBroken(0)));
    }
}
