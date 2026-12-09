//! Owner unit: md-identity-enrol
//! Module `passkey` of md-identity: owner sign-up with a passkey (PROF-008). No phone number, no SMS; recovery by single-use codes stored only as digests.

use p256::ecdsa::VerifyingKey;
use sha2::{Digest, Sha256};

use crate::device::verify_sig;

const MAX_CREDENTIAL_ID: usize = 1024;
const MIN_CODE_LEN: usize = 8;
const MAX_CODE_LEN: usize = 64;
const MAX_CODES: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PasskeyError {
    #[error("credential id must be 1 to {MAX_CREDENTIAL_ID} bytes")]
    BadCredentialId,
    #[error("passkey public key is not a valid P-256 point")]
    BadPublicKey,
    #[error("recovery codes must be 1 to {MAX_CODES} distinct codes of {MIN_CODE_LEN} to {MAX_CODE_LEN} ASCII alphanumerics")]
    BadRecoveryCodes,
    #[error("recovery code refused")]
    RecoveryRefused,
    #[error("passkey assertion refused")]
    AssertionRefused,
}

/// An owner account: the passkey's public key and unused recovery-code digests. It has no phone-number field in R1.
#[derive(Clone, Debug)]
pub struct OwnerAccount {
    credential_id: Vec<u8>,
    key: VerifyingKey,
    recovery: Vec<[u8; 32]>,
}

fn digest(code: &str) -> [u8; 32] {
    Sha256::digest(code.as_bytes()).into()
}

fn ct_eq(a: &[u8; 32], b: &[u8; 32]) -> bool {
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn valid_code(code: &str) -> bool {
    (MIN_CODE_LEN..=MAX_CODE_LEN).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_alphanumeric())
}

impl OwnerAccount {
    /// Creates the account from the credential manager's output; `recovery_codes` come from the caller's random source.
    pub fn sign_up(credential_id: &[u8], public_key_sec1: &[u8], recovery_codes: &[String]) -> Result<Self, PasskeyError> {
        if credential_id.is_empty() || credential_id.len() > MAX_CREDENTIAL_ID {
            return Err(PasskeyError::BadCredentialId);
        }
        let key = VerifyingKey::from_sec1_bytes(public_key_sec1).map_err(|_| PasskeyError::BadPublicKey)?;
        let mut recovery: Vec<[u8; 32]> = Vec::new();
        if recovery_codes.is_empty() || recovery_codes.len() > MAX_CODES {
            return Err(PasskeyError::BadRecoveryCodes);
        }
        for code in recovery_codes {
            let d = digest(code);
            if !valid_code(code) || recovery.contains(&d) {
                return Err(PasskeyError::BadRecoveryCodes);
            }
            recovery.push(d);
        }
        Ok(Self { credential_id: credential_id.to_vec(), key, recovery })
    }

    pub fn credential_id(&self) -> &[u8] {
        &self.credential_id
    }

    /// Verifies a passkey assertion: the signature over the server's challenge.
    pub fn verify_assertion(&self, challenge: &[u8], signature: &[u8]) -> Result<(), PasskeyError> {
        verify_sig(&self.key, challenge, signature).map_err(|_| PasskeyError::AssertionRefused)
    }

    /// Spends a recovery code; the second use of the same code is refused.
    pub fn use_recovery_code(&mut self, code: &str) -> Result<(), PasskeyError> {
        let d = digest(code);
        // Scan every digest so timing does not reveal the position of a match.
        let hit = self.recovery.iter().enumerate().fold(None, |hit, (i, s)| if ct_eq(s, &d) { Some(i) } else { hit });
        match hit {
            Some(i) => {
                self.recovery.swap_remove(i);
                Ok(())
            }
            None => Err(PasskeyError::RecoveryRefused),
        }
    }

    pub fn recovery_codes_left(&self) -> usize {
        self.recovery.len()
    }
}
