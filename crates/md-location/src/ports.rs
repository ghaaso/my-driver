//! Owner unit: md-c-ports
//! Module `ports` of md-location: the `LocationSource` mirror of the md-core shell trait. Every method returns `Result` with the port's own error enum; no `From` impl from a foreign error.

use md_types::geometry::{LatLon, Metres};
use md_types::time::Timestamp;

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
    /// Failure of a `LocationSource`.
    LocationSourceError
);

/// One position reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocationFix {
    pub at: Timestamp,
    pub position: LatLon,
    pub accuracy: Metres,
}

/// Position readings. `Ok(None)` means no new fix yet.
pub trait LocationSource {
    fn poll(&self) -> Result<Option<LocationFix>, LocationSourceError>;
}

// The fakes also run their contract tests in a plain `cargo test` (without feature `testkit`).
#[cfg(all(test, not(feature = "testkit")))]
#[path = "testkit.rs"]
#[allow(dead_code)]
mod testkit_for_tests;
