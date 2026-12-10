//! Owner unit: md-p58-sim
//! The fault transport of the simulation (PLAN 4.3). Every device sends through a `FaultTransport` over `ReqwestTransport`. A fault is
//! drawn from the seed when the operation is made (`FaultRates::draw`), armed on the device's `Link` before the operation runs, and
//! applied to the first request the operation sends:
//!
//! - request lost: the first copy is dropped before it reaches the server, the same bytes (so the same `Idempotency-Key`) go again;
//! - response lost: the server does the work, the reply is dropped, the same bytes go again and the second reply is the one kept;
//! - duplicate delivery: the same bytes twice at once, and (late) once more after a few later requests;
//! - delay: the request is held 0-5 s (scaled down in time-travel mode) while others of the household go.
//!
//! Whenever the server answered the same key twice, the two answers are compared (property SP4): a replay must give the same status
//! and the same body. The device being offline is not a drawn fault: `Link::offline` makes every send fail as a dead network would.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use md_client::envelope::{Method, NetRequest, NetResponse};
use md_core::ports::{NetTransport, NetTransportError};
use serde_json::{Value, json};

use super::rng::SplitMix64;
use crate::net_reqwest::ReqwestTransport;

/// A request over this long is a liveness failure (SP9).
pub const SLOW_MS: u64 = 15_000;
/// Requests that start this long before a window opens, or end this long after it closes, count as inside it.
const WINDOW_BEFORE_MS: i64 = 2_000;
const WINDOW_AFTER_MS: i64 = 3_000;
/// A late duplicate arrives after this many later requests of the same device (its "30 s later").
const LATE_AFTER_REQUESTS: u32 = 6;
/// The most evidence strings a list keeps.
const KEEP: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    RequestLost,
    ResponseLost,
    Duplicate,
    LateDuplicate,
    /// Held this many milliseconds before it is sent.
    Delay(u64),
}

impl Fault {
    pub const fn name(self) -> &'static str {
        match self {
            Self::RequestLost => "request-lost",
            Self::ResponseLost => "response-lost",
            Self::Duplicate => "duplicate",
            Self::LateDuplicate => "late-duplicate",
            Self::Delay(_) => "delay",
        }
    }
}

/// The rates of PLAN 4.3, per operation that sends (a draw with no fault is the common case).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaultRates {
    pub request_lost: f64,
    pub response_lost: f64,
    /// Duplicate delivery; half of it is the late kind.
    pub duplicate: f64,
    pub delay: f64,
}

impl FaultRates {
    /// 2 %, 2 %, 1 %, 3 % (PLAN 4.3).
    pub const PLAN: Self = Self { request_lost: 0.02, response_lost: 0.02, duplicate: 0.01, delay: 0.03 };
    pub const NONE: Self = Self { request_lost: 0.0, response_lost: 0.0, duplicate: 0.0, delay: 0.0 };

    /// The fault of one operation, drawn from its seed: at most one.
    pub fn draw(&self, rng: &mut SplitMix64) -> Option<Fault> {
        let r = rng.unit();
        let mut edge = self.request_lost;
        if r < edge {
            return Some(Fault::RequestLost);
        }
        edge += self.response_lost;
        if r < edge {
            return Some(Fault::ResponseLost);
        }
        edge += self.duplicate;
        if r < edge {
            return Some(if rng.chance(0.5) { Fault::Duplicate } else { Fault::LateDuplicate });
        }
        edge += self.delay;
        if r < edge {
            return Some(Fault::Delay(rng.range(0, 5_000)));
        }
        None
    }

    pub fn to_json(&self) -> Value {
        json!({ "request_lost": self.request_lost, "response_lost": self.response_lost, "duplicate_delivery": self.duplicate, "delay_and_reorder": self.delay })
    }
}

/// What the faults and the transport did, summed over the run.
#[derive(Default)]
pub struct Counts {
    pub requests: AtomicU64,
    pub request_lost: AtomicU64,
    pub response_lost: AtomicU64,
    pub duplicate: AtomicU64,
    pub late_duplicate: AtomicU64,
    pub delayed: AtomicU64,
    pub offline_refusals: AtomicU64,
    pub replays_compared: AtomicU64,
    pub status_2xx: AtomicU64,
    pub status_4xx: AtomicU64,
    pub status_5xx: AtomicU64,
    pub transport_errors: AtomicU64,
}

impl Counts {
    pub fn to_json(&self) -> Value {
        let n = |a: &AtomicU64| a.load(Ordering::Relaxed);
        json!({
            "requests": n(&self.requests), "request_lost": n(&self.request_lost), "response_lost": n(&self.response_lost),
            "duplicate_delivery": n(&self.duplicate), "late_duplicate_delivery": n(&self.late_duplicate), "delayed": n(&self.delayed),
            "offline_refusals": n(&self.offline_refusals), "replays_compared": n(&self.replays_compared),
            "status_2xx": n(&self.status_2xx), "status_4xx": n(&self.status_4xx), "status_5xx": n(&self.status_5xx), "transport_errors": n(&self.transport_errors),
        })
    }
}

/// The spans in which the server was being restarted or was unreachable; failures inside them are allowed (SP9).
pub struct Windows {
    t0: Instant,
    spans: Mutex<Vec<(i64, i64)>>,
}

impl Windows {
    pub fn new(t0: Instant) -> Arc<Self> {
        Arc::new(Self { t0, spans: Mutex::new(Vec::new()) })
    }

    pub fn now_ms(&self) -> i64 {
        i64::try_from(self.t0.elapsed().as_millis()).unwrap_or(i64::MAX)
    }

    /// A restart begins.
    pub fn open(&self) {
        let now = self.now_ms();
        self.spans.lock().unwrap_or_else(PoisonError::into_inner).push((now, i64::MAX));
    }

    /// The server answers again.
    pub fn close(&self) {
        let now = self.now_ms();
        if let Some(last) = self.spans.lock().unwrap_or_else(PoisonError::into_inner).last_mut()
            && last.1 == i64::MAX
        {
            last.1 = now;
        }
    }

    pub fn count(&self) -> usize {
        self.spans.lock().unwrap_or_else(PoisonError::into_inner).len()
    }

    /// True while a failure is allowed: a window is open, or closed less than the margin ago.
    pub fn failing_allowed_now(&self) -> bool {
        self.contains(self.now_ms(), 0)
    }

    /// Whether a request that began at `at_ms` and took `took_ms` overlaps a window, with the margins.
    pub fn contains(&self, at_ms: i64, took_ms: u64) -> bool {
        let finished = at_ms.saturating_add(i64::try_from(took_ms).unwrap_or(i64::MAX));
        self.spans.lock().unwrap_or_else(PoisonError::into_inner).iter().any(|(start, end)| {
            let end = if *end == i64::MAX { i64::MAX } else { end.saturating_add(WINDOW_AFTER_MS) };
            finished >= start.saturating_sub(WINDOW_BEFORE_MS) && at_ms <= end
        })
    }
}

/// Everything the transports of one run share.
pub struct Shared {
    pub t0: Instant,
    pub counts: Counts,
    pub windows: Arc<Windows>,
    /// Latencies in milliseconds, of the requests that reached the server.
    latencies: Mutex<Vec<u32>>,
    /// SP4: a replay answered differently, a key used for two different requests, a key counter that went back.
    idempotency: Mutex<Vec<String>>,
    /// SP9: a 5xx or a dead server outside a window, a request over 15 s.
    liveness: Mutex<Vec<String>>,
    liveness_total: AtomicU64,
    idempotency_total: AtomicU64,
    /// Delays are divided by this (1 in wall mode, large in time-travel mode, where the clock is a number).
    delay_scale: u64,
    /// The simulated now in ms; reads of it stamp nothing, it is only here so evidence can name it.
    pub sim_now: AtomicI64,
}

fn keep(list: &Mutex<Vec<String>>, total: &AtomicU64, text: String) {
    total.fetch_add(1, Ordering::Relaxed);
    let mut list = list.lock().unwrap_or_else(PoisonError::into_inner);
    if list.len() < KEEP {
        list.push(text);
    }
}

impl Shared {
    pub fn new(delay_scale: u64) -> Arc<Self> {
        let t0 = Instant::now();
        Arc::new(Self {
            t0,
            counts: Counts::default(),
            windows: Windows::new(t0),
            latencies: Mutex::new(Vec::new()),
            idempotency: Mutex::new(Vec::new()),
            liveness: Mutex::new(Vec::new()),
            liveness_total: AtomicU64::new(0),
            idempotency_total: AtomicU64::new(0),
            delay_scale: delay_scale.max(1),
            sim_now: AtomicI64::new(0),
        })
    }

    pub fn idempotency_violations(&self) -> (u64, Vec<String>) {
        (self.idempotency_total.load(Ordering::Relaxed), self.idempotency.lock().unwrap_or_else(PoisonError::into_inner).clone())
    }

    pub fn liveness_violations(&self) -> (u64, Vec<String>) {
        (self.liveness_total.load(Ordering::Relaxed), self.liveness.lock().unwrap_or_else(PoisonError::into_inner).clone())
    }

    /// Every latency kept so far, in ms.
    pub fn latencies(&self) -> Vec<u32> {
        self.latencies.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// p50, p95 and max of the latencies so far, in ms (0s when none).
    pub fn latency_summary(&self) -> (u64, u64, u64, usize) {
        summarize(&self.latencies())
    }
}

/// p50, p95, max and count of latencies in ms.
pub fn summarize(latencies: &[u32]) -> (u64, u64, u64, usize) {
    let mut v = latencies.to_vec();
    v.sort_unstable();
    let at = |p: usize| -> u64 {
        if v.is_empty() {
            return 0;
        }
        let i = (v.len().saturating_mul(p)).div_ceil(100).saturating_sub(1).min(v.len() - 1);
        v.get(i).copied().map_or(0, u64::from)
    };
    (at(50), at(95), v.last().copied().map_or(0, u64::from), v.len())
}

/// A device's side of the network: what is armed for its next request, whether it is offline, the keys it has used.
pub struct Link {
    pub who: String,
    armed: Mutex<VecDeque<Fault>>,
    offline: AtomicBool,
    late: Mutex<Vec<LateCopy>>,
    /// Key → fingerprint of the request that first used it.
    keys: Mutex<HashMap<String, u64>>,
    /// The highest counter seen in a key `<device hex>-<n>`.
    max_counter: AtomicU64,
    requests: AtomicU64,
}

struct LateCopy {
    request: Vec<u8>,
    first_reply: Vec<u8>,
    due: u64,
    describe: String,
}

impl Link {
    pub fn new(who: &str) -> Arc<Self> {
        Arc::new(Self {
            who: who.to_owned(),
            armed: Mutex::new(VecDeque::new()),
            offline: AtomicBool::new(false),
            late: Mutex::new(Vec::new()),
            keys: Mutex::new(HashMap::new()),
            max_counter: AtomicU64::new(0),
            requests: AtomicU64::new(0),
        })
    }

    pub fn arm(&self, fault: Fault) {
        self.armed.lock().unwrap_or_else(PoisonError::into_inner).push_back(fault);
    }

    pub fn disarm(&self) {
        self.armed.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }

    pub fn set_offline(&self, offline: bool) {
        self.offline.store(offline, Ordering::SeqCst);
    }

    pub fn is_offline(&self) -> bool {
        self.offline.load(Ordering::SeqCst)
    }

    pub fn requests_sent(&self) -> u64 {
        self.requests.load(Ordering::Relaxed)
    }
}

/// FNV-1a over a request's path and body: what makes two requests "the same" for the key check.
fn fingerprint(path: &str, body: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in path.bytes().chain([0u8]).chain(body.bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

struct Meta {
    method: &'static str,
    path: String,
    idem: Option<String>,
}

fn meta_of(request: &[u8]) -> (Meta, u64) {
    match NetRequest::from_bytes(request) {
        Ok(r) => {
            let method = match r.method {
                Method::Get => "GET",
                Method::Post => "POST",
                Method::Put => "PUT",
                Method::Delete => "DELETE",
            };
            let idem = r.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("idempotency-key")).map(|(_, v)| v.clone());
            let fp = fingerprint(&r.path, &r.body);
            (Meta { method, path: r.path, idem }, fp)
        }
        Err(_) => (Meta { method: "?", path: String::new(), idem: None }, 0),
    }
}

fn short(text: &str) -> String {
    let mut s: String = text.chars().take(120).collect();
    if text.chars().count() > 120 {
        s.push_str("...");
    }
    s
}

/// `ReqwestTransport` with the faults, the offline switch and the books of SP4 and SP9. Clones share the link and the totals.
#[derive(Clone)]
pub struct FaultTransport {
    inner: ReqwestTransport,
    link: Arc<Link>,
    shared: Arc<Shared>,
}

impl FaultTransport {
    pub fn new(server: &str, link: Arc<Link>, shared: Arc<Shared>) -> Self {
        Self { inner: ReqwestTransport::new(server), link, shared }
    }

    pub fn link(&self) -> &Arc<Link> {
        &self.link
    }

    /// One exchange with the server: timed, counted, and checked for SP9. Returns the reply bytes and the status.
    fn exchange(&self, request: &[u8], meta: &Meta, tag: &str) -> Result<(Vec<u8>, Option<u16>), NetTransportError> {
        let sh = &self.shared;
        let at_ms = sh.windows.now_ms();
        let began = Instant::now();
        let result = self.inner.send(request);
        let took = u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX);
        sh.counts.requests.fetch_add(1, Ordering::Relaxed);
        self.link.requests.fetch_add(1, Ordering::Relaxed);
        sh.latencies.lock().unwrap_or_else(PoisonError::into_inner).push(u32::try_from(took).unwrap_or(u32::MAX));
        let status = result.as_ref().ok().and_then(|b| NetResponse::from_bytes(b).ok()).map(|r| r.status);
        let in_window = sh.windows.contains(at_ms, took);
        match (&result, status) {
            (Err(e), _) => {
                sh.counts.transport_errors.fetch_add(1, Ordering::Relaxed);
                if !in_window {
                    keep(&sh.liveness, &sh.liveness_total, format!("{} {} {}{tag}: no answer outside a restart window: {e}", self.link.who, meta.method, meta.path));
                }
            }
            (Ok(_), Some(200..=299)) => {
                sh.counts.status_2xx.fetch_add(1, Ordering::Relaxed);
            }
            (Ok(_), Some(500..=599)) => {
                sh.counts.status_5xx.fetch_add(1, Ordering::Relaxed);
                if !in_window {
                    keep(&sh.liveness, &sh.liveness_total, format!("{} {} {}{tag}: status {} outside a restart window", self.link.who, meta.method, meta.path, status.unwrap_or(0)));
                }
            }
            (Ok(_), Some(_)) => {
                sh.counts.status_4xx.fetch_add(1, Ordering::Relaxed);
            }
            (Ok(_), None) => {}
        }
        if took > SLOW_MS {
            keep(&sh.liveness, &sh.liveness_total, format!("{} {} {}: took {took} ms (over {SLOW_MS} ms)", self.link.who, meta.method, meta.path));
        }
        result.map(|bytes| (bytes, status))
    }

    /// SP4: the key's first use fixes what it means, and its counter only goes up.
    fn check_key(&self, meta: &Meta, fp: u64) {
        let Some(key) = &meta.idem else { return };
        let mut keys = self.link.keys.lock().unwrap_or_else(PoisonError::into_inner);
        match keys.get(key) {
            Some(first) if *first != fp => keep(
                &self.shared.idempotency,
                &self.shared.idempotency_total,
                format!("{}: the key {key} was used for two different requests ({} {})", self.link.who, meta.method, meta.path),
            ),
            Some(_) => {}
            None => {
                keys.insert(key.clone(), fp);
                let counter = key.rsplit('-').next().and_then(|n| n.parse::<u64>().ok());
                if let Some(counter) = counter {
                    let before = self.link.max_counter.fetch_max(counter, Ordering::SeqCst);
                    if counter <= before {
                        keep(
                            &self.shared.idempotency,
                            &self.shared.idempotency_total,
                            format!("{}: a new key {key} has counter {counter}, not above {before} (the counter went back)", self.link.who),
                        );
                    }
                }
            }
        }
    }

    /// SP4: two answers to the same key must be the same answer.
    fn compare(&self, meta: &Meta, first: &[u8], second: &[u8]) {
        if meta.idem.is_none() {
            return;
        }
        self.shared.counts.replays_compared.fetch_add(1, Ordering::Relaxed);
        let (a, b) = (NetResponse::from_bytes(first), NetResponse::from_bytes(second));
        if let (Ok(a), Ok(b)) = (a, b)
            && !matches!(a.status, 401 | 403)
            && !matches!(b.status, 401 | 403)
            && (a.status != b.status || a.body != b.body)
        {
            keep(
                &self.shared.idempotency,
                &self.shared.idempotency_total,
                format!(
                    "{} {} {} key {}: the first answer was {} {}, the replay {} {}",
                    self.link.who,
                    meta.method,
                    meta.path,
                    meta.idem.as_deref().unwrap_or(""),
                    a.status,
                    short(&a.body),
                    b.status,
                    short(&b.body)
                ),
            );
        }
    }

    /// Sends the copies that were held back and are now due.
    fn deliver_late(&self) {
        let now = self.link.requests.load(Ordering::Relaxed);
        let due: Vec<LateCopy> = {
            let mut late = self.link.late.lock().unwrap_or_else(PoisonError::into_inner);
            let (due, rest): (Vec<LateCopy>, Vec<LateCopy>) = std::mem::take(&mut *late).into_iter().partition(|c| c.due <= now);
            *late = rest;
            due
        };
        for copy in due {
            let (meta, _) = meta_of(&copy.request);
            self.shared.counts.late_duplicate.fetch_add(1, Ordering::Relaxed);
            if let Ok((reply, _)) = self.exchange(&copy.request, &meta, " [late duplicate]") {
                self.compare(&meta, &copy.first_reply, &reply);
            } else {
                // The late copy found no server: it is lost, as a packet can be.
                let _ = copy.describe;
            }
        }
    }
}

impl NetTransport for FaultTransport {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        let (meta, fp) = meta_of(request);
        if self.link.is_offline() {
            self.shared.counts.offline_refusals.fetch_add(1, Ordering::Relaxed);
            return Err(NetTransportError::Unavailable);
        }
        self.check_key(&meta, fp);
        self.deliver_late();
        let fault = self.link.armed.lock().unwrap_or_else(PoisonError::into_inner).pop_front();
        let counts = &self.shared.counts;
        match fault {
            None => self.exchange(request, &meta, "").map(|(b, _)| b),
            Some(Fault::RequestLost) => {
                counts.request_lost.fetch_add(1, Ordering::Relaxed);
                // The first copy never arrives; the phone sends the same bytes again.
                self.exchange(request, &meta, " [after a lost request]").map(|(b, _)| b)
            }
            Some(Fault::ResponseLost) => {
                counts.response_lost.fetch_add(1, Ordering::Relaxed);
                let first = self.exchange(request, &meta, "")?;
                let second = self.exchange(request, &meta, " [after a lost response]")?;
                self.compare(&meta, &first.0, &second.0);
                Ok(second.0)
            }
            Some(Fault::Duplicate) => {
                counts.duplicate.fetch_add(1, Ordering::Relaxed);
                let first = self.exchange(request, &meta, "")?;
                if let Ok(second) = self.exchange(request, &meta, " [duplicate]") {
                    self.compare(&meta, &first.0, &second.0);
                }
                Ok(first.0)
            }
            Some(Fault::LateDuplicate) => {
                let first = self.exchange(request, &meta, "")?;
                let due = self.link.requests.load(Ordering::Relaxed).saturating_add(u64::from(LATE_AFTER_REQUESTS));
                if meta.idem.is_some() {
                    self.link.late.lock().unwrap_or_else(PoisonError::into_inner).push(LateCopy {
                        request: request.to_vec(),
                        first_reply: first.0.clone(),
                        due,
                        describe: format!("{} {}", meta.method, meta.path),
                    });
                }
                Ok(first.0)
            }
            Some(Fault::Delay(ms)) => {
                counts.delayed.fetch_add(1, Ordering::Relaxed);
                std::thread::sleep(Duration::from_millis(ms / self.shared.delay_scale));
                self.exchange(request, &meta, " [delayed]").map(|(b, _)| b)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_draw_each_fault_about_as_often_as_asked() {
        let mut rng = SplitMix64::new(5);
        let mut n = [0u32; 5];
        let total = 200_000u32;
        for _ in 0..total {
            match FaultRates::PLAN.draw(&mut rng) {
                Some(Fault::RequestLost) => n[0] += 1,
                Some(Fault::ResponseLost) => n[1] += 1,
                Some(Fault::Duplicate | Fault::LateDuplicate) => n[2] += 1,
                Some(Fault::Delay(ms)) => {
                    assert!(ms <= 5_000);
                    n[3] += 1;
                }
                None => n[4] += 1,
            }
        }
        let pct = |c: u32| f64::from(c) / f64::from(total) * 100.0;
        assert!((pct(n[0]) - 2.0).abs() < 0.2, "{}", pct(n[0]));
        assert!((pct(n[1]) - 2.0).abs() < 0.2, "{}", pct(n[1]));
        assert!((pct(n[2]) - 1.0).abs() < 0.15, "{}", pct(n[2]));
        assert!((pct(n[3]) - 3.0).abs() < 0.25, "{}", pct(n[3]));
    }

    #[test]
    fn windows_allow_failures_inside_and_a_little_around() {
        let w = Windows::new(Instant::now());
        assert!(!w.contains(0, 10));
        w.open();
        assert!(w.contains(w.now_ms(), 0));
        w.close();
        assert!(w.contains(w.now_ms(), 0), "a request just after the window is inside the margin");
        assert!(!w.contains(w.now_ms() + 60_000, 1), "a long time after it is not");
        assert_eq!(w.count(), 1);
    }

    #[test]
    fn the_key_book_flags_a_reused_key_and_a_counter_that_went_back() {
        let shared = Shared::new(1);
        let link = Link::new("t");
        let t = FaultTransport::new("http://127.0.0.1:1", link, shared.clone());
        let m = |key: &str| Meta { method: "POST", path: "/x".to_owned(), idem: Some(key.to_owned()) };
        t.check_key(&m("dev-5"), 1);
        t.check_key(&m("dev-5"), 1);
        assert_eq!(shared.idempotency_violations().0, 0, "the same key for the same request is a resend");
        t.check_key(&m("dev-5"), 2);
        assert_eq!(shared.idempotency_violations().0, 1, "the same key for another request");
        t.check_key(&m("dev-3"), 3);
        assert_eq!(shared.idempotency_violations().0, 2, "a new key under the highest counter");
        t.check_key(&m("dev-6"), 4);
        assert_eq!(shared.idempotency_violations().0, 2);
    }

    #[test]
    fn latency_summary_is_percentiles() {
        let shared = Shared::new(1);
        shared.latencies.lock().unwrap_or_else(PoisonError::into_inner).extend(1..=100);
        assert_eq!(shared.latency_summary(), (50, 95, 100, 100));
    }
}
