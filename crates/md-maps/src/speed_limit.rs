//! Owner unit: md-maps-match
//! Module `speed_limit` of md-maps: the posted or inferred limit of a matched fix, labelled so the employer sees how
//! sure it is (ADR-003 D6). Detection of speeding itself belongs to P38; this only supplies limit, label and the gate.

use crate::matcher::{FixMatch, MatchStatus};
use crate::road_pack::{Edge, SpeedConfidence};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitKind {
    /// The way carries a `maxspeed` tag.
    Posted,
    /// Filled from the per-class default table.
    Inferred,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeedLimit {
    pub kmh: u16,
    pub kind: LimitKind,
}

/// The limit of an edge; `None` when the pack stores none.
pub fn limit_of(edge: &Edge) -> Option<SpeedLimit> {
    let kmh = edge.speed_limit_kmh()?;
    let kind = if edge.speed_confidence() == SpeedConfidence::Tagged { LimitKind::Posted } else { LimitKind::Inferred };
    Some(SpeedLimit { kmh, kind })
}

/// The limit at a fix: only matched fixes have one (an unmatched fix is on no known edge).
pub fn limit_at(m: &FixMatch, edges: &[Edge]) -> Option<SpeedLimit> {
    if m.status == MatchStatus::Unmatched {
        return None;
    }
    limit_of(edges.get(m.edge?)?)
}

/// By how many km/h a speed exceeds the limit, raised only when the match confidence is above `min_confidence`.
pub fn excess_kmh(speed_mps: f64, limit: SpeedLimit, confidence: f64, min_confidence: f64) -> Option<(f64, LimitKind)> {
    let over = speed_mps * 3.6 - f64::from(limit.kmh);
    (confidence > min_confidence && over > 0.0).then_some((over, limit.kind))
}
