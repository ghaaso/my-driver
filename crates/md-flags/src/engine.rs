//! Owner unit: md-flags-engine
//! The one flag engine (INT-12, INT-32, G-39): observations in, graded flags out, evidence first, then the
//! employer confirms, then one deduction record (UR-10). Pure and sans-IO; the caller supplies every timestamp.
//! Typestate covers the in-memory lifecycle only (`Raised`, `Confirmed`, `Deducted`); persisted state is the shell's plain enum.

use std::marker::PhantomData;

use md_types::ids::{DeviceId, RecordId};
use md_types::money::Money;
use md_types::time::Timestamp;

/// Why the engine refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FlagError {
    /// Flags are computed on the employer phone and the server only (INT-12, OA-12).
    #[error("the driver's phone never computes a flag")]
    DriverDevice,
    /// A flag always carries evidence (PRV-012); an observation without records is refused.
    #[error("an observation without evidence cannot raise a flag")]
    NoEvidence,
    /// A flag reaches the confirmed state only with a confirmation; this guards a corrupted one.
    #[error("the flag carries no confirmation")]
    NotConfirmed,
    /// A deduction is a positive amount.
    #[error("a deduction amount must be positive")]
    AmountNotPositive,
}

/// Where this engine runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    Driver,
    Employer,
    Server,
}

/// The device integrity level current when the records were made (INT-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IntegrityLevel {
    Hardware,
    Unlocked,
    Software,
    None,
}

/// What kind of condition a flag reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FlagKind {
    // Hard by ADR-010 D7.
    ChainBreak,
    ConsistencyProofFailed,
    AttestationFailure,
    TimeAnchorContradiction,
    // Mock fix: hard on L-hardware, soft below (INT-33).
    MockLocation,
    // Soft by ADR-010 D7.
    ImplausibleSpeed,
    AccuracyTooGood,
    ProviderDisagreement,
    UniformCn0,
    AgcDrop,
    TimeGap,
    // MOV-033 evidence flags.
    CoverageGap,
    StaleSampler,
    PermissionChange,
    LocationSettingChange,
    ContradictedCrossing,
    ShiftCapPassed,
    // FACE-21 and FUEL-013.
    NoSelfie,
    FuelBundle,
    // DRIVE-004: a speeding episode past the flag margin, or a severe harsh event.
    Driving,
}

impl FlagKind {
    /// Every kind, so a test can walk the whole list.
    pub const ALL: [FlagKind; 20] = [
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

    fn english(self) -> &'static str {
        match self {
            FlagKind::ChainBreak => "a break in the signed record chain",
            FlagKind::ConsistencyProofFailed => "a failed consistency proof",
            FlagKind::AttestationFailure => "a failed device attestation at shift start",
            FlagKind::TimeAnchorContradiction => "a time anchor that contradicts the records",
            FlagKind::MockLocation => "a mock location fix",
            FlagKind::ImplausibleSpeed => "an implausible speed between fixes",
            FlagKind::AccuracyTooGood => "location accuracy that is too good to be real",
            FlagKind::ProviderDisagreement => "GNSS and network locations that disagree",
            FlagKind::UniformCn0 => "uniform satellite signal strength",
            FlagKind::AgcDrop => "a drop in the receiver gain level",
            FlagKind::TimeGap => "an unexplained gap in time",
            FlagKind::CoverageGap => "a gap in location coverage",
            FlagKind::StaleSampler => "a silent or stale location sampler",
            FlagKind::PermissionChange => "a change in app permissions",
            FlagKind::LocationSettingChange => "a change in the phone's location settings",
            FlagKind::ContradictedCrossing => "a fence crossing that other evidence contradicts",
            FlagKind::ShiftCapPassed => "a duty that ran past the shift cap",
            FlagKind::NoSelfie => "a duty day without a required selfie",
            FlagKind::FuelBundle => "a bundle of fuel evidence",
            FlagKind::Driving => "a driving episode over the flag margin",
        }
    }

    fn urdu(self) -> &'static str {
        match self {
            FlagKind::ChainBreak => "دستخط شدہ ریکارڈ کی زنجیر میں خلل",
            FlagKind::ConsistencyProofFailed => "مطابقت کا ثبوت ناکام",
            FlagKind::AttestationFailure => "شفٹ کے آغاز پر ڈیوائس کی تصدیق ناکام",
            FlagKind::TimeAnchorContradiction => "وقت کا ایسا حوالہ جو ریکارڈ سے متضاد ہے",
            FlagKind::MockLocation => "جعلی لوکیشن",
            FlagKind::ImplausibleSpeed => "دو لوکیشنز کے درمیان ناممکن رفتار",
            FlagKind::AccuracyTooGood => "لوکیشن کی درستگی جو حقیقی ہونے کے لیے حد سے زیادہ ہے",
            FlagKind::ProviderDisagreement => "GNSS اور نیٹ ورک لوکیشن میں اختلاف",
            FlagKind::UniformCn0 => "سیٹلائٹ سگنل کی یکساں طاقت",
            FlagKind::AgcDrop => "ریسیور گین میں کمی",
            FlagKind::TimeGap => "وقت میں بے وضاحت خلا",
            FlagKind::CoverageGap => "لوکیشن ریکارڈ میں خلا",
            FlagKind::StaleSampler => "لوکیشن ریکارڈنگ کا خاموش یا پرانا ہونا",
            FlagKind::PermissionChange => "ایپ کی اجازتوں میں تبدیلی",
            FlagKind::LocationSettingChange => "فون کی لوکیشن سیٹنگ میں تبدیلی",
            FlagKind::ContradictedCrossing => "ایسا حد عبور جسے دوسرا ثبوت جھٹلاتا ہے",
            FlagKind::ShiftCapPassed => "ڈیوٹی شفٹ کی حد سے آگے چلی گئی",
            FlagKind::NoSelfie => "مطلوبہ سیلفی کے بغیر ڈیوٹی کا دن",
            FlagKind::FuelBundle => "ایندھن کے شواہد کا مجموعہ",
            FlagKind::Driving => "ڈرائیونگ کا واقعہ جو حد سے زیادہ ہے",
        }
    }
}

/// Hard or soft; both reach the employer with the confirm option (UR-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Grade {
    Hard,
    Soft,
}

/// The grade table of ADR-010 D7 plus INT-33 and D-19. Total over kind and level.
pub const fn grade(kind: FlagKind, level: IntegrityLevel) -> Grade {
    match kind {
        FlagKind::ChainBreak | FlagKind::ConsistencyProofFailed | FlagKind::TimeAnchorContradiction => Grade::Hard,
        FlagKind::MockLocation => match level {
            IntegrityLevel::Hardware => Grade::Hard,
            _ => Grade::Soft,
        },
        // D-19: a device that was L-none or L-software since enrolment does not fail hard.
        FlagKind::AttestationFailure => match level {
            IntegrityLevel::Hardware | IntegrityLevel::Unlocked => Grade::Hard,
            _ => Grade::Soft,
        },
        _ => Grade::Soft,
    }
}

/// One observed condition with the records that show it. There is no driver-explanation field (MOV-033).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub kind: FlagKind,
    pub at: Timestamp,
    pub level: IntegrityLevel,
    pub evidence: Vec<RecordId>,
}

impl Observation {
    pub fn new(kind: FlagKind, at: Timestamp, level: IntegrityLevel, evidence: Vec<RecordId>) -> Self {
        Self { kind, at, level, evidence }
    }
}

/// One duty day as FACE-11 check records show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DutyDay {
    pub day_start: Timestamp,
    pub selfie_required: bool,
    /// The duty-start record, the evidence of a gap.
    pub punch: RecordId,
    pub selfie: Option<RecordId>,
}

/// FACE-21: one `NoSelfie` observation per required day without a selfie.
pub fn no_selfie_observations(days: &[DutyDay], level: IntegrityLevel) -> Vec<Observation> {
    days.iter()
        .filter(|d| d.selfie_required && d.selfie.is_none())
        .map(|d| Observation::new(FlagKind::NoSelfie, d.day_start, level, vec![d.punch]))
        .collect()
}

/// Lifecycle states of a flag (in memory only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Raised;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Confirmed;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deducted;

/// A flag in lifecycle state `S`. Fields are private: a flag is made only by the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flag<S> {
    kind: FlagKind,
    grade: Grade,
    level: IntegrityLevel,
    at: Timestamp,
    evidence: Vec<RecordId>,
    confirmed: Option<(DeviceId, Timestamp)>,
    _state: PhantomData<S>,
}

impl<S> Flag<S> {
    pub fn kind(&self) -> FlagKind {
        self.kind
    }
    pub fn grade(&self) -> Grade {
        self.grade
    }
    /// The integrity level current when the records were made (INT-04).
    pub fn level(&self) -> IntegrityLevel {
        self.level
    }
    pub fn at(&self) -> Timestamp {
        self.at
    }
    pub fn evidence(&self) -> &[RecordId] {
        &self.evidence
    }

    fn into_state<T>(self) -> Flag<T> {
        Flag {
            kind: self.kind,
            grade: self.grade,
            level: self.level,
            at: self.at,
            evidence: self.evidence,
            confirmed: self.confirmed,
            _state: PhantomData,
        }
    }
}

/// What the employer sees for a raised flag: the evidence and the confirm-deduction option.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfirmPrompt<'a> {
    pub kind: FlagKind,
    pub grade: Grade,
    pub evidence: &'a [RecordId],
}

impl Flag<Raised> {
    /// Every flag, hard or soft, offers the employer the confirm option (UR-10).
    pub fn employer_prompt(&self) -> ConfirmPrompt<'_> {
        ConfirmPrompt { kind: self.kind, grade: self.grade, evidence: &self.evidence }
    }

    /// The employer's device confirms; only this step leads to a deduction.
    pub fn confirm(mut self, by: DeviceId, at: Timestamp) -> Flag<Confirmed> {
        self.confirmed = Some((by, at));
        self.into_state()
    }
}

/// Plain-explanation language for the driver after confirmation (WF-33).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    Urdu,
}

/// What the driver receives once the employer confirmed: the evidence and a plain explanation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverNotice {
    pub evidence: Vec<RecordId>,
    pub explanation: String,
}

/// One deduction entry for the pay ledger, referencing the flag's evidence bundle (FUEL-013).
/// Only `Flag<Confirmed>::deduct` makes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeductionEntry {
    pub kind: FlagKind,
    pub bundle: Vec<RecordId>,
    pub amount: Money,
    pub confirmed_by: DeviceId,
    pub confirmed_at: Timestamp,
}

impl Flag<Confirmed> {
    pub fn confirmed_by(&self) -> Option<DeviceId> {
        self.confirmed.map(|(d, _)| d)
    }

    pub fn driver_notice(&self, language: Language) -> DriverNotice {
        let explanation = match language {
            Language::English => format!(
                "Your employer confirmed a flag for {}. The evidence is attached.",
                self.kind.english()
            ),
            Language::Urdu => format!(
                "آپ کے آجر نے اس کی تصدیق کی ہے: {}۔ ثبوت ساتھ منسلک ہے۔",
                self.kind.urdu()
            ),
        };
        DriverNotice { evidence: self.evidence.clone(), explanation }
    }

    /// The confirmation writes one deduction entry; a non-positive amount is refused.
    pub fn deduct(self, amount: Money) -> Result<(Flag<Deducted>, DeductionEntry), FlagError> {
        if amount.minor() <= 0 {
            return Err(FlagError::AmountNotPositive);
        }
        let (confirmed_by, confirmed_at) = self.confirmed.ok_or(FlagError::NotConfirmed)?;
        let entry = DeductionEntry {
            kind: self.kind,
            bundle: self.evidence.clone(),
            amount,
            confirmed_by,
            confirmed_at,
        };
        Ok((self.into_state(), entry))
    }
}

/// The one engine. Board, grid, pay and evidence packages all call `evaluate`; there is no second path.
#[derive(Clone, Copy, Debug)]
pub struct FlagEngine {
    host: Host,
}

impl FlagEngine {
    /// The driver's phone gets no engine (INT-12).
    pub fn new(host: Host) -> Result<Self, FlagError> {
        match host {
            Host::Driver => Err(FlagError::DriverDevice),
            Host::Employer | Host::Server => Ok(Self { host }),
        }
    }

    pub fn host(&self) -> Host {
        self.host
    }

    /// Deterministic: the same observations give the same flags in the same order, on any host.
    /// Duplicates (same kind, time and evidence) raise one flag. Raising changes nothing else (PRV-012).
    pub fn evaluate(&self, observations: &[Observation]) -> Result<Vec<Flag<Raised>>, FlagError> {
        let mut flags = Vec::with_capacity(observations.len());
        for o in observations {
            if o.evidence.is_empty() {
                return Err(FlagError::NoEvidence);
            }
            flags.push(Flag {
                kind: o.kind,
                grade: grade(o.kind, o.level),
                level: o.level,
                at: o.at,
                evidence: o.evidence.clone(),
                confirmed: None,
                _state: PhantomData,
            });
        }
        flags.sort_by(|a, b| {
            (a.at, a.kind, &a.evidence, a.level).cmp(&(b.at, b.kind, &b.evidence, b.level))
        });
        flags.dedup_by(|a, b| (a.at, a.kind, &a.evidence, a.level) == (b.at, b.kind, &b.evidence, b.level));
        Ok(flags)
    }
}
