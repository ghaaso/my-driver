//! Tests of `md-server-edge`: PRV-001, G-36, G-48, G-49, plus the edge stack (SRV-14, SRV-21).

use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use axum::{
    Extension, Router,
    body::{Body, to_bytes},
    http::{HeaderValue, Request, StatusCode, header},
    middleware::from_fn_with_state,
    response::Response,
    routing::get,
};
use md_server::{
    auth::{Session, Sessions, ct_eq, require_bearer},
    edge::{EdgeConfig, edge_stack, serve},
    jobs::{JOBS_DDL, JobError, Jobs, Outcome, Trigger, jitter},
    tenant::{SET_TENANT_SQL, TenantError, rls_sql, tenant_value},
};
use md_types::ids::HouseholdId;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const B: HouseholdId = HouseholdId::from_u128(0xb);

fn get_req(auth: Option<&[u8]>) -> Request<Body> {
    let mut req = Request::builder().uri("/who");
    if let Some(v) = auth {
        req = req.header(header::AUTHORIZATION, HeaderValue::from_bytes(v).expect("header bytes"));
    }
    req.body(Body::empty()).expect("request")
}

/// `/who` answers with the tenant value of the authenticated session's household.
fn authed_app() -> Router {
    let mut sessions = Sessions::default();
    sessions.insert(b"token-a", Session { household: A });
    sessions.insert(b"token-b", Session { household: B });
    Router::new()
        .route("/who", get(|Extension(s): Extension<Session>| async move { tenant_value(s.household) }))
        .layer(from_fn_with_state(Arc::new(sessions), require_bearer))
}

async fn body_text(res: Response) -> String {
    String::from_utf8(to_bytes(res.into_body(), 1 << 20).await.expect("body").to_vec()).expect("utf8")
}

/// No read crosses households: a query with household A's credentials for household B's data fails.
#[tokio::test]
async fn prv_001() {
    // The tenant is set per transaction from the session, and only from it.
    assert!(SET_TENANT_SQL.contains("set_config('app.household_id', $1, true)"));
    let res = authed_app().oneshot(get_req(Some(b"Bearer token-a"))).await.expect("response");
    assert_eq!(body_text(res).await, tenant_value(A));
    let res = authed_app().oneshot(get_req(Some(b"Bearer token-b"))).await.expect("response");
    assert_eq!(body_text(res).await, tenant_value(B));
    assert_ne!(tenant_value(A), tenant_value(B));
    assert_eq!(tenant_value(A), "00000000-0000-0000-0000-00000000000a");

    // Every tenant table is ENABLE + FORCE with USING and WITH CHECK; an unset tenant matches no row.
    let [enable, force, policy] = rls_sql("jobs").expect("plain name");
    assert!(enable.ends_with("ENABLE ROW LEVEL SECURITY"));
    assert!(force.ends_with("FORCE ROW LEVEL SECURITY"));
    assert!(policy.contains("USING (") && policy.contains("WITH CHECK ("));
    assert!(policy.contains("NULLIF(current_setting('app.household_id', true), '')"));
    assert!(JOBS_DDL.contains("household_id uuid NOT NULL") && JOBS_DDL.contains("UNIQUE (household_id,"));

    // A table name is never spliced in unchecked.
    for bad in ["", "Jobs", "jobs; DROP TABLE jobs", "a.b", "j\"obs"] {
        assert_eq!(rls_sql(bad), Err(TenantError::BadTable(bad.to_owned())));
    }
}

/// Needs a live PostgreSQL role without BYPASSRLS; md-server has no PostgreSQL client dependency yet.
#[test]
#[ignore = "needs MD_PG_URL"]
fn prv_001_live_rls() {
    let url = std::env::var("MD_PG_URL").expect("MD_PG_URL");
    panic!("not written: md-server needs a tokio-postgres dependency to run RLS against {url}");
}

/// A credential compare with non-ASCII input returns failure, not an error, and is constant time.
#[tokio::test]
async fn g_36() {
    assert!(ct_eq(b"secret", b"secret"));
    assert!(!ct_eq(b"secret", b"secreT"));
    assert!(!ct_eq(b"secret", b"secre"));
    assert!(!ct_eq(b"a", b"a\0"), "a zero tail is a length mismatch, not padding");
    assert!(!ct_eq("sécret".as_bytes(), b"secret"));
    assert!(!ct_eq(&[0xff, 0xfe], b"secret"));
    assert!(ct_eq(&[0xff, 0xfe], &[0xff, 0xfe]));
    assert!(ct_eq(b"", b""));

    // Through the edge: non-ASCII header bytes are a 401, never a 500.
    for bad in [&b"Bearer \xff\xfe\xc3\xa9"[..], b"Bearer ", b"Bearer token-a ", b"bearer token-a", b"token-a"] {
        let res = authed_app().oneshot(get_req(Some(bad))).await.expect("response");
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{bad:?}");
        assert_eq!(res.headers()[header::WWW_AUTHENTICATE], "Bearer");
        assert_eq!(res.headers()[header::CONTENT_TYPE], "application/problem+json");
    }
    let res = authed_app().oneshot(get_req(None)).await.expect("response");
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    let res = authed_app().oneshot(get_req(Some(b"Bearer token-a"))).await.expect("response");
    assert_eq!(res.status(), StatusCode::OK);
}

/// The deployment record places the server in the users' region; no screen request needs more round trips than the stated budget.
#[test]
#[ignore = "fixture: deployment-record pending (evidence row)"]
fn g_48() {}

fn trigger(kind: &str, household: HouseholdId) -> Trigger {
    Trigger::new(kind, household, "Asia/Karachi", jiff::Timestamp::UNIX_EPOCH).expect("trigger")
}

/// A job run twice has the same effect; a failing job does not stop the others.
#[tokio::test(start_paused = true)]
async fn g_49() {
    let effect = Arc::new(AtomicU32::new(0));
    let flaky = Arc::new(AtomicU32::new(0));
    let mut jobs = Jobs::new(Duration::from_secs(5), 3, Duration::from_secs(1));
    let e = effect.clone();
    jobs.register(
        "count",
        Arc::new(move |_| {
            let e = e.clone();
            Box::pin(async move {
                e.fetch_add(1, Ordering::SeqCst);
                Ok(())
            })
        }),
    );
    jobs.register("fails", Arc::new(|_| Box::pin(async { Err(JobError::Failed("no".to_owned())) })));
    jobs.register("panics", Arc::new(|_| Box::pin(async { panic!("job bug") })));
    jobs.register("hangs", Arc::new(|_| Box::pin(std::future::pending())));
    let f = flaky.clone();
    jobs.register(
        "flaky",
        Arc::new(move |_| {
            let f = f.clone();
            Box::pin(async move {
                if f.fetch_add(1, Ordering::SeqCst) < 2 { Err(JobError::Failed("again".to_owned())) } else { Ok(()) }
            })
        }),
    );

    // Same trigger twice: one effect. A different household or due time is a different trigger.
    assert_eq!(jobs.run(&trigger("count", A)).await, Outcome::Done);
    assert_eq!(jobs.run(&trigger("count", A)).await, Outcome::Skipped);
    assert_eq!(effect.load(Ordering::SeqCst), 1);
    assert_eq!(jobs.run(&trigger("count", B)).await, Outcome::Done);
    assert_eq!(effect.load(Ordering::SeqCst), 2);

    // Failing, panicking and hanging jobs do not stop the ones after them.
    let all = [trigger("fails", A), trigger("panics", A), trigger("hangs", A), trigger("flaky", A), trigger("count", A), trigger("nope", A)];
    let out = jobs.run_all(&all).await;
    assert_eq!(
        out,
        [
            Outcome::Failed(JobError::Failed("no".to_owned())),
            Outcome::Failed(JobError::Panicked),
            Outcome::Failed(JobError::TimedOut),
            Outcome::Done,
            Outcome::Skipped,
            Outcome::Failed(JobError::UnknownKind("nope".to_owned())),
        ]
    );
    assert_eq!(flaky.load(Ordering::SeqCst), 3, "retried up to the bound, then succeeded");

    // A failed trigger is not marked done: a later run tries again.
    assert_eq!(jobs.run(&trigger("fails", A)).await, Outcome::Failed(JobError::Failed("no".to_owned())));

    // Every trigger carries a real household zone.
    let t = trigger("count", A);
    assert_eq!((t.zone(), t.household()), ("Asia/Karachi", A));
    assert_eq!(
        Trigger::new("count", A, "Mars/Olympus", jiff::Timestamp::UNIX_EPOCH).unwrap_err(),
        JobError::BadZone("Mars/Olympus".to_owned())
    );

    // Jitter is deterministic, bounded, and differs between households.
    let max = Duration::from_secs(60);
    assert_eq!(jitter("watchdog", A, max), jitter("watchdog", A, max));
    assert!(jitter("watchdog", A, max) < max);
    assert_ne!(jitter("watchdog", A, max), jitter("watchdog", B, max));
    assert_eq!(jitter("watchdog", A, Duration::ZERO), Duration::ZERO);
}

fn cfg() -> EdgeConfig {
    EdgeConfig { timeout: Duration::from_secs(1), body_limit: 16, max_in_flight: 1, retry_after_secs: 3 }
}

/// Load shedding: a second request while the only slot is busy gets 503 with Retry-After; the probe still answers.
#[tokio::test]
async fn edge_sheds_load_with_503_and_retry_after() {
    let (started, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let (s, r) = (started.clone(), release.clone());
    let app = edge_stack(
        Router::new().route(
            "/slow",
            get(move || {
                let (s, r) = (s.clone(), r.clone());
                async move {
                    s.notify_one();
                    r.notified().await;
                    "done"
                }
            }),
        ),
        &EdgeConfig { timeout: Duration::from_secs(30), ..cfg() },
    );
    let req = || Request::builder().uri("/slow").body(Body::empty()).expect("request");
    let first = tokio::spawn(app.clone().oneshot(req()));
    started.notified().await;
    let res = app.clone().oneshot(req()).await.expect("response");
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(res.headers()[header::RETRY_AFTER], "3");
    assert_eq!(res.headers()[header::CONTENT_TYPE], "application/problem+json");
    let health = app.clone().oneshot(Request::builder().uri("/healthz").body(Body::empty()).expect("request")).await.expect("response");
    assert_eq!(health.status(), StatusCode::OK);
    release.notify_one();
    assert_eq!(first.await.expect("join").expect("response").status(), StatusCode::OK);
}

/// Panic, timeout and body limit become problem+json responses; every response carries a request id.
#[tokio::test(start_paused = true)]
async fn edge_maps_panic_timeout_and_big_bodies() {
    let app = edge_stack(
        Router::new()
            .route("/panic", get(|| async { panic!("secret-detail") }))
            .route("/hang", get(std::future::pending::<&'static str>))
            .route("/echo", axum::routing::post(|body: String| async move { body })),
        &cfg(),
    );
    let call = |req: Request<Body>| app.clone().oneshot(req);
    let res = call(Request::builder().uri("/panic").body(Body::empty()).expect("request")).await.expect("response");
    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "application/problem+json");
    assert!(res.headers().contains_key("x-request-id"));
    assert!(!body_text(res).await.contains("secret-detail"));

    let res = call(Request::builder().uri("/hang").body(Body::empty()).expect("request")).await.expect("response");
    assert_eq!(res.status(), StatusCode::REQUEST_TIMEOUT);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "application/problem+json");

    let post = |n: usize| Request::builder().method("POST").uri("/echo").body(Body::from(vec![b'x'; n])).expect("request");
    assert_eq!(call(post(16)).await.expect("response").status(), StatusCode::OK);
    assert_eq!(call(post(17)).await.expect("response").status(), StatusCode::PAYLOAD_TOO_LARGE);
}

/// Cancelling the token stops the server (the drain bound is the upper limit on how long it may take).
#[tokio::test]
async fn edge_serve_stops_when_cancelled() {
    let app = edge_stack(Router::new(), &cfg());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let token = CancellationToken::new();
    let server = tokio::spawn(serve(listener, app, token.clone(), Duration::from_millis(100)));
    token.cancel();
    let done = tokio::time::timeout(Duration::from_secs(5), server).await.expect("stops in time");
    done.expect("join").expect("serve result");
}
