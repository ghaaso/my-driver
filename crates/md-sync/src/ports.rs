//! Owner unit: md-c-ports
//! Module `ports` of md-sync: the `NetTransport` mirror (the shell moves bytes). Every method returns `Result` with the port's own error enum; no `From` impl from a foreign error.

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
    /// Failure of a `NetTransport`.
    NetTransportError
);

/// Bytes out, bytes back.
pub trait NetTransport {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError>;
}

// The fakes also run their contract tests in a plain `cargo test` (without feature `testkit`).
#[cfg(all(test, not(feature = "testkit")))]
#[path = "testkit.rs"]
#[allow(dead_code)]
mod testkit_for_tests;
