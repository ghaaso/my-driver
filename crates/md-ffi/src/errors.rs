//! Owner unit: md-ffi
//! Module `errors` of md-ffi: the one export error, the twelve foreign-trait error types (each convertible from
//! `UnexpectedUniFFICallbackError`, ADR-001 D3) and the unwind guard every export runs in (ARCH §8 item 7).

use std::panic::{AssertUnwindSafe, catch_unwind};

use uniffi::UnexpectedUniFFICallbackError;

/// What every export returns on failure. Messages never carry a panic payload or foreign text beyond a short cap.
#[derive(Debug, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum FfiError {
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("refused by the core: {0}")]
    Core(String),
    #[error("an internal fault was contained; nothing was changed by this call")]
    Panicked,
}

/// Runs an export body; a panic becomes `FfiError::Panicked`, never an unwind across the boundary.
pub fn guard<T>(f: impl FnOnce() -> Result<T, FfiError>) -> Result<T, FfiError> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(Err(FfiError::Panicked))
}

pub(crate) const REASON_CAP: usize = 256;

pub(crate) fn cap(reason: String) -> String {
    reason.chars().take(REASON_CAP).collect()
}

macro_rules! foreign_error {
    ($(#[$meta:meta])* $ffi:ident => $core:ident) => {
        $(#[$meta])*
        #[derive(Debug, thiserror::Error, uniffi::Error)]
        pub enum $ffi {
            #[error("the platform facility is unavailable")]
            Unavailable,
            #[error("the platform refused: {reason}")]
            Refused { reason: String },
            #[error("the foreign side failed unexpectedly: {reason}")]
            Unexpected { reason: String },
        }

        impl From<UnexpectedUniFFICallbackError> for $ffi {
            fn from(e: UnexpectedUniFFICallbackError) -> Self {
                Self::Unexpected { reason: e.reason }
            }
        }

        impl From<$ffi> for md_core::ports::$core {
            fn from(e: $ffi) -> Self {
                match e {
                    $ffi::Unavailable => Self::Unavailable,
                    $ffi::Refused { reason } | $ffi::Unexpected { reason } => Self::Refused(cap(reason)),
                }
            }
        }
    };
}

foreign_error!(/// Error of `LocationSourceFfi`.
    LocationSourceFfiError => LocationSourceError);
foreign_error!(/// Error of `MotionSensorSourceFfi`.
    MotionSensorSourceFfiError => MotionSensorSourceError);
foreign_error!(/// Error of `ClockFfi`.
    ClockFfiError => ClockError);
foreign_error!(/// Error of `SecureKeyStoreFfi`.
    SecureKeyStoreFfiError => SecureKeyStoreError);
foreign_error!(/// Error of `NotifierFfi`.
    NotifierFfiError => NotifierError);
foreign_error!(/// Error of `NetTransportFfi`.
    NetTransportFfiError => NetTransportError);
foreign_error!(/// Error of `MediaCaptureFfi`.
    MediaCaptureFfiError => MediaCaptureError);
foreign_error!(/// Error of `TelephonyFfi`.
    TelephonyFfiError => TelephonyError);
foreign_error!(/// Error of `GeofenceSourceFfi`.
    GeofenceSourceFfiError => GeofenceSourceError);
foreign_error!(/// Error of `ActivitySourceFfi`.
    ActivitySourceFfiError => ActivitySourceError);
foreign_error!(/// Error of `WifiSourceFfi`.
    WifiSourceFfiError => WifiSourceError);
foreign_error!(/// Error of `CameraFramesFfi`.
    CameraFramesFfiError => CameraFramesError);
