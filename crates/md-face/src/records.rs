//! Owner unit: md-face
//! Module `records` of md-face: face-check settings, the enrolment template, the local check record (FACE-01, 07, 11, 16, 20).

use md_types::time::Timestamp;

/// The version of the face model; a template and every check record carry it (FACE-16).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModelVersion(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FaceMode {
    #[default]
    Off,
    SelfieEvidence,
    OnDeviceMatch,
}

/// The employer's per-driver setting (FACE-01). Default: off; one check per shift, no random re-checks, no evidence photos (P3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FaceSettings {
    pub mode: FaceMode,
    pub random_rechecks: u8,
    pub evidence_photos: bool,
}

impl FaceSettings {
    pub fn runs_check(&self) -> bool {
        self.mode != FaceMode::Off
    }

    pub fn selfie_enabled(&self) -> bool {
        self.mode == FaceMode::SelfieEvidence
    }
}

/// The enrolled template. Private bytes, no `Clone`, no `Debug` of the bytes, no serialisation: it only goes to the matcher on the phone (FACE-07).
pub struct Template {
    model: ModelVersion,
    embedding: Vec<u8>,
}

impl std::fmt::Debug for Template {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Template({:?}, redacted)", self.model)
    }
}

impl Template {
    pub(crate) fn new(model: ModelVersion, embedding: Vec<u8>) -> Self {
        Self { model, embedding }
    }

    pub fn model(&self) -> ModelVersion {
        self.model
    }

    pub(crate) fn embedding(&self) -> &[u8] {
        &self.embedding
    }
}

/// The one place a template lives on the phone; withdrawal or uninstall empties it (FACE-07).
#[derive(Debug, Default)]
pub struct TemplateSlot(Option<Template>);

impl TemplateSlot {
    pub fn store(&mut self, template: Template) {
        self.0 = Some(template);
    }

    pub fn get(&self) -> Option<&Template> {
        self.0.as_ref()
    }

    pub fn withdraw(&mut self) {
        self.0 = None;
    }
}

/// A match score in four coarse buckets; the record keeps the bucket, not the score.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreBucket(u8);

impl ScoreBucket {
    pub fn from_score(score: u16) -> Self {
        Self((score.min(999) / 250) as u8)
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Pass,
    Fail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FallbackOutcome {
    NotUsed,
    /// The employer confirmed presence by hand: "verified by employer" (FACE-09).
    VerifiedByEmployer,
}

/// The local record of one check (FACE-11). The fields are the eight of the requirement; there is no field that could hold a template or a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckRecord {
    pub at: Timestamp,
    pub mode: FaceMode,
    pub liveness_passed: bool,
    pub score_bucket: Option<ScoreBucket>,
    pub decision: Decision,
    pub model: ModelVersion,
    pub attempt_count: u8,
    pub fallback: FallbackOutcome,
}

impl CheckRecord {
    /// The employer's manual presence confirmation of a flagged check (FACE-09).
    pub fn resolved_by_employer(mut self) -> Self {
        self.fallback = FallbackOutcome::VerifiedByEmployer;
        self
    }
}

/// A day of duty, counted from any fixed origin by the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DutyDay(pub u32);

/// The selfie-gap list: duty days without a selfie; empty when selfies are not enabled (FACE-20).
pub fn selfie_gap(settings: &FaceSettings, duty_days: &[DutyDay], selfie_days: &[DutyDay]) -> Vec<DutyDay> {
    if !settings.selfie_enabled() {
        return Vec::new();
    }
    duty_days.iter().copied().filter(|d| !selfie_days.contains(d)).collect()
}
