//! Owner unit: md-face
//! Module `attempts` of md-face: the attempt budget of one check window (FACE-08).

use md_types::time::Timestamp;

pub const TRANSACTION_MAX_ATTEMPTS: u8 = 3;
pub const TRANSACTION_SPAN_MS: i64 = 30_000;
pub const WINDOW_MAX_ATTEMPTS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attempt {
    pub at: Timestamp,
    pub passed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AttemptError {
    #[error("the biometric path is locked for this window")]
    WindowLocked,
    #[error("this transaction has used its 3 attempts; wait for its 30 s to end")]
    TransactionFull,
}

/// One check window: at most 5 attempts, grouped in transactions of at most 3 attempts within 30 s.
#[derive(Clone, Debug, Default)]
pub struct CheckWindow {
    log: Vec<Attempt>,
    txn_start: Option<Timestamp>,
    txn_attempts: u8,
}

impl CheckWindow {
    /// Admit one attempt (counted at once, failed until `mark_passed`), or refuse it.
    pub fn admit(&mut self, now: Timestamp) -> Result<(), AttemptError> {
        if self.is_locked() {
            return Err(AttemptError::WindowLocked);
        }
        let in_txn = self.txn_start.is_some_and(|s| now.unix_millis().saturating_sub(s.unix_millis()) < TRANSACTION_SPAN_MS);
        if in_txn && self.txn_attempts >= TRANSACTION_MAX_ATTEMPTS {
            return Err(AttemptError::TransactionFull);
        }
        if !in_txn {
            self.txn_start = Some(now);
            self.txn_attempts = 0;
        }
        self.txn_attempts += 1;
        self.log.push(Attempt { at: now, passed: false });
        Ok(())
    }

    pub fn mark_passed(&mut self) {
        if let Some(last) = self.log.last_mut() {
            last.passed = true;
        }
    }

    pub fn is_locked(&self) -> bool {
        self.log.len() >= WINDOW_MAX_ATTEMPTS
    }

    pub fn attempts_in_window(&self) -> usize {
        self.log.len()
    }

    pub fn attempts_in_transaction(&self) -> u8 {
        self.txn_attempts
    }

    pub fn log(&self) -> &[Attempt] {
        &self.log
    }
}
