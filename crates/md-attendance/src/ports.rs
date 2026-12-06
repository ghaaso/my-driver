//! Owner unit: md-c-ports
//! Module `ports` of md-attendance: the `GeofenceSource` mirror and the `Clock` port. Every method returns `Result` with the port's own error enum; no `From` impl from a foreign error.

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
    /// Failure of a `GeofenceSource`.
    GeofenceSourceError
);
port_error!(
    /// Failure of a `Clock`.
    ClockError
);

/// A circular geofence the platform watches (it only wakes the app; the verdict is computed here).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fence {
    pub id: u32,
    pub centre: LatLon,
    pub radius: Metres,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeofenceEvent {
    pub at: Timestamp,
    pub fence_id: u32,
    pub entered: bool,
}

pub trait GeofenceSource {
    fn register(&self, fence: Fence) -> Result<(), GeofenceSourceError>;
    fn poll(&self) -> Result<Option<GeofenceEvent>, GeofenceSourceError>;
}

/// The injectable source of time; a device clock is a claim, not proof.
pub trait Clock {
    fn now(&self) -> Result<Timestamp, ClockError>;
}

// The fakes also run their contract tests in a plain `cargo test` (without feature `testkit`).
#[cfg(all(test, not(feature = "testkit")))]
#[path = "testkit.rs"]
#[allow(dead_code)]
mod testkit_for_tests;
