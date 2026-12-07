//! R1 tests of md-flags-engine. Timestamps are fixtures; the engine itself never reads a clock.

use md_flags::engine::{
    grade, no_selfie_observations, DutyDay, FlagEngine, FlagError, FlagKind, Grade, Host, IntegrityLevel as L,
    Language, Observation,
};
use md_types::ids::{DeviceId, RecordId, Seq};
use md_types::money::Money;
use md_types::time::Timestamp;

fn rec(n: u64) -> RecordId {
    RecordId::new(DeviceId::from_u128(7), Seq::new(n))
}
fn at(n: i64) -> Timestamp {
    Timestamp::from_unix_millis(n * 60_000)
}
fn obs(kind: FlagKind, level: L, n: u64) -> Observation {
    Observation::new(kind, at(n as i64), level, vec![rec(n)])
}
fn employer() -> FlagEngine {
    FlagEngine::new(Host::Employer).unwrap()
}

/// Coverage gaps, a stale sampler, permission or setting changes, contradicted crossings, a passed shift cap and mock fixes each raise one flag to the employer; no driver explanation field.
#[test]
fn mov_033() {
    let kinds = [
        FlagKind::CoverageGap,
        FlagKind::StaleSampler,
        FlagKind::PermissionChange,
        FlagKind::LocationSettingChange,
        FlagKind::ContradictedCrossing,
        FlagKind::ShiftCapPassed,
        FlagKind::MockLocation,
    ];
    for (i, k) in kinds.into_iter().enumerate() {
        let flags = employer().evaluate(&[obs(k, L::Software, i as u64 + 1)]).unwrap();
        assert_eq!(flags.len(), 1, "{k:?}");
        assert_eq!(flags[0].kind(), k);
        assert!(!flags[0].employer_prompt().evidence.is_empty());
    }
    // The flag type has no explanation field to set; the only text is the generated notice after confirmation.
}

/// The same fixture records give identical flags and grades on the employer phone and the server; the driver's phone has no engine.
#[test]
fn int_12() {
    let input: Vec<_> = FlagKind::ALL.iter().enumerate().map(|(i, k)| obs(*k, L::Hardware, i as u64 + 1)).collect();
    let a = FlagEngine::new(Host::Employer).unwrap().evaluate(&input).unwrap();
    let b = FlagEngine::new(Host::Server).unwrap().evaluate(&input).unwrap();
    assert_eq!(a, b);
    let hard: Vec<_> = a.iter().filter(|f| f.grade() == Grade::Hard).map(|f| f.kind()).collect();
    assert_eq!(
        hard,
        [
            FlagKind::ChainBreak,
            FlagKind::ConsistencyProofFailed,
            FlagKind::AttestationFailure,
            FlagKind::TimeAnchorContradiction,
            FlagKind::MockLocation
        ]
    );
    assert_eq!(FlagEngine::new(Host::Driver).unwrap_err(), FlagError::DriverDevice);
}

/// Board, pay and evidence package take their flags from the one engine and show identical flags for the same input.
#[test]
fn int_32() {
    let input = vec![obs(FlagKind::TimeGap, L::None, 3), obs(FlagKind::ChainBreak, L::None, 1)];
    let engine = employer();
    let (board, pay, package) = (
        engine.evaluate(&input).unwrap(),
        engine.evaluate(&input).unwrap(),
        FlagEngine::new(Host::Server).unwrap().evaluate(&input).unwrap(),
    );
    assert_eq!(board, pay);
    assert_eq!(pay, package);
}

/// A mock fix raises the flag, hard on L-hardware and soft otherwise, with the confirm option; no deduction posts without confirmation.
#[test]
fn int_33() {
    for (level, expected) in [(L::Hardware, Grade::Hard), (L::Unlocked, Grade::Soft), (L::Software, Grade::Soft), (L::None, Grade::Soft)] {
        let flags = employer().evaluate(&[obs(FlagKind::MockLocation, level, 1)]).unwrap();
        assert_eq!(flags[0].grade(), expected);
        assert_eq!(flags[0].level(), level);
        assert_eq!(flags[0].employer_prompt().grade, expected);
    }
    assert_eq!(grade(FlagKind::MockLocation, L::Hardware), Grade::Hard);
}

/// A confirmation writes one deduction entry referencing the bundle; none exists before a confirmation.
#[test]
fn fuel_013() {
    let o = Observation::new(FlagKind::FuelBundle, at(5), L::Hardware, vec![rec(1), rec(2)]);
    let raised = employer().evaluate(&[o]).unwrap().remove(0);
    let prompt = raised.employer_prompt();
    assert_eq!(prompt.evidence, &[rec(1), rec(2)]);
    let confirmed = raised.confirm(DeviceId::from_u128(99), at(6));
    assert_eq!(confirmed.confirmed_by(), Some(DeviceId::from_u128(99)));
    assert_eq!(confirmed.clone().deduct(Money::from_minor(0)).unwrap_err(), FlagError::AmountNotPositive);
    let (_, entry) = confirmed.deduct(Money::from_minor(25_000)).unwrap();
    assert_eq!(entry.bundle, vec![rec(1), rec(2)]);
    assert_eq!(entry.amount, Money::from_minor(25_000));
    assert_eq!(entry.confirmed_at, at(6));
}

/// With selfies required, a duty day without a selfie raises one `no selfie` flag.
#[test]
fn face_21() {
    let days = [
        DutyDay { day_start: at(0), selfie_required: true, punch: rec(1), selfie: None },
        DutyDay { day_start: at(1440), selfie_required: true, punch: rec(2), selfie: Some(rec(3)) },
        DutyDay { day_start: at(2880), selfie_required: false, punch: rec(4), selfie: None },
    ];
    let flags = employer().evaluate(&no_selfie_observations(&days, L::Hardware)).unwrap();
    assert_eq!(flags.len(), 1);
    assert_eq!(flags[0].kind(), FlagKind::NoSelfie);
    assert_eq!(flags[0].evidence(), &[rec(1)]);
}

/// Each flag type reaches the employer with evidence and the confirm option; no deduction until confirmation; afterwards the driver gets the evidence and a plain explanation in English or Urdu.
#[test]
fn wf_33() {
    for (i, k) in FlagKind::ALL.iter().enumerate() {
        let raised = employer().evaluate(&[obs(*k, L::Hardware, i as u64 + 1)]).unwrap().remove(0);
        assert_eq!(raised.employer_prompt().evidence, raised.evidence());
        let confirmed = raised.confirm(DeviceId::from_u128(1), at(100));
        let en = confirmed.driver_notice(Language::English);
        let ur = confirmed.driver_notice(Language::Urdu);
        assert_eq!(en.evidence, confirmed.evidence());
        assert!(en.explanation.is_ascii() && !en.explanation.is_empty());
        assert!(!ur.explanation.is_ascii());
        assert_eq!(ur.evidence, en.evidence);
    }
}

/// A raised flag changes no pay, score or status without a human step: raising is pure, needs evidence, and a deduction exists only through confirm.
#[test]
fn prv_012() {
    let input = vec![obs(FlagKind::ShiftCapPassed, L::Hardware, 1)];
    let engine = employer();
    assert_eq!(engine.evaluate(&input).unwrap(), engine.evaluate(&input).unwrap());
    let empty = Observation::new(FlagKind::TimeGap, at(1), L::None, vec![]);
    assert_eq!(engine.evaluate(&[empty]).unwrap_err(), FlagError::NoEvidence);
    // `Flag<Raised>` has no `deduct`; the compiler enforces that `confirm` comes first.
}

/// Board, grid and pay show identical flags for the same input, in a stable order, with duplicates raised once.
#[test]
fn g_39() {
    let a = obs(FlagKind::TimeGap, L::None, 2);
    let b = obs(FlagKind::AgcDrop, L::None, 1);
    let forward = employer().evaluate(&[a.clone(), b.clone(), a.clone()]).unwrap();
    let reverse = employer().evaluate(&[b, a]).unwrap();
    assert_eq!(forward.len(), 2);
    assert_eq!(forward, reverse);
}
