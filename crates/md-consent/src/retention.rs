//! Owner unit: md-consent
//! Deadlines as data: the 72-hour breach notice and the breach record (PRV-019).

use md_types::time::{Minutes, TimeError, Timestamp};

/// Hours allowed from detection to notice.
pub const BREACH_NOTICE_HOURS: u32 = 72;

/// The stored record of a breach.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreachRecord {
    pub detected_at: Timestamp,
    pub notify_by: Timestamp,
    pub notified_at: Option<Timestamp>,
}

impl BreachRecord {
    pub fn open(detected_at: Timestamp) -> Result<Self, TimeError> {
        let notify_by = detected_at.checked_add(Minutes::new(BREACH_NOTICE_HOURS * 60))?;
        Ok(BreachRecord { detected_at, notify_by, notified_at: None })
    }

    pub fn record_notice(&mut self, at: Timestamp) {
        self.notified_at = Some(at);
    }

    /// True when the notice went out within the deadline.
    pub fn notified_in_time(&self) -> bool {
        self.notified_at.is_some_and(|t| t <= self.notify_by)
    }

    pub fn overdue(&self, now: Timestamp) -> bool {
        self.notified_at.is_none() && now > self.notify_by
    }
}
