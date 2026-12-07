//! Owner unit: md-x-record-kinds
//! Record kind of md-face (`TagOwner::Face`, tag 0), version 1: one face-check result, the eight fields of the local
//! check record (FACE-11) plus the content id of the uploaded photo when there is one (UR-4, FACE-20).

use md_records::cbor::{CborError, Reader, Writer};
use md_records::chain::Hash;
use md_records::record_kind;
use md_records::tags::TagOwner;
use md_records::x_record_kinds::{get_opt, put_opt};
use md_types::time::Timestamp;

use crate::records::{CheckRecord, Decision, FaceMode, FallbackOutcome, ModelVersion, ScoreBucket};

/// What the employer's side stores of one face check: the record, and the photo's content id if a photo went up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FaceCheckResult {
    pub check: CheckRecord,
    pub photo: Option<Hash>,
}

const BAD: fn(&'static str) -> CborError = CborError::Invalid;

fn put_result(c: &FaceCheckResult, w: &mut Writer) -> Result<(), CborError> {
    let k = &c.check;
    w.array(2)?.array(8)?.i64(k.at.unix_millis())?;
    w.u64(match k.mode {
        FaceMode::Off => 0,
        FaceMode::SelfieEvidence => 1,
        FaceMode::OnDeviceMatch => 2,
    })?
    .bool(k.liveness_passed)?;
    put_opt(w, k.score_bucket.as_ref(), |w, b| w.u64(u64::from(b.get())).map(drop))?;
    w.u64(match k.decision {
        Decision::Pass => 0,
        Decision::Fail => 1,
    })?
    .u64(u64::from(k.model.0))?
    .u64(u64::from(k.attempt_count))?
    .u64(match k.fallback {
        FallbackOutcome::NotUsed => 0,
        FallbackOutcome::VerifiedByEmployer => 1,
    })?;
    put_opt(w, c.photo.as_ref(), |w, h| w.bytes(h).map(drop))
}

fn get_result(r: &mut Reader<'_>) -> Result<FaceCheckResult, CborError> {
    r.array(2)?;
    r.array(8)?;
    let at = Timestamp::from_unix_millis(r.i64()?);
    let mode = match r.u64()? {
        0 => FaceMode::Off,
        1 => FaceMode::SelfieEvidence,
        2 => FaceMode::OnDeviceMatch,
        _ => return Err(BAD("unknown face mode")),
    };
    let liveness_passed = r.bool()?;
    // The record keeps one of four buckets; `from_score` of the bucket's lowest score gives it back.
    let score_bucket = get_opt(r, |r| match r.u64()? {
        b @ 0..=3 => Ok(ScoreBucket::from_score(b as u16 * 250)),
        _ => Err(BAD("score bucket above 3")),
    })?;
    let decision = match r.u64()? {
        0 => Decision::Pass,
        1 => Decision::Fail,
        _ => return Err(BAD("unknown decision")),
    };
    let model = ModelVersion(r.u32()?);
    let attempt_count = u8::try_from(r.u64()?).map_err(|_| CborError::Range("u8"))?;
    let fallback = match r.u64()? {
        0 => FallbackOutcome::NotUsed,
        1 => FallbackOutcome::VerifiedByEmployer,
        _ => return Err(BAD("unknown fallback outcome")),
    };
    let photo = get_opt(r, |r| r.hash())?;
    let check = CheckRecord { at, mode, liveness_passed, score_bucket, decision, model, attempt_count, fallback };
    Ok(FaceCheckResult { check, photo })
}

// Offset 0 of the Face block. No place: FACE-11 lists eight fields and none is a fix.
record_kind!(FaceCheckResult, owner: TagOwner::Face, offset: 0, version: 1, requires_place: false,
    encode: |c: &FaceCheckResult, w: &mut Writer| put_result(c, w),
    decode: |r: &mut Reader<'_>| get_result(r));
