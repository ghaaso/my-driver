//! Owner unit: md-records-log
//! The append-only household log: records enter as untrusted bytes and are stored only after the
//! signature, the canonical form, the household, the per-device chain link and (for a correction)
//! the reason and the corrected record are checked. Nothing stored is edited or deleted; a
//! correction is a new signed event. Also the pure checks over a log slice: verify (G-18), the
//! tree head (PAY-026), the kept-head comparison (G-20) and the witnessed-head proof (PAY-029).
//! The store port is idempotent but not transactional: the household has a single writer (the posting device).

use std::collections::{BTreeMap, BTreeSet};

use md_types::ids::{DeviceId, HouseholdId, RecordId, Seq};
use md_types::time::Timestamp;
use p256::ecdsa::VerifyingKey;

use crate::cbor::{CborError, Reader, Writer};
use crate::chain::{GENESIS, Hash};
use crate::envelope::{Envelope, EnvelopeError};
use crate::kind::RecordKind;
use crate::merkle::{
    MerkleError, TreeHead, consistency_proof, leaf_hash, root, verify_consistency,
};
use crate::ports::{Appended, Store, StoreError};
use crate::record_kind;
use crate::tags::TagOwner;

/// Longest correction reason accepted, in bytes.
pub const MAX_REASON_BYTES: usize = 1024;
/// A chain verify runs at least once a day (PAY-027).
pub const VERIFY_INTERVAL_MS: i64 = 86_400_000;
/// PAY-028 / G-20: stated in the records, because the comparison is the only defence.
pub const HONEST_LIMIT: &str = "A chain cut after its last kept head still verifies on its own; the only check is comparing an earlier kept head hash with the current chain, weekly and monthly.";

/// INT-29 / WF-04: a correction is a new event naming the record it supersedes and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Correction {
    superseded: RecordId,
    reason: String,
}

fn check_reason(reason: &str) -> bool {
    !reason.trim().is_empty() && reason.len() <= MAX_REASON_BYTES
}

impl Correction {
    pub fn new(superseded: RecordId, reason: &str) -> Result<Self, LogError> {
        if !check_reason(reason) {
            return Err(LogError::ReasonRequired);
        }
        Ok(Self {
            superseded,
            reason: reason.to_owned(),
        })
    }

    pub fn superseded(&self) -> RecordId {
        self.superseded
    }

    pub fn reason(&self) -> &str {
        &self.reason
    }
}

record_kind!(Correction, owner: TagOwner::Records, offset: 10, version: 1, requires_place: false,
encode: |c: &Correction, w: &mut Writer| {
    w.array(3)?
        .u128(c.superseded.device().as_u128())?
        .u64(c.superseded.seq().get())?
        .text(&c.reason)
        .map(drop)
},
decode: |r: &mut Reader<'_>| {
    r.array(3)?;
    let device = DeviceId::from_u128(r.u128()?);
    let seq = Seq::new(r.u64()?);
    let reason = r.text()?;
    if !check_reason(reason) {
        return Err(CborError::Invalid("correction reason is empty or too long"));
    }
    Ok(Correction { superseded: RecordId::new(device, seq), reason: reason.to_owned() })
});

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogError {
    #[error(transparent)]
    Envelope(#[from] EnvelopeError),
    #[error(transparent)]
    Store(StoreError),
    #[error(transparent)]
    Cbor(#[from] CborError),
    #[error(transparent)]
    Merkle(#[from] MerkleError),
    #[error("the record belongs to another household")]
    WrongHousehold,
    #[error("the record is not in its canonical encoding")]
    NonCanonical,
    #[error("stored records are never edited or deleted; write a correction")]
    Immutable,
    #[error("a correction needs a reason of 1 to {MAX_REASON_BYTES} bytes")]
    ReasonRequired,
    #[error("the corrected record is not in the log")]
    UnknownSuperseded,
    #[error("seq {found} where {expected} was required next for the device")]
    OutOfOrder { expected: u64, found: u64 },
    #[error("the record does not hold the hash of the device's previous record")]
    BrokenLink,
    #[error("a stored record cannot be read back")]
    CorruptStore,
    #[error("only the posting device may run the verify")]
    NotPostingDevice,
    #[error("the log has {found} records but a kept head covers {kept}: the tail was cut")]
    CutTail { kept: u64, found: u64 },
    #[error("the log no longer matches the kept head")]
    HeadMismatch,
}

impl From<StoreError> for LogError {
    fn from(e: StoreError) -> Self {
        match e {
            StoreError::Conflict(_) => LogError::Immutable,
            other => LogError::Store(other),
        }
    }
}

/// One household's log over a `Store`.
pub struct EventLog<S: Store> {
    store: S,
    household: HouseholdId,
}

impl<S: Store> EventLog<S> {
    pub fn new(store: S, household: HouseholdId) -> Self {
        Self { store, household }
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    /// Validates untrusted record bytes and stores them. A known id with the same bytes is
    /// `Duplicate` (WF-02); with other bytes it is refused (`Immutable`, INT-29).
    pub fn append(&self, bytes: &[u8], device_key: &VerifyingKey) -> Result<Appended, LogError> {
        let env = Envelope::decode(bytes)?;
        if env.household != self.household {
            return Err(LogError::WrongHousehold);
        }
        env.verify(device_key)?;
        if env.encode()? != bytes {
            return Err(LogError::NonCanonical);
        }
        if let Some(old) = self.store.get(env.id)? {
            return if old == bytes {
                Ok(Appended::Duplicate)
            } else {
                Err(LogError::Immutable)
            };
        }
        let device = env.id.device();
        let (expected_seq, expected_prev) = match self.store.last_seq(device)? {
            None => (Seq::FIRST, GENESIS),
            Some(last) => {
                let prev = self.load(RecordId::new(device, last))?;
                let next = last.next().ok_or(LogError::OutOfOrder {
                    expected: u64::MAX,
                    found: env.id.seq().get(),
                })?;
                (next, prev.hash()?)
            }
        };
        if env.id.seq() != expected_seq {
            return Err(LogError::OutOfOrder {
                expected: expected_seq.get(),
                found: env.id.seq().get(),
            });
        }
        if env.prev_hash != expected_prev {
            return Err(LogError::BrokenLink);
        }
        if env.tag == Correction::TAG {
            let correction = env.payload_as::<Correction>()?;
            let target = self
                .store
                .get(correction.superseded)?
                .ok_or(LogError::UnknownSuperseded)?;
            if Envelope::decode(&target)?.household != self.household {
                return Err(LogError::UnknownSuperseded);
            }
        }
        Ok(self.store.append(env.id, bytes)?)
    }

    /// Always refused: a stored record is never replaced (WF-01, INT-29).
    pub fn edit(&self, _id: RecordId, _replacement: &[u8]) -> Result<(), LogError> {
        Err(LogError::Immutable)
    }

    /// Always refused: a stored record is never deleted (WF-01).
    pub fn delete(&self, _id: RecordId) -> Result<(), LogError> {
        Err(LogError::Immutable)
    }

    pub fn load(&self, id: RecordId) -> Result<Envelope, LogError> {
        let bytes = self.store.get(id)?.ok_or(LogError::CorruptStore)?;
        Ok(Envelope::decode(&bytes)?)
    }
}

/// PAY-026: the head over a household log slice; a leaf is the hash of a record's full encoding.
pub fn tree_head(records: &[Envelope]) -> Result<TreeHead, LogError> {
    let leaves = leaves(records)?;
    Ok(TreeHead {
        size: u64::try_from(leaves.len()).map_err(|_| CborError::Range("log size"))?,
        root: root(&leaves),
    })
}

fn leaves(records: &[Envelope]) -> Result<Vec<Hash>, LogError> {
    records.iter().map(|r| Ok(leaf_hash(&r.hash()?))).collect()
}

/// The consistency proof that `records[..old_size]` is the prefix whose head `old` was kept.
pub fn head_proof(records: &[Envelope], old_size: u64) -> Result<Vec<Hash>, LogError> {
    Ok(consistency_proof(&leaves(records)?, old_size)?)
}

/// G-20 / PAY-028: compares the log with an earlier kept head; a cut tail or a changed row is reported.
pub fn check_against_kept(kept: TreeHead, records: &[Envelope]) -> Result<(), LogError> {
    let found = u64::try_from(records.len()).unwrap_or(u64::MAX);
    if found < kept.size {
        return Err(LogError::CutTail {
            kept: kept.size,
            found,
        });
    }
    let prefix = usize::try_from(kept.size).map_err(|_| LogError::HeadMismatch)?;
    let prefix_records = records.get(..prefix).ok_or(LogError::HeadMismatch)?;
    if tree_head(prefix_records)? != kept {
        return Err(LogError::HeadMismatch);
    }
    Ok(())
}

/// PAY-029: the party that holds a witnessed head accepts a newer head only with a consistency proof.
#[derive(Clone, Copy, Debug, Default)]
pub struct HeadWitness {
    kept: Option<TreeHead>,
}

impl HeadWitness {
    pub fn kept(&self) -> Option<TreeHead> {
        self.kept
    }

    /// The first head is taken as given; every later one must extend the kept head.
    pub fn accept(&mut self, new: TreeHead, proof: &[Hash]) -> Result<(), LogError> {
        if let Some(old) = self.kept {
            verify_consistency(old, new, proof)?;
        }
        self.kept = Some(new);
        Ok(())
    }
}

/// What a verify can report (G-18); the ledger crate maps EMS's twelve ledger-specific kinds onto these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IssueKind {
    /// A record does not hold the hash of its device's previous record.
    HashMismatch,
    SeqGap,
    /// The signature, key or encoding of the row does not check out.
    RowTampered,
    DuplicateEvent,
    WrongHousehold,
    /// A correction names a record not earlier in the log.
    OrphanCorrection,
    /// A chain record the live book does not hold.
    MissingInBook,
    /// A book entry with no record in the chain.
    BookEntryNotInChain,
    /// The book (subject) was passed empty while the chain holds records: reported for every record.
    Orphan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Issue {
    pub id: RecordId,
    pub kind: IssueKind,
}

/// G-18 / PAY-027: recomputes the chain over `records` (household log order), checks every signature
/// against `keys` and reconciles with `book`, the ids the live read model holds. Runs only on the
/// posting device (the household's single writer). Never trusts the book it audits.
pub fn verify_log(
    runner: DeviceId,
    posting: DeviceId,
    household: HouseholdId,
    records: &[Envelope],
    keys: &BTreeMap<DeviceId, VerifyingKey>,
    book: &BTreeSet<RecordId>,
) -> Result<Vec<Issue>, LogError> {
    if runner != posting {
        return Err(LogError::NotPostingDevice);
    }
    let mut issues = Vec::new();
    let mut seen = BTreeSet::new();
    let mut next: BTreeMap<DeviceId, (Seq, Hash)> = BTreeMap::new();
    for rec in records {
        let id = rec.id;
        let mut flag = |kind| issues.push(Issue { id, kind });
        if !seen.insert(id) {
            flag(IssueKind::DuplicateEvent);
            continue;
        }
        if rec.household != household {
            flag(IssueKind::WrongHousehold);
        }
        if !keys
            .get(&id.device())
            .is_some_and(|k| rec.verify(k).is_ok())
        {
            flag(IssueKind::RowTampered);
        }
        let (want_seq, want_prev) = next
            .get(&id.device())
            .copied()
            .unwrap_or((Seq::FIRST, GENESIS));
        if id.seq() != want_seq {
            flag(IssueKind::SeqGap);
        } else if rec.prev_hash != want_prev {
            flag(IssueKind::HashMismatch);
        }
        match (rec.hash(), id.seq().next()) {
            (Ok(hash), Some(seq)) => {
                next.insert(id.device(), (seq, hash));
            }
            _ => flag(IssueKind::RowTampered),
        }
        if rec.tag == Correction::TAG {
            match rec.payload_as::<Correction>() {
                Ok(c) if seen.contains(&c.superseded) => {}
                Ok(_) => flag(IssueKind::OrphanCorrection),
                Err(_) => flag(IssueKind::RowTampered),
            }
        }
        if book.is_empty() {
            flag(IssueKind::Orphan);
        } else if !book.contains(&id) {
            flag(IssueKind::MissingInBook);
        }
    }
    issues.extend(book.difference(&seen).map(|&id| Issue {
        id,
        kind: IssueKind::BookEntryNotInChain,
    }));
    Ok(issues)
}

/// Whether the daily verify is due: never run, or a day or more since the last run.
pub fn verify_due(last_run: Option<Timestamp>, now: Timestamp) -> bool {
    last_run.is_none_or(|last| {
        now.unix_millis()
            .checked_sub(last.unix_millis())
            .is_none_or(|elapsed| elapsed >= VERIFY_INTERVAL_MS)
    })
}
