//! Owner unit: md-p58-sim
//! md-faultproxy (PLAN D11, section 5): a plain `std::net` proxy between a phone (an emulator or a real one over `adb reverse`) and md-server.
//! It reads each request whole, then does what the control mode says with it:
//!
//! - `pass`: forward it and give back the reply;
//! - `lost-response`: forward it, wait for the server's whole reply, and close the client's connection without giving it (the server did the
//!   work; the phone sees the line die and sends the same bytes again);
//! - `delay <ms>`: hold it that long, then pass;
//! - `reset`: close the client's connection at once, without forwarding (a request lost on the way);
//! - `blackhole`: take the bytes and never answer, until the client gives up (a partition).
//!
//! Each mode may carry a probability (`p=0.3`, default 1) and a count (`count=N`: it applies to the next N requests, then the mode is `pass`).
//! The control port takes one line per connection (`mode lost-response p=0.5`, `mode delay 800`, `pass`, `status`) or an HTTP `GET /mode?...`
//! so `curl` works; the answer is one line. Every request is closed after its reply (`Connection: close`), so a mode applies per request.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::rng::SplitMix64;

const MAX_HEAD: usize = 64 * 1024;
const MAX_BODY: usize = 32 * 1024 * 1024;
const UPSTREAM_TIMEOUT: Duration = Duration::from_secs(60);
const BLACKHOLE_HOLD: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Pass,
    LostResponse,
    Delay(u64),
    Reset,
    Blackhole,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::LostResponse => "lost-response",
            Self::Delay(_) => "delay",
            Self::Reset => "reset",
            Self::Blackhole => "blackhole",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Setting {
    mode: Mode,
    probability: f64,
    /// Requests the mode still applies to; `None` is for ever.
    remaining: Option<u64>,
}

/// What the proxy has done.
#[derive(Default)]
pub struct Tally {
    pub requests: AtomicU64,
    pub forwarded: AtomicU64,
    pub replies_dropped: AtomicU64,
    pub delayed: AtomicU64,
    pub reset: AtomicU64,
    pub blackholed: AtomicU64,
    pub upstream_errors: AtomicU64,
}

impl Tally {
    pub fn line(&self) -> String {
        let n = |a: &AtomicU64| a.load(Ordering::Relaxed);
        format!(
            "requests={} forwarded={} replies_dropped={} delayed={} reset={} blackholed={} upstream_errors={}",
            n(&self.requests),
            n(&self.forwarded),
            n(&self.replies_dropped),
            n(&self.delayed),
            n(&self.reset),
            n(&self.blackholed),
            n(&self.upstream_errors)
        )
    }
}

/// Parses `mode lost-response p=0.5 count=3`, `delay 800`, `pass`, `reset` ... (the leading word `mode` is optional).
pub fn parse_setting(text: &str) -> Result<(Mode, f64, Option<u64>), String> {
    let mut words = text.split_whitespace().peekable();
    if words.peek() == Some(&"mode") {
        words.next();
    }
    let name = words.next().ok_or("no mode named")?;
    let mut probability = 1.0f64;
    let mut count = None;
    let mut ms = None;
    for w in words {
        if let Some(v) = w.strip_prefix("p=") {
            probability = v.parse::<f64>().map_err(|_| format!("p={v} is not a number"))?;
            if !(0.0..=1.0).contains(&probability) {
                return Err("p is 0..1".to_owned());
            }
        } else if let Some(v) = w.strip_prefix("count=") {
            count = Some(v.parse::<u64>().map_err(|_| format!("count={v} is not a number"))?);
        } else if let Ok(n) = w.parse::<u64>() {
            ms = Some(n);
        } else {
            return Err(format!("unknown word {w:?}"));
        }
    }
    let mode = match name {
        "pass" => Mode::Pass,
        "lost-response" => Mode::LostResponse,
        "delay" => Mode::Delay(ms.ok_or("delay needs milliseconds")?),
        "reset" => Mode::Reset,
        "blackhole" => Mode::Blackhole,
        other => return Err(format!("unknown mode {other:?} (pass, lost-response, delay <ms>, reset, blackhole)")),
    };
    Ok((mode, probability, count))
}

pub struct Proxy {
    pub forward: String,
    setting: Mutex<Setting>,
    rng: Mutex<SplitMix64>,
    pub tally: Tally,
}

impl Proxy {
    pub fn new(forward: &str, seed: u64) -> Arc<Self> {
        Arc::new(Self { forward: forward.to_owned(), setting: Mutex::new(Setting { mode: Mode::Pass, probability: 1.0, remaining: None }), rng: Mutex::new(SplitMix64::new(seed)), tally: Tally::default() })
    }

    pub fn set(&self, mode: Mode, probability: f64, count: Option<u64>) {
        *self.setting.lock().unwrap_or_else(PoisonError::into_inner) = Setting { mode, probability, remaining: count };
    }

    /// The mode for the next request: the setting, its probability drawn, its count taken down.
    fn next_mode(&self) -> Mode {
        let mut s = self.setting.lock().unwrap_or_else(PoisonError::into_inner);
        if s.mode == Mode::Pass {
            return Mode::Pass;
        }
        let hit = self.rng.lock().unwrap_or_else(PoisonError::into_inner).chance(s.probability);
        if !hit {
            return Mode::Pass;
        }
        let mode = s.mode;
        if let Some(n) = s.remaining.as_mut() {
            *n = n.saturating_sub(1);
            if *n == 0 {
                *s = Setting { mode: Mode::Pass, probability: 1.0, remaining: None };
            }
        }
        mode
    }

    pub fn describe(&self) -> String {
        let s = *self.setting.lock().unwrap_or_else(PoisonError::into_inner);
        format!("mode={} p={} remaining={} {}", s.mode.name(), s.probability, s.remaining.map_or_else(|| "unlimited".to_owned(), |n| n.to_string()), self.tally.line())
    }

    fn handle_control(self: &Arc<Self>, mut stream: TcpStream) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut line = String::new();
        if BufReader::new(&stream).read_line(&mut line).is_err() {
            return;
        }
        let line = line.trim();
        let (http, command) = match line.strip_prefix("GET ") {
            // `GET /mode?m=lost-response&p=0.5&count=1 HTTP/1.1` or `GET /status HTTP/1.1`
            Some(rest) => {
                let target = rest.split_whitespace().next().unwrap_or("");
                let command = if let Some(q) = target.strip_prefix("/mode?") {
                    q.split('&').map(|kv| kv.replacen("m=", "", 1).replacen("ms=", "", 1)).collect::<Vec<_>>().join(" ")
                } else {
                    target.trim_start_matches('/').to_owned()
                };
                (true, command)
            }
            None => (false, line.to_owned()),
        };
        let answer = if command.trim() == "status" {
            self.describe()
        } else {
            match parse_setting(&command) {
                Ok((mode, p, count)) => {
                    self.set(mode, p, count);
                    format!("ok {}", self.describe())
                }
                Err(e) => format!("error {e}"),
            }
        };
        let _ = if http {
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}\n", answer.len() + 1)
        } else {
            writeln!(stream, "{answer}")
        };
    }

    fn serve_client(self: &Arc<Self>, mut client: TcpStream) {
        let _ = client.set_read_timeout(Some(Duration::from_secs(30)));
        let Some(request) = read_message(&mut client, true) else { return };
        self.tally.requests.fetch_add(1, Ordering::Relaxed);
        match self.next_mode() {
            Mode::Reset => {
                self.tally.reset.fetch_add(1, Ordering::Relaxed);
            }
            Mode::Blackhole => {
                self.tally.blackholed.fetch_add(1, Ordering::Relaxed);
                // Take whatever else comes and answer nothing, until the client gives up.
                let until = Instant::now() + BLACKHOLE_HOLD;
                let mut sink = [0u8; 4096];
                let _ = client.set_read_timeout(Some(Duration::from_secs(1)));
                while Instant::now() < until {
                    match client.read(&mut sink) {
                        Ok(0) => break,
                        Ok(_) => {}
                        Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                        Err(_) => break,
                    }
                }
            }
            mode => {
                if let Mode::Delay(ms) = mode {
                    self.tally.delayed.fetch_add(1, Ordering::Relaxed);
                    std::thread::sleep(Duration::from_millis(ms));
                }
                match self.exchange(&request) {
                    Some(reply) => {
                        self.tally.forwarded.fetch_add(1, Ordering::Relaxed);
                        if mode == Mode::LostResponse {
                            self.tally.replies_dropped.fetch_add(1, Ordering::Relaxed);
                        } else {
                            let _ = client.write_all(&reply);
                            let _ = client.flush();
                        }
                    }
                    None => {
                        self.tally.upstream_errors.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        }
        let _ = client.shutdown(Shutdown::Both);
    }

    /// One request to the server on a connection of its own, the whole reply back (read to the end: the request says `Connection: close`).
    fn exchange(&self, request: &[u8]) -> Option<Vec<u8>> {
        let addr = self.forward.to_socket_addrs().ok()?.next()?;
        let mut up = TcpStream::connect_timeout(&addr, Duration::from_secs(5)).ok()?;
        let _ = up.set_read_timeout(Some(UPSTREAM_TIMEOUT));
        up.write_all(request).ok()?;
        let mut reply = Vec::new();
        let mut buf = [0u8; 16 * 1024];
        loop {
            match up.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    reply.extend_from_slice(buf.get(..n)?);
                    if reply.len() > MAX_BODY {
                        return None;
                    }
                }
                Err(_) => return None,
            }
        }
        Some(reply)
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Reads one HTTP message (head and a `Content-Length` body) from `stream`. When `rewrite` is set, its `Connection` header becomes `close`.
fn read_message(stream: &mut TcpStream, rewrite: bool) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    let mut buf = [0u8; 8192];
    let head_end = loop {
        if let Some(i) = find(&data, b"\r\n\r\n") {
            break i + 4;
        }
        if data.len() > MAX_HEAD {
            return None;
        }
        let n = stream.read(&mut buf).ok()?;
        if n == 0 {
            return None;
        }
        data.extend_from_slice(buf.get(..n)?);
    };
    let head = String::from_utf8_lossy(data.get(..head_end)?).into_owned();
    let mut length = 0usize;
    let mut lines: Vec<String> = Vec::new();
    for (i, line) in head.trim_end_matches("\r\n").split("\r\n").enumerate() {
        let lower = line.to_ascii_lowercase();
        if i > 0 && lower.starts_with("connection:") {
            continue;
        }
        if let Some(v) = lower.strip_prefix("content-length:") {
            length = v.trim().parse().ok()?;
        }
        if lower.starts_with("transfer-encoding:") && lower.contains("chunked") {
            return None;
        }
        lines.push(line.to_owned());
    }
    if length > MAX_BODY {
        return None;
    }
    while data.len() < head_end + length {
        let n = stream.read(&mut buf).ok()?;
        if n == 0 {
            return None;
        }
        data.extend_from_slice(buf.get(..n)?);
    }
    let body = data.get(head_end..head_end + length)?.to_vec();
    if !rewrite {
        return Some(data);
    }
    lines.push("Connection: close".to_owned());
    let mut out = lines.join("\r\n").into_bytes();
    out.extend_from_slice(b"\r\n\r\n");
    out.extend_from_slice(&body);
    Some(out)
}

/// Listens on `listen` and `control`; returns the proxy and the two listeners' addresses. The threads run for the life of the process.
pub fn start(listen: &str, control: &str, forward: &str, seed: u64) -> std::io::Result<(Arc<Proxy>, std::net::SocketAddr, std::net::SocketAddr)> {
    let proxy = Proxy::new(forward, seed);
    let data = TcpListener::bind(listen)?;
    let ctl = TcpListener::bind(control)?;
    let (data_addr, ctl_addr) = (data.local_addr()?, ctl.local_addr()?);
    let p = proxy.clone();
    std::thread::spawn(move || {
        for stream in data.incoming().flatten() {
            let p = p.clone();
            std::thread::spawn(move || p.serve_client(stream));
        }
    });
    let p = proxy.clone();
    std::thread::spawn(move || {
        for stream in ctl.incoming().flatten() {
            p.handle_control(stream);
        }
    });
    Ok((proxy, data_addr, ctl_addr))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_parse_with_probability_count_and_milliseconds() {
        assert_eq!(parse_setting("mode lost-response p=0.5 count=3"), Ok((Mode::LostResponse, 0.5, Some(3))));
        assert_eq!(parse_setting("delay 800"), Ok((Mode::Delay(800), 1.0, None)));
        assert_eq!(parse_setting("pass"), Ok((Mode::Pass, 1.0, None)));
        assert!(parse_setting("delay").is_err());
        assert!(parse_setting("lose").is_err());
        assert!(parse_setting("reset p=2").is_err());
    }

    #[test]
    fn a_count_ends_the_mode_and_a_probability_of_zero_never_hits() {
        let p = Proxy::new("127.0.0.1:1", 1);
        p.set(Mode::Reset, 1.0, Some(2));
        assert_eq!([p.next_mode(), p.next_mode(), p.next_mode()], [Mode::Reset, Mode::Reset, Mode::Pass]);
        p.set(Mode::Blackhole, 0.0, None);
        assert!((0..50).all(|_| p.next_mode() == Mode::Pass));
    }
}
