//! Owner unit: md-server-edge
//! Module `jobs` of md-server: the jobs table and the in-process runner of ADR-004 D6 and SRV-15. Single replica; a job is
//! idempotent per trigger (kind, household, due time); every trigger carries the household zone; one failing, panicking or
//! timed-out job never stops the others; retries are bounded; jitter is deterministic. The daily jobs of md-x-server-harden
//! are at the end: the token purge and the attestation revocation list refresh, each run by `spawn_every`.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use futures_util::future::BoxFuture;
use md_integrity::attestation::{ListSource, RevocationList};
use md_store_pg::store::PgStore;
use md_types::{ids::HouseholdId, time::Timestamp};
use serde::Deserialize;

use crate::routes::{Api, signin::SignIn};

/// The table, created in a migration. RLS is added with `tenant::rls_sql("jobs")`. A job staged in the transaction of the
/// change that causes it commits or rolls back with it; `dedupe_key` makes a second stage of the same trigger a no-op.
pub const JOBS_DDL: &str = "CREATE TABLE jobs (\
    id bigserial PRIMARY KEY, \
    household_id uuid NOT NULL, \
    kind text NOT NULL, \
    zone text NOT NULL, \
    due_at timestamptz NOT NULL, \
    dedupe_key text NOT NULL, \
    state text NOT NULL DEFAULT 'pending' CHECK (state IN ('pending', 'running', 'done', 'failed')), \
    attempts integer NOT NULL DEFAULT 0, \
    last_error text, \
    UNIQUE (household_id, kind, dedupe_key))";

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum JobError {
    #[error("no handler for job kind {0:?}")]
    UnknownKind(String),
    #[error("unknown time zone {0:?}")]
    BadZone(String),
    #[error("job failed: {0}")]
    Failed(String),
    #[error("job timed out")]
    TimedOut,
    #[error("job panicked")]
    Panicked,
}

type Key = (String, HouseholdId, jiff::Timestamp);

/// One due job. Built only through [`Trigger::new`], so the zone is always a real IANA zone.
#[derive(Clone, Debug)]
pub struct Trigger {
    kind: String,
    household: HouseholdId,
    zone: String,
    due: jiff::Timestamp,
}

impl Trigger {
    pub fn new(kind: &str, household: HouseholdId, zone: &str, due: jiff::Timestamp) -> Result<Self, JobError> {
        jiff::tz::TimeZone::get(zone).map_err(|_| JobError::BadZone(zone.to_owned()))?;
        Ok(Self { kind: kind.to_owned(), household, zone: zone.to_owned(), due })
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn household(&self) -> HouseholdId {
        self.household
    }

    pub fn zone(&self) -> &str {
        &self.zone
    }

    pub fn due(&self) -> jiff::Timestamp {
        self.due
    }

    fn key(&self) -> Key {
        (self.kind.clone(), self.household, self.due)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    /// The same trigger already ran to completion, or is running: nothing happened this time.
    Skipped,
    Failed(JobError),
}

pub type Handler = Arc<dyn Fn(Trigger) -> BoxFuture<'static, Result<(), JobError>> + Send + Sync>;

enum State {
    Running,
    Done,
}

pub struct Jobs {
    handlers: HashMap<String, Handler>,
    state: Mutex<HashMap<Key, State>>,
    timeout: Duration,
    max_attempts: u32,
    retry_delay: Duration,
}

impl Jobs {
    pub fn new(timeout: Duration, max_attempts: u32, retry_delay: Duration) -> Self {
        Self { handlers: HashMap::new(), state: Mutex::default(), timeout, max_attempts, retry_delay }
    }

    pub fn register(&mut self, kind: &str, handler: Handler) {
        self.handlers.insert(kind.to_owned(), handler);
    }

    fn mark(&self, key: &Key, state: Option<State>) {
        let mut map = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        match state {
            Some(s) => map.insert(key.clone(), s),
            None => map.remove(key),
        };
    }

    // shortcut: done-state is in memory (single replica, one process); persisting it in the jobs table needs a database
    // connection, which md-server does not have yet; do it when md-server-api wires md-store-pg (a restart forgets it now).
    pub async fn run(&self, trigger: &Trigger) -> Outcome {
        let Some(handler) = self.handlers.get(trigger.kind()).cloned() else {
            return Outcome::Failed(JobError::UnknownKind(trigger.kind().to_owned()));
        };
        let key = trigger.key();
        {
            let mut map = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if map.contains_key(&key) {
                return Outcome::Skipped;
            }
            map.insert(key.clone(), State::Running);
        }
        let mut last = JobError::TimedOut;
        for attempt in 0..self.max_attempts.max(1) {
            if attempt > 0 {
                tokio::time::sleep(self.retry_delay).await;
            }
            // spawned so a panic in the job is a JoinError here, not a panic in the scheduler.
            let mut task = tokio::spawn(handler(trigger.clone()));
            let result = match tokio::time::timeout(self.timeout, &mut task).await {
                Ok(Ok(r)) => r,
                Ok(Err(e)) if e.is_panic() => Err(JobError::Panicked),
                Ok(Err(_)) => Err(JobError::Failed("cancelled".to_owned())),
                Err(_) => {
                    task.abort();
                    Err(JobError::TimedOut)
                }
            };
            match result {
                Ok(()) => {
                    self.mark(&key, Some(State::Done));
                    return Outcome::Done;
                }
                Err(e) => last = e,
            }
        }
        // Not done: a later run of the same trigger may try again.
        self.mark(&key, None);
        Outcome::Failed(last)
    }

    /// Run every trigger in order; a failure is that trigger's outcome only.
    pub async fn run_all(&self, triggers: &[Trigger]) -> Vec<Outcome> {
        let mut out = Vec::with_capacity(triggers.len());
        for t in triggers {
            out.push(self.run(t).await);
        }
        out
    }
}

/// A fixed offset in `0..max` for this job and household (FNV-1a), so periodic jobs do not fire together and a restart
/// does not move them.
pub fn jitter(kind: &str, household: HouseholdId, max: Duration) -> Duration {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in kind.bytes().chain(household.as_u128().to_be_bytes()) {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    let max_ms = u64::try_from(max.as_millis()).unwrap_or(u64::MAX);
    Duration::from_millis(h.checked_rem(max_ms).unwrap_or(0))
}

/// The injected clock, as the sign-in and the API take it.
pub type ClockFn = Arc<dyn Fn() -> Timestamp + Send + Sync>;

/// Once a day (the period of both jobs below).
pub const DAILY: Duration = Duration::from_secs(24 * 3600);

/// Runs `job` now and then every `period`, each run in its own task, so a failing or panicking run is logged and the next
/// one still happens. The returned handle stops the loop when aborted.
pub fn spawn_every<F>(name: &'static str, period: Duration, job: F) -> tokio::task::JoinHandle<()>
where
    F: Fn() -> BoxFuture<'static, Result<(), JobError>> + Send + Sync + 'static,
{
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(period);
        loop {
            tick.tick().await;
            match tokio::spawn(job()).await {
                Ok(Ok(())) => {}
                Ok(Err(e)) => tracing::warn!(job = name, "job failed: {e}"),
                Err(_) => tracing::warn!(job = name, "job panicked"),
            }
        }
    })
}

/// Deletes access tokens that expired and refresh tokens that are used or expired, by the injected clock. Returns
/// `(access tokens, refresh tokens)` deleted. Nonces are in memory and need no purge.
pub async fn purge_expired_tokens(store: &PgStore, clock: &ClockFn) -> Result<(u64, u64), JobError> {
    store.purge_expired_tokens(clock().unix_millis()).await.map_err(|e| JobError::Failed(format!("token purge: {e}")))
}

/// The daily token purge, every `period`.
pub fn spawn_token_purge(store: PgStore, clock: ClockFn, period: Duration) -> tokio::task::JoinHandle<()> {
    spawn_every("token-purge", period, move || {
        let (store, clock) = (store.clone(), clock.clone());
        Box::pin(async move { purge_expired_tokens(&store, &clock).await.map(drop) })
    })
}

const MAX_LIST_BYTES: usize = 2 * 1024 * 1024;
const MAX_LIST_ENTRIES: usize = 200_000;
const MAX_SERIAL_HEX: usize = 64;
const FETCH_TIMEOUT: Duration = Duration::from_secs(30);

/// Where the attestation revocation list comes from. The URL is configuration (never in source, never logged); it must be
/// `https`, except that `http` is accepted for a loopback host so tests can use a local stub.
pub struct RevocationFeed {
    client: reqwest::Client,
    url: reqwest::Url,
}

impl RevocationFeed {
    pub fn new(url: &str) -> Result<Self, JobError> {
        let url = reqwest::Url::parse(url).map_err(|_| JobError::Failed("revocation list url is not a url".to_owned()))?;
        let loopback = url
            .host_str()
            .is_some_and(|h| h.eq_ignore_ascii_case("localhost") || h.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|a| a.is_loopback()));
        if url.scheme() != "https" && !(url.scheme() == "http" && loopback) {
            return Err(JobError::Failed("revocation list url must be https".to_owned()));
        }
        // Idempotent: an Err only means a provider is already installed (the workspace builds rustls with `ring` only).
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::Client::builder()
            .timeout(FETCH_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| JobError::Failed("could not build the http client".to_owned()))?;
        Ok(Self { client, url })
    }

    /// One fetch: the parsed list and the `Cache-Control` the server sent. Any failure is an `Err` and changes nothing.
    pub async fn fetch(&self, now: Timestamp) -> Result<(RevocationList, String), JobError> {
        let fail = |what: &str| JobError::Failed(format!("revocation list: {what}"));
        let mut resp = self.client.get(self.url.clone()).send().await.map_err(|_| fail("fetch failed"))?;
        if !resp.status().is_success() {
            return Err(fail("the server did not answer 200"));
        }
        let cache_control = resp.headers().get(reqwest::header::CACHE_CONTROL).and_then(|v| v.to_str().ok()).unwrap_or_default().to_owned();
        let mut body = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(|_| fail("read failed"))? {
            if body.len() + chunk.len() > MAX_LIST_BYTES {
                return Err(fail("the list is too large"));
            }
            body.extend_from_slice(&chunk);
        }
        Ok((parse_revocation_list(&body, now)?, cache_control))
    }
}

#[derive(Deserialize)]
struct ListDoc {
    entries: HashMap<String, serde::de::IgnoredAny>,
}

/// Reads the list: a JSON object `{"entries": {"<certificate serial, hex>": {..}, ..}}` (Google's attestation status list;
/// what an entry says is not read, because every listed serial is distrusted). The whole list is refused if it is empty, too
/// large, or holds a key that is not a hex serial: a list that cannot be read in full must not replace a good one.
pub fn parse_revocation_list(body: &[u8], now: Timestamp) -> Result<RevocationList, JobError> {
    let bad = |what: &str| JobError::Failed(format!("revocation list: {what}"));
    let doc: ListDoc = serde_json::from_slice(body).map_err(|_| bad("not the expected json"))?;
    if doc.entries.is_empty() || doc.entries.len() > MAX_LIST_ENTRIES {
        return Err(bad("empty or too many entries"));
    }
    if doc.entries.keys().any(|k| k.is_empty() || k.len() > MAX_SERIAL_HEX || !k.bytes().all(|b| b.is_ascii_hexdigit())) {
        return Err(bad("an entry is not a hex serial"));
    }
    Ok(RevocationList::new(doc.entries.keys(), ListSource::Fetched, now))
}

/// Fetches the list and, only if it was read in full, makes it the list every attestation check uses. On any failure the
/// previous list stays in force and the error is returned.
pub async fn refresh_revocation(feed: &RevocationFeed, sign_in: &SignIn, clock: &ClockFn) -> Result<(), JobError> {
    let (list, cache_control) = feed.fetch(clock()).await?;
    sign_in.update_revocation(list, &cache_control);
    Ok(())
}

/// The daily revocation list refresh (ADR-004 SRV-19, UR-15), every `period`.
pub fn spawn_revocation_refresh(feed: Arc<RevocationFeed>, sign_in: Arc<SignIn>, clock: ClockFn, period: Duration) -> tokio::task::JoinHandle<()> {
    spawn_every("revocation-refresh", period, move || {
        let (feed, sign_in, clock) = (feed.clone(), sign_in.clone(), clock.clone());
        Box::pin(async move { refresh_revocation(&feed, &sign_in, &clock).await })
    })
}

/// The flag sweep (md-x-server-flags, ADR-004 SRV-29): every `period` plus a deterministic jitter of up to a fifth, each sweep
/// in its own task so a panic in one is logged and the next still runs. The returned handle stops the loop when aborted.
pub fn spawn_flag_sweep(api: Arc<Api>, period: Duration) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut round: u128 = 0;
        loop {
            round = round.wrapping_add(1);
            tokio::time::sleep(period + jitter("flag-sweep", HouseholdId::from_u128(round), period / 5)).await;
            let api = api.clone();
            let sweep = tokio::spawn(async move {
                if let Some(flags) = api.flags() {
                    flags.sweep(&api).await;
                }
            });
            if sweep.await.is_err() {
                tracing::warn!(job = "flag-sweep", "sweep panicked");
            }
        }
    })
}
