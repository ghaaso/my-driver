//! Owner unit: md-flags-evidence
//! The per-day "needs attention" digest (WF-34): the open flags of one day, grouped by grade.
//! The caller supplies the day's bounds, so the household time zone stays outside this crate.

use md_types::ids::EventId;
use md_types::time::Timestamp;

use crate::engine::{Flag, FlagKind, Grade};

/// One flag as the digest needs it; `open` is false once the employer has closed it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DigestEntry {
    pub id: EventId,
    pub kind: FlagKind,
    pub grade: Grade,
    pub at: Timestamp,
    pub open: bool,
}

impl DigestEntry {
    pub fn from_flag<S>(id: EventId, flag: &Flag<S>, open: bool) -> Self {
        Self { id, kind: flag.kind(), grade: flag.grade(), at: flag.at(), open }
    }
}

/// Open flags of one day: hard first, then soft, each by time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digest {
    pub hard: Vec<DigestEntry>,
    pub soft: Vec<DigestEntry>,
}

impl Digest {
    pub fn len(&self) -> usize {
        self.hard.len() + self.soft.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// The day is `[day_start, next_day_start)`.
pub fn needs_attention(entries: &[DigestEntry], day_start: Timestamp, next_day_start: Timestamp) -> Digest {
    let mut day: Vec<DigestEntry> = entries
        .iter()
        .copied()
        .filter(|e| e.open && e.at >= day_start && e.at < next_day_start)
        .collect();
    day.sort_by_key(|e| (e.at, e.kind, e.id));
    let (hard, soft) = day.into_iter().partition(|e| e.grade == Grade::Hard);
    Digest { hard, soft }
}
