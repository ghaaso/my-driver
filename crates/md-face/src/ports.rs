//! Owner unit: md-c-ports
//! Module `ports` of md-face: the `FaceMatcher` port and the `CameraFrames` mirror. Every method returns `Result` with the port's own error enum; no `From` impl from a foreign error.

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
    /// Failure of a `FaceMatcher`.
    FaceMatcherError
);
port_error!(
    /// Failure of `CameraFrames`.
    CameraFramesError
);

/// One camera frame (8-bit grey, row-major).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Embedding in, score out: 0 (different) to 1000 (same). No native ML code in the host build (P9-5).
pub trait FaceMatcher {
    fn score(&self, probe: &[u8], reference: &[u8]) -> Result<u16, FaceMatcherError>;
}

pub trait CameraFrames {
    fn next_frame(&self) -> Result<Option<Frame>, CameraFramesError>;
}

// The fakes also run their contract tests in a plain `cargo test` (without feature `testkit`).
#[cfg(all(test, not(feature = "testkit")))]
#[path = "testkit.rs"]
#[allow(dead_code)]
mod testkit_for_tests;
