//! Owner unit: md-integrity
//! Release signing pin (INT-14): releases carry v2 and v3 APK signatures and the signing certificate's SHA-256 is pinned.
//! Parsing the APK signing block is device-side evidence work; this checks the facts it yields.

use sha2::{Digest, Sha256};

/// The pinned SHA-256 of the release signing certificate (DER).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SigningPin(pub [u8; 32]);

/// Which APK signature schemes verified on the release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schemes {
    pub v2: bool,
    pub v3: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PinError {
    #[error("the release does not verify under both v2 and v3 signing")]
    MissingScheme,
    #[error("the signing certificate digest is not the pinned one")]
    DigestMismatch,
}

pub fn cert_digest(cert_der: &[u8]) -> [u8; 32] {
    Sha256::digest(cert_der).into()
}

pub fn verify_release(schemes: Schemes, signer_cert_der: &[u8], pin: &SigningPin) -> Result<(), PinError> {
    if !(schemes.v2 && schemes.v3) {
        return Err(PinError::MissingScheme);
    }
    if cert_digest(signer_cert_der) != pin.0 {
        return Err(PinError::DigestMismatch);
    }
    Ok(())
}
