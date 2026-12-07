//! Owner unit: md-traffic
//! Fleet per-edge speed aggregation into jam items (TRAF-005, D-43). Defaults held as constants; the server may hold them as data.

use crate::expiry::{EdgeId, ItemLocation, TrafficItem, TrafficKind};
use md_types::time::Timestamp;
use std::collections::BTreeMap;

pub const JAM_PERCENT: u32 = 40;
pub const JAM_MIN_CARS: usize = 3;
pub const JAM_WINDOW_MS: i64 = 15 * 60_000;

/// One car's speed summary for an edge. `reporter` is an opaque per-report-batch tag used only to count distinct cars;
/// it is never copied into an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeedReport {
    pub reporter: u64,
    pub edge: EdgeId,
    pub bucket: u32,
    pub at: Timestamp,
    pub speed_kmh: u32,
}

/// Jam items for every (edge, bucket) with at least 3 distinct cars below 40 % of `usual(edge, bucket)` within 15 minutes.
pub fn detect_jams(
    reports: &[SpeedReport],
    usual: impl Fn(EdgeId, u32) -> Option<u32>,
    city: &str,
    source: &str,
) -> Vec<TrafficItem> {
    let mut groups: BTreeMap<(EdgeId, u32), Vec<&SpeedReport>> = BTreeMap::new();
    for r in reports {
        if usual(r.edge, r.bucket).is_some_and(|u| r.speed_kmh * 100 < u * JAM_PERCENT) {
            groups.entry((r.edge, r.bucket)).or_default().push(r);
        }
    }
    let mut out = Vec::new();
    for ((edge, _), mut g) in groups {
        g.sort_by_key(|r| r.at);
        let hit = (0..g.len()).find_map(|i| {
            let win: Vec<_> = g[i..].iter().take_while(|r| r.at.unix_millis() - g[i].at.unix_millis() <= JAM_WINDOW_MS).collect();
            let mut cars: Vec<u64> = win.iter().map(|r| r.reporter).collect();
            cars.sort_unstable();
            cars.dedup();
            (cars.len() >= JAM_MIN_CARS).then(|| win.last().map(|r| r.at))?
        });
        if let Some(at) = hit {
            out.push(TrafficItem {
                kind: TrafficKind::Jam,
                location: ItemLocation::Edge(edge),
                city: city.to_owned(),
                at,
                expires_at: None,
                source: source.to_owned(),
            });
        }
    }
    out
}
