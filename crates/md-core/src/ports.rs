//! Owner unit: md-c-ports
//! Module `ports` of md-core: the twelve shell traits (ARCH section 3, ADR-001 D3), synchronous, mirrored by `md-ffi`.
//! Every method returns `Result` with the port's own error enum; there is no `From` impl from a foreign error type.
//! Calls are coarse and poll-style: the shell moves bytes and readings, the core decides (no async, no Tokio: ARCH §8 item 18).

use md_types::geometry::{LatLon, Metres};
use md_types::time::Timestamp;

macro_rules! port_error {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
        pub enum $name {
            #[error("the platform facility is unavailable")]
            Unavailable,
            #[error("the platform refused: {0}")]
            Refused(String),
        }
    };
}

port_error!(
    /// Failure of a `LocationSource`.
    LocationSourceError
);
port_error!(
    /// Failure of a `MotionSensorSource`.
    MotionSensorSourceError
);
port_error!(
    /// Failure of a `Clock`.
    ClockError
);
port_error!(
    /// Failure of a `SecureKeyStore` (including a refused user authentication).
    SecureKeyStoreError
);
port_error!(
    /// Failure of a `Notifier`.
    NotifierError
);
port_error!(
    /// Failure of a `NetTransport` (no network, timeout, refused).
    NetTransportError
);
port_error!(
    /// Failure of a `MediaCapture`.
    MediaCaptureError
);
port_error!(
    /// Failure of `Telephony`.
    TelephonyError
);
port_error!(
    /// Failure of a `GeofenceSource`.
    GeofenceSourceError
);
port_error!(
    /// Failure of an `ActivitySource`.
    ActivitySourceError
);
port_error!(
    /// Failure of a `WifiSource`.
    WifiSourceError
);
port_error!(
    /// Failure of `CameraFrames`.
    CameraFramesError
);

/// One position reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocationFix {
    pub at: Timestamp,
    pub position: LatLon,
    pub accuracy: Metres,
}

/// One accelerometer sample in milli-g (never stored or uploaded: it lives in a short ring buffer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionSample {
    pub at: Timestamp,
    pub x_mg: i32,
    pub y_mg: i32,
    pub z_mg: i32,
}

/// What the platform's activity recogniser reports.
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

/// A circular geofence the platform watches (it only wakes the app; the verdict is the core's).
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

/// A user-visible notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    pub title: String,
    pub body: String,
}

/// What a capture asks the platform for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Selfie,
    Document,
}

/// One Wi-Fi access point seen in a scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WifiObservation {
    pub bssid: [u8; 6],
    pub signal_dbm: i16,
}

/// One camera frame (8-bit grey, row-major).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Position readings. `Ok(None)` means no new fix yet.
pub trait LocationSource {
    fn poll(&self) -> Result<Option<LocationFix>, LocationSourceError>;
}

/// Accelerometer readings. `Ok(None)` means no new sample yet.
pub trait MotionSensorSource {
    fn poll(&self) -> Result<Option<MotionSample>, MotionSensorSourceError>;
}

/// The one source of time. A device clock is a claim, not proof (md-types).
pub trait Clock {
    fn now(&self) -> Result<Timestamp, ClockError>;
}

/// The device key in hardware. Signing is behind this port; money and flag confirmations ask for user authentication.
pub trait SecureKeyStore {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreError>;
    fn sign(&self, message: &[u8], require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreError>;
}

pub trait Notifier {
    fn notify(&self, notification: &Notification) -> Result<(), NotifierError>;
}

/// Bytes out, bytes back; no Rust HTTP or TLS stack (ARCH §8 item 18).
pub trait NetTransport {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError>;
}

/// Capture or pick of a selfie or document; returns the encoded bytes.
pub trait MediaCapture {
    fn capture(&self, kind: MediaKind) -> Result<Vec<u8>, MediaCaptureError>;
}

pub trait Telephony {
    fn dial(&self, number: &str) -> Result<(), TelephonyError>;
}

pub trait GeofenceSource {
    fn register(&self, fence: Fence) -> Result<(), GeofenceSourceError>;
    fn poll(&self) -> Result<Option<GeofenceEvent>, GeofenceSourceError>;
}

pub trait ActivitySource {
    fn poll(&self) -> Result<Option<ActivityReading>, ActivitySourceError>;
}

pub trait WifiSource {
    fn scan(&self) -> Result<Vec<WifiObservation>, WifiSourceError>;
}

pub trait CameraFrames {
    fn next_frame(&self) -> Result<Option<Frame>, CameraFramesError>;
}
