//! Owner unit: md-server-edge
//! Module `auth` of md-server: bearer-token session check at the edge. Constant-time compare on bytes (G-36); the household of
//! the matched session is what `tenant` sets per transaction (ADR-004 D5). Deny by default.

use std::{hint::black_box, sync::Arc};

use axum::{
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::Response,
};
use md_types::ids::HouseholdId;

use crate::edge::problem;

/// Equal bytes, in time that depends only on the longer length. Works on raw bytes, so non-ASCII input is a plain mismatch.
// shortcut: the longer length leaks through timing; fine for fixed-length random tokens, revisit if tokens vary in length.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    let mut diff = u8::from(a.len() != b.len());
    for i in 0..a.len().max(b.len()) {
        diff |= a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0);
    }
    black_box(diff) == 0
}

/// What an authenticated request carries into the handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Session {
    pub household: HouseholdId,
}

/// Token to session table. Lookup visits every entry so the match position is not timed.
#[derive(Default)]
pub struct Sessions(Vec<(Box<[u8]>, Session)>);

impl Sessions {
    pub fn insert(&mut self, token: &[u8], session: Session) {
        self.0.push((token.into(), session));
    }

    pub fn lookup(&self, presented: &[u8]) -> Option<Session> {
        let mut found = None;
        for (token, session) in &self.0 {
            if ct_eq(token, presented) {
                found = Some(*session);
            }
        }
        found
    }
}

/// The value of an `Authorization: Bearer` header as bytes (never `to_str`: a non-ASCII value must not error).
fn bearer(value: &HeaderValue) -> Option<&[u8]> {
    value.as_bytes().strip_prefix(b"Bearer ")
}

/// Middleware: `from_fn_with_state(Arc<Sessions>, require_bearer)`. Inserts the [`Session`] as a request extension.
pub async fn require_bearer(State(sessions): State<Arc<Sessions>>, mut req: Request, next: Next) -> Response {
    let session = req.headers().get(header::AUTHORIZATION).and_then(bearer).and_then(|t| sessions.lookup(t));
    match session {
        Some(s) => {
            req.extensions_mut().insert(s);
            next.run(req).await
        }
        None => {
            let mut res = problem(StatusCode::UNAUTHORIZED, "unauthorized", "Missing or invalid credentials");
            res.headers_mut().insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
            res
        }
    }
}
