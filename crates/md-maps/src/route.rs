//! Owner unit: md-maps-match
//! Module `route` of md-maps: the road graph of one tile and a bounded A* route distance between two
//! positions on edges (ADR-003 D5: search limit 5x the distance between fixes). Offline, in-house: no routing API (FUEL-023).

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::geometry::haversine_m;
use crate::road_pack::{Edge, OneWay};
use md_types::geometry::LatLon;

/// A position on an edge: `offset_m` metres from the edge's first point (0..=edge length).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgePos {
    pub edge: usize,
    pub offset_m: f64,
}

#[derive(Clone, Copy)]
struct Arc {
    to: usize,
    cost: f64,
}

/// Nodes are edge end points; a two-way edge gives an arc each way, a one-way edge one.
pub struct RoadGraph<'a> {
    edges: &'a [Edge],
    nodes: Vec<LatLon>,
    adj: Vec<Vec<Arc>>,
    ends: Vec<(usize, usize)>,
}

fn directions(e: &Edge) -> (bool, bool) {
    match e.oneway() {
        OneWay::No => (true, true),
        OneWay::Forward => (true, false),
        OneWay::Backward => (false, true),
    }
}

impl<'a> RoadGraph<'a> {
    pub fn new(edges: &'a [Edge]) -> Self {
        let mut ids: HashMap<(i32, i32), usize> = HashMap::new();
        let mut nodes = Vec::new();
        let mut node_of = |p: LatLon, nodes: &mut Vec<LatLon>| {
            *ids.entry((p.lat().e7(), p.lon().e7())).or_insert_with(|| {
                nodes.push(p);
                nodes.len() - 1
            })
        };
        let mut ends = Vec::with_capacity(edges.len());
        for e in edges {
            let pts = e.points();
            let first = node_of(pts[0], &mut nodes);
            let last = node_of(pts[pts.len() - 1], &mut nodes);
            ends.push((first, last));
        }
        let mut adj = vec![Vec::new(); nodes.len()];
        for (e, &(a, b)) in edges.iter().zip(&ends) {
            let (fwd, bwd) = directions(e);
            let cost = f64::from(e.length().get());
            if fwd {
                adj[a].push(Arc { to: b, cost });
            }
            if bwd {
                adj[b].push(Arc { to: a, cost });
            }
        }
        Self { edges, nodes, adj, ends }
    }

    pub fn edges(&self) -> &'a [Edge] {
        self.edges
    }

    fn length(&self, edge: usize) -> f64 {
        f64::from(self.edges[edge].length().get())
    }

    /// Shortest drivable distance in metres from `from` to `to`, or `None` when it is longer than `limit_m`
    /// or there is no way (one-way streets respected).
    pub fn route_distance(&self, from: EdgePos, to: EdgePos, limit_m: f64) -> Option<f64> {
        let (ef, et) = (self.edges.get(from.edge)?, self.edges.get(to.edge)?);
        let (len_f, len_t) = (self.length(from.edge), self.length(to.edge));
        let mut best = f64::INFINITY;
        if from.edge == to.edge {
            let (fwd, bwd) = directions(ef);
            let d = to.offset_m - from.offset_m;
            if (fwd && d >= 0.0) || (bwd && d <= 0.0) {
                best = d.abs();
            }
        }
        let (f_first, f_last) = self.ends[from.edge];
        let (t_first, t_last) = self.ends[to.edge];
        let (f_fwd, f_bwd) = directions(ef);
        let (t_fwd, t_bwd) = directions(et);
        let mut starts = Vec::new();
        if f_fwd {
            starts.push((f_last, (len_f - from.offset_m).max(0.0)));
        }
        if f_bwd {
            starts.push((f_first, from.offset_m.max(0.0)));
        }
        let mut goals = Vec::new();
        if t_fwd {
            goals.push((t_first, to.offset_m.max(0.0)));
        }
        if t_bwd {
            goals.push((t_last, (len_t - to.offset_m).max(0.0)));
        }
        let limit = limit_m.min(best);
        if let Some(d) = self.astar(&starts, &goals, limit) {
            best = best.min(d);
        }
        (best <= limit_m).then_some(best)
    }

    /// Multi-source A* over the arcs; the heuristic is the straight line to the nearest goal node,
    /// which never overestimates and is consistent. Prunes everything past `limit`.
    fn astar(&self, starts: &[(usize, f64)], goals: &[(usize, f64)], limit: f64) -> Option<f64> {
        if goals.is_empty() {
            return None;
        }
        let h = |n: usize| goals.iter().map(|&(g, _)| haversine_m(self.nodes[n], self.nodes[g])).fold(f64::INFINITY, f64::min) * 0.999;
        let key = |f: f64| (f * 1000.0) as u64;
        let mut dist: HashMap<usize, f64> = HashMap::new();
        let mut heap = BinaryHeap::new();
        for &(n, c) in starts {
            if c <= limit && dist.get(&n).is_none_or(|&d| c < d) {
                dist.insert(n, c);
                heap.push(Reverse((key(c + h(n)), n)));
            }
        }
        let mut best = limit;
        let mut found = None;
        while let Some(Reverse((f, n))) = heap.pop() {
            let g = dist[&n];
            if f > key(best) + 1 {
                break;
            }
            if f > key(g + h(n)) {
                continue; // stale entry
            }
            for &(gn, c) in goals {
                if gn == n && g + c <= best {
                    best = g + c;
                    found = Some(best);
                }
            }
            for a in &self.adj[n] {
                let ng = g + a.cost;
                if ng <= best && dist.get(&a.to).is_none_or(|&d| ng < d) {
                    dist.insert(a.to, ng);
                    heap.push(Reverse((key(ng + h(a.to)), a.to)));
                }
            }
        }
        found
    }
}
