//! Owner unit: md-x-integrity-chain. RFC 5280 6.1.4 issuer checks on the attestation chain.

use crate::integrity::{Alg, CertSpec, FAR, Kd, Key, KeyUsageSpec, cert, now, pki, run};
use md_integrity::attestation::AttestationError;

/// Root -> inter -> leaf with the given inter and root key usage / path length.
fn chain(root_ku: KeyUsageSpec, root_path: Option<u64>, inter_ku: KeyUsageSpec) -> Result<(), AttestationError> {
    let _ = now();
    let (rk, ik, lk) = (Key { alg: Alg::Rsa, secret: 0 }, Key { alg: Alg::EcP256, secret: 2 }, Key { alg: Alg::EcP256, secret: 3 });
    let spec = |serial, issuer, subject, key, ca, key_usage, path_len, kd| CertSpec { serial, issuer, subject, subject_key: key, ca, key_description: kd, not_after: FAR, key_usage, path_len };
    let root = cert(&spec(1, "Root", "Root", &rk, true, root_ku, root_path, None), &rk);
    let inter = cert(&spec(2, "Root", "Inter", &ik, true, inter_ku, None, None), &rk);
    let leaf = cert(&spec(3, "Inter", "Leaf", &lk, false, KeyUsageSpec::CertSign, None, Some(Kd::good().der())), &ik);
    run(&[&leaf, &inter, &root], std::slice::from_ref(&root)).map(|_| ())
}

/// The existing valid fixture chain still passes.
#[test]
fn integrity_chain_inv_001() {
    let p = pki(&Kd::good());
    assert!(run(&[&p.leaf, &p.inter, &p.root], std::slice::from_ref(&p.root)).is_ok());
    assert_eq!(chain(KeyUsageSpec::CertSign, Some(1), KeyUsageSpec::CertSign), Ok(()));
}

/// An issuer with cA and a KeyUsage without keyCertSign is refused.
#[test]
fn integrity_chain_inv_002() {
    assert_eq!(chain(KeyUsageSpec::CertSign, None, KeyUsageSpec::NoCertSign), Err(AttestationError::IssuerNoKeyCertSign));
}

/// A chain with more intermediates than an issuer's pathLenConstraint allows is refused.
#[test]
fn integrity_chain_inv_003() {
    assert_eq!(chain(KeyUsageSpec::CertSign, Some(0), KeyUsageSpec::CertSign), Err(AttestationError::PathLenExceeded));
}

/// An issuer with cA and no KeyUsage extension is accepted.
#[test]
fn integrity_chain_inv_004() {
    assert_eq!(chain(KeyUsageSpec::Absent, None, KeyUsageSpec::Absent), Ok(()));
}
