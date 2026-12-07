//! Owner unit: md-x-server-metrics
//! Module `metrics` of md-server: golden-signal metrics (ADR-004 SRV-20) written by hand in the Prometheus text format, the
//! middleware that records them and writes one JSON log line per request, and the router served on the separate metrics listener.
//! Labels are route templates (`/v1/things/{id}`), never raw paths; a request that matched no route is `unmatched`. A log line holds
//! the method, route template, status and latency only: no header, body, query or path parameter.

use std::{
    collections::BTreeMap,
    fmt::Write,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicI64, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use axum::{
    Router,
    extract::{MatchedPath, Request, State},
    http::header,
    middleware::Next,
    response::Response,
    routing::get,
};

/// Upper bounds of the latency histogram in microseconds, with the `le` label of each (the last bucket is `+Inf`).
const BOUNDS_US: [u64; 11] = [5_000, 10_000, 25_000, 50_000, 100_000, 250_000, 500_000, 1_000_000, 2_500_000, 5_000_000, 10_000_000];
const BOUNDS_LE: [&str; 11] = ["0.005", "0.01", "0.025", "0.05", "0.1", "0.25", "0.5", "1", "2.5", "5", "10"];
const CLASSES: [&str; 5] = ["1xx", "2xx", "3xx", "4xx", "5xx"];

#[derive(Default)]
struct Route {
    by_class: [u64; 5],
    /// Non-cumulative: the last slot is the `+Inf` bucket.
    buckets: [u64; 12],
    sum_us: u64,
}

/// The recorded metrics. The label set is bounded by the router's templates plus `unmatched`.
#[derive(Default)]
pub struct Metrics {
    routes: Mutex<BTreeMap<String, Route>>,
    in_flight: AtomicI64,
    shed: AtomicU64,
    pool: Option<deadpool_postgres::Pool>,
}

impl Metrics {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the database pool whose saturation is exported.
    #[must_use]
    pub fn with_pool(mut self, pool: deadpool_postgres::Pool) -> Self {
        self.pool = Some(pool);
        self
    }

    /// One request shed by the edge stack's load shedding.
    pub fn count_shed(&self) {
        self.shed.fetch_add(1, Ordering::Relaxed);
    }

    pub fn observe(&self, route: &str, status: u16, took: Duration) {
        let us = u64::try_from(took.as_micros()).unwrap_or(u64::MAX);
        let class = usize::from((status / 100).clamp(1, 5) - 1);
        let slot = BOUNDS_US.iter().position(|b| us <= *b).unwrap_or(BOUNDS_US.len());
        let mut routes = self.routes.lock().unwrap_or_else(PoisonError::into_inner);
        let r = routes.entry(route.to_owned()).or_default();
        r.by_class[class] += 1;
        r.buckets[slot] += 1;
        r.sum_us = r.sum_us.saturating_add(us);
    }

    /// The Prometheus text exposition.
    pub fn render(&self) -> String {
        let mut o = String::new();
        let routes = self.routes.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = writeln!(o, "# HELP md_http_requests_total Requests by route template and status class.\n# TYPE md_http_requests_total counter");
        for (route, r) in routes.iter() {
            let route = escape(route);
            for (class, n) in CLASSES.iter().zip(r.by_class) {
                if n > 0 {
                    let _ = writeln!(o, "md_http_requests_total{{route=\"{route}\",class=\"{class}\"}} {n}");
                }
            }
        }
        let _ = writeln!(o, "# HELP md_http_request_duration_seconds Request latency by route template.\n# TYPE md_http_request_duration_seconds histogram");
        for (route, r) in routes.iter() {
            let route = escape(route);
            let mut cumulative = 0u64;
            for (le, n) in BOUNDS_LE.iter().zip(r.buckets) {
                cumulative += n;
                let _ = writeln!(o, "md_http_request_duration_seconds_bucket{{route=\"{route}\",le=\"{le}\"}} {cumulative}");
            }
            let count = cumulative + r.buckets[BOUNDS_US.len()];
            let _ = writeln!(o, "md_http_request_duration_seconds_bucket{{route=\"{route}\",le=\"+Inf\"}} {count}");
            let _ = writeln!(o, "md_http_request_duration_seconds_sum{{route=\"{route}\"}} {}.{:06}", r.sum_us / 1_000_000, r.sum_us % 1_000_000);
            let _ = writeln!(o, "md_http_request_duration_seconds_count{{route=\"{route}\"}} {count}");
        }
        drop(routes);
        let _ = writeln!(o, "# HELP md_http_requests_in_flight Requests being served.\n# TYPE md_http_requests_in_flight gauge");
        let _ = writeln!(o, "md_http_requests_in_flight {}", self.in_flight.load(Ordering::Relaxed).max(0));
        let _ = writeln!(o, "# HELP md_http_requests_shed_total Requests refused by load shedding.\n# TYPE md_http_requests_shed_total counter");
        let _ = writeln!(o, "md_http_requests_shed_total {}", self.shed.load(Ordering::Relaxed));
        if let Some(pool) = &self.pool {
            let s = pool.status();
            for (name, help, v) in [
                ("md_db_pool_max_size", "Configured pool size.", s.max_size.to_string()),
                ("md_db_pool_size", "Connections open.", s.size.to_string()),
                ("md_db_pool_available", "Idle connections.", s.available.to_string()),
                ("md_db_pool_waiting", "Tasks waiting for a connection.", s.waiting.to_string()),
            ] {
                let _ = writeln!(o, "# HELP {name} {help}\n# TYPE {name} gauge\n{name} {v}");
            }
        }
        o
    }
}

/// Label values: backslash, quote and newline escaped as the text format asks.
fn escape(v: &str) -> String {
    v.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

struct InFlight(Arc<Metrics>);

impl Drop for InFlight {
    fn drop(&mut self) {
        self.0.in_flight.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Outermost layer of the edge stack: counts, times and logs every request, and changes nothing about it. A request cut off by
/// the client is not counted (its future is dropped) but the in-flight gauge still goes down.
pub async fn track(State(m): State<Arc<Metrics>>, req: Request, next: Next) -> Response {
    let route = req.extensions().get::<MatchedPath>().map_or_else(|| "unmatched".to_owned(), |p| p.as_str().to_owned());
    let method = req.method().clone();
    m.in_flight.fetch_add(1, Ordering::Relaxed);
    let _guard = InFlight(m.clone());
    let started = Instant::now();
    let res = next.run(req).await;
    let took = started.elapsed();
    let status = res.status().as_u16();
    m.observe(&route, status, took);
    tracing::info!(
        target: "md_server::request",
        method = %method,
        route = %route,
        status,
        latency_us = u64::try_from(took.as_micros()).unwrap_or(u64::MAX),
        "request"
    );
    res
}

/// `GET /metrics` for the separate listener. It is never merged into the public router.
pub fn metrics_router(m: Arc<Metrics>) -> Router {
    Router::new()
        .route(
            "/metrics",
            get(|State(m): State<Arc<Metrics>>| async move {
                ([(header::CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")], m.render())
            }),
        )
        .with_state(m)
}
