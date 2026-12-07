//! Owner unit: md-flags-evidence
//! The evidence package of a flag (INT-13) and the per-day evidence query (INT-31).
//! `verify` is the offline structural check any party can run. The cryptographic parts of the package
//! (inclusion and consistency proofs, attestation chain) belong to md-records and md-integrity, which md-flags
//! does not depend on; the package carries the flagged record ids so the shell can attach and check them.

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
}

fn reason(kind: FlagKind, level: IntegrityLevel) -> String {
    format!("{:?} grade for {:?} on integrity level {:?}", grade(kind, level), kind, level)
}

impl EvidencePackage {
    /// A package for any flag, in any lifecycle state.
    pub fn for_flag<S>(id: EventId, flag: &Flag<S>, anchors: Anchors) -> Result<Self, PackageError> {
        Self::build(id, flag, anchors, false)
    }

    /// The copy the driver receives once a deduction is confirmed.
    pub fn for_deduction(
        id: EventId,
        flag: &Flag<crate::engine::Deducted>,
        anchors: Anchors,
    ) -> Result<Self, PackageError> {
        Self::build(id, flag, anchors, true)
    }

    fn build<S>(id: EventId, flag: &Flag<S>, anchors: Anchors, sent_to_driver: bool) -> Result<Self, PackageError> {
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
