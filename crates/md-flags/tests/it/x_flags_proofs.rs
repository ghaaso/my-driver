//! R1 tests of md-x-flags-proofs: the evidence package carries and checks its Merkle proofs.

use md_flags::engine::{FlagEngine, FlagKind, Host, IntegrityLevel as L, Observation};
use md_flags::packages::{Anchors, EvidencePackage, PackageError, Proofs, RecordProof};
use md_records::chain::Hash;
use md_records::merkle::{consistency_proof, inclusion_proof, leaf_hash, root, verify_inclusion, TreeHead};
use md_types::ids::{DeviceId, EventId, RecordId, Seq};
use md_types::time::Timestamp;

fn bytes(i: usize) -> Vec<u8> {
    format!("record-{i}").into_bytes()
}
fn leaves(n: usize) -> Vec<Hash> {
    (0..n).map(|i| leaf_hash(&bytes(i))).collect()
}
fn head(all: &[Hash]) -> TreeHead {
    TreeHead { size: all.len() as u64, root: root(all) }
}

/// Proofs for the first `k` leaves of a five-leaf tree; the employer holds the three-leaf head.
pub fn proofs_for(k: usize) -> Proofs {
    let all = leaves(5);
    Proofs {
        records: (0..k)
            .map(|i| RecordProof { leaf: bytes(i), index: i as u64, path: inclusion_proof(&all, i as u64).unwrap() })
            .collect(),
        head: head(&all),
        employer_head: head(&all[..3]),
        consistency: consistency_proof(&all, 3).unwrap(),
    }
}

fn package(proofs: Proofs) -> Result<EvidencePackage, PackageError> {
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

/// For every tree size 1 to 17 and every leaf, the generated inclusion proof verifies, and a wrong leaf, index or root fails.
#[test]
fn flags_proofs_inv_001() {
    for n in 1..=17usize {
        let all = leaves(n);
        let h = head(&all);
        for (i, l) in all.iter().enumerate() {
            let p = inclusion_proof(&all, i as u64).unwrap();
            assert!(verify_inclusion(*l, i as u64, h, &p).is_ok(), "n={n} i={i}");
            assert!(verify_inclusion(leaf_hash(b"other"), i as u64, h, &p).is_err());
            assert!(verify_inclusion(*l, (i as u64 + 1) % n as u64, h, &p).is_err() || n == 1);
            assert!(verify_inclusion(*l, n as u64, h, &p).is_err());
            let bad = TreeHead { size: h.size, root: leaf_hash(b"root") };
            assert!(verify_inclusion(*l, i as u64, bad, &p).is_err());
        }
    }
}

/// A valid package passes verify.
#[test]
fn flags_proofs_inv_002() {
    assert_eq!(package(proofs_for(2)).unwrap().verify(), Ok(()));
}

/// A package with one altered record fails verify.
#[test]
fn flags_proofs_inv_003() {
    let mut p = proofs_for(2);
    p.records[1].leaf = b"altered".to_vec();
    assert_eq!(package(p).unwrap_err(), PackageError::BadInclusion);
}

/// A package whose consistency proof does not link its two heads fails verify.
#[test]
fn flags_proofs_inv_004() {
    let mut p = proofs_for(2);
    p.employer_head = head(&leaves(4)[..2].iter().map(|_| leaf_hash(b"fork")).collect::<Vec<_>>());
    assert_eq!(package(p).unwrap_err(), PackageError::BadConsistency);
    let mut p = proofs_for(2);
    p.consistency.clear();
    assert_eq!(package(p).unwrap_err(), PackageError::BadConsistency);
}

/// A package missing any inclusion proof fails verify.
#[test]
fn flags_proofs_inv_005() {
    let mut p = proofs_for(2);
    p.records.pop();
    assert_eq!(package(p).unwrap_err(), PackageError::MissingProof);
    let mut p = proofs_for(2);
    p.records[0].path.clear();
    assert_eq!(package(p).unwrap_err(), PackageError::MissingProof);
    assert_eq!(package(proofs_for(0)).unwrap_err(), PackageError::MissingProof);
}
