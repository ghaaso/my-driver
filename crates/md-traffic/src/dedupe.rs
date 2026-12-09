//! Owner unit: md-traffic
//! One incident reported more than once is shown once (TRAF-004): same kind, within 300 m (or same edge) and 30 minutes.

use crate::expiry::{ItemLocation, TrafficItem};
use crate::relevance::distance;

pub const DEDUPE_RADIUS_M: u32 = 300;
pub const DEDUPE_WINDOW_MS: i64 = 30 * 60_000;

fn same_place(a: &ItemLocation, b: &ItemLocation) -> bool {
    match (a, b) {
        (ItemLocation::Point(p), ItemLocation::Point(q)) => distance(*p, *q).get() <= DEDUPE_RADIUS_M,
        (ItemLocation::Edge(e), ItemLocation::Edge(f)) => e == f,
        _ => false,
    }
}

pub fn is_duplicate(a: &TrafficItem, b: &TrafficItem) -> bool {
    a.kind == b.kind
        && (a.at.unix_millis() - b.at.unix_millis()).abs() <= DEDUPE_WINDOW_MS
        && same_place(&a.location, &b.location)
}

/// Keeps the earliest of each duplicate group (input order for equal times).
pub fn dedupe(items: &[TrafficItem]) -> Vec<&TrafficItem> {
    let mut sorted: Vec<&TrafficItem> = items.iter().collect();
    sorted.sort_by_key(|i| i.at);
    let mut kept: Vec<&TrafficItem> = Vec::new();
    for i in sorted {
        if !kept.iter().any(|k| is_duplicate(k, i)) {
            kept.push(i);
        }
    }
    kept
}
