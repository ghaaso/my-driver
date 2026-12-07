//! R1 tests of md-x-flags-binding: a flagged record is bound to the leaf its proof reaches.

use md_flags::engine::{FlagEngine, FlagKind, Host, IntegrityLevel as L, Observation};
use md_flags::packages::{Anchors, EvidencePackage, PackageError, RecordProof};
use md_records::merkle::inclusion_proof;
use md_types::ids::{DeviceId, EventId, RecordId, Seq};
use md_types::time::Timestamp;

use crate::x_flags_proofs::{envelope, leaves, proofs_for};

fn package(proofs: md_flags::packages::Proofs) -> Result<EvidencePackage, PackageError> {
    let rec = |n: u64| RecordId::new(DeviceId::from_u128(7), Seq::new(n));
    let at = Timestamp::from_unix_millis(5000);
    let flag = FlagEngine::new(Host::Employer)
        .unwrap()
        .evaluate(&[Observation::new(FlagKind::MockLocation, at, L::Hardware, vec![rec(1), rec(2)])])
        .unwrap()
        .remove(0);
    let anchors = Anchors { before: Timestamp::from_unix_millis(4000), after: Timestamp::from_unix_millis(6000) };
    EvidencePackage::for_flag(EventId::from_u128(1), &flag, anchors, proofs)
}

/// A valid package, each entry carrying its record's envelope, passes verify.
#[test]
fn flags_binding_inv_001() {
    assert_eq!(package(proofs_for(2)).unwrap().verify(), Ok(()));
}

/// A package pairing a flagged record with another record's real leaf and valid inclusion proof fails verify.
#[test]
fn flags_binding_inv_002() {
    let mut p = proofs_for(2);
    // Flagged record 2 is paired with record 4's real envelope, index and audit path (all valid in the tree).
    p.records[1] = RecordProof {
        envelope: envelope(4, 0).encode().unwrap(),
        index: 3,
        path: inclusion_proof(&leaves(5), 3).unwrap(),
    };
    assert_eq!(package(p).unwrap_err(), PackageError::RecordMismatch);
}

/// An entry whose envelope's RecordId differs from the flagged id fails verify.
#[test]
fn flags_binding_inv_003() {
    let mut p = proofs_for(2);
    p.records.swap(0, 1);
    assert_eq!(package(p).unwrap_err(), PackageError::RecordMismatch);
    let mut p = proofs_for(2);
    p.records[0].envelope = b"not an envelope".to_vec();
    assert_eq!(package(p).unwrap_err(), PackageError::BadEnvelope);
}
