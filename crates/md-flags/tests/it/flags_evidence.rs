//! R1 tests of md-flags-evidence. md-flags has no Clock port: every time is a fixture passed in.

use md_flags::citations::{CitationError, Citations, EvidenceKind};
use md_flags::digest::{needs_attention, DigestEntry};
use md_flags::engine::{FlagEngine, FlagKind, Grade, Host, IntegrityLevel as L, Observation};
use md_flags::evidence_gap::{gap_report, CloseEvent, Party, Subject, DEFAULT_GAP_DAYS};
use md_flags::packages::{day_evidence, Anchors, DayEvidence, DayItem, EvidencePackage, PackageError};
use md_types::ids::{DeviceId, EventId, RecordId, Seq};
use md_types::money::Money;
use md_types::time::Timestamp;

const DAY: i64 = 86_400_000;

fn rec(n: u64) -> RecordId {
    RecordId::new(DeviceId::from_u128(7), Seq::new(n))
}
fn ev(n: u128) -> EventId {
    EventId::from_u128(n)
}
fn t(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}
fn raised(kind: FlagKind, level: L, at: i64) -> md_flags::engine::Flag<md_flags::engine::Raised> {
    let engine = FlagEngine::new(Host::Employer).unwrap();
    engine.evaluate(&[Observation::new(kind, t(at), level, vec![rec(1), rec(2)])]).unwrap().remove(0)
}
fn anchors(at: i64) -> Anchors {
    Anchors { before: t(at - 1000), after: t(at + 1000) }
}

/// The evidence package of section 2.11 is produced for every flag, verifiable offline by either app or a third party, and sent to the driver on deduction.
#[test]
fn int_13() {
    for kind in FlagKind::ALL {
        let f = raised(kind, L::Hardware, 5000);
        let p = EvidencePackage::for_flag(ev(1), &f, anchors(5000), crate::x_flags_proofs::proofs_for(2)).unwrap();
        assert_eq!(p.verify(), Ok(()), "{kind:?}");
        assert!(!p.sent_to_driver);
        assert_eq!(p.records, [rec(1), rec(2)]);
    }
    // A tampered package fails offline.
    let f = raised(FlagKind::MockLocation, L::Hardware, 5000);
    let mut p = EvidencePackage::for_flag(ev(1), &f, anchors(5000), crate::x_flags_proofs::proofs_for(2)).unwrap();
    p.grade = Grade::Soft;
    assert_eq!(p.verify(), Err(PackageError::GradeMismatch));
    p.grade = Grade::Hard;
    p.records.clear();
    assert_eq!(p.verify(), Err(PackageError::NoEvidence));
    // The driver's copy exists once the deduction is confirmed.
    let (deducted, _entry) = f.confirm(DeviceId::from_u128(9), t(6000)).deduct(Money::from_minor(500)).unwrap();
    let copy = EvidencePackage::for_deduction(ev(1), &deducted, anchors(5000), crate::x_flags_proofs::proofs_for(2)).unwrap();
    assert!(copy.sent_to_driver);
    assert_eq!(copy.verify(), Ok(()));
}

/// The query for a fixture day returns all five lists.
#[test]
fn int_31() {
    let item = |n: u64, at: i64| DayItem { id: rec(n), at: t(at) };
    let all = DayEvidence {
        records: vec![item(2, DAY + 20), item(1, DAY + 10), item(9, 5)],
        verdicts: vec![item(3, DAY + 30), item(10, 2 * DAY)],
        mock_flags: vec![item(4, DAY + 40)],
        crossings: vec![item(5, DAY + 50)],
        corrections: vec![item(6, DAY + 60), item(11, DAY - 1)],
    };
    let day = day_evidence(&all, t(DAY), t(2 * DAY));
    assert_eq!(day.records, [item(1, DAY + 10), item(2, DAY + 20)]);
    assert_eq!(day.verdicts, [item(3, DAY + 30)]);
    assert_eq!(day.mock_flags, [item(4, DAY + 40)]);
    assert_eq!(day.crossings, [item(5, DAY + 50)]);
    assert_eq!(day.corrections, [item(6, DAY + 60)]);
}

/// A day closed offline stores a close event listing the pending evidence.
#[test]
fn wf_30() {
    let close = CloseEvent::close(Subject::Day(ev(1)), t(DAY), vec![ev(10), ev(11)]);
    assert_eq!(close.pending, [ev(10), ev(11)]);
    assert_eq!(close.closed_at, t(DAY));
    assert_eq!(close.without(&[ev(10)]).pending, [ev(11)]);
}

/// An item pending 3 days after close appears for both parties; one pending 1 day does not.
#[test]
fn wf_31() {
    let three = CloseEvent::close(Subject::Day(ev(1)), t(0), vec![ev(10)]);
    let one = CloseEvent::close(Subject::Errand(ev(2)), t(2 * DAY), vec![ev(11)]);
    let none = CloseEvent::close(Subject::Instance(ev(3)), t(0), vec![]);
    let report = gap_report(&[three.clone(), one, none], t(3 * DAY), DEFAULT_GAP_DAYS);
    for party in [Party::Employer, Party::Driver] {
        let seen = report.visible_to(party);
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].subject, three.subject);
    }
    // Exactly N days is not yet "more than N days".
    let edge = CloseEvent::close(Subject::Day(ev(4)), t(DAY), vec![ev(12)]);
    assert!(gap_report(&[edge], t(3 * DAY), 2).gaps().is_empty());
}

/// A delete of evidence cited by an open flag is refused for both parties; a face-check photo is deleted 30 days after its flag closes.
#[test]
fn wf_32() {
    let mut c = Citations::new();
    c.cite(ev(1), &[rec(1), rec(2)]);
    let now = t(100 * DAY);
    for party in [Party::Employer, Party::Driver] {
        for kind in [EvidenceKind::FaceCheckPhoto, EvidenceKind::Other] {
            assert_eq!(c.check_delete(party, rec(1), kind, now), Err(CitationError::Cited));
        }
    }
    assert_eq!(c.close(ev(9), now), Err(CitationError::UnknownFlag));
    c.close(ev(1), t(10 * DAY)).unwrap();
    let photo = |c: &Citations, at| c.check_delete(Party::Employer, rec(1), EvidenceKind::FaceCheckPhoto, at);
    assert_eq!(photo(&c, t(40 * DAY - 1)), Err(CitationError::Cited));
    assert_eq!(photo(&c, t(40 * DAY)), Ok(()));
    // Selfies and other evidence stay kept even after the flag closes.
    assert_eq!(c.check_delete(Party::Driver, rec(1), EvidenceKind::Other, t(400 * DAY)), Err(CitationError::Cited));
    // Uncited records delete freely.
    assert_eq!(c.check_delete(Party::Driver, rec(77), EvidenceKind::Other, now), Ok(()));
    // A photo cited by a second, still open flag stays.
    c.cite(ev(2), &[rec(1)]);
    assert_eq!(photo(&c, t(400 * DAY)), Err(CitationError::Cited));
}

/// The digest for a day lists exactly the open flags of that day.
#[test]
fn wf_34() {
    let entry = |id: u128, kind, grade, at, open| DigestEntry { id: ev(id), kind, grade, at: t(at), open };
    let entries = [
        entry(1, FlagKind::TimeGap, Grade::Soft, DAY + 500, true),
        entry(2, FlagKind::ChainBreak, Grade::Hard, DAY + 900, true),
        entry(3, FlagKind::CoverageGap, Grade::Soft, DAY + 100, false), // closed
        entry(4, FlagKind::TimeGap, Grade::Soft, DAY - 1, true),        // day before
        entry(5, FlagKind::TimeGap, Grade::Soft, 2 * DAY, true),        // day after
    ];
    let d = needs_attention(&entries, t(DAY), t(2 * DAY));
    assert_eq!(d.hard.iter().map(|e| e.id).collect::<Vec<_>>(), [ev(2)]);
    assert_eq!(d.soft.iter().map(|e| e.id).collect::<Vec<_>>(), [ev(1)]);
    assert_eq!(d.len(), 2);
    assert!(needs_attention(&entries, t(5 * DAY), t(6 * DAY)).is_empty());
}
