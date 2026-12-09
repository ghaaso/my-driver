//! Owner unit: md-flags-evidence
//! The evidence package of a flag (INT-13) and the per-day evidence query (INT-31).
//! `verify` is the offline check any party can run: structure, then the inclusion proof of every flagged
//! record to the package's tree head and the consistency proof between that head and the employer-held head
//! (md-records' RFC 9162 functions). The attestation chain and tree-head signatures are not checked here.

use md_records::chain::Hash;
use md_records::envelope::Envelope;
use md_records::merkle::{leaf_hash, verify_consistency, verify_inclusion, TreeHead};
use md_types::ids::{EventId, RecordId};
use md_types::time::Timestamp;

use crate::engine::{grade, Flag, FlagKind, Grade, IntegrityLevel};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PackageError {
    #[error("a package without flagged records proves nothing")]
    NoEvidence,
    #[error("the grade does not match the grading table for this kind and level")]
    GradeMismatch,
    #[error("the stated reason does not match the grading")]
    ReasonMismatch,
    #[error("the time anchors do not bracket the flag")]
    AnchorsOutOfOrder,
    #[error("a flagged record has no inclusion proof, or its proof is empty")]
    MissingProof,
    #[error("a flagged record's envelope does not decode")]
    BadEnvelope,
    #[error("a flagged record's envelope carries a different record id than the flagged one")]
    RecordMismatch,
    #[error("an inclusion proof does not link its record to the tree head")]
    BadInclusion,
    #[error("the consistency proof does not link the package head and the employer-held head")]
    BadConsistency,
}

/// One flagged record's signed envelope bytes (its leaf is derived from them), its position and its audit path to the package's tree head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordProof {
    pub envelope: Vec<u8>,
    pub index: u64,
    pub path: Vec<Hash>,
}

/// The proofs of INTEGRITY.md 2.11: one `RecordProof` per flagged record (same order as `records`), the
/// head they prove against, the employer-held head and the consistency proof between the two heads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proofs {
    pub records: Vec<RecordProof>,
    pub head: TreeHead,
    pub employer_head: TreeHead,
    pub consistency: Vec<Hash>,
}

/// The relay time anchors on either side of the flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anchors {
    pub before: Timestamp,
    pub after: Timestamp,
}

/// Everything a reader needs to judge one flag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidencePackage {
    pub flag: EventId,
    pub kind: FlagKind,
    pub grade: Grade,
    pub level: IntegrityLevel,
    pub at: Timestamp,
    pub reason: String,
    pub records: Vec<RecordId>,
    pub anchors: Anchors,
    /// True when sent to the driver on a confirmed deduction.
    pub sent_to_driver: bool,
    pub proofs: Proofs,
}

fn reason(kind: FlagKind, level: IntegrityLevel) -> String {
    format!("{:?} grade for {:?} on integrity level {:?}", grade(kind, level), kind, level)
}

impl EvidencePackage {
    /// A package for any flag, in any lifecycle state.
    pub fn for_flag<S>(id: EventId, flag: &Flag<S>, anchors: Anchors, proofs: Proofs) -> Result<Self, PackageError> {
        Self::build(id, flag, anchors, false, proofs)
    }

    /// The copy the driver receives once a deduction is confirmed.
    pub fn for_deduction(
        id: EventId,
        flag: &Flag<crate::engine::Deducted>,
        anchors: Anchors,
        proofs: Proofs,
    ) -> Result<Self, PackageError> {
        Self::build(id, flag, anchors, true, proofs)
    }

    fn build<S>(
        id: EventId,
        flag: &Flag<S>,
        anchors: Anchors,
        sent_to_driver: bool,
        proofs: Proofs,
    ) -> Result<Self, PackageError> {
        let p = Self {
            flag: id,
            kind: flag.kind(),
            grade: flag.grade(),
            level: flag.level(),
            at: flag.at(),
            reason: reason(flag.kind(), flag.level()),
            records: flag.evidence().to_vec(),
            anchors,
            sent_to_driver,
            proofs,
        };
        p.verify()?;
        Ok(p)
    }

    /// Offline check: needs no store, clock or network.
    pub fn verify(&self) -> Result<(), PackageError> {
        if self.records.is_empty() {
            return Err(PackageError::NoEvidence);
        }
        if self.grade != grade(self.kind, self.level) {
            return Err(PackageError::GradeMismatch);
        }
        if self.reason != reason(self.kind, self.level) {
            return Err(PackageError::ReasonMismatch);
        }
        if !(self.anchors.before <= self.at && self.at <= self.anchors.after) {
            return Err(PackageError::AnchorsOutOfOrder);
        }
        let pr = &self.proofs;
        if pr.records.len() != self.records.len() {
            return Err(PackageError::MissingProof);
        }
        for (id, r) in self.records.iter().zip(&pr.records) {
            // An empty path proves something only in a one-leaf tree.
            if r.path.is_empty() && pr.head.size != 1 {
                return Err(PackageError::MissingProof);
            }
            // The leaf is derived as md-records' log does on append: the hash of the full envelope encoding.
            let env = Envelope::decode(&r.envelope).map_err(|_| PackageError::BadEnvelope)?;
            if env.id != *id {
                return Err(PackageError::RecordMismatch);
            }
            let data = env.hash().map_err(|_| PackageError::BadEnvelope)?;
            verify_inclusion(leaf_hash(&data), r.index, pr.head, &r.path).map_err(|_| PackageError::BadInclusion)?;
        }
        let (old, new) = if pr.employer_head.size <= pr.head.size {
            (pr.employer_head, pr.head)
        } else {
            (pr.head, pr.employer_head)
        };
        verify_consistency(old, new, &pr.consistency).map_err(|_| PackageError::BadConsistency)?;
        Ok(())
    }
}

/// One dated item in a day query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayItem {
    pub id: RecordId,
    pub at: Timestamp,
}

/// The five lists of INT-31, over any span of days.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DayEvidence {
    pub records: Vec<DayItem>,
    pub verdicts: Vec<DayItem>,
    pub mock_flags: Vec<DayItem>,
    pub crossings: Vec<DayItem>,
    pub corrections: Vec<DayItem>,
}

/// The items of `all` inside `[day_start, next_day_start)`, each list by time. Employer and driver views share it.
pub fn day_evidence(all: &DayEvidence, day_start: Timestamp, next_day_start: Timestamp) -> DayEvidence {
    let pick = |v: &[DayItem]| {
        let mut out: Vec<DayItem> = v.iter().copied().filter(|i| i.at >= day_start && i.at < next_day_start).collect();
        out.sort_by_key(|i| (i.at, i.id));
        out
    };
    DayEvidence {
        records: pick(&all.records),
        verdicts: pick(&all.verdicts),
        mock_flags: pick(&all.mock_flags),
        crossings: pick(&all.crossings),
        corrections: pick(&all.corrections),
    }
}
