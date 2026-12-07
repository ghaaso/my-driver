//! Owner unit: md-server-edge
//! Module `edge` of md-server: the ADR-004 D12 edge stack (trace, request-id, catch-panic, error mapping, timeout, body limit,
//! concurrency limit with explicit load shedding), `application/problem+json` errors, liveness, graceful shutdown.

use std::{any::Any, io, time::Duration};

use axum::{
    BoxError, Router,
    body::Body,
    error_handling::HandleErrorLayer,
    http::{HeaderValue, Request, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use tokio_util::sync::CancellationToken;
use tower::{ServiceBuilder, limit::GlobalConcurrencyLimitLayer, load_shed::LoadShedLayer, timeout::TimeoutLayer};
use tower_http::{
    catch_panic::CatchPanicLayer,
    limit::RequestBodyLimitLayer,
    request_id::{MakeRequestId, PropagateRequestIdLayer, RequestId, SetRequestIdLayer},
    trace::TraceLayer,
};

/// Edge limits. Defaults are planning figures (ADR-004 D14 is an estimate until the load test, SRV-22).
#[derive(Clone, Debug)]
pub struct EdgeConfig {
    pub timeout: Duration,
    pub body_limit: usize,
    pub max_in_flight: usize,
    pub retry_after_secs: u32,
}

impl Default for EdgeConfig {
    fn default() -> Self {
        Self { timeout: Duration::from_secs(15), body_limit: 8 * 1024 * 1024, max_in_flight: 512, retry_after_secs: 1 }
    }
}

/// An `application/problem+json` response with a stable type URI (SRV-13).
pub fn problem(status: StatusCode, slug: &str, title: &str) -> Response {
    let body = serde_json::json!({
        "type": format!("urn:my-driver:problem:{slug}"),
        "title": title,
        "status": status.as_u16(),
    });
    let mut res = (status, body.to_string()).into_response();
    res.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/problem+json"));
    res
}

#[derive(Clone, Copy)]
struct RandomId;

impl MakeRequestId for RandomId {
    fn make_request_id<B>(&mut self, _: &Request<B>) -> Option<RequestId> {
        let mut raw = [0u8; 16];
        getrandom::fill(&mut raw).ok()?;
        let hex: String = raw.iter().map(|b| format!("{b:02x}")).collect();
        HeaderValue::from_str(&hex).ok().map(RequestId::new)
    }
}

fn panic_response(_: Box<dyn Any + Send + 'static>) -> Response<Body> {
    // The panic payload can hold internal detail; never echo it.
    problem(StatusCode::INTERNAL_SERVER_ERROR, "internal", "Internal error")
}

fn error_response(retry_after_secs: u32, err: &BoxError) -> Response {
    if err.is::<tower::timeout::error::Elapsed>() {
        problem(StatusCode::REQUEST_TIMEOUT, "timeout", "Request timed out")
    } else if err.is::<tower::load_shed::error::Overloaded>() {
        let mut res = problem(StatusCode::SERVICE_UNAVAILABLE, "overloaded", "Server is busy, retry later");
        res.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from(retry_after_secs));
        res
    } else {
        problem(StatusCode::INTERNAL_SERVER_ERROR, "internal", "Internal error")
    }
}

/// Wrap `router` in the edge stack, outermost first as ADR-004 D12 lists it. `/healthz` (liveness only) sits outside the
/// limits so a shedding server still answers its probe.
pub fn edge_stack(router: Router, cfg: &EdgeConfig) -> Router {
    let retry_after = cfg.retry_after_secs;
    let stack = ServiceBuilder::new()
        .layer(TraceLayer::new_for_http())
        .layer(SetRequestIdLayer::x_request_id(RandomId))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(CatchPanicLayer::custom(panic_response))
        .layer(HandleErrorLayer::new(move |err: BoxError| async move { error_response(retry_after, &err) }))
        .layer(TimeoutLayer::new(cfg.timeout))
        .layer(RequestBodyLimitLayer::new(cfg.body_limit))
        // Global: the plain ConcurrencyLimitLayer makes a new semaphore per wrapped route, and axum may re-wrap per request.
        .layer(LoadShedLayer::new())
        .layer(GlobalConcurrencyLimitLayer::new(cfg.max_in_flight));
    router.layer(stack).route("/healthz", get(|| async { "ok" }))
}

/// Serve until `shutdown` is cancelled, then let in-flight requests finish for at most `drain` (SRV-21).
pub async fn serve(listener: tokio::net::TcpListener, app: Router, shutdown: CancellationToken, drain: Duration) -> io::Result<()> {
    let server = axum::serve(listener, app).with_graceful_shutdown(shutdown.clone().cancelled_owned());
    tokio::select! {
        res = server => res,
        () = async { shutdown.cancelled().await; tokio::time::sleep(drain).await } => Ok(()),
    }
}

/// Structured JSON logs to stdout (SRV-20); call once at start-up.
pub fn init_logging() -> anyhow::Result<()> {
    tracing_subscriber::fmt().json().with_writer(io::stdout).try_init().map_err(|e| anyhow::anyhow!(e))
}
