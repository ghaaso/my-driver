//! Tests of `md-x-int-srv-404`: a path naming another household answers 404 with the same body as a resource that is not
//! there (ADR-007 D6), and a wrong role inside the caller's own household stays 403.

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use md_types::ids::HouseholdId;
use md_wire::codec;
use tower::ServiceExt;

use crate::server_api::server;

const A: HouseholdId = HouseholdId::from_u128(0xa);
const T_OWNER_A: &[u8] = b"token-owner-a";
const T_DRIVER_A: &[u8] = b"token-driver-a";
const T_OWNER_B: &[u8] = b"token-owner-b";

/// The body every refusal across households carries: the one of a resource that is not there.
const UNKNOWN_HOUSEHOLD_BODY: &str = r#"{"status":404,"title":"No such resource","type":"urn:my-driver:problem:not-found"}"#;

/// Every GET route that takes a household in its path and was refusing another household with 403.
const READ_TAILS: [&str; 10] = [
    "records",
    "tree-head",
    "sync-status",
    "cars/ca/fix",
    "pay-book",
    "fuel-stations",
    "workflow",
    "consent-flags",
    "exports/household",
    "breaches",
];

fn uri(tail: &str) -> String {
    format!("/v1/households/{}/{tail}", codec::id_to_hex(A.as_u128()))
}

async fn call(app: &Router, method: Method, uri: &str, token: &[u8], body: &str) -> (StatusCode, String) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", [b"Bearer ".as_slice(), token].concat())
        .header("Idempotency-Key", "k-1")
        .body(Body::from(body.to_owned()))
        .expect("request");
    let res = app.clone().oneshot(req).await.expect("response");
    let status = res.status();
    let bytes = to_bytes(res.into_body(), usize::MAX).await.expect("body");
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// int_srv_404_001: another household's owner on this household's path gets 404 and the unknown-household body, on each touched route.
#[tokio::test]
async fn int_srv_404_001() {
    let (app, _, _) = server();
    for tail in READ_TAILS {
        let (status, body) = call(&app, Method::GET, &uri(tail), T_OWNER_B, "").await;
        assert_eq!((status, body.as_str()), (StatusCode::NOT_FOUND, UNKNOWN_HOUSEHOLD_BODY), "GET {tail}");
    }
    for tail in ["chunks", "records", "waivers", "invites", "cars/ca/find"] {
        let (status, body) = call(&app, Method::POST, &uri(tail), T_OWNER_B, "{}").await;
        assert_eq!((status, body.as_str()), (StatusCode::NOT_FOUND, UNKNOWN_HOUSEHOLD_BODY), "POST {tail}");
    }
}

/// int_srv_404_002: a wrong role in the caller's own household is still 403.
#[tokio::test]
async fn int_srv_404_002() {
    let (app, _, _) = server();
    for (token, tail) in [
        (T_DRIVER_A, "records"),
        (T_DRIVER_A, "tree-head"),
        (T_DRIVER_A, "consent-flags"),
        (T_DRIVER_A, "exports/household"),
        (T_OWNER_A, "exports/driver"),
        (T_DRIVER_A, "breaches"),
    ] {
        let (status, body) = call(&app, Method::GET, &uri(tail), token, "").await;
        assert_eq!(status, StatusCode::FORBIDDEN, "GET {tail}: {body}");
        assert!(body.contains("urn:my-driver:problem:forbidden"), "GET {tail}: {body}");
    }
    let (status, _) = call(&app, Method::POST, &uri("waivers"), T_DRIVER_A, "{}").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "a driver cannot waive");
}

/// int_srv_404_003: the 404 never tells a household that exists from one that does not: the body of a household that has no
/// such resource for the caller is the same bytes whichever household the path names.
#[tokio::test]
async fn int_srv_404_003() {
    let (app, _, _) = server();
    let missing = format!("/v1/households/{}/workflow", codec::id_to_hex(0xdead_beef));
    let (s_missing, b_missing) = call(&app, Method::GET, &missing, T_OWNER_B, "").await;
    let (s_other, b_other) = call(&app, Method::GET, &uri("workflow"), T_OWNER_B, "").await;
    assert_eq!((s_missing, s_other), (StatusCode::NOT_FOUND, StatusCode::NOT_FOUND));
    assert_eq!(b_missing, b_other, "an existing and an unknown household look the same");
    assert_eq!(b_other, UNKNOWN_HOUSEHOLD_BODY);
}
