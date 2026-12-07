//! Owner unit: md-ffi
//! Module `bridge` of md-ffi: the twelve foreign traits (what the shell implements) and, for each, one bridge that
//! implements the matching `md_core::ports` trait. Everything a foreign side returns is untrusted: it is range-checked
//! here and a bad value becomes the port's `Refused` error before it reaches md-core.

use std::sync::Arc;

use md_core::ports as core;
use md_types::geometry::{LatLon, Latitude, Longitude, Metres};
use md_types::time::Timestamp;

use crate::errors::*;

/// Largest byte string accepted from a foreign side, per kind (bounds allocation by foreign input).
pub const MAX_NET_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_MEDIA_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_KEY_BYTES: usize = 4096;
pub const MAX_FRAME_PIXELS: usize = 8 * 1024 * 1024;
pub const MAX_WIFI: usize = 512;

#[derive(uniffi::Record)]
pub struct FfiPosition {
    pub lat_e7: i32,
    pub lon_e7: i32,
}

#[derive(uniffi::Record)]
pub struct FfiLocationFix {
    pub at_unix_ms: i64,
    pub position: FfiPosition,
    pub accuracy_m: u32,
}

#[derive(uniffi::Record)]
pub struct FfiMotionSample {
    pub at_unix_ms: i64,
    pub x_mg: i32,
    pub y_mg: i32,
    pub z_mg: i32,
}

#[derive(uniffi::Enum)]
pub enum FfiActivity {
    Still,
    Walking,
    InVehicle,
    Unknown,
}

#[derive(uniffi::Record)]
pub struct FfiActivityReading {
    pub at_unix_ms: i64,
    pub activity: FfiActivity,
}

#[derive(uniffi::Record)]
pub struct FfiFence {
    pub id: u32,
    pub centre: FfiPosition,
    pub radius_m: u32,
}

#[derive(uniffi::Record)]
pub struct FfiGeofenceEvent {
    pub at_unix_ms: i64,
    pub fence_id: u32,
    pub entered: bool,
}

#[derive(uniffi::Record)]
pub struct FfiNotification {
    pub title: String,
    pub body: String,
}

#[derive(uniffi::Enum)]
pub enum FfiMediaKind {
    Selfie,
    Document,
}

#[derive(uniffi::Record)]
pub struct FfiWifiObservation {
    /// Exactly 6 bytes.
    pub bssid: Vec<u8>,
    pub signal_dbm: i16,
}

#[derive(uniffi::Record)]
pub struct FfiFrame {
    pub width: u32,
    pub height: u32,
    /// 8-bit grey, row-major: exactly `width * height` bytes.
    pub pixels: Vec<u8>,
}

#[uniffi::export(with_foreign)]
pub trait LocationSourceFfi: Send + Sync {
    fn poll(&self) -> Result<Option<FfiLocationFix>, LocationSourceFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait MotionSensorSourceFfi: Send + Sync {
    fn poll(&self) -> Result<Option<FfiMotionSample>, MotionSensorSourceFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait ClockFfi: Send + Sync {
    fn now_unix_ms(&self) -> Result<i64, ClockFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait SecureKeyStoreFfi: Send + Sync {
    fn public_key(&self) -> Result<Vec<u8>, SecureKeyStoreFfiError>;
    fn sign(&self, message: Vec<u8>, require_user_auth: bool) -> Result<Vec<u8>, SecureKeyStoreFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait NotifierFfi: Send + Sync {
    fn notify(&self, notification: FfiNotification) -> Result<(), NotifierFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait NetTransportFfi: Send + Sync {
    fn send(&self, request: Vec<u8>) -> Result<Vec<u8>, NetTransportFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait MediaCaptureFfi: Send + Sync {
    fn capture(&self, kind: FfiMediaKind) -> Result<Vec<u8>, MediaCaptureFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait TelephonyFfi: Send + Sync {
    fn dial(&self, number: String) -> Result<(), TelephonyFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait GeofenceSourceFfi: Send + Sync {
    fn register(&self, fence: FfiFence) -> Result<(), GeofenceSourceFfiError>;
    fn poll(&self) -> Result<Option<FfiGeofenceEvent>, GeofenceSourceFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait ActivitySourceFfi: Send + Sync {
    fn poll(&self) -> Result<Option<FfiActivityReading>, ActivitySourceFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait WifiSourceFfi: Send + Sync {
    fn scan(&self) -> Result<Vec<FfiWifiObservation>, WifiSourceFfiError>;
}
#[uniffi::export(with_foreign)]
pub trait CameraFramesFfi: Send + Sync {
    fn next_frame(&self) -> Result<Option<FfiFrame>, CameraFramesFfiError>;
}

fn position(p: &FfiPosition) -> Result<LatLon, String> {
    let lat = Latitude::from_e7(p.lat_e7).map_err(|e| e.to_string())?;
    let lon = Longitude::from_e7(p.lon_e7).map_err(|e| e.to_string())?;
    Ok(LatLon::new(lat, lon))
}

fn bounded(bytes: Vec<u8>, max: usize, what: &str) -> Result<Vec<u8>, String> {
    if bytes.len() > max { Err(format!("{what} of {} bytes exceeds the {max} byte limit", bytes.len())) } else { Ok(bytes) }
}

macro_rules! bridge {
    ($(#[$meta:meta])* $name:ident($foreign:ident)) => {
        $(#[$meta])*
        pub struct $name(pub Arc<dyn $foreign>);
        impl $name {
            pub fn new(foreign: Arc<dyn $foreign>) -> Self {
                Self(foreign)
            }
        }
    };
}

bridge!(LocationSourceBridge(LocationSourceFfi));
bridge!(MotionSensorSourceBridge(MotionSensorSourceFfi));
bridge!(ClockBridge(ClockFfi));
bridge!(SecureKeyStoreBridge(SecureKeyStoreFfi));
bridge!(NotifierBridge(NotifierFfi));
bridge!(NetTransportBridge(NetTransportFfi));
bridge!(MediaCaptureBridge(MediaCaptureFfi));
bridge!(TelephonyBridge(TelephonyFfi));
bridge!(GeofenceSourceBridge(GeofenceSourceFfi));
bridge!(ActivitySourceBridge(ActivitySourceFfi));
bridge!(WifiSourceBridge(WifiSourceFfi));
bridge!(CameraFramesBridge(CameraFramesFfi));

impl core::LocationSource for LocationSourceBridge {
    fn poll(&self) -> Result<Option<core::LocationFix>, core::LocationSourceError> {
        let Some(f) = self.0.poll()? else { return Ok(None) };
        let position = position(&f.position).map_err(core::LocationSourceError::Refused)?;
        Ok(Some(core::LocationFix { at: Timestamp::from_unix_millis(f.at_unix_ms), position, accuracy: Metres::new(f.accuracy_m) }))
    }
}

impl core::MotionSensorSource for MotionSensorSourceBridge {
    fn poll(&self) -> Result<Option<core::MotionSample>, core::MotionSensorSourceError> {
        Ok(self.0.poll()?.map(|s| core::MotionSample { at: Timestamp::from_unix_millis(s.at_unix_ms), x_mg: s.x_mg, y_mg: s.y_mg, z_mg: s.z_mg }))
    }
}

impl core::Clock for ClockBridge {
    fn now(&self) -> Result<Timestamp, core::ClockError> {
        Ok(Timestamp::from_unix_millis(self.0.now_unix_ms()?))
    }
}

impl core::SecureKeyStore for SecureKeyStoreBridge {
    fn public_key(&self) -> Result<Vec<u8>, core::SecureKeyStoreError> {
        let k = self.0.public_key()?;
        bounded(k, MAX_KEY_BYTES, "public key").map_err(core::SecureKeyStoreError::Refused)
    }

    fn sign(&self, message: &[u8], require_user_auth: bool) -> Result<Vec<u8>, core::SecureKeyStoreError> {
        let s = self.0.sign(message.to_vec(), require_user_auth)?;
        bounded(s, MAX_KEY_BYTES, "signature").map_err(core::SecureKeyStoreError::Refused)
    }
}

impl core::Notifier for NotifierBridge {
    fn notify(&self, n: &core::Notification) -> Result<(), core::NotifierError> {
        Ok(self.0.notify(FfiNotification { title: n.title.clone(), body: n.body.clone() })?)
    }
}

impl core::NetTransport for NetTransportBridge {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, core::NetTransportError> {
        let r = self.0.send(request.to_vec())?;
        bounded(r, MAX_NET_BYTES, "response").map_err(core::NetTransportError::Refused)
    }
}

impl core::MediaCapture for MediaCaptureBridge {
    fn capture(&self, kind: core::MediaKind) -> Result<Vec<u8>, core::MediaCaptureError> {
        let kind = match kind {
            core::MediaKind::Selfie => FfiMediaKind::Selfie,
            core::MediaKind::Document => FfiMediaKind::Document,
        };
        let b = self.0.capture(kind)?;
        bounded(b, MAX_MEDIA_BYTES, "capture").map_err(core::MediaCaptureError::Refused)
    }
}

impl core::Telephony for TelephonyBridge {
    fn dial(&self, number: &str) -> Result<(), core::TelephonyError> {
        Ok(self.0.dial(number.to_owned())?)
    }
}

impl core::GeofenceSource for GeofenceSourceBridge {
    fn register(&self, f: core::Fence) -> Result<(), core::GeofenceSourceError> {
        let fence = FfiFence {
            id: f.id,
            centre: FfiPosition { lat_e7: f.centre.lat().e7(), lon_e7: f.centre.lon().e7() },
            radius_m: f.radius.get(),
        };
        Ok(self.0.register(fence)?)
    }

    fn poll(&self) -> Result<Option<core::GeofenceEvent>, core::GeofenceSourceError> {
        Ok(self.0.poll()?.map(|e| core::GeofenceEvent { at: Timestamp::from_unix_millis(e.at_unix_ms), fence_id: e.fence_id, entered: e.entered }))
    }
}

impl core::ActivitySource for ActivitySourceBridge {
    fn poll(&self) -> Result<Option<core::ActivityReading>, core::ActivitySourceError> {
        Ok(self.0.poll()?.map(|r| core::ActivityReading {
            at: Timestamp::from_unix_millis(r.at_unix_ms),
            activity: match r.activity {
                FfiActivity::Still => core::Activity::Still,
                FfiActivity::Walking => core::Activity::Walking,
                FfiActivity::InVehicle => core::Activity::InVehicle,
                FfiActivity::Unknown => core::Activity::Unknown,
            },
        }))
    }
}

impl core::WifiSource for WifiSourceBridge {
    fn scan(&self) -> Result<Vec<core::WifiObservation>, core::WifiSourceError> {
        let seen = self.0.scan()?;
        if seen.len() > MAX_WIFI {
            return Err(core::WifiSourceError::Refused(format!("{} access points exceed the {MAX_WIFI} limit", seen.len())));
        }
        seen.into_iter()
            .map(|o| {
                let bssid: [u8; 6] = o.bssid.as_slice().try_into().map_err(|_| core::WifiSourceError::Refused("a BSSID is not 6 bytes".to_owned()))?;
                Ok(core::WifiObservation { bssid, signal_dbm: o.signal_dbm })
            })
            .collect()
    }
}

impl core::CameraFrames for CameraFramesBridge {
    fn next_frame(&self) -> Result<Option<core::Frame>, core::CameraFramesError> {
        let Some(f) = self.0.next_frame()? else { return Ok(None) };
        let refuse = |m: &str| core::CameraFramesError::Refused(m.to_owned());
        let want = usize::try_from(f.width).ok().zip(usize::try_from(f.height).ok()).and_then(|(w, h)| w.checked_mul(h));
        match want {
            Some(n) if n == f.pixels.len() && n <= MAX_FRAME_PIXELS => Ok(Some(core::Frame { width: f.width, height: f.height, pixels: f.pixels })),
            _ => Err(refuse("frame size does not match width * height, or is over the limit")),
        }
    }
}
