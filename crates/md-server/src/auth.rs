//! Owner unit: md-server-edge
//! Module `auth` of md-server: bearer-token session check at the edge. Constant-time compare on bytes (G-36); the household of
//! the matched session is what `tenant` sets per transaction (ADR-004 D5). Deny by default.

use std::{
    hint::black_box,
    sync::{Arc, Mutex, PoisonError},
};

use axum::{
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::Response,
};
use md_types::ids::HouseholdId;

use sha2::{Digest, Sha256};

use crate::{edge::problem, routes::signin::SignIn};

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

/// The SHA-256 of a bearer token: the only form in which a token is kept.
pub fn token_hash(token: &[u8]) -> [u8; 32] {
    Sha256::digest(token).into()
}

/// An access token issued by sign-in: its hash, its session and when it stops working (Unix ms).
type Issued = ([u8; 32], Session, i64);

/// Token to session table. Lookup visits every entry so the match position is not timed. Fixed tokens are inserted before
/// the server starts; with sign-in configured, access tokens it issues are added at run time (as hashes, with an expiry)
/// and work at once, no restart.
// shortcut: lookup scans every live issued token (all expire within minutes); an indexed store if tokens ever number in the many thousands.
#[derive(Default)]
pub struct Sessions {
    fixed: Vec<(Box<[u8]>, Session)>,
    issued: Mutex<Vec<Issued>>,
    sign_in: Option<Arc<SignIn>>,
}

impl Sessions {
    pub fn insert(&mut self, token: &[u8], session: Session) {
        self.fixed.push((token.into(), session));
    }

    /// Turns the four sign-in routes on: they issue tokens through `sign_in`, and its clock decides expiry.
    #[must_use]
    pub fn with_sign_in(mut self, sign_in: Arc<SignIn>) -> Self {
        self.sign_in = Some(sign_in);
        self
    }

    pub fn sign_in(&self) -> Option<&Arc<SignIn>> {
        self.sign_in.as_ref()
    }

    /// Admits an access token by its hash until `expires_ms`; expired entries are dropped on the way.
    pub fn issue(&self, hash: [u8; 32], session: Session, expires_ms: i64, now_ms: i64) {
        let mut issued = self.issued.lock().unwrap_or_else(PoisonError::into_inner);
        issued.retain(|(_, _, e)| *e > now_ms);
        issued.push((hash, session, expires_ms));
    }

    pub fn lookup(&self, presented: &[u8]) -> Option<Session> {
        let mut found = None;
        for (token, session) in &self.fixed {
            if ct_eq(token, presented) {
                found = Some(*session);
            }
        }
        if let Some(sign_in) = &self.sign_in {
            let (now, hash) = (sign_in.now_ms(), token_hash(presented));
            for (stored, session, expires) in self.issued.lock().unwrap_or_else(PoisonError::into_inner).iter() {
                if ct_eq(stored, &hash) && *expires > now {
                    found = Some(*session);
                }
            }
        }
        found
    }
}

impl Sessions {
    /// The session of an access token this process does not hold in memory (issued before a restart): its household comes
    /// from the stored token row, which carries the token's expiry. Without sign-in configured there is no such token.
    pub async fn lookup_stored(&self, presented: &[u8]) -> Option<Session> {
        self.sign_in.as_ref()?.stored_session(presented).await
    }
}

/// The value of an `Authorization: Bearer` header as bytes (never `to_str`: a non-ASCII value must not error).
fn bearer(value: &HeaderValue) -> Option<&[u8]> {
    value.as_bytes().strip_prefix(b"Bearer ")
}

/// Middleware: `from_fn_with_state(Arc<Sessions>, require_bearer)`. Inserts the [`Session`] as a request extension.
pub async fn require_bearer(State(sessions): State<Arc<Sessions>>, mut req: Request, next: Next) -> Response {
    let token = req.headers().get(header::AUTHORIZATION).and_then(bearer);
    let mut session = token.and_then(|t| sessions.lookup(t));
    if let (None, Some(t)) = (session, token) {
        session = sessions.lookup_stored(t).await;
    }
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
