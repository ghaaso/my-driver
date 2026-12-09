//! Owner unit: md-x-int-host
//! `ReqwestTransport`: md-core's `NetTransport` over HTTP for the test vehicle (never the phone: there the shell's OkHttp moves the
//! bytes, ADR-001:79-82). It takes the K8 request envelope (`md_client::envelope`), sends it to `--server` and returns the K8 response
//! envelope; the path in the envelope is always relative, the base URL is the transport's.
//!
//! `send` is a blocking call. The HTTP work runs on one runtime of its own (a process-wide pool of a few worker threads), never on
//! the caller's: the caller is a plain thread (md-client is synchronous), and waits on a channel, so `send` also works when it is
//! called from inside another runtime's thread (that thread is then blocked for the call; the test vehicle accepts that).
//! Everything that comes back is untrusted and bounded: the body is read in chunks against a cap, redirects are not followed,
//! every request has a connect and a total timeout, and plain `http` is only used for a loopback address.

use std::collections::BTreeMap;
use std::sync::mpsc;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use md_client::device::check_path;
use md_client::envelope::{Method, NetRequest, NetResponse};
use md_core::ports::{NetTransport, NetTransportError};
use reqwest::header::{HeaderName, HeaderValue};

/// The largest response body this transport hands back.
pub const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;
/// Time to open a connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// Time for a whole exchange; the caller sees `Unavailable` after it.
const TOTAL_TIMEOUT: Duration = Duration::from_secs(30);
/// The wait on the runtime's answer: the exchange's own timeout plus a margin, so a stuck task cannot block a caller for ever.
const CALLER_WAIT: Duration = Duration::from_secs(40);
const RUNTIME_WORKERS: usize = 4;
/// Request headers the envelope may not set: the HTTP stack owns them.
const OWNED_HEADERS: [&str; 5] = ["host", "content-length", "connection", "transfer-encoding", "upgrade"];

/// Installs the process's TLS provider (`ring`, the one md-archive installs too). Idempotent: an Err only means one is installed.
/// Deprecated upstream for lack of post-quantum groups; the workspace builds rustls with `ring` only.
#[allow(deprecated)]
fn install_tls_provider() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

fn runtime() -> Result<&'static tokio::runtime::Runtime, NetTransportError> {
    static RUNTIME: OnceLock<Result<tokio::runtime::Runtime, String>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            install_tls_provider();
            tokio::runtime::Builder::new_multi_thread().worker_threads(RUNTIME_WORKERS).thread_name("md-reqwest").enable_all().build().map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(|e| NetTransportError::Refused(format!("no runtime for the transport: {e}")))
}

#[derive(Clone, Debug)]
pub struct ReqwestTransport {
    base_url: String,
    client: Arc<OnceLock<Result<reqwest::Client, String>>>,
}

impl ReqwestTransport {
    /// A transport that sends to `base_url` (the test vehicle's `--server` flag).
    pub fn new(base_url: &str) -> Self {
        Self { base_url: base_url.trim_end_matches('/').to_owned(), client: Arc::new(OnceLock::new()) }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    fn client(&self) -> Result<reqwest::Client, NetTransportError> {
        let made = self.client.get_or_init(|| {
            install_tls_provider();
            reqwest::Client::builder().connect_timeout(CONNECT_TIMEOUT).timeout(TOTAL_TIMEOUT).redirect(reqwest::redirect::Policy::none()).build().map_err(|e| e.to_string())
        });
        match made {
            Ok(client) => Ok(client.clone()),
            Err(e) => Err(NetTransportError::Refused(format!("no HTTP client: {e}"))),
        }
    }

    /// The URL of a request path, after the base URL has passed its checks: `https`, or `http` to a loopback address only.
    fn url_of(&self, path: &str) -> Result<String, NetTransportError> {
        check_path(path).map_err(|e| NetTransportError::Refused(e.to_string()))?;
        let url = reqwest::Url::parse(&self.base_url).map_err(|e| NetTransportError::Refused(format!("the server address is not a URL: {e}")))?;
        let loopback = url.host_str().is_some_and(|host| {
            let bare = host.trim_start_matches('[').trim_end_matches(']');
            bare.eq_ignore_ascii_case("localhost") || bare.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
        });
        let allowed = match url.scheme() {
            "https" => true,
            "http" => loopback,
            _ => false,
        };
        if !allowed || !url.username().is_empty() || url.password().is_some() {
            return Err(NetTransportError::Refused("the server address must be https, or http to a loopback address, with no credentials".to_owned()));
        }
        Ok(format!("{}{path}", self.base_url))
    }
}

fn to_reqwest_method(m: Method) -> reqwest::Method {
    match m {
        Method::Get => reqwest::Method::GET,
        Method::Post => reqwest::Method::POST,
        Method::Put => reqwest::Method::PUT,
        Method::Delete => reqwest::Method::DELETE,
    }
}

fn io_error(e: &reqwest::Error) -> NetTransportError {
    // The port's `Unavailable` carries no text; `MD_TRANSPORT_DEBUG=1` prints the cause for whoever runs the test vehicle.
    if std::env::var_os("MD_TRANSPORT_DEBUG").is_some() {
        eprintln!("md-owner-host transport: {e:?}");
    }
    if e.is_timeout() || e.is_connect() || e.is_request() || e.is_body() {
        NetTransportError::Unavailable
    } else {
        NetTransportError::Refused(format!("the exchange failed: {e}"))
    }
}

/// One exchange on the runtime: the response as a K8 envelope.
async fn exchange(client: reqwest::Client, method: Method, url: String, headers: BTreeMap<String, String>, body: Vec<u8>) -> Result<NetResponse, NetTransportError> {
    let mut request = client.request(to_reqwest_method(method), url);
    for (name, value) in &headers {
        if OWNED_HEADERS.iter().any(|h| name.eq_ignore_ascii_case(h)) {
            continue;
        }
        let name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| NetTransportError::Refused(format!("header name {name:?} is not valid")))?;
        let value = HeaderValue::from_str(value).map_err(|_| NetTransportError::Refused("a header value is not valid".to_owned()))?;
        request = request.header(name, value);
    }
    if !body.is_empty() || method != Method::Get {
        request = request.body(body);
    }
    let mut response = request.send().await.map_err(|e| io_error(&e))?;
    let status = response.status().as_u16();
    if response.content_length().is_some_and(|n| n > MAX_BODY_BYTES as u64) {
        return Err(NetTransportError::Refused("the answer is larger than this transport hands back".to_owned()));
    }
    let mut out_headers = BTreeMap::new();
    for (name, value) in response.headers() {
        if let Ok(text) = value.to_str() {
            out_headers.insert(name.as_str().to_owned(), text.to_owned());
        }
    }
    let mut bytes: Vec<u8> = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| io_error(&e))? {
        if bytes.len().saturating_add(chunk.len()) > MAX_BODY_BYTES {
            return Err(NetTransportError::Refused("the answer is larger than this transport hands back".to_owned()));
        }
        bytes.extend_from_slice(&chunk);
    }
    let mut out = NetResponse::new(status).with_body(&bytes);
    out.headers = out_headers;
    Ok(out)
}

impl NetTransport for ReqwestTransport {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        let envelope = NetRequest::from_bytes(request).map_err(|e| NetTransportError::Refused(e.to_string()))?;
        let url = self.url_of(&envelope.path)?;
        let body = envelope.body_bytes().map_err(|e| NetTransportError::Refused(e.to_string()))?;
        let client = self.client()?;
        let (tx, rx) = mpsc::channel();
        runtime()?.spawn(async move {
            // The caller may have given up; a failed send is not an error here.
            let _ = tx.send(exchange(client, envelope.method, url, envelope.headers, body).await);
        });
        let response = rx.recv_timeout(CALLER_WAIT).map_err(|_| NetTransportError::Unavailable)??;
        response.to_bytes().map_err(|e| NetTransportError::Refused(e.to_string()))
    }
}
