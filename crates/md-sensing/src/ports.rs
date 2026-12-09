//! Owner unit: md-c-ports
//! Module `ports` of md-sensing: the `MotionSensorSource` and `ActivitySource` mirrors. Every method returns `Result` with the port's own error enum; no `From` impl from a foreign error.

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
    /// Failure of a `MotionSensorSource`.
    MotionSensorSourceError
);
port_error!(
    /// Failure of an `ActivitySource`.
    ActivitySourceError
);

/// One accelerometer sample in milli-g (raw samples are never stored or uploaded).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionSample {
    pub at: Timestamp,
    pub x_mg: i32,
    pub y_mg: i32,
    pub z_mg: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Still,
    Walking,
    InVehicle,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivityReading {
    pub at: Timestamp,
    pub activity: Activity,
}

pub trait MotionSensorSource {
    fn poll(&self) -> Result<Option<MotionSample>, MotionSensorSourceError>;
}

pub trait ActivitySource {
    fn poll(&self) -> Result<Option<ActivityReading>, ActivitySourceError>;
}

// The fakes also run their contract tests in a plain `cargo test` (without feature `testkit`).
#[cfg(all(test, not(feature = "testkit")))]
#[path = "testkit.rs"]
#[allow(dead_code)]
mod testkit_for_tests;
