//! Owner unit: md-c-ports
//! Module `ports` of md-identity: the `SecureKeyStore` mirror and the `SignInChannel` port (declared, no R1 adapter). Every method returns `Result` with the port's own error enum; no `From` impl from a foreign error.

macro_rules! port_error {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
        pub enum $name {
            #[error("the facility is unavailable")]
            Unavailable,
            #[error("refused: {0}")]
            Refused(String),
        }
    };
}

port_error!(
    /// Failure of a `SecureKeyStore`, including a refused user authentication.
    SecureKeyStoreError
);
port_error!(
    /// Failure of a `SignInChannel`.
    SignInChannelError
);

pub trait SecureKeyStore {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError>;
    fn sign(&self, message: &[u8], require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError>;
}

/// Delivers a one-time sign-in code (paid SMS later; ADR-007 D1).
pub trait SignInChannel {
    fn send_code(&self, destination: &str, code: &str) -> Result<(), SignInChannelError>;
}

// The fakes also run their contract tests in a plain `cargo test` (without feature `testkit`).
#[cfg(all(test, not(feature = "testkit")))]
#[path = "testkit.rs"]
#[allow(dead_code)]
mod testkit_for_tests;
