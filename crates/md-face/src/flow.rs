//! Owner unit: md-face
//! Module `flow` of md-face: enrolment and the face-check flow over the `FaceMatcher` port (FACE-03, 05, 06, 08, 10, 13, 16).

use crate::attempts::{Attempt, AttemptError, CheckWindow, TRANSACTION_MAX_ATTEMPTS};
use crate::liveness::{DeviceFlag, DeviceSignals, LivenessOutcome, device_flags};
use crate::ports::{FaceMatcher, FaceMatcherError};
use crate::records::{CheckRecord, Decision, FallbackOutcome, FaceMode, FaceSettings, ModelVersion, ScoreBucket, Template};
use md_types::time::Timestamp;

pub const MIN_CAPTURES: usize = 3;
pub const MAX_CAPTURES: usize = 5;
pub const MAX_FAILED_ENROLMENTS: u8 = 3;

/// The one-time code the employer shows in person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OneTimeCode(pub u32);

/// What the detector measured on one enrolment frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quality {
    pub faces: u8,
    pub face_px: u32,
    pub eye_distance_px: u32,
    pub yaw_deg: i16,
    pub pitch_deg: i16,
    pub eyes_open: bool,
    pub mouth_closed: bool,
    pub exposure_ok: bool,
    pub sharp: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum EnrolError {
    #[error("the one-time code does not match")]
    CodeMismatch,
    #[error("the frame fails a quality gate")]
    QualityGate,
    #[error("5 captures are already held")]
    TooManyCaptures,
    #[error("3 to 5 captures are needed")]
    TooFewCaptures,
    #[error("the captures' embeddings differ in length")]
    EmbeddingLength,
    #[error("failure to enrol: 3 failed enrolment transactions")]
    FailureToEnrol,
}

impl Quality {
    pub fn passes_gates(&self) -> bool {
        self.faces == 1
            && self.face_px >= 200
            && self.eye_distance_px >= 100
            && self.yaw_deg.abs() <= 20
            && self.pitch_deg.abs() <= 20
            && self.eyes_open
            && self.mouth_closed
            && self.exposure_ok
            && self.sharp
    }
}

/// One enrolment transaction. It exists only after the code matched; the code is consumed.
#[derive(Debug)]
pub struct Enrolment {
    captures: Vec<Vec<u8>>,
}

impl Enrolment {
    pub fn start(shown: OneTimeCode, entered: OneTimeCode) -> Result<Self, EnrolError> {
        if shown != entered {
            return Err(EnrolError::CodeMismatch);
        }
        Ok(Self { captures: Vec::new() })
    }

    /// Takes the embedding of a gated frame; the frame itself never enters this type.
    pub fn add_capture(&mut self, quality: &Quality, embedding: Vec<u8>) -> Result<(), EnrolError> {
        if !quality.passes_gates() {
            return Err(EnrolError::QualityGate);
        }
        if self.captures.len() >= MAX_CAPTURES {
            return Err(EnrolError::TooManyCaptures);
        }
        if self.captures.first().is_some_and(|c| c.len() != embedding.len()) {
            return Err(EnrolError::EmbeddingLength);
        }
        self.captures.push(embedding);
        Ok(())
    }

    /// Averages the captures into the template; consuming `self` drops every capture.
    pub fn finish(self, model: ModelVersion) -> Result<Template, EnrolError> {
        let n = self.captures.len();
        if !(MIN_CAPTURES..=MAX_CAPTURES).contains(&n) {
            return Err(EnrolError::TooFewCaptures);
        }
        let len = self.captures[0].len();
        let mean = (0..len)
            .map(|i| (self.captures.iter().map(|c| usize::from(c[i])).sum::<usize>() / n) as u8)
            .collect();
        Ok(Template::new(model, mean))
    }
}

/// Counts failed enrolment transactions; the third is "failure to enrol".
#[derive(Debug, Default)]
pub struct EnrolAttempts(u8);

impl EnrolAttempts {
    pub fn record_failure(&mut self) -> Result<(), EnrolError> {
        self.0 = self.0.saturating_add(1);
        if self.0 >= MAX_FAILED_ENROLMENTS { Err(EnrolError::FailureToEnrol) } else { Ok(()) }
    }
}

/// The one threshold fixed for a model version (FACE-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelThreshold {
    pub model: ModelVersion,
    pub min_score: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlagKind {
    /// The transaction's 3 attempts failed.
    CheckFailed,
    /// The window locked (FACE-08).
    CouldNotVerify,
}

/// A failed check goes to the employer as a flag; the confirm-deduction option is offered and nothing is deducted by this crate (FACE-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceFlag {
    pub kind: FlagKind,
    pub attempt_log: Vec<Attempt>,
    pub confirm_deduction_option: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CheckError {
    #[error("this mode runs no on-device match")]
    NoMatchInThisMode,
    #[error("the template is from another model version: re-enrol with the employer present")]
    ReEnrolmentRequired,
    #[error(transparent)]
    Attempt(#[from] AttemptError),
    #[error("matcher: {0}")]
    Matcher(FaceMatcherError),
}

pub struct CheckInput<'a> {
    pub now: Timestamp,
    pub settings: &'a FaceSettings,
    pub current: ModelThreshold,
    pub template: &'a Template,
    pub probe: &'a [u8],
    pub liveness: LivenessOutcome,
    pub signals: DeviceSignals,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckResult {
    pub record: CheckRecord,
    pub flag: Option<FaceFlag>,
    pub device_flags: Vec<DeviceFlag>,
}

/// One attempt of an on-device check. Device-signal flags never block it (FACE-13); liveness needs both parts (FACE-06).
pub fn run_check<M: FaceMatcher>(matcher: &M, window: &mut CheckWindow, input: &CheckInput<'_>) -> Result<CheckResult, CheckError> {
    if input.settings.mode != FaceMode::OnDeviceMatch {
        return Err(CheckError::NoMatchInThisMode);
    }
    if input.template.model() != input.current.model {
        return Err(CheckError::ReEnrolmentRequired);
    }
    window.admit(input.now)?;
    let liveness_passed = input.liveness.passes();
    let score = if liveness_passed {
        Some(matcher.score(input.probe, input.template.embedding()).map_err(CheckError::Matcher)?)
    } else {
        None
    };
    let pass = score.is_some_and(|s| s >= input.current.min_score);
    if pass {
        window.mark_passed();
    }
    let flag = if pass {
        None
    } else if window.is_locked() {
        Some(FlagKind::CouldNotVerify)
    } else if window.attempts_in_transaction() >= TRANSACTION_MAX_ATTEMPTS {
        Some(FlagKind::CheckFailed)
    } else {
        None
    }
    .map(|kind| FaceFlag { kind, attempt_log: window.log().to_vec(), confirm_deduction_option: true });
    Ok(CheckResult {
        record: CheckRecord {
            at: input.now,
            mode: input.settings.mode,
            liveness_passed,
            score_bucket: score.map(ScoreBucket::from_score),
            decision: if pass { Decision::Pass } else { Decision::Fail },
            model: input.current.model,
            attempt_count: window.attempts_in_transaction(),
            fallback: FallbackOutcome::NotUsed,
        },
        flag,
        device_flags: device_flags(input.signals),
    })
}

/// FMR and FRR in parts per 10,000 over labelled pairs at `threshold` (FACE-05 calibration logic).
pub fn error_rates(mated: &[u16], non_mated: &[u16], threshold: u16) -> (u32, u32) {
    let rate = |count: usize, total: usize| if total == 0 { 0 } else { (count * 10_000).div_ceil(total) as u32 };
    let fmr = rate(non_mated.iter().filter(|&&s| s >= threshold).count(), non_mated.len());
    let frr = rate(mated.iter().filter(|&&s| s < threshold).count(), mated.len());
    (fmr, frr)
}

/// The lowest threshold that reaches FMR <= 1:10,000 (1 in 10,000 parts) and FRR <= 5%, or `None` (FACE-05).
pub fn pick_threshold(mated: &[u16], non_mated: &[u16]) -> Option<u16> {
    (0..=1000u16).find(|&t| {
        let (fmr, frr) = error_rates(mated, non_mated, t);
        fmr <= 1 && frr <= 500
    })
}

pub const EMBEDDING_MODEL_MAX_BYTES: u64 = 5 * 1024 * 1024;
pub const MODEL_BUNDLE_MAX_BYTES: u64 = 15 * 1024 * 1024;
pub const LATENCY_TARGET_MS: u32 = 1000;

/// Sizes and the latency reading are measured on the device; this judges them (FACE-05, FACE-14).
pub fn model_sizes_ok(embedding_model_bytes: u64, bundle_bytes: u64) -> bool {
    embedding_model_bytes <= EMBEDDING_MODEL_MAX_BYTES && bundle_bytes <= MODEL_BUNDLE_MAX_BYTES
}

/// FRR per group in parts per 10,000, at the one threshold (FACE-15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupRate {
    pub frr: u32,
}

/// Every group, low light and harsh sun included as groups, must be under 6% FRR; an empty report is not a pass.
pub fn calibration_ok(groups: &[GroupRate]) -> bool {
    !groups.is_empty() && groups.iter().all(|g| g.frr < 600)
}
