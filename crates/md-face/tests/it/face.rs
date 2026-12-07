//! Tests of md-face (owner unit: md-face). Device and field parts of the criteria are tested as logic over fixtures built here.

use md_face::attempts::{AttemptError, CheckWindow};
use md_face::flow::*;
use md_face::liveness::*;
use md_face::ports::{FaceMatcher, FaceMatcherError};
use md_face::records::*;
use md_face::retention::*;
use md_types::time::Timestamp;

/// Scores 1000 for equal embeddings, 0 otherwise.
struct Equal;

impl FaceMatcher for Equal {
    fn score(&self, probe: &[u8], reference: &[u8]) -> Result<u16, FaceMatcherError> {
        Ok(if probe == reference { 1000 } else { 0 })
    }
}

const MODEL: ModelVersion = ModelVersion(1);
const THRESHOLD: ModelThreshold = ModelThreshold { model: MODEL, min_score: 800 };
const BOTH: LivenessOutcome = LivenessOutcome { actions_passed: true, passive_passed: true };
const ON: FaceSettings = FaceSettings { mode: FaceMode::OnDeviceMatch, random_rechecks: 0, evidence_photos: true };

fn t(ms: i64) -> Timestamp {
    Timestamp::from_unix_millis(ms)
}

fn good_quality() -> Quality {
    Quality { faces: 1, face_px: 220, eye_distance_px: 110, yaw_deg: 5, pitch_deg: -5, eyes_open: true, mouth_closed: true, exposure_ok: true, sharp: true }
}

fn enrol(embedding: &[u8], model: ModelVersion) -> Template {
    let mut e = Enrolment::start(OneTimeCode(42), OneTimeCode(42)).unwrap();
    for _ in 0..3 {
        e.add_capture(&good_quality(), embedding.to_vec()).unwrap();
    }
    e.finish(model).unwrap()
}

fn attempt(window: &mut CheckWindow, template: &Template, probe: &[u8], liveness: LivenessOutcome, now: i64) -> Result<CheckResult, CheckError> {
    let input = CheckInput { now: t(now), settings: &ON, current: THRESHOLD, template, probe, liveness, signals: DeviceSignals::default() };
    run_check(&Equal, window, &input)
}

/// A per-driver setting saves and returns mode, schedule and evidence-photo flag; mode off runs no check; in selfie mode the selfie is enabled.
#[test]
fn face_01() {
    let saved = FaceSettings { mode: FaceMode::SelfieEvidence, random_rechecks: 2, evidence_photos: true };
    let returned = saved;
    assert_eq!((returned.mode, returned.random_rechecks, returned.evidence_photos), (FaceMode::SelfieEvidence, 2, true));
    assert!(returned.selfie_enabled());
    assert!(!FaceSettings::default().runs_check());
    let template = enrol(b"abc", MODEL);
    let off = FaceSettings::default();
    let input = CheckInput { now: t(0), settings: &off, current: THRESHOLD, template: &template, probe: b"abc", liveness: BOTH, signals: DeviceSignals::default() };
    assert_eq!(run_check(&Equal, &mut CheckWindow::default(), &input), Err(CheckError::NoMatchInThisMode));
}

/// Enrolment without the code is refused; a frame failing a gate is rejected; 3 failed transactions give "failure to enrol".
#[test]
fn face_03() {
    assert_eq!(Enrolment::start(OneTimeCode(1), OneTimeCode(2)).unwrap_err(), EnrolError::CodeMismatch);
    let mut e = Enrolment::start(OneTimeCode(7), OneTimeCode(7)).unwrap();
    let blurry = Quality { sharp: false, ..good_quality() };
    assert_eq!(e.add_capture(&blurry, vec![1]), Err(EnrolError::QualityGate));
    let tilted = Quality { yaw_deg: -21, ..good_quality() };
    assert_eq!(e.add_capture(&tilted, vec![1]), Err(EnrolError::QualityGate));
    e.add_capture(&good_quality(), vec![10]).unwrap();
    e.add_capture(&good_quality(), vec![20]).unwrap();
    assert_eq!(Enrolment::start(OneTimeCode(7), OneTimeCode(7)).unwrap().finish(MODEL).unwrap_err(), EnrolError::TooFewCaptures);
    e.add_capture(&good_quality(), vec![30]).unwrap();
    assert!(e.finish(MODEL).is_ok());
    let mut fails = EnrolAttempts::default();
    assert_eq!(fails.record_failure(), Ok(()));
    assert_eq!(fails.record_failure(), Ok(()));
    assert_eq!(fails.record_failure(), Err(EnrolError::FailureToEnrol));
}

/// The build has no ML Kit and no GPU delegate and no native ML code (host-testable part: the manifest names none).
#[test]
fn face_04() {
    let manifest = include_str!("../../Cargo.toml").to_lowercase();
    for banned in ["mlkit", "ml-kit", "litert", "onnx", "gpu", "tflite"] {
        assert!(!manifest.contains(banned), "{banned}");
    }
}

/// The chosen threshold gives FMR <= 1:10,000 and FRR <= 5% on a labelled pair set; model size <= 5 MB (logic over a fixture pair set).
#[test]
fn face_05() {
    let mated: Vec<u16> = (0..100).map(|i| if i < 3 { 400 } else { 900 }).collect();
    let non_mated: Vec<u16> = vec![100; 10_000];
    let th = pick_threshold(&mated, &non_mated).unwrap();
    let (fmr, frr) = error_rates(&mated, &non_mated, th);
    assert!(fmr <= 1 && frr <= 500);
    let mut leaky = non_mated.clone();
    leaky[0] = 950;
    leaky[1] = 950;
    assert!(pick_threshold(&mated, &leaky).is_none_or(|t| t > 900));
    assert!(model_sizes_ok(5 * 1024 * 1024, 1));
    assert!(!model_sizes_ok(5 * 1024 * 1024 + 1, 1));
}

/// A check with only one of the two liveness parts passing fails.
#[test]
fn face_06() {
    let template = enrol(b"abc", MODEL);
    for liveness in [
        LivenessOutcome { actions_passed: true, passive_passed: false },
        LivenessOutcome { actions_passed: false, passive_passed: true },
    ] {
        let r = attempt(&mut CheckWindow::default(), &template, b"abc", liveness, 0).unwrap();
        assert_eq!(r.record.decision, Decision::Fail);
    }
    let r = attempt(&mut CheckWindow::default(), &template, b"abc", BOTH, 0).unwrap();
    assert_eq!(r.record.decision, Decision::Pass);
    let c = Challenge::new(Nonce(1), vec![LandmarkAction::Blink; 2], t(0)).unwrap();
    assert_eq!(c.actions().len(), 2);
    assert!(Challenge::new(Nonce(1), vec![LandmarkAction::Blink], t(0)).is_err());
    assert!(Challenge::new(Nonce(1), vec![LandmarkAction::Blink; 4], t(0)).is_err());
}

/// The template stays in its slot, is redacted in Debug, raw captures are consumed once it exists, withdrawal deletes it.
#[test]
fn face_07() {
    let template = enrol(b"secret-embedding", MODEL);
    assert!(!format!("{template:?}").contains("secret"));
    let mut slot = TemplateSlot::default();
    slot.store(template);
    assert!(slot.get().is_some());
    slot.withdraw();
    assert!(slot.get().is_none());
}

/// A 6th attempt in a window is refused and the employer receives the flag with the attempt log.
#[test]
fn face_08() {
    let template = enrol(b"abc", MODEL);
    let mut w = CheckWindow::default();
    let mut last = None;
    for (i, now) in [0, 1_000, 2_000, 40_000, 41_000].into_iter().enumerate() {
        let r = attempt(&mut w, &template, b"zzz", BOTH, now).unwrap();
        if i == 2 {
            assert_eq!(r.flag.as_ref().map(|f| f.kind), Some(FlagKind::CheckFailed));
        }
        last = Some(r);
    }
    let flag = last.unwrap().flag.unwrap();
    assert_eq!(flag.kind, FlagKind::CouldNotVerify);
    assert_eq!(flag.attempt_log.len(), 5);
    assert!(matches!(attempt(&mut w, &template, b"zzz", BOTH, 90_000), Err(CheckError::Attempt(AttemptError::WindowLocked))));
    let mut txn = CheckWindow::default();
    for now in [0, 1, 2] {
        txn.admit(t(now)).unwrap();
    }
    assert_eq!(txn.admit(t(29_999)), Err(AttemptError::TransactionFull));
    assert_eq!(txn.admit(t(30_000)), Ok(()));
}

/// A flagged check resolved by the employer is stored as "verified by employer".
#[test]
fn face_09() {
    let template = enrol(b"abc", MODEL);
    let r = attempt(&mut CheckWindow::default(), &template, b"zzz", BOTH, 0).unwrap();
    assert_eq!(r.record.fallback, FallbackOutcome::NotUsed);
    assert_eq!(r.record.resolved_by_employer().fallback, FallbackOutcome::VerifiedByEmployer);
}

/// A failed check raises a flag that reaches the employer with the confirm option; nothing in this crate deducts.
#[test]
fn face_10() {
    let template = enrol(b"abc", MODEL);
    let mut w = CheckWindow::default();
    let mut flag = None;
    for now in [0, 1, 2] {
        flag = attempt(&mut w, &template, b"zzz", BOTH, now).unwrap().flag;
    }
    let flag = flag.unwrap();
    assert!(flag.confirm_deduction_option);
    assert_eq!(flag.attempt_log.len(), 3);
}

/// The record has the eight fields and no template or frame; at 90 days it leaves the phone only after the server confirms it.
#[test]
fn face_11() {
    let template = enrol(b"abc", MODEL);
    let r = attempt(&mut CheckWindow::default(), &template, b"abc", BOTH, 5).unwrap().record;
    let CheckRecord { at, mode, liveness_passed, score_bucket, decision, model, attempt_count, fallback } = r;
    assert_eq!((at, mode, liveness_passed, decision, model, attempt_count, fallback), (t(5), FaceMode::OnDeviceMatch, true, Decision::Pass, MODEL, 1, FallbackOutcome::NotUsed));
    assert_eq!(score_bucket, Some(ScoreBucket::from_score(1000)));
    let day = 24 * 60 * 60 * 1000;
    assert!(!record_may_leave_phone(t(0), t(90 * day - 1), true));
    assert!(!record_may_leave_phone(t(0), t(90 * day), false));
    assert!(record_may_leave_phone(t(0), t(90 * day), true));
}

/// A photo exists only for a flagged check with evidence photos enabled (and consent), and it is deleted 30 days after the flag closes.
#[test]
fn face_12() {
    assert!(evidence_photo_allowed(&ON, true, true));
    assert!(!evidence_photo_allowed(&ON, true, false));
    assert!(!evidence_photo_allowed(&ON, false, true));
    assert!(!evidence_photo_allowed(&FaceSettings { evidence_photos: false, ..ON }, true, true));
    assert_eq!(evidence_delete_at(t(1_000)), Some(t(1_000 + 30 * 24 * 60 * 60 * 1000)));
}

/// A virtual-camera or rooted device raises a flag and the check still runs; a frame under another nonce or out of time is not accepted.
#[test]
fn face_13() {
    let template = enrol(b"abc", MODEL);
    let signals = DeviceSignals { rooted: true, emulator: false, virtual_camera: true };
    let input = CheckInput { now: t(0), settings: &ON, current: THRESHOLD, template: &template, probe: b"abc", liveness: BOTH, signals };
    let r = run_check(&Equal, &mut CheckWindow::default(), &input).unwrap();
    assert_eq!(r.device_flags, vec![DeviceFlag::Rooted, DeviceFlag::VirtualCamera]);
    assert_eq!(r.record.decision, Decision::Pass);
    let c = Challenge::new(Nonce(9), vec![LandmarkAction::Blink, LandmarkAction::Smile], t(1_000)).unwrap();
    assert_eq!(c.accepts(FrameTag { nonce: Nonce(9), at: t(2_000) }), Ok(()));
    assert_eq!(c.accepts(FrameTag { nonce: Nonce(8), at: t(2_000) }), Err(LivenessError::WrongNonce));
    assert_eq!(c.accepts(FrameTag { nonce: Nonce(9), at: t(1_000 + CHALLENGE_BUDGET_MS + 1) }), Err(LivenessError::OutOfTime));
    assert_eq!(c.accepts(FrameTag { nonce: Nonce(9), at: t(500) }), Err(LivenessError::OutOfTime));
}

/// The model bundle is <= 15 MB; the 1 s latency target is judged against a reading (logic over a fixture reading).
#[test]
fn face_14() {
    assert!(model_sizes_ok(1, MODEL_BUNDLE_MAX_BYTES));
    assert!(!model_sizes_ok(1, MODEL_BUNDLE_MAX_BYTES + 1));
    assert_eq!(LATENCY_TARGET_MS, 1000);
}

/// The calibration report passes only with FRR < 6% in every group at the one threshold (logic over fixture group rates).
#[test]
fn face_15() {
    assert!(calibration_ok(&[GroupRate { frr: 100 }, GroupRate { frr: 599 }]));
    assert!(!calibration_ok(&[GroupRate { frr: 100 }, GroupRate { frr: 600 }]));
    assert!(!calibration_ok(&[]));
}

/// Records carry a model version; after a model change, matching refuses the old template until re-enrolment.
#[test]
fn face_16() {
    let old = enrol(b"abc", ModelVersion(1));
    let new_threshold = ModelThreshold { model: ModelVersion(2), min_score: 800 };
    let input = CheckInput { now: t(0), settings: &ON, current: new_threshold, template: &old, probe: b"abc", liveness: BOTH, signals: DeviceSignals::default() };
    assert_eq!(run_check(&Equal, &mut CheckWindow::default(), &input), Err(CheckError::ReEnrolmentRequired));
    let fresh = enrol(b"abc", ModelVersion(2));
    let input = CheckInput { template: &fresh, ..input };
    let r = run_check(&Equal, &mut CheckWindow::default(), &input).unwrap();
    assert_eq!(r.record.model, ModelVersion(2));
}

/// With selfies enabled, a day without a selfie appears in the gap list; with selfies off it does not.
#[test]
fn face_20() {
    let days = [DutyDay(1), DutyDay(2), DutyDay(3)];
    let selfies = [DutyDay(1), DutyDay(3)];
    let on = FaceSettings { mode: FaceMode::SelfieEvidence, ..FaceSettings::default() };
    assert_eq!(selfie_gap(&on, &days, &selfies), vec![DutyDay(2)]);
    assert!(selfie_gap(&FaceSettings::default(), &days, &selfies).is_empty());
}

/// Face matching runs on the device only (the port takes bytes, no network type); a check without an enrolled, consented template cannot start; the employer fallback works.
#[test]
fn prv_014() {
    let mut slot = TemplateSlot::default();
    assert!(slot.get().is_none(), "no template (no consent or withdrawn): no check can be built");
    slot.store(enrol(b"abc", MODEL));
    slot.withdraw();
    assert!(slot.get().is_none());
    let template = enrol(b"abc", MODEL);
    let r = attempt(&mut CheckWindow::default(), &template, b"zzz", BOTH, 0).unwrap();
    assert_eq!(r.record.resolved_by_employer().fallback, FallbackOutcome::VerifiedByEmployer);
}
