//! Owner unit: md-push. Invariant tests of the push adapter; every one uses a fake transport.

use std::collections::HashMap;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use md_notify::ports::WakeChannel;
use md_notify::testkit::contract_wake_channel;
use md_push::apns;
use md_push::fcm::{
    self, HttpRequest, HttpResponse, HttpTransport, Notice, PushConfig, PushDirectory, PushError, PushWake, Target,
};
use md_types::ids::{DeviceId, Seq};
use md_types::time::Timestamp;

fn lock<X>(m: &Mutex<X>) -> MutexGuard<'_, X> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Records every request; answers with `status`. The only egress of these tests.
struct FakeTransport {
    sent: Mutex<Vec<HttpRequest>>,
    arrived: Condvar,
    status: u16,
}

impl FakeTransport {
    fn new(status: u16) -> Self {
        Self { sent: Mutex::new(Vec::new()), arrived: Condvar::new(), status }
    }
    fn wait_for(&self, count: usize) -> Vec<HttpRequest> {
        let guard = lock(&self.sent);
        let (guard, _) =
            self.arrived.wait_timeout_while(guard, Duration::from_secs(10), |s| s.len() < count).unwrap_or_else(|e| e.into_inner());
        guard.clone()
    }
}

impl HttpTransport for &'static FakeTransport {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, String> {
        lock(&self.sent).push(request);
        self.arrived.notify_all();
        Ok(HttpResponse { status: self.status, body: Vec::new() })
    }
}

fn leak_transport(status: u16) -> &'static FakeTransport {
    Box::leak(Box::new(FakeTransport::new(status)))
}

#[derive(Default)]
struct FakeDirectory {
    targets: HashMap<DeviceId, (Target, Notice)>,
    gone: Mutex<Vec<DeviceId>>,
}

impl PushDirectory for &'static FakeDirectory {
    fn target(&self, device: DeviceId) -> Option<(Target, Notice)> {
        self.targets.get(&device).cloned()
    }
    fn token_gone(&self, device: DeviceId) {
        lock(&self.gone).push(device);
    }
}

fn notice(urgent: bool) -> Notice {
    Notice {
        display_line: "Ali is late \"again\"".into(),
        seq: Seq::new(42),
        urgent,
        collapse_key: "late".into(),
        expires_at: Timestamp::from_unix_millis(1_700_000_600_000),
    }
}

fn now() -> Timestamp {
    Timestamp::from_unix_millis(1_700_000_000_000)
}

fn config() -> PushConfig {
    PushConfig {
        fcm_project: "proj".into(),
        apns_sandbox: false,
        bearer: Box::new(|_| "secret".into()),
        now: Box::new(now),
    }
}

fn directory(device: DeviceId, target: Target, urgent: bool) -> &'static FakeDirectory {
    let mut d = FakeDirectory::default();
    d.targets.insert(device, (target, notice(urgent)));
    Box::leak(Box::new(d))
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread().worker_threads(1).build().expect("runtime")
}

/// The adapter implements `WakeChannel` and passes the port's contract-test suite
#[test]
fn push_inv_001() {
    let rt = runtime();
    let device = DeviceId::from_u128(9); // the device the contract function wakes
    let transport = leak_transport(200);
    let dir = directory(device, Target::Fcm { token: "tok9".into() }, true);
    let wake = PushWake::new(transport, dir, config(), rt.handle().clone());
    contract_wake_channel(&wake, || {
        let sent = transport.wait_for(1);
        sent.iter().filter(|r| String::from_utf8_lossy(&r.body).contains("tok9")).map(|_| device).collect()
    });
    // A device with no token is refused at once.
    assert!(wake.wake(DeviceId::from_u128(1)).is_err());
}

/// An FCM body carries only the display line, the sequence number, a collapse key, a priority and an expiry; no other household data
#[test]
fn push_inv_002() {
    let req = fcm::build_request("proj", "tok", "secret", &notice(true), now()).expect("request");
    assert_eq!(
        String::from_utf8(req.body).expect("utf8"),
        "{\"message\":{\"token\":\"tok\",\"data\":{\"line\":\"Ali is late \\\"again\\\"\",\"seq\":\"42\"},\"android\":{\"collapse_key\":\"late\",\"priority\":\"HIGH\",\"ttl\":\"600s\"}}}"
    );
    assert_eq!(req.url, "https://fcm.googleapis.com/v1/projects/proj/messages:send");
    let normal = fcm::build_request("proj", "tok", "secret", &notice(false), now()).expect("request");
    assert!(String::from_utf8(normal.body).expect("utf8").contains("\"priority\":\"NORMAL\""));
    let empty_key = Notice { collapse_key: String::new(), ..notice(true) };
    assert_eq!(
        fcm::build_request("proj", "tok", "secret", &empty_key, now()),
        Err(PushError::Invalid("project, bearer, token or collapse key is empty or not visible ASCII"))
    );
}

/// An APNs request carries priority 10 or 5, `apns-collapse-id` and `apns-expiration` from the notice class, and no household data beyond the display line and sequence number
#[test]
fn push_inv_003() {
    let req = apns::build_request("abc123", "app.topic", false, "secret", &notice(true)).expect("request");
    let h = |name: &str| req.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str());
    assert_eq!(h("apns-priority"), Some("10"));
    assert_eq!(h("apns-collapse-id"), Some("late"));
    assert_eq!(h("apns-expiration"), Some("1700000600"));
    assert_eq!(h("apns-push-type"), Some("alert"));
    assert_eq!(req.url, "https://api.push.apple.com/3/device/abc123");
    assert_eq!(
        String::from_utf8(req.body).expect("utf8"),
        "{\"aps\":{\"alert\":{\"body\":\"Ali is late \\\"again\\\"\"}},\"seq\":42}"
    );
    let low = apns::build_request("abc123", "app.topic", true, "secret", &notice(false)).expect("request");
    assert_eq!(low.headers.iter().find(|(k, _)| k == "apns-priority").map(|(_, v)| v.as_str()), Some("5"));
    assert!(low.url.starts_with("https://api.sandbox.push.apple.com/"));
    // A collapse id over 64 bytes, or a token that would break the URL, is refused.
    let long = Notice { collapse_key: "x".repeat(65), ..notice(true) };
    assert!(apns::build_request("abc", "t", false, "s", &long).is_err());
    assert!(apns::build_request("a/../b", "t", false, "s", &notice(true)).is_err());
    assert!(apns::build_request("a b", "t", false, "s", &notice(true)).is_err());
}

/// A token the push service reports as gone yields a typed error the caller can act on
#[tokio::test]
async fn push_inv_004() {
    let (fcm_dev, apns_dev) = (DeviceId::from_u128(1), DeviceId::from_u128(2));
    let mut d = FakeDirectory::default();
    d.targets.insert(fcm_dev, (Target::Fcm { token: "f".into() }, notice(true)));
    d.targets.insert(apns_dev, (Target::Apns { token: "a".into(), topic: "t".into() }, notice(true)));
    let dir: &'static FakeDirectory = Box::leak(Box::new(d));
    let fcm_gone = PushWake::new(leak_transport(404), dir, config(), tokio::runtime::Handle::current());
    assert_eq!(fcm_gone.push(fcm_dev).await, Err(PushError::TokenGone));
    let apns_gone = PushWake::new(leak_transport(410), dir, config(), tokio::runtime::Handle::current());
    assert_eq!(apns_gone.push(apns_dev).await, Err(PushError::TokenGone));
    assert_eq!(*lock(&dir.gone), vec![fcm_dev, apns_dev]);
    // Other failures stay distinct and do not drop the token.
    let busy = PushWake::new(leak_transport(503), dir, config(), tokio::runtime::Handle::current());
    assert_eq!(busy.push(fcm_dev).await, Err(PushError::Rejected(503)));
    assert_eq!(lock(&dir.gone).len(), 2);
    assert_eq!(busy.push(DeviceId::from_u128(7)).await, Err(PushError::NoToken));
}

/// Tests use an injected HTTP transport fake; none opens a network connection
#[tokio::test]
async fn push_inv_005() {
    let device = DeviceId::from_u128(3);
    let transport = leak_transport(200);
    let dir = directory(device, Target::Apns { token: "a".into(), topic: "t".into() }, false);
    let wake = PushWake::new(transport, dir, config(), tokio::runtime::Handle::current());
    assert_eq!(wake.push(device).await, Ok(()));
    assert_eq!(lock(&transport.sent).len(), 1);
    // Tripwire: the crate's sources do not name a real HTTP client (a transport impl belongs to the caller).
    for src in [include_str!("../../src/fcm.rs"), include_str!("../../src/apns.rs")] {
        assert!(!src.contains("reqwest::"));
    }
}
