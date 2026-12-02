//! # Chapter 5 — Routing
//!
//! Every represented pair travels along a shortest path of the skeleton, in
//! Euclidean length (plan, section 5.4, κ = 1), and the loads of the edges
//! are the sums of what goes through them, by direction.
//!
//! ## Notation
//!
//! - `G` is the skeleton seen as an undirected graph over the places; edge
//!   `e = (a, b)`, `a < b`, has length `len(e) = dist(a, b)`.
//! - `dist_o(v)` is the length of the shortest path from `o` to `v`, as
//!   computed below in IEEE double precision: the left fold
//!   `((len(e1) + len(e2)) + len(e3)) + …` along the path, minimized over
//!   all paths. Rounding of `x ↦ x + w` is monotone and never goes below
//!   `x` for `w ≥ 0`, so Dijkstra's algorithm computes this minimum exactly;
//!   in particular the value does not depend on the order of iteration.
//!
//! ## Algorithm R (route)
//!
//! - R1. Build the adjacency of `G`: for each place, its neighbours in
//!   increasing index, with the index of the connecting edge.
//! - R2. For each origin `o` with at least one represented pair (pairs are
//!   sorted by `(o, d)`, M1, so they come in contiguous groups), run
//!   Dijkstra from `o` once: a shortest-path tree.
//! - R3. For each represented pair `(o, d)` of the group, follow the
//!   predecessors from `d` back to `o`. No path: the pair gets `None`.
//! - R4. Walk the path from `o` to `d` and add the pair's value to
//!   `load[e][0]` when it crosses `e = (a, b)` from `a` to `b`, to
//!   `load[e][1]` otherwise. Pairs are visited in index order, so the sums
//!   are always made in the same order.
//!
//! ## Algorithm K (loads by category), in [`loads_by_category`]
//!
//! With categories (chapter 2, Algorithm C), after Algorithm R:
//!
//! - K1. For every routed pair, in index order, and every edge of its path,
//!   add each category value of the pair (M6) to the load of that category
//!   on that edge, in the direction of travel.
//! - K2. Replace each `load[e][dir]` by the left fold of its category loads
//!   in increasing category. The loads then equal the sum of their lines
//!   **exactly** (M7), and still satisfy (M5) within its tolerance: the
//!   difference is only the order of the floating-point sums.
//!
//! ## Tie-breaking rule
//!
//! Several shortest paths can have exactly the same floating-point length
//! (a square, a regular grid). The rule:
//!
//! - the queue pops the unsettled place with the smallest `(dist, index)`;
//! - the predecessor of `v` is the place `u`, among the neighbours of `v`
//!   settled before `v`, with the smallest `dist_o(u) + len(u, v)`, and among
//!   those with exactly equal value, the **smallest index** `u`.
//!
//! With positive lengths, every neighbour that achieves the minimum is
//! settled before `v`, so the rule reads: "the lowest-indexed neighbour on a
//! shortest path". (A zero-length edge, between two places on the same point,
//! can only arise from user data; the rule still decides, by `(dist, index)`.)
//! All paths from one origin form a tree, so two pairs from the same origin
//! never split and merge again. Paths of `(o, d)` and `(d, o)` come from
//! different trees and may differ when ties exist.
//!
//! ## Invariants
//!
//! (M4) and (M5) of chapter 1 on return, checked by [`check`]. The length of
//! a returned path, folded from `o` ([`path_length`]), is exactly `dist_o(d)`.
//!
//! ## Not guaranteed
//!
//! - A path is a shortest path of the skeleton, not of the plane: its
//!   stretch over the straight line is measured elsewhere, never bounded here.
//! - A corridor is a graphical aggregate, not an observed route (plan,
//!   section 1): different sets of pairs can give the same loads.
//!
//! ## References
//!
//! E. W. Dijkstra, "A note on two problems in connexion with graphs",
//! Numerische Mathematik 1 (1959) 269–271.

use crate::model::{Categories, Problem, Routing, Skeleton};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// No place / no edge.
pub(crate) const NONE: u32 = u32::MAX;

/// The skeleton as adjacency lists (step R1).
#[derive(Debug, Clone)]
pub(crate) struct Graph {
    /// `adj[v]`: `(neighbour, edge index)`, by increasing neighbour.
    pub adj: Vec<Vec<(u32, u32)>>,
    /// Edges `(a, b)`, as in the skeleton.
    pub edges: Vec<(u32, u32)>,
    /// `len[e] = dist(a, b)`.
    pub len: Vec<f64>,
}

impl Graph {
    pub fn new(problem: &Problem, skeleton: &Skeleton) -> Graph {
        let n = problem.places.len();
        let mut adj = vec![Vec::new(); n];
        let mut len = Vec::with_capacity(skeleton.edges.len());
        for (e, &(a, b)) in skeleton.edges.iter().enumerate() {
            adj[a as usize].push((b, e as u32));
            adj[b as usize].push((a, e as u32));
            len.push(problem.dist(a, b));
        }
        for list in &mut adj {
            list.sort_unstable();
        }
        Graph {
            adj,
            edges: skeleton.edges.clone(),
            len,
        }
    }

    pub fn n(&self) -> usize {
        self.adj.len()
    }
}

/// An entry of the priority queue: smallest `(dist, place)` first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Entry {
    pub dist: f64,
    pub v: u32,
}

impl Eq for Entry {}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reversed: `BinaryHeap` is a max-heap. Distances are never NaN.
        other.dist.total_cmp(&self.dist).then(other.v.cmp(&self.v))
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The shortest-path tree of one origin (step R2).
#[derive(Debug, Clone)]
pub(crate) struct Tree {
    /// `dist[v] = dist_o(v)`, `INFINITY` when unreachable.
    pub dist: Vec<f64>,
    /// Predecessor place and the edge to it; `NONE` at the origin and at
    /// unreachable places.
    pub pred: Vec<u32>,
    pub pred_edge: Vec<u32>,
    /// Reachable places in the order they were settled (origin first).
    pub order: Vec<u32>,
}

impl Tree {
    /// Places from `o` to `d`, or `None` when `d` is unreachable.
    pub fn path(&self, o: u32, d: u32) -> Option<Vec<u32>> {
        if !self.dist[d as usize].is_finite() {
            return None;
        }
        let mut path = vec![d];
        let mut v = d;
        while v != o {
            v = self.pred[v as usize];
            path.push(v);
        }
        path.reverse();
        Some(path)
    }
}

/// Dijkstra from `o` over the edges with `alive[e]` (all when `None`), with
/// the tie-breaking rule of the chapter.
pub(crate) fn tree(g: &Graph, alive: Option<&[bool]>, o: u32) -> Tree {
    let n = g.n();
    let mut dist = vec![f64::INFINITY; n];
    let mut pred = vec![NONE; n];
    let mut pred_edge = vec![NONE; n];
    let mut settled = vec![false; n];
    let mut order = Vec::with_capacity(n);
    let mut heap = BinaryHeap::new();
    dist[o as usize] = 0.0;
    heap.push(Entry { dist: 0.0, v: o });
    while let Some(Entry { dist: du, v: u }) = heap.pop() {
        if settled[u as usize] || du > dist[u as usize] {
            continue;
        }
        settled[u as usize] = true;
        order.push(u);
        for &(v, e) in &g.adj[u as usize] {
            if settled[v as usize] || alive.is_some_and(|a| !a[e as usize]) {
                continue;
            }
            let nd = du + g.len[e as usize];
            let dv = dist[v as usize];
            if nd < dv || (nd == dv && u < pred[v as usize]) {
                if nd < dv {
                    heap.push(Entry { dist: nd, v });
                }
                dist[v as usize] = nd;
                pred[v as usize] = u;
                pred_edge[v as usize] = e;
            }
        }
    }
    Tree {
        dist,
        pred,
        pred_edge,
        order,
    }
}

/// Length of a path, folded from its first place (equal, bit for bit, to
/// the `dist` Dijkstra computes for it).
pub fn path_length(problem: &Problem, path: &[u32]) -> f64 {
    path.windows(2)
        .fold(0.0, |acc, w| acc + problem.dist(w[0], w[1]))
}

/// Route every pair with `represent[p] == true` along the shortest path (in
/// Euclidean length) of the skeleton, ties broken deterministically, and
/// sum the loads (M4, M5). A pair with no path gets `None`.
pub fn route(problem: &Problem, skeleton: &Skeleton, represent: &[bool]) -> Routing {
    assert_eq!(
        represent.len(),
        problem.pairs.len(),
        "one `represent` flag per pair"
    );
    debug_assert!(crate::skeleton::check(problem, skeleton));
    let g = Graph::new(problem, skeleton);
    let pairs = &problem.pairs;
    let mut paths: Vec<Option<Vec<u32>>> = vec![None; pairs.len()];
    let mut load = vec![[0.0f64; 2]; skeleton.edges.len()];

    let mut start = 0;
    while start < pairs.len() {
        // R2: the group of pairs with the same origin.
        let o = pairs[start].o;
        let mut end = start;
        while end < pairs.len() && pairs[end].o == o {
            end += 1;
        }
        if represent[start..end].iter().any(|&r| r) {
            let t = tree(&g, None, o);
            for p in start..end {
                if !represent[p] {
                    continue;
                }
                // R3, R4.
                let d = pairs[p].d;
                let Some(path) = t.path(o, d) else { continue };
                let mut v = d;
                while v != o {
                    let e = t.pred_edge[v as usize] as usize;
                    let dir = usize::from(g.edges[e].0 == v); // a → b ends at b
                    load[e][dir] += pairs[p].value;
                    v = t.pred[v as usize];
                }
                debug_assert!(path_length(problem, &path) == t.dist[d as usize]);
                paths[p] = Some(path);
            }
        }
        start = end;
    }

    let routing = Routing { paths, load };
    debug_assert!(check(problem, skeleton, represent, &routing));
    routing
}

/// The load of one category on one edge: `(category, [a→b, b→a])`.
pub type CategoryLoad = (u32, [f64; 2]);

/// Algorithm K: the loads of each skeleton edge by category (only the
/// categories with load, by increasing category), and the loads of
/// `routing` refolded from them (step K2).
pub fn loads_by_category(
    categories: &Categories,
    skeleton: &Skeleton,
    routing: &mut Routing,
) -> Vec<Vec<CategoryLoad>> {
    let k = categories.len();
    let m = skeleton.edges.len();
    let mut dense = vec![[0.0f64; 2]; m * k];
    // K1.
    for (p, path) in routing.paths.iter().enumerate() {
        let Some(path) = path else { continue };
        for w in path.windows(2) {
            let key = (w[0].min(w[1]), w[0].max(w[1]));
            let e = skeleton
                .edges
                .binary_search(&key)
                .expect("a path runs on skeleton edges (M4)");
            let dir = usize::from(w[0] > w[1]);
            for &(c, v) in &categories.values[p] {
                dense[e * k + c as usize][dir] += v;
            }
        }
    }
    // K2.
    let mut out = Vec::with_capacity(m);
    for e in 0..m {
        let list: Vec<CategoryLoad> = (0..k)
            .map(|c| (c as u32, dense[e * k + c]))
            .filter(|(_, l)| l[0] > 0.0 || l[1] > 0.0)
            .collect();
        let mut folded = [0.0f64; 2];
        for (dir, f) in folded.iter_mut().enumerate() {
            if let Some(((_, first), rest)) = list.split_first() {
                *f = rest.iter().fold(first[dir], |acc, (_, l)| acc + l[dir]);
            }
        }
        routing.load[e] = folded;
        out.push(list);
    }
    out
}

/// Invariants (M4) and (M5): every path is a walk on the skeleton from the
/// pair's origin to its destination, only represented pairs have one, and
/// the loads are the sums of the values of the pairs through each edge, by
/// direction (relative tolerance `1e-9`).
pub fn check(
    problem: &Problem,
    skeleton: &Skeleton,
    represent: &[bool],
    routing: &Routing,
) -> bool {
    let pairs = &problem.pairs;
    if routing.paths.len() != pairs.len()
        || represent.len() != pairs.len()
        || routing.load.len() != skeleton.edges.len()
    {
        return false;
    }
    let mut load = vec![[0.0f64; 2]; skeleton.edges.len()];
    for (p, path) in routing.paths.iter().enumerate() {
        let Some(path) = path else { continue };
        if !represent[p] || path.first() != Some(&pairs[p].o) || path.last() != Some(&pairs[p].d) {
            return false;
        }
        for w in path.windows(2) {
            let key = (w[0].min(w[1]), w[0].max(w[1]));
            let Ok(e) = skeleton.edges.binary_search(&key) else {
                return false;
            };
            load[e][usize::from(w[0] > w[1])] += pairs[p].value;
        }
    }
    load.iter().zip(&routing.load).all(|(want, got)| {
        (0..2).all(|k| (want[k] - got[k]).abs() <= 1e-9 * want[k].abs().max(1.0))
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::{Pair, Place};

    /// SplitMix64: a small deterministic generator for the tests.
    pub struct Rng(pub u64);

    impl Rng {
        pub fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }
        /// Uniform in `0..k`.
        pub fn below(&mut self, k: u64) -> u64 {
            self.next() % k
        }
        /// Uniform in `[0, 1)`.
        pub fn unit(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    pub fn problem(xy: &[(f64, f64)], pairs: &[(u32, u32, f64)]) -> Problem {
        let places = xy
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| Place {
                id: format!("p{i}"),
                label: format!("p{i}"),
                x,
                y,
                internal: 0.0,
                members: 1,
            })
            .collect();
        let mut pairs: Vec<Pair> = pairs
            .iter()
            .map(|&(o, d, value)| Pair { o, d, value })
            .collect();
        pairs.sort_by_key(|p| (p.o, p.d));
        let total = pairs.iter().map(|p| p.value).sum();
        let p = Problem {
            places,
            pairs,
            total,
            internal: 0.0,
            user_edges: None,
            boundary: vec![],
            crs: None,
            units: None,
            warnings: vec![],
        };
        assert!(crate::problem::check(&p));
        p
    }

    /// `n` places on an integer grid in `0..side` (distinct), and each
    /// ordered pair present with probability `density`.
    pub fn random_problem(rng: &mut Rng, n: usize, side: u64, density: f64) -> Problem {
        let mut xy: Vec<(f64, f64)> = Vec::with_capacity(n);
        while xy.len() < n {
            let q = (rng.below(side) as f64, rng.below(side) as f64);
            if !xy.contains(&q) {
                xy.push(q);
            }
        }
        let mut pairs = Vec::new();
        for o in 0..n as u32 {
            for d in 0..n as u32 {
                if o != d && rng.unit() < density {
                    pairs.push((o, d, 1.0 + rng.below(100) as f64));
                }
            }
        }
        problem(&xy, &pairs)
    }

    fn sk(edges: &[(u32, u32)]) -> Skeleton {
        let mut edges = edges.to_vec();
        edges.sort_unstable();
        Skeleton { edges }
    }

    #[test]
    fn loads_add_by_direction() {
        // 0 — 1 — 2 on a line.
        let p = problem(
            &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)],
            &[(0, 2, 3.0), (2, 0, 1.0), (1, 2, 2.0), (2, 1, 0.5)],
        );
        let s = sk(&[(0, 1), (1, 2)]);
        let r = route(&p, &s, &[true; 4]);
        assert_eq!(r.paths[0], Some(vec![0, 1, 2]));
        assert_eq!(r.paths[2], Some(vec![2, 1, 0]));
        assert_eq!(r.paths[3], Some(vec![2, 1]));
        assert_eq!(r.load, vec![[3.0, 1.0], [5.0, 1.5]]);
        assert!(check(&p, &s, &[true; 4], &r));
    }

    #[test]
    fn ties_go_to_the_lowest_index_predecessor() {
        // A unit square 0 (0,0), 1 (1,0), 2 (0,1), 3 (1,1): two paths of
        // exactly length 2 from 0 to 3, through 1 or through 2.
        let p = problem(
            &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)],
            &[(0, 3, 1.0), (3, 0, 1.0)],
        );
        let s = sk(&[(0, 1), (0, 2), (1, 3), (2, 3)]);
        let r = route(&p, &s, &[true, true]);
        assert_eq!(r.paths[0], Some(vec![0, 1, 3]));
        assert_eq!(r.paths[1], Some(vec![3, 1, 0]));
    }

    #[test]
    fn unreachable_and_unrepresented_pairs_have_no_path() {
        // Two components: {0, 1} and {2, 3}.
        let p = problem(
            &[(0.0, 0.0), (1.0, 0.0), (5.0, 0.0), (6.0, 0.0)],
            &[(0, 1, 1.0), (0, 2, 2.0), (2, 3, 4.0), (3, 0, 8.0)],
        );
        let s = sk(&[(0, 1), (2, 3)]);
        let rep = [true, true, false, true];
        let r = route(&p, &s, &rep);
        assert_eq!(r.paths, vec![Some(vec![0, 1]), None, None, None]);
        assert_eq!(r.load, vec![[1.0, 0.0], [0.0, 0.0]]);
        assert!(check(&p, &s, &rep, &r));
    }

    #[test]
    fn empty_cases() {
        let p = problem(&[], &[]);
        let r = route(&p, &Skeleton::default(), &[]);
        assert!(r.paths.is_empty() && r.load.is_empty());
        let p = problem(&[(0.0, 0.0), (1.0, 0.0)], &[(0, 1, 1.0)]);
        let r = route(&p, &Skeleton::default(), &[true]);
        assert_eq!(r.paths, vec![None]);
    }

    #[test]
    fn the_star_cannot_tell_who_goes_where() {
        // Plan, section 1: junction J = 4 at the centre, A, B, C, D around.
        let xy = [(-1.0, 0.0), (0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (0.0, 0.0)];
        let (a, b, c, d) = (0, 1, 2, 3);
        let s = sk(&[(0, 4), (1, 4), (2, 4), (3, 4)]);
        let one = problem(&xy, &[(a, c, 5.0), (b, d, 5.0)]);
        let two = problem(&xy, &[(a, d, 5.0), (b, c, 5.0)]);
        let r1 = route(&one, &s, &[true, true]);
        let r2 = route(&two, &s, &[true, true]);
        assert_ne!(r1.paths, r2.paths);
        assert_eq!(r1.load, r2.load);
    }

    /// Plan, section 5.5 (iii): for every set S of places, the oriented
    /// balance of the loads across the cut equals the balance of the routed
    /// pairs that cross it.
    pub fn cut_identity_holds(
        p: &Problem,
        s: &Skeleton,
        r: &Routing,
        rng: &mut Rng,
        trials: usize,
    ) {
        let n = p.places.len();
        for _ in 0..trials {
            let inside: Vec<bool> = (0..n).map(|_| rng.below(2) == 1).collect();
            let mut by_loads = 0.0;
            for (e, &(a, b)) in s.edges.iter().enumerate() {
                let [ab, ba] = r.load[e];
                match (inside[a as usize], inside[b as usize]) {
                    (true, false) => by_loads += ab - ba,
                    (false, true) => by_loads += ba - ab,
                    _ => {}
                }
            }
            let mut by_pairs = 0.0;
            for (q, path) in p.pairs.iter().zip(&r.paths) {
                if path.is_none() {
                    continue;
                }
                match (inside[q.o as usize], inside[q.d as usize]) {
                    (true, false) => by_pairs += q.value,
                    (false, true) => by_pairs -= q.value,
                    _ => {}
                }
            }
            let scale = p.total.max(1.0);
            assert!(
                (by_loads - by_pairs).abs() <= 1e-9 * scale,
                "cut: {by_loads} vs {by_pairs}"
            );
        }
    }

    #[test]
    fn cut_identity_on_random_instances() {
        let mut rng = Rng(7);
        for k in 0..30 {
            let n = 3 + (k % 20);
            let p = random_problem(&mut rng, n, 50, 0.4);
            let s = crate::skeleton::delaunay(&p);
            // Drop some edges, so that some pairs are unroutable.
            let kept: Vec<(u32, u32)> = s
                .edges
                .iter()
                .copied()
                .filter(|_| rng.below(4) != 0)
                .collect();
            let s = Skeleton { edges: kept };
            let rep: Vec<bool> = p.pairs.iter().map(|_| rng.below(5) != 0).collect();
            let r = route(&p, &s, &rep);
            assert!(check(&p, &s, &rep, &r));
            for (path, q) in r.paths.iter().zip(&p.pairs) {
                if let Some(path) = path {
                    // A shortest path never repeats a place.
                    let mut seen = path.clone();
                    seen.sort_unstable();
                    seen.dedup();
                    assert_eq!(seen.len(), path.len(), "{q:?}");
                }
            }
            cut_identity_holds(&p, &s, &r, &mut rng, 20);
        }
    }

    #[test]
    fn paths_are_shortest() {
        // Compare with Floyd–Warshall on random skeletons.
        let mut rng = Rng(11);
        for _ in 0..20 {
            let p = random_problem(&mut rng, 12, 40, 0.5);
            let s = crate::skeleton::delaunay(&p);
            let n = p.places.len();
            let mut fw = vec![vec![f64::INFINITY; n]; n];
            for (i, row) in fw.iter_mut().enumerate() {
                row[i] = 0.0;
            }
            for &(a, b) in &s.edges {
                fw[a as usize][b as usize] = p.dist(a, b);
                fw[b as usize][a as usize] = p.dist(a, b);
            }
            for k in 0..n {
                for i in 0..n {
                    for j in 0..n {
                        let via = fw[i][k] + fw[k][j];
                        if via < fw[i][j] {
                            fw[i][j] = via;
                        }
                    }
                }
            }
            let r = route(&p, &s, &vec![true; p.pairs.len()]);
            for (q, path) in p.pairs.iter().zip(&r.paths) {
                let len = path_length(&p, path.as_ref().unwrap());
                assert!((len - fw[q.o as usize][q.d as usize]).abs() <= 1e-9 * len.max(1.0));
            }
        }
    }
}
