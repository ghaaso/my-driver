//! Owner unit: md-maps-match
//! Module `matcher` of md-maps: the HMM map matcher (Newson-Krumm, as Valhalla Meili; ADR-003 D5) and trip distance (D7).
//! Emission is Gaussian in the distance from the fix to the edge, transition is exp(-|route - great-circle| / beta),
//! route distances come from the bounded A* in `route`. Batch Viterbi over a whole trace; runs offline.
//! shortcut: the stored edge-id sequence lists the edges of the matched fixes, not every edge the route passes between
//! two fixes; upgrade when A* returns its path. Confidence is the softmax of the Viterbi scores at that fix.

use crate::geometry::{
    TraceFix, MIN_TRUSTED_SAMPLES, MAX_FIX_ACCURACY_M, gap_count, haversine_m, offset_e7, path_sum, project_onto,
};
use crate::road_pack::RoadTile;
use crate::route::{EdgePos, RoadGraph};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatchParams {
    /// Candidate search radius start and cap, metres (widened by the fix's accuracy).
    pub search_start_m: f64,
    pub search_cap_m: f64,
    pub sigma_z_m: f64,
    pub beta: f64,
    /// A gap between consecutive fixes over this breaks the trace.
    pub break_gap_m: f64,
    /// A* search limit as a multiple of the distance between fixes.
    pub search_factor: f64,
    /// A fix this close to the last matched one is interpolated.
    pub interpolate_under_m: f64,
    pub max_candidates: usize,
}

impl Default for MatchParams {
    fn default() -> Self {
        Self {
            search_start_m: 50.0,
            search_cap_m: 100.0,
            sigma_z_m: 4.07,
            beta: 3.0,
            break_gap_m: 2000.0,
            search_factor: 5.0,
            interpolate_under_m: 10.0,
            max_candidates: 8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchStatus {
    Matched,
    Interpolated,
    Unmatched,
}

/// What the matcher says about one fix (FUEL-019: every fix carries a label).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixMatch {
    pub status: MatchStatus,
    /// Index into the tile's edges, when matched or interpolated.
    pub edge: Option<usize>,
    pub way_id: Option<u64>,
    pub offset_m: f64,
    /// Distance from the fix to the edge, metres.
    pub distance_m: f64,
    /// 0..=1; 0 when unmatched.
    pub confidence: f64,
    /// Route distance from the previous matched fix of the same unbroken stretch.
    pub route_from_prev_m: Option<f64>,
}

impl FixMatch {
    const UNMATCHED: Self = Self {
        status: MatchStatus::Unmatched,
        edge: None,
        way_id: None,
        offset_m: 0.0,
        distance_m: 0.0,
        confidence: 0.0,
        route_from_prev_m: None,
    };
}

/// A matched trip as stored: one label per fix, the edge-id sequence and the pack version (FUEL-019).
#[derive(Clone, Debug, PartialEq)]
pub struct MatchedTrip {
    pub fixes: Vec<FixMatch>,
    /// OSM way ids of the matched edges in travel order, consecutive repeats dropped.
    pub edge_ids: Vec<u64>,
    pub pack_version: u32,
}

#[derive(Clone, Copy)]
struct Cand {
    edge: usize,
    offset_m: f64,
    dist_m: f64,
}

struct Layer {
    fix: usize,
    cands: Vec<Cand>,
    score: Vec<f64>,
    back: Vec<usize>,
    route_in: Vec<f64>,
}

pub struct Matcher<'a> {
    graph: RoadGraph<'a>,
    version: u32,
    params: MatchParams,
}

impl<'a> Matcher<'a> {
    pub fn new(tile: &'a RoadTile) -> Self {
        Self::with_params(tile, MatchParams::default())
    }

    pub fn with_params(tile: &'a RoadTile, params: MatchParams) -> Self {
        Self { graph: RoadGraph::new(tile.edges()), version: tile.version(), params }
    }

    pub fn graph(&self) -> &RoadGraph<'a> {
        &self.graph
    }

    fn candidates(&self, f: &TraceFix) -> Vec<Cand> {
        let p = &self.params;
        let radius = f64::from(f.accuracy.get()).clamp(p.search_start_m, p.search_cap_m);
        let dlat = (radius / 110_000.0 * 1e7) as i64 + 1;
        let cos = (f64::from(f.pos.lat().e7()) / 1e7).to_radians().cos().max(0.01);
        let dlon = (radius / (111_000.0 * cos) * 1e7) as i64 + 1;
        let (sw, ne) = (offset_e7(f.pos, -dlat, -dlon), offset_e7(f.pos, dlat, dlon));
        let mut out: Vec<Cand> = self
            .graph
            .edges()
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                let (lo, hi) = e.bbox();
                lo.lat().e7() <= ne.lat().e7() && hi.lat().e7() >= sw.lat().e7() && lo.lon().e7() <= ne.lon().e7() && hi.lon().e7() >= sw.lon().e7()
            })
            .filter_map(|(i, e)| {
                let pr = project_onto(f.pos, e.points())?;
                (pr.distance_m <= radius).then(|| Cand {
                    edge: i,
                    offset_m: pr.fraction * f64::from(e.length().get()),
                    dist_m: pr.distance_m,
                })
            })
            .collect();
        out.sort_by(|a, b| a.dist_m.total_cmp(&b.dist_m));
        out.truncate(p.max_candidates);
        out
    }

    fn emission(&self, c: &Cand) -> f64 {
        -0.5 * (c.dist_m / self.params.sigma_z_m).powi(2)
    }

    /// Matches a trace in trace order. Mock, inaccurate and out-of-order fixes are left unmatched.
    pub fn match_trace(&self, fixes: &[TraceFix]) -> MatchedTrip {
        let p = &self.params;
        let mut out = vec![FixMatch::UNMATCHED; fixes.len()];
        let mut interpolated_after: Vec<(usize, usize)> = Vec::new(); // (fix, kept fix it copies)
        let mut chain: Vec<Layer> = Vec::new();
        let mut last_kept: Option<usize> = None;
        let mut last_elapsed = i64::MIN;
        for (i, f) in fixes.iter().enumerate() {
            if f.mock || f.accuracy.get() > 2 * MAX_FIX_ACCURACY_M || f.elapsed_ms <= last_elapsed {
                continue;
            }
            last_elapsed = f.elapsed_ms;
            if let Some(k) = last_kept
                && haversine_m(fixes[k].pos, f.pos) < p.interpolate_under_m
            {
                interpolated_after.push((i, k));
                continue;
            }
            let gap = last_kept.map(|k| haversine_m(fixes[k].pos, f.pos));
            last_kept = Some(i);
            let cands = self.candidates(f);
            if cands.is_empty() {
                self.finish(&mut chain, &mut out);
                continue;
            }
            let emis: Vec<f64> = cands.iter().map(|c| self.emission(c)).collect();
            let extended = match (chain.last(), gap) {
                (Some(prev), Some(gc)) if gc <= p.break_gap_m => self.extend(prev, &cands, &emis, gc),
                _ => None,
            };
            match extended {
                Some((score, back, route_in)) => chain.push(Layer { fix: i, cands, score, back, route_in }),
                None => {
                    self.finish(&mut chain, &mut out);
                    let n = cands.len();
                    chain.push(Layer { fix: i, cands, score: emis, back: vec![0; n], route_in: vec![f64::NAN; n] });
                }
            }
        }
        self.finish(&mut chain, &mut out);
        for (i, k) in interpolated_after {
            if out[k].status == MatchStatus::Matched {
                out[i] = FixMatch { status: MatchStatus::Interpolated, route_from_prev_m: Some(0.0), ..out[k] };
            }
        }
        let mut edge_ids: Vec<u64> = Vec::new();
        for m in &out {
            if let (MatchStatus::Matched, Some(id)) = (m.status, m.way_id)
                && edge_ids.last() != Some(&id)
            {
                edge_ids.push(id);
            }
        }
        MatchedTrip { fixes: out, edge_ids, pack_version: self.version }
    }

    /// One Viterbi step; `None` when no candidate is reachable from the previous layer.
    fn extend(&self, prev: &Layer, cands: &[Cand], emis: &[f64], gc: f64) -> Option<(Vec<f64>, Vec<usize>, Vec<f64>)> {
        let limit = self.params.search_factor * gc;
        let mut score = vec![f64::NEG_INFINITY; cands.len()];
        let mut back = vec![0; cands.len()];
        let mut route_in = vec![f64::NAN; cands.len()];
        for (j, c) in cands.iter().enumerate() {
            for (i, pc) in prev.cands.iter().enumerate() {
                let from = EdgePos { edge: pc.edge, offset_m: pc.offset_m };
                let to = EdgePos { edge: c.edge, offset_m: c.offset_m };
                if let Some(r) = self.graph.route_distance(from, to, limit) {
                    let s = prev.score[i] - (r - gc).abs() / self.params.beta + emis[j];
                    if s > score[j] {
                        (score[j], back[j], route_in[j]) = (s, i, r);
                    }
                }
            }
        }
        score.iter().any(|s| s.is_finite()).then_some((score, back, route_in))
    }

    /// Backtracks the unbroken stretch in `chain` into `out` and empties it.
    fn finish(&self, chain: &mut Vec<Layer>, out: &mut [FixMatch]) {
        let Some(last) = chain.last() else { return };
        let mut state = last
            .score
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_finite())
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map_or(0, |(i, _)| i);
        for (n, layer) in chain.iter().enumerate().rev() {
            let c = layer.cands[state];
            let top = layer.score.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let total: f64 = layer.score.iter().map(|s| (s - top).exp()).sum();
            let route = layer.route_in[state];
            out[layer.fix] = FixMatch {
                status: MatchStatus::Matched,
                edge: Some(c.edge),
                way_id: Some(self.graph.edges()[c.edge].way_id()),
                offset_m: c.offset_m,
                distance_m: c.dist_m,
                confidence: (layer.score[state] - top).exp() / total,
                route_from_prev_m: (n > 0 && route.is_finite()).then_some(route),
            };
            state = layer.back[state];
        }
        chain.clear();
    }
}

/// Trip distance by method (MOV-012, MOV-013, FUEL-023): matched edge lengths plus the haversine path-sum of the
/// unmatched stretches. Each method's share of the total is recorded.
#[derive(Clone, Debug, PartialEq)]
pub struct TripDistance {
    /// `None` when the trace has fewer than five trusted samples.
    pub total_m: Option<f64>,
    pub matched_m: f64,
    pub haversine_m: f64,
    pub matched_share: f64,
    pub haversine_share: f64,
    /// A sampling gap over twice the cadence was found.
    pub partial: bool,
    pub gap_flags: u32,
}

pub fn trip_distance(fixes: &[TraceFix], trip: &MatchedTrip, cadence_ms: i64) -> TripDistance {
    let gap_flags = gap_count(fixes, cadence_ms);
    let enough = path_sum(fixes, MIN_TRUSTED_SAMPLES).metres.is_some();
    let matched_m: f64 = trip.fixes.iter().filter_map(|m| m.route_from_prev_m).sum();
    // Unmatched stretches, each with its bridge to the neighbouring matched fixes.
    let mut haversine = 0.0;
    let n = fixes.len();
    let mut i = 0;
    while i < n {
        if trip.fixes[i].status != MatchStatus::Unmatched {
            i += 1;
            continue;
        }
        let mut e = i;
        while e + 1 < n && trip.fixes[e + 1].status == MatchStatus::Unmatched {
            e += 1;
        }
        haversine += path_sum(&fixes[i.saturating_sub(1)..=(e + 1).min(n - 1)], 0).metres.unwrap_or(0.0);
        i = e + 1;
    }
    let total = matched_m + haversine;
    let share = |x: f64| if total > 0.0 { x / total } else { 0.0 };
    TripDistance {
        total_m: enough.then_some(total),
        matched_m,
        haversine_m: haversine,
        matched_share: share(matched_m),
        haversine_share: share(haversine),
        partial: gap_flags > 0,
        gap_flags,
    }
}
