//! Owner unit: md-notify-outbox
//! Module `outbox` of md-notify: the per-recipient outbox model (ARCH F7). A row is written in the same transaction as its cause;
//! a push only wakes the app, which runs "sync since my last acked sequence", so lost or reordered pushes cost latency, never a notice.

use std::collections::BTreeMap;

use md_types::ids::{DeviceId, Seq};
use md_types::time::Timestamp;

use crate::message::Notice;

/// WATCH-006: an urgent item reaches the owner's phone within 2 minutes.
pub const URGENT_TARGET_MILLIS: u64 = 120_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum OutboxError {
    #[error("the recipient's sequence space is exhausted")]
    SeqExhausted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub seq: Seq,
    pub notice: Notice,
    pub created_at: Timestamp,
}

#[derive(Debug, Default)]
pub struct Outbox(BTreeMap<DeviceId, Vec<Row>>);

impl Outbox {
    /// Appends a row to the recipient's outbox with the next sequence number (1, 2, 3, ...).
    pub fn enqueue(&mut self, recipient: DeviceId, notice: Notice, at: Timestamp) -> Result<Seq, OutboxError> {
        let rows = self.0.entry(recipient).or_default();
        let seq = match rows.last() {
            None => Seq::FIRST,
            Some(last) => last.seq.next().ok_or(OutboxError::SeqExhausted)?,
        };
        rows.push(Row { seq, notice, created_at: at });
        Ok(seq)
    }

    /// Every row after the recipient's last acked sequence (`None`: from the start), in order.
    pub fn since(&self, recipient: DeviceId, acked: Option<Seq>) -> &[Row] {
        let rows = self.0.get(&recipient).map_or(&[][..], Vec::as_slice);
        let start = acked.map_or(0, |a| rows.partition_point(|r| r.seq <= a));
        &rows[start..]
    }
}

/// Milliseconds from the triggering record's arrival to the push; `None` if the push is before the arrival (a bad clock claim).
pub fn urgent_delay_millis(arrived: Timestamp, pushed: Timestamp) -> Option<u64> {
    u64::try_from(pushed.unix_millis().checked_sub(arrived.unix_millis())?).ok()
}

/// 95th percentile by nearest rank; `None` for no samples.
pub fn p95_millis(delays: &[u64]) -> Option<u64> {
    let mut sorted = delays.to_vec();
    sorted.sort_unstable();
    let rank = (sorted.len() * 95).div_ceil(100);
    rank.checked_sub(1).map(|i| sorted[i])
}

/// The field-test verdict: the 95th percentile against 2 minutes.
pub fn meets_urgent_target(delays: &[u64]) -> bool {
    p95_millis(delays).is_some_and(|p| p <= URGENT_TARGET_MILLIS)
}
