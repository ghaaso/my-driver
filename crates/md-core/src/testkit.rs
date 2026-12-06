//! Owner unit: md-c-ports
//! Module `testkit` of md-core (feature `testkit`, additive): one in-memory fake and one contract function per shell trait.
//! Written against `super::ports` so that the integration test can include this file without the feature.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::ports::*;
use md_types::time::{Minutes, Timestamp};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A scripted queue: the test pushes readings, the port pops them.
#[derive(Debug)]
pub struct Scripted<T>(Mutex<VecDeque<T>>);

impl<T> Default for Scripted<T> {
    fn default() -> Self {
        Self(Mutex::new(VecDeque::new()))
    }
}

impl<T> Scripted<T> {
    pub fn push(&self, item: T) {
        lock(&self.0).push_back(item);
    }

    pub fn pop(&self) -> Option<T> {
        lock(&self.0).pop_front()
    }
}

macro_rules! scripted_fake {
    ($fake:ident, $item:ty, $trait:ident, $err:ty, $method:ident) => {
        #[derive(Debug, Default)]
        pub struct $fake(pub Scripted<$item>);

        impl $trait for $fake {
            fn $method(&self) -> Result<Option<$item>, $err> {
                Ok(self.0.pop())
            }
        }
    };
}

scripted_fake!(FakeLocationSource, LocationFix, LocationSource, LocationSourceError, poll);
scripted_fake!(FakeMotionSensorSource, MotionSample, MotionSensorSource, MotionSensorSourceError, poll);
scripted_fake!(FakeActivitySource, ActivityReading, ActivitySource, ActivitySourceError, poll);
scripted_fake!(FakeCameraFrames, Frame, CameraFrames, CameraFramesError, next_frame);

/// A clock that moves only when the test says so.
#[derive(Debug)]
pub struct FakeClock(AtomicI64);

impl FakeClock {
    pub fn new(start: Timestamp) -> Self {
        Self(AtomicI64::new(start.unix_millis()))
    }

    pub fn advance_millis(&self, millis: i64) {
        self.0.fetch_add(millis, Ordering::SeqCst);
    }

    pub fn advance(&self, span: Minutes) {
        self.advance_millis(i64::from(span.get()) * 60_000);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Result<Timestamp, ClockError> {
        Ok(Timestamp::from_unix_millis(self.0.load(Ordering::SeqCst)))
    }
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

#[derive(Debug, Default)]
pub struct FakeNotifier(Mutex<Vec<Notification>>);

impl FakeNotifier {
    pub fn sent(&self) -> Vec<Notification> {
        lock(&self.0).clone()
    }
}

impl Notifier for FakeNotifier {
    fn notify(&self, notification: &Notification) -> Result<(), NotifierError> {
        lock(&self.0).push(notification.clone());
        Ok(())
    }
}

/// Replies are scripted; with none left the network is "down".
#[derive(Debug, Default)]
pub struct FakeNetTransport {
    pub replies: Scripted<Vec<u8>>,
    requests: Mutex<Vec<Vec<u8>>>,
}

impl FakeNetTransport {
    pub fn requests(&self) -> Vec<Vec<u8>> {
        lock(&self.requests).clone()
    }
}

impl NetTransport for FakeNetTransport {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        lock(&self.requests).push(request.to_vec());
        self.replies.pop().ok_or(NetTransportError::Unavailable)
    }
}

#[derive(Debug, Default)]
pub struct FakeMediaCapture(pub Scripted<Vec<u8>>);

impl MediaCapture for FakeMediaCapture {
    fn capture(&self, _kind: MediaKind) -> Result<Vec<u8>, MediaCaptureError> {
        self.0.pop().ok_or(MediaCaptureError::Unavailable)
    }
}

#[derive(Debug, Default)]
pub struct FakeTelephony(Mutex<Vec<String>>);

impl FakeTelephony {
    pub fn dialled(&self) -> Vec<String> {
        lock(&self.0).clone()
    }
}

impl Telephony for FakeTelephony {
    fn dial(&self, number: &str) -> Result<(), TelephonyError> {
        if number.is_empty() {
            return Err(TelephonyError::Refused("empty number".into()));
        }
        lock(&self.0).push(number.to_owned());
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct FakeGeofenceSource {
    pub events: Scripted<GeofenceEvent>,
    fences: Mutex<Vec<Fence>>,
}

impl FakeGeofenceSource {
    pub fn fences(&self) -> Vec<Fence> {
        lock(&self.fences).clone()
    }
}

impl GeofenceSource for FakeGeofenceSource {
    fn register(&self, fence: Fence) -> Result<(), GeofenceSourceError> {
        lock(&self.fences).push(fence);
        Ok(())
    }

    fn poll(&self) -> Result<Option<GeofenceEvent>, GeofenceSourceError> {
        Ok(self.events.pop())
    }
}

#[derive(Debug, Default)]
pub struct FakeWifiSource(pub Scripted<Vec<WifiObservation>>);

impl WifiSource for FakeWifiSource {
    fn scan(&self) -> Result<Vec<WifiObservation>, WifiSourceError> {
        Ok(self.0.pop().unwrap_or_default())
    }
}

// Contract suites: written once per port; they take the fake because they script it.

/// `feed` scripts the next fix into the port under test.
pub fn contract_location_source<S: LocationSource>(src: &S, feed: impl Fn(LocationFix), a: LocationFix, b: LocationFix) {
    assert_eq!(src.poll(), Ok(None));
    feed(a);
    feed(b);
    assert_eq!(src.poll(), Ok(Some(a)));
    assert_eq!(src.poll(), Ok(Some(b)));
    assert_eq!(src.poll(), Ok(None));
}

pub fn contract_motion_sensor_source<S: MotionSensorSource>(src: &S, feed: impl Fn(MotionSample), a: MotionSample) {
    assert_eq!(src.poll(), Ok(None));
    feed(a);
    assert_eq!(src.poll(), Ok(Some(a)));
    assert_eq!(src.poll(), Ok(None));
}

pub fn contract_activity_source<S: ActivitySource>(src: &S, feed: impl Fn(ActivityReading), a: ActivityReading) {
    assert_eq!(src.poll(), Ok(None));
    feed(a);
    assert_eq!(src.poll(), Ok(Some(a)));
    assert_eq!(src.poll(), Ok(None));
}

pub fn contract_camera_frames<S: CameraFrames>(src: &S, feed: impl Fn(Frame), frame: Frame) {
    assert_eq!(src.next_frame(), Ok(None));
    feed(frame.clone());
    assert_eq!(src.next_frame(), Ok(Some(frame)));
    assert_eq!(src.next_frame(), Ok(None));
}

/// Time is the same until the test advances it, and then moves by exactly that much.
pub fn contract_clock<C: Clock>(clock: &C, advance: impl Fn(Minutes)) {
    let t0 = clock.now().expect("clock never fails in the contract");
    assert_eq!(clock.now(), Ok(t0));
    advance(Minutes::new(2));
    assert_eq!(clock.now(), Ok(Timestamp::from_unix_millis(t0.unix_millis() + 120_000)));
}

pub fn contract_secure_key_store<S: SecureKeyStore>(passing: &S, failing: &S) {
    assert_eq!(passing.public_key(), failing.public_key());
    assert_eq!(passing.sign(b"m", false), passing.sign(b"m", false));
    assert_ne!(passing.sign(b"m", false), passing.sign(b"n", false));
    assert!(passing.sign(b"m", true).is_ok());
    assert!(matches!(failing.sign(b"m", true), Err(SecureKeyStoreError::Refused(_))));
    assert!(failing.sign(b"m", false).is_ok());
}

pub fn contract_notifier<N: Notifier>(notifier: &N, sent: impl Fn() -> Vec<Notification>) {
    let n = Notification { title: "t".into(), body: "b".into() };
    assert_eq!(notifier.notify(&n), Ok(()));
    assert_eq!(sent().last(), Some(&n));
}

pub fn contract_net_transport<T: NetTransport>(net: &T, reply: impl Fn(Vec<u8>), requests: impl Fn() -> Vec<Vec<u8>>) {
    assert_eq!(net.send(b"down"), Err(NetTransportError::Unavailable));
    reply(b"pong".to_vec());
    assert_eq!(net.send(b"ping"), Ok(b"pong".to_vec()));
    assert_eq!(requests(), vec![b"down".to_vec(), b"ping".to_vec()]);
}

pub fn contract_media_capture<M: MediaCapture>(media: &M, feed: impl Fn(Vec<u8>)) {
    assert_eq!(media.capture(MediaKind::Selfie), Err(MediaCaptureError::Unavailable));
    feed(vec![1, 2, 3]);
    assert_eq!(media.capture(MediaKind::Document), Ok(vec![1, 2, 3]));
}

pub fn contract_telephony<T: Telephony>(phone: &T, dialled: impl Fn() -> Vec<String>) {
    assert!(matches!(phone.dial(""), Err(TelephonyError::Refused(_))));
    assert_eq!(phone.dial("0300"), Ok(()));
    assert_eq!(dialled(), vec!["0300".to_owned()]);
}

pub fn contract_geofence_source<G: GeofenceSource>(
    src: &G,
    feed: impl Fn(GeofenceEvent),
    fences: impl Fn() -> Vec<Fence>,
    fence: Fence,
    event: GeofenceEvent,
) {
    assert_eq!(src.poll(), Ok(None));
    assert_eq!(src.register(fence), Ok(()));
    assert_eq!(fences(), vec![fence]);
    feed(event);
    assert_eq!(src.poll(), Ok(Some(event)));
    assert_eq!(src.poll(), Ok(None));
}

pub fn contract_wifi_source<W: WifiSource>(wifi: &W, feed: impl Fn(Vec<WifiObservation>), scan: Vec<WifiObservation>) {
    assert_eq!(wifi.scan(), Ok(vec![]));
    feed(scan.clone());
    assert_eq!(wifi.scan(), Ok(scan));
}
