//! Owner unit: md-push
//! Module `fcm` of md-push: the FCM data-message request (ADR-005 D3), plus the types both senders share (transport, notice, error, the `WakeChannel` adapter), because `lib.rs` is not this unit's file.
//!
//! shortcut: bearer tokens (FCM OAuth, APNs JWT) are minted by the caller through `PushConfig::bearer`, and the real HTTP/2 transport is the caller's `HttpTransport`; upgrade when the server wires push.

use std::future::Future;
use std::sync::Arc;

use md_notify::ports::{WakeChannel, WakeChannelError};
use md_types::ids::{DeviceId, Seq};
use md_types::time::Timestamp;

use crate::apns;

/// One POST. Header names are lower case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpRequest {
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

/// The only way this crate reaches the network; tests inject a fake.
pub trait HttpTransport: Send + Sync + 'static {
    fn send(&self, request: HttpRequest) -> impl Future<Output = Result<HttpResponse, String>> + Send;
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PushError {
    /// The service says the token is dead; the caller drops it.
    #[error("the push token is gone")]
    TokenGone,
    #[error("no push token for the device")]
    NoToken,
    #[error("invalid push request: {0}")]
    Invalid(&'static str),
    #[error("the push service answered {0}")]
    Rejected(u16),
    #[error("transport failure: {0}")]
    Transport(String),
}

/// What a push may carry: the display line and sequence number, plus delivery hints (ADR-005 D1, D3, D4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub display_line: String,
    pub seq: Seq,
    pub urgent: bool,
    pub collapse_key: String,
    pub expires_at: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Fcm { token: String },
    Apns { token: String, topic: String },
}

/// Where tokens and the pending notice of a device come from (the server's store).
pub trait PushDirectory: Send + Sync + 'static {
    fn target(&self, device: DeviceId) -> Option<(Target, Notice)>;
    /// Called when the service reports the token gone.
    fn token_gone(&self, device: DeviceId);
}

pub struct PushConfig {
    pub fcm_project: String,
    pub apns_sandbox: bool,
    /// The current bearer for the service; `true` asks for FCM, `false` for APNs.
    pub bearer: Box<dyn Fn(bool) -> String + Send + Sync>,
    pub now: Box<dyn Fn() -> Timestamp + Send + Sync>,
}

/// JSON string content (no surrounding quotes).
pub(crate) fn escape_json(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// A high or normal priority data message with a collapse key and a time to live; the data is the display line and the sequence number only.
pub fn build_request(
    project: &str,
    token: &str,
    bearer: &str,
    notice: &Notice,
    now: Timestamp,
) -> Result<HttpRequest, PushError> {
    let visible = |v: &str| !v.is_empty() && v.bytes().all(|b| b.is_ascii_graphic());
    if !visible(project) || !visible(bearer) || token.is_empty() || !visible(&notice.collapse_key) {
        return Err(PushError::Invalid("project, bearer, token or collapse key is empty or not visible ASCII"));
    }
    let ttl = (notice.expires_at.unix_millis() - now.unix_millis()).max(0) / 1000;
    let body = format!(
        "{{\"message\":{{\"token\":\"{}\",\"data\":{{\"line\":\"{}\",\"seq\":\"{}\"}},\"android\":{{\"collapse_key\":\"{}\",\"priority\":\"{}\",\"ttl\":\"{}s\"}}}}}}",
        escape_json(token),
        escape_json(&notice.display_line),
        notice.seq.get(),
        escape_json(&notice.collapse_key),
        if notice.urgent { "HIGH" } else { "NORMAL" },
        ttl
    );
    Ok(HttpRequest {
        url: format!("https://fcm.googleapis.com/v1/projects/{project}/messages:send"),
        headers: vec![
            ("authorization".into(), format!("Bearer {bearer}")),
            ("content-type".into(), "application/json".into()),
        ],
        body: body.into_bytes(),
    })
}

/// 404 (UNREGISTERED) means the token is dead.
pub fn read_response(response: &HttpResponse) -> Result<(), PushError> {
    match response.status {
        200..=299 => Ok(()),
        404 => Err(PushError::TokenGone),
        status => Err(PushError::Rejected(status)),
    }
}

type ReadResponse = fn(&HttpResponse) -> Result<(), PushError>;

struct Inner<T, D> {
    transport: T,
    directory: D,
    config: PushConfig,
}

/// The `WakeChannel` for FCM and APNs. `wake` hands the send to the captured tokio runtime and returns at once.
pub struct PushWake<T, D> {
    inner: Arc<Inner<T, D>>,
    handle: tokio::runtime::Handle,
}

impl<T: HttpTransport, D: PushDirectory> PushWake<T, D> {
    pub fn new(transport: T, directory: D, config: PushConfig, handle: tokio::runtime::Handle) -> Self {
        Self { inner: Arc::new(Inner { transport, directory, config }), handle }
    }

    /// Sends one push and waits for the answer; a dead token is reported to the directory and returned as `PushError::TokenGone`.
    pub async fn push(&self, device: DeviceId) -> Result<(), PushError> {
        self.inner.push(device).await
    }
}

impl<T: HttpTransport, D: PushDirectory> Inner<T, D> {
    async fn push(&self, device: DeviceId) -> Result<(), PushError> {
        let (target, notice) = self.directory.target(device).ok_or(PushError::NoToken)?;
        let cfg = &self.config;
        let (request, read): (_, ReadResponse) = match &target {
            Target::Fcm { token } => (
                build_request(&cfg.fcm_project, token, &(cfg.bearer)(true), &notice, (cfg.now)())?,
                read_response,
            ),
            Target::Apns { token, topic } => (
                apns::build_request(token, topic, cfg.apns_sandbox, &(cfg.bearer)(false), &notice)?,
                apns::read_response,
            ),
        };
        let response = self.transport.send(request).await.map_err(PushError::Transport)?;
        let result = read(&response);
        if result == Err(PushError::TokenGone) {
            self.directory.token_gone(device);
        }
        result
    }
}

impl<T: HttpTransport, D: PushDirectory> WakeChannel for PushWake<T, D> {
    fn wake(&self, device: DeviceId) -> Result<(), WakeChannelError> {
        // Fail fast on what can be known now; the answer of the service arrives later.
        if self.inner.directory.target(device).is_none() {
            return Err(WakeChannelError::Refused(PushError::NoToken.to_string()));
        }
        let inner = Arc::clone(&self.inner);
        // A failed wake costs latency only: the outbox sync and polling are the backstop (ADR-005 D1).
        self.handle.spawn(async move {
            let _ = inner.push(device).await;
        });
        Ok(())
    }
}
