//! Owner unit: md-x-record-kinds
//! Record kinds of md-flags (`TagOwner::Flags`, tags 0 to 2), version 1: flag raised, flag closed and the evidence
//! package of a flag (INT-13). Positional canonical CBOR arrays; a change is a new version and an upcaster.

use md_records::cbor::{CborError, Reader, Writer};
use md_records::chain::Hash;
use md_records::merkle::TreeHead;
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_list, put_list};
use md_types::ids::{DeviceId, EventId, RecordId, Seq};
use md_types::time::Timestamp;

use crate::citations::EvidenceKind;
use crate::engine::{FlagKind, Grade, IntegrityLevel};
use crate::evidence_gap::{CloseEvent, Subject};
use crate::packages::{Anchors, EvidencePackage, Proofs, RecordProof};

/// A photo or other media a flag cites, by content id (the hash of its bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CitedMedia {
    pub content_id: Hash,
    pub kind: EvidenceKind,
}

/// A flag raised: what it is, how hard, when, and the records and media it cites (WF-32).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagRaised {
    pub flag: EventId,
    pub kind: FlagKind,
    pub grade: Grade,
    pub level: IntegrityLevel,
    pub at: Timestamp,
    pub records: Vec<RecordId>,
    pub media: Vec<CitedMedia>,
}

/// A flag closed: the flag, and the close event (subject, time, evidence still pending) that closed it (WF-30).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagClosed {
    pub flag: EventId,
    pub close: CloseEvent,
}

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

const KINDS: [FlagKind; 20] = [
    FlagKind::ChainBreak,
    FlagKind::ConsistencyProofFailed,
    FlagKind::AttestationFailure,
    FlagKind::TimeAnchorContradiction,
    FlagKind::MockLocation,
    FlagKind::ImplausibleSpeed,
    FlagKind::AccuracyTooGood,
    FlagKind::ProviderDisagreement,
    FlagKind::UniformCn0,
    FlagKind::AgcDrop,
    FlagKind::TimeGap,
    FlagKind::CoverageGap,
    FlagKind::StaleSampler,
    FlagKind::PermissionChange,
    FlagKind::LocationSettingChange,
    FlagKind::ContradictedCrossing,
    FlagKind::ShiftCapPassed,
    FlagKind::NoSelfie,
    FlagKind::FuelBundle,
    FlagKind::Driving,
];

const LEVELS: [IntegrityLevel; 4] =
    [IntegrityLevel::Hardware, IntegrityLevel::Unlocked, IntegrityLevel::Software, IntegrityLevel::None];

/// The code of `item` is its position in `all`; a new variant gets the next code and a new schema version.
fn code_of<T: PartialEq>(all: &[T], item: &T) -> u64 {
    all.iter().position(|x| x == item).map_or(u64::MAX, |p| p as u64)
}

fn from_code<T: Copy>(all: &[T], code: u64, what: &'static str) -> Result<T, CborError> {
    usize::try_from(code).ok().and_then(|i| all.get(i)).copied().ok_or(BAD(what))
}

fn put_kind_grade_level(w: &mut Writer, k: FlagKind, g: Grade, l: IntegrityLevel) -> Result<(), CborError> {
    w.u64(code_of(&KINDS, &k))?
        .u64(match g {
            Grade::Hard => 0,
            Grade::Soft => 1,
        })?
        .u64(code_of(&LEVELS, &l))?;
    Ok(())
}

fn get_kind_grade_level(r: &mut Reader<'_>) -> Result<(FlagKind, Grade, IntegrityLevel), CborError> {
    let kind = from_code(&KINDS, r.u64()?, "unknown flag kind")?;
    let grade = from_code(&[Grade::Hard, Grade::Soft], r.u64()?, "unknown grade")?;
    let level = from_code(&LEVELS, r.u64()?, "unknown integrity level")?;
    Ok((kind, grade, level))
}

fn put_record_id(w: &mut Writer, id: &RecordId) -> Result<(), CborError> {
    w.u128(id.device().as_u128())?.u64(id.seq().get())?;
    Ok(())
}

fn get_record_id(r: &mut Reader<'_>) -> Result<RecordId, CborError> {
    Ok(RecordId::new(DeviceId::from_u128(r.u128()?), Seq::new(r.u64()?)))
}

fn put_raised(f: &FlagRaised, w: &mut Writer) -> Result<(), CborError> {
    w.array(7)?.u128(f.flag.as_u128())?;
    put_kind_grade_level(w, f.kind, f.grade, f.level)?;
    w.i64(f.at.unix_millis())?;
    put_list(w, &f.records, put_record_id)?;
    put_list(w, &f.media, |w, m| {
        let kind = match m.kind {
            EvidenceKind::FaceCheckPhoto => 0,
            EvidenceKind::Other => 1,
        };
        w.array(2)?.bytes(&m.content_id)?.u64(kind).map(drop)
    })
}

fn get_raised(r: &mut Reader<'_>) -> Result<FlagRaised, CborError> {
    r.array(7)?;
    let flag = EventId::from_u128(r.u128()?);
    let (kind, grade, level) = get_kind_grade_level(r)?;
    let at = Timestamp::from_unix_millis(r.i64()?);
    let records = get_list(r, get_record_id)?;
    let media = get_list(r, |r| {
        r.array(2)?;
        let content_id = r.hash()?;
        let kind = from_code(&[EvidenceKind::FaceCheckPhoto, EvidenceKind::Other], r.u64()?, "unknown evidence kind")?;
        Ok(CitedMedia { content_id, kind })
    })?;
    Ok(FlagRaised { flag, kind, grade, level, at, records, media })
}

fn put_closed(c: &FlagClosed, w: &mut Writer) -> Result<(), CborError> {
    let (code, id) = match c.close.subject {
        Subject::Day(e) => (0, e),
        Subject::Instance(e) => (1, e),
        Subject::Errand(e) => (2, e),
    };
    w.array(4)?.u128(c.flag.as_u128())?.array(2)?.u64(code)?.u128(id.as_u128())?;
    w.i64(c.close.closed_at.unix_millis())?;
    put_list(w, &c.close.pending, |w, e| w.u128(e.as_u128()).map(drop))
}

fn get_closed(r: &mut Reader<'_>) -> Result<FlagClosed, CborError> {
    r.array(4)?;
    let flag = EventId::from_u128(r.u128()?);
    r.array(2)?;
    let code = r.u64()?;
    let id = EventId::from_u128(r.u128()?);
    let subject = match code {
        0 => Subject::Day(id),
        1 => Subject::Instance(id),
        2 => Subject::Errand(id),
        _ => return Err(BAD("unknown close subject")),
    };
    let closed_at = Timestamp::from_unix_millis(r.i64()?);
    let pending = get_list(r, |r| r.u128().map(EventId::from_u128))?;
    Ok(FlagClosed { flag, close: CloseEvent { subject, closed_at, pending } })
}

fn put_head(w: &mut Writer, h: &TreeHead) -> Result<(), CborError> {
    w.array(2)?.u64(h.size)?.bytes(&h.root)?;
    Ok(())
}

fn get_head(r: &mut Reader<'_>) -> Result<TreeHead, CborError> {
    r.array(2)?;
    Ok(TreeHead { size: r.u64()?, root: r.hash()? })
}

fn put_hash(w: &mut Writer, h: &Hash) -> Result<(), CborError> {
    w.bytes(h)?;
    Ok(())
}

fn put_package(p: &EvidencePackage, w: &mut Writer) -> Result<(), CborError> {
    w.array(10)?.u128(p.flag.as_u128())?;
    put_kind_grade_level(w, p.kind, p.grade, p.level)?;
    w.i64(p.at.unix_millis())?.text(&p.reason)?;
    put_list(w, &p.records, put_record_id)?;
    w.array(2)?.i64(p.anchors.before.unix_millis())?.i64(p.anchors.after.unix_millis())?;
    w.bool(p.sent_to_driver)?;
    w.array(4)?;
    put_list(w, &p.proofs.records, |w, rp| {
        w.array(3)?.bytes(&rp.envelope)?.u64(rp.index)?;
        put_list(w, &rp.path, put_hash)
    })?;
    put_head(w, &p.proofs.head)?;
    put_head(w, &p.proofs.employer_head)?;
    put_list(w, &p.proofs.consistency, put_hash)
}

fn get_package(r: &mut Reader<'_>) -> Result<EvidencePackage, CborError> {
    r.array(10)?;
    let flag = EventId::from_u128(r.u128()?);
    let (kind, grade, level) = get_kind_grade_level(r)?;
    let at = Timestamp::from_unix_millis(r.i64()?);
    let reason = r.text()?.to_owned();
    let records = get_list(r, get_record_id)?;
    r.array(2)?;
    let anchors = Anchors {
        before: Timestamp::from_unix_millis(r.i64()?),
        after: Timestamp::from_unix_millis(r.i64()?),
    };
    let sent_to_driver = r.bool()?;
    r.array(4)?;
    let proof_records = get_list(r, |r| {
        r.array(3)?;
        let envelope = r.bytes()?.to_vec();
        let index = r.u64()?;
        Ok(RecordProof { envelope, index, path: get_list(r, |r| r.hash())? })
    })?;
    let head = get_head(r)?;
    let employer_head = get_head(r)?;
    let consistency = get_list(r, |r| r.hash())?;
    Ok(EvidencePackage {
        flag,
        kind,
        grade,
        level,
        at,
        reason,
        records,
        anchors,
        sent_to_driver,
        proofs: Proofs { records: proof_records, head, employer_head, consistency },
    })
}

// Offsets 0 to 2 of the Flags block. Flags are raised from records already in the log, so none needs a place.
record_kind!(FlagRaised, owner: TagOwner::Flags, offset: 0, version: 1, requires_place: false,
    encode: |f: &FlagRaised, w: &mut Writer| put_raised(f, w),
    decode: |r: &mut Reader<'_>| get_raised(r));

record_kind!(FlagClosed, owner: TagOwner::Flags, offset: 1, version: 1, requires_place: false,
    encode: |c: &FlagClosed, w: &mut Writer| put_closed(c, w),
    decode: |r: &mut Reader<'_>| get_closed(r));

record_kind!(EvidencePackage, owner: TagOwner::Flags, offset: 2, version: 1, requires_place: false,
    encode: |p: &EvidencePackage, w: &mut Writer| put_package(p, w),
    decode: |r: &mut Reader<'_>| get_package(r));
