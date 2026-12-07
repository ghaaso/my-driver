//! Owner unit: md-traffic
//! The owner's alert, written from the owner's side (TRAF-003).

use crate::expiry::{TrafficItem, TrafficKind};
use md_types::time::{Minutes, Timestamp};

/// What the item may delay. `label` is preformatted by the caller in local time, e.g. "14:00 pickup".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Affected {
    TripInProgress { label: String },
    Pickup { label: String, at: Timestamp },
    Errand { label: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Urgency {
    Urgent,
    Daily,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnerAlert {
    pub text: String,
    pub urgency: Urgency,
}

pub const URGENT_WITHIN: Minutes = Minutes::new(120);

fn kind_word(k: TrafficKind) -> &'static str {
    match k {
        TrafficKind::Closure => "closure",
        TrafficKind::Jam => "jam",
        TrafficKind::Accident => "accident",
        TrafficKind::Protest => "protest",
    }
}

/// Urgent for a trip in progress or a pickup within 2 hours of `now`; daily otherwise.
pub fn owner_alert(item: &TrafficItem, place: &str, affected: &Affected, now: Timestamp) -> OwnerAlert {
    let (label, urgent) = match affected {
        Affected::TripInProgress { label } => (label, true),
        Affected::Pickup { label, at } => (label, at.unix_millis() <= now.unix_millis() + i64::from(URGENT_WITHIN.get()) * 60_000),
        Affected::Errand { label } => (label, false),
    };
    OwnerAlert {
        text: format!("{} near {place}: the {label} may be late", kind_word(item.kind)),
        urgency: if urgent { Urgency::Urgent } else { Urgency::Daily },
    }
}
