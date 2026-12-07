//! Owner unit: md-server-edge
//! Module `jobs` of md-server: the jobs table and the in-process runner of ADR-004 D6 and SRV-15. Single replica; a job is
//! idempotent per trigger (kind, household, due time); every trigger carries the household zone; one failing, panicking or
//! timed-out job never stops the others; retries are bounded; jitter is deterministic.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use futures_util::future::BoxFuture;
use md_types::ids::HouseholdId;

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
