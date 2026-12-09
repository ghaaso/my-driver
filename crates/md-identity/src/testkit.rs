//! Owner unit: md-c-ports
//! Module `testkit` of md-identity (feature `testkit`, additive): in-memory fakes of `SecureKeyStore` and `SignInChannel` with contract functions.

use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::ports::*;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A key store with a fixed fake key; "signing" is deterministic bytes, not cryptography.
#[derive(Debug, Default)]
pub struct FakeSecureKeyStore {
    pub user_auth_passes: bool,
}

impl SecureKeyStore for FakeSecureKeyStore {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError> {
        Ok(vec![0xFA, 0x4E])
    }

    fn sign(&self, message: &[u8], require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError> {
        if require_user_auth && !self.user_auth_passes {
            return Err(SecureKeyStoreError::Refused("user authentication failed".into()));
        }
        let mut sig = vec![0xFA, 0x4E];
        sig.extend_from_slice(message);
        Ok(sig)
    }
}

/// Records the codes it was asked to send.
#[derive(Debug, Default)]
pub struct FakeSignInChannel(Mutex<Vec<(String, String)>>);

impl FakeSignInChannel {
    pub fn sent(&self) -> Vec<(String, String)> {
        lock(&self.0).clone()
    }
}

impl SignInChannel for FakeSignInChannel {
    fn send_code(&self, destination: &str, code: &str) -> Result<(), SignInChannelError> {
        if destination.is_empty() {
            return Err(SignInChannelError::Refused("empty destination".into()));
        }
        lock(&self.0).push((destination.to_owned(), code.to_owned()));
        Ok(())
    }
}

pub fn contract_secure_key_store<S: SecureKeyStore>(passing: &S, failing: &S) {
    assert_eq!(passing.public_key(), failing.public_key());
    assert_eq!(passing.sign(b"m", false), passing.sign(b"m", false));
    assert_ne!(passing.sign(b"m", false), passing.sign(b"n", false));
    assert!(passing.sign(b"m", true).is_ok());
    assert!(matches!(failing.sign(b"m", true), Err(SecureKeyStoreError::Refused(_))));
    assert!(failing.sign(b"m", false).is_ok());
}

pub fn contract_sign_in_channel<S: SignInChannel>(channel: &S, sent: impl Fn() -> Vec<(String, String)>) {
    assert!(matches!(channel.send_code("", "123456"), Err(SignInChannelError::Refused(_))));
    assert_eq!(channel.send_code("0300", "123456"), Ok(()));
    assert_eq!(sent(), vec![("0300".to_owned(), "123456".to_owned())]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fakes_pass_their_contracts() {
        contract_secure_key_store(&FakeSecureKeyStore { user_auth_passes: true }, &FakeSecureKeyStore::default());
        let ch = FakeSignInChannel::default();
        contract_sign_in_channel(&ch, || ch.sent());
    }
}
