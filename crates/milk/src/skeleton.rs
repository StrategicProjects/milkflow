//! # Chapter 4 — The skeleton
//!
//! The corridors the flows will share (plan, section 5.3, option E-a): start
//! from the Delaunay triangulation of the places and remove, greedily, the
//! edges whose ink is worth more than the detour their absence causes.
//!
//! ## Notation
//!
//! - `G` is a skeleton (a set of edges over the places); `len(e)` the
//!   Euclidean length of edge `e`; `d_G(o, d)` the length of the shortest
//!   path from `o` to `d` in `G`, folded from `o` in IEEE double precision
//!   exactly as chapter 5 (routing) computes it; `d₀(o, d)` the straight
//!   distance.
//! - The **design pairs** are the pairs with `design[p] == true`: they
//!   choose the skeleton. Their weights are `f̂_p = f_p / Σ_{design} f`.
//! - The objective, for a weight `mu ≥ 0` of the detour against the ink:
//!
//!   ```text
//!   J(G) = Σ_{e ∈ G} len(e) + mu · Σ_{design p} f̂_p · d_G(o_p, d_p)
//!   ΔJ(e) = J(G − e) − J(G) = −len(e) + mu · Σ_p f̂_p · (d_{G−e}(o_p, d_p) − d_G(o_p, d_p))
//!   ```
//!
//! ## Algorithm D (delaunay)
//!
//! - D1. Fewer than 3 places, or all of them collinear (the triangulation
//!   has no triangle): the path through the places in `(x, y, index)` order,
//!   which is their order along the line.
//! - D2. Otherwise the edges of the triangles of `delaunator` (robust
//!   orientation predicate), each stored as `(a, b)` with `a < b`.
//! - D3. A place the triangulation skipped (it falls on another place, which
//!   only aggregated groups can produce) is joined to the nearest place that
//!   was triangulated, ties by index.
//! - D4. Sort and remove duplicates (M3).
//!
//! ## Algorithm P (prune)
//!
//! - P1. Build the adjacency of the start skeleton. For each origin with
//!   design pairs, run Dijkstra once; the design pairs that are already
//!   disconnected in the start skeleton are left out of `J` (nothing can
//!   reconnect them). Set `J₀ = J(start)` and `tol = 1e-12 · J₀`.
//! - P2. For every origin `o` with design pairs, compute its shortest-path
//!   tree `T_o` in the current skeleton (chapter 5's tie rule).
//! - P3. For every edge `e` of `T_o` whose lower subtree `S` (the places
//!   that hang from `e`) holds a design destination of `o`, compute the new
//!   distances from `o` to the places of `S` in `G − e` by a Dijkstra
//!   restricted to `S`, seeded at each `v ∈ S` with
//!   `min { d_G(o, u) + len(u, v) : u ∉ S, (u, v) ∈ G − e }`. Places outside
//!   `S` keep their distance (their tree path does not use `e`), and the
//!   restricted search returns, bit for bit, what a full Dijkstra on
//!   `G − e` would: both are the minimum over paths of the same folded sums,
//!   and a path that leaves `S` and comes back is never shorter than the
//!   best path to its last exit. Accumulate `f̂ · (new − old)` over the
//!   design destinations of `o` in `S`. Mark `e` **blocked** if one of them
//!   becomes unreachable, or, when `max_stretch = t` is set, if one of them
//!   gets longer and ends above `t · d₀(o, d)`.
//!   Edges outside every `T_o`, and tree edges whose subtree has no design
//!   destination, change no design distance: their `ΔJ` is `−len(e)`.
//! - P4. Among the edges not blocked, take the one with the smallest `ΔJ`,
//!   ties by edge index. If `ΔJ < −tol`, remove it; otherwise stop.
//!   (`ΔJ(e) = −len(e) + mu · Σ_o contrib_o(e)`, summed in origin order.)
//! - P4′. With `keep_connected`, an edge chosen in P4 that is a bridge of
//!   the current skeleton is not removed: it is set aside for good (a
//!   bridge stays a bridge when other edges leave) and P4 chooses again.
//!   The components of the result are then those of the start.
//! - P5. Update, per origin, what P2–P3 found, and go to P4. If the removed
//!   edge `r` is in `T_o`, redo P2–P3 for `o`. Otherwise `T_o` is unchanged
//!   (`r` was not on it, so Dijkstra makes the same choices) and only the
//!   restricted searches whose shortest paths went through `r` are redone:
//!   any other search keeps an optimal path that avoids `r`, and removing a
//!   candidate that is not the minimum leaves the minimum, bit for bit.
//!   The result is identical to redoing P2–P3 for everything (tested).
//!
//! Every candidate is evaluated with its exact `ΔJ` at every step: there is
//! no surrogate score and no lazy evaluation, so the edge removed is the one
//! of steepest descent among all feasible single removals. The work of a
//! full P2–P3 for one origin is the sum of the sizes of the subtrees of its
//! tree (the sum of the hop depths of its places) times the degree and a
//! heap logarithm; P5 saves about half of it on 150 places (tests, `timing`).
//!
//! ## Invariants and guarantees
//!
//! - (M3) on return; the result is a subset of the start skeleton, so a
//!   subset of the Delaunay triangulation is still planar.
//! - Every design pair connected in `start` is connected in the result.
//! - With `max_stretch = t`: every design pair either satisfies
//!   `d_G(o, d) ≤ t · d₀(o, d)`, or did not satisfy it in `start` and its
//!   length did not grow.
//! - `J` never increases: each removal has `ΔJ < −tol ≤ 0` (up to the
//!   rounding of the sums, about `1e-15 · J` per step).
//! - The result is a local minimum for single removals: no remaining edge
//!   can be removed with `ΔJ < −tol` without breaking the two rules above.
//! - The result does not depend on hash order: plain vectors, sorted
//!   adjacency, ties by index, and only `+ − × ÷ √` in the decisions.
//!
//! ## Not guaranteed
//!
//! - **No approximation ratio.** Greedy removal is a heuristic: a removal
//!   can make a later, better one impossible, and the search never adds an
//!   edge back nor swaps two. The gap to the optimum is measured on tiny
//!   instances by enumeration (tests), not bounded.
//! - Places with no design pair, and pairs that are only *represented*,
//!   are not protected: an edge that no design pair uses has `ΔJ = −len < 0`
//!   and leaves, which can disconnect such places and leave such pairs
//!   unroutable (they are then accounted as unroutable, plan 5.5).
//! - Stretch is bounded only through `max_stretch`, and only for design
//!   pairs. Without it, the stretch is whatever `mu` buys.
//! - `ΔJ` is the change of `J` with distances as computed in floating
//!   point; two edges whose `ΔJ` differ only by rounding are ordered by that
//!   rounding (deterministically, but not "by the real numbers").
//! - `delaunator` has a robust orientation test but a plain floating-point
//!   in-circle test: for (nearly) cocircular places the diagonal chosen may
//!   differ from the exact Delaunay one. It is still a function of the
//!   coordinates alone (no hash, no FMA contraction in Rust).
//!
//! ## Options and panics
//!
//! [`PruneOptions::validate`] is the public check of the options: a caller
//! that takes them from outside (the pipeline, chapter 10) calls it and
//! turns a refusal into an `Err`. The `assert!`s at the start of [`prune`]
//! are internal invariants of the chapter (one design flag per pair, and
//! options that passed `validate`), not input validation.
//!
//! ## References
//!
//! - B. Delaunay, "Sur la sphère vide", 1934; the triangulation is computed
//!   by the `delaunator` crate (after Mapbox's Delaunator, a sweep-hull
//!   algorithm with a robust orientation test).
//! - Fixed-charge network design (Magnanti & Wong, "Network design and
//!   transportation planning", Transportation Science 18, 1984) is the exact
//!   model of the plan's section 5.3; this module is its greedy heuristic.

use crate::model::{Error, Problem, Skeleton};
use crate::route::{Entry, Graph, NONE, Tree, tree};
use delaunator::{Point, triangulate};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Options of the pruning (Algorithm P).
#[derive(Debug, Clone, Copy)]
pub struct PruneOptions {
    /// Weight of the detour against ink in the objective
    /// `J = Σ_e len(e)·y_e + mu · Σ_pairs f · len(path)`, with `f`
    /// normalized so that `Σ f = 1` over the design pairs.
    pub mu: f64,
    /// Optional cap on `len(path) / straight distance` for every design pair.
    pub max_stretch: Option<f64>,
    /// Never remove a bridge: the result has the same connected components
    /// as the start, so every pair routable there stays routable, design
    /// pair or not (step P4′).
    pub keep_connected: bool,
}

impl PruneOptions {
    /// The reason the options are refused, if any: `mu` must be finite and
    /// not negative, `max_stretch` finite and positive. [`prune`] asserts
    /// exactly this.
    pub fn validate(&self) -> Result<(), Error> {
        if !(self.mu.is_finite() && self.mu >= 0.0) {
            return Err(Error("skeleton: the weight of the detours (`mu` times the reference scale) must be finite and not negative".into()));
        }
        if let Some(t) = self.max_stretch {
            if !(t.is_finite() && t > 0.0) {
                return Err(Error(
                    "skeleton: `max_stretch` must be finite and positive".into(),
                ));
            }
        }
        Ok(())
    }
}

/// The factor that makes `mu` comparable across instances (step P0): the
/// length of a minimum spanning forest of `start` (the least ink that keeps
/// it connected) over the mean straight distance of the design pairs. With
/// `mu = m · reference_scale(..)`, `m = 1` weighs "all the ink of a tree"
/// the same as "every trip twice as long as the straight line".
/// Zero when there is no design pair or no distance.
pub fn reference_scale(problem: &Problem, design: &[bool], start: &Skeleton) -> f64 {
    assert_eq!(
        design.len(),
        problem.pairs.len(),
        "one `design` flag per pair"
    );
    // Kruskal, edges by (length, index).
    let n = problem.places.len();
    let mut order: Vec<usize> = (0..start.edges.len()).collect();
    let len: Vec<f64> = start
        .edges
        .iter()
        .map(|&(a, b)| problem.dist(a, b))
        .collect();
    order.sort_by(|&i, &j| len[i].total_cmp(&len[j]).then(i.cmp(&j)));
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], mut v: usize) -> usize {
        while parent[v] != v {
            parent[v] = parent[parent[v]];
            v = parent[v];
        }
        v
    }
    let mut forest = 0.0;
    for e in order {
        let (a, b) = start.edges[e];
        let (ra, rb) = (find(&mut parent, a as usize), find(&mut parent, b as usize));
        if ra != rb {
            parent[ra.max(rb)] = ra.min(rb);
            forest += len[e];
        }
    }
    let (mut weight, mut straight) = (0.0, 0.0);
    for (p, _) in problem.pairs.iter().zip(design).filter(|(_, d)| **d) {
        weight += p.value;
        straight += p.value * problem.dist(p.o, p.d);
    }
    if weight > 0.0 && straight > 0.0 {
        forest * weight / straight
    } else {
        0.0
    }
}

/// The Delaunay triangulation of the places, as a skeleton (M3).
/// Fewer than 3 places, or all collinear: the path through them in order.
pub fn delaunay(problem: &Problem) -> Skeleton {
    let places = &problem.places;
    let n = places.len();
    let points: Vec<Point> = places.iter().map(|p| Point { x: p.x, y: p.y }).collect();
    let triangles = if n >= 3 {
        triangulate(&points).triangles
    } else {
        Vec::new()
    };

    let mut edges: Vec<(u32, u32)> = Vec::with_capacity(3 * n);
    if triangles.is_empty() {
        // D1. Numeric comparison (not `total_cmp`, which puts −0 before +0).
        let mut order: Vec<u32> = (0..n as u32).collect();
        let num = |a: f64, b: f64| a.partial_cmp(&b).unwrap_or(Ordering::Equal);
        order.sort_by(|&i, &j| {
            let (p, q) = (&places[i as usize], &places[j as usize]);
            num(p.x, q.x).then(num(p.y, q.y)).then(i.cmp(&j))
        });
        for w in order.windows(2) {
            edges.push((w[0].min(w[1]), w[0].max(w[1])));
        }
    } else {
        // D2.
        let mut used = vec![false; n];
        for t in triangles.chunks_exact(3) {
            for k in 0..3 {
                let (a, b) = (t[k] as u32, t[(k + 1) % 3] as u32);
                edges.push((a.min(b), a.max(b)));
                used[t[k]] = true;
            }
        }
        // D3.
        for i in 0..n {
            if used[i] {
                continue;
            }
            let i = i as u32;
            let mut best = (f64::INFINITY, NONE);
            for j in (0..n as u32).filter(|&j| used[j as usize]) {
                let dj = problem.dist(i, j);
                if dj < best.0 {
                    best = (dj, j);
                }
            }
            edges.push((i.min(best.1), i.max(best.1)));
        }
    }
    // D4.
    edges.sort_unstable();
    edges.dedup();
    let s = Skeleton { edges };
    debug_assert!(check(problem, &s));
    s
}

/// A design destination of one origin.
#[derive(Debug, Clone, Copy)]
struct Dest {
    d: u32,
    /// `f̂ = f / Σ_{design} f`.
    w: f64,
    /// `t · d₀(o, d)`, or infinity without `max_stretch`.
    cap: f64,
}

/// What steps P2 and P3 found for one origin, kept between steps (P5).
struct OriginCache {
    tree: Tree,
    /// `contrib[e] = Σ f̂ · (d_{G−e} − d_G)` over the design destinations of
    /// this origin; zero for the edges that change none of them.
    contrib: Vec<f64>,
    /// Removing `e` disconnects a destination of this origin or breaks its
    /// stretch rule.
    blocked: Vec<bool>,
    items: Vec<Item>,
}

/// One evaluated tree edge.
struct Item {
    e: u32,
    /// The place just below `e` in the tree.
    root: u32,
    /// The edges on the shortest paths found by the restricted search: as
    /// long as none of them, and no tree edge, is removed, the result holds.
    uses: Vec<u32>,
}

/// Scratch space of steps P2 and P3, reused across origins and subtrees.
struct Work {
    /// `mark[v] == stamp`: `v` is in the current subtree `S`.
    mark: Vec<u32>,
    /// `done[v] == stamp`: `v` is settled in the restricted search.
    done: Vec<u32>,
    stamp: u32,
    /// New distance from the origin, for the places of `S`, and the edge
    /// through which it was reached.
    lab: Vec<f64>,
    via: Vec<u32>,
    /// The places of `S`, in depth-first order.
    sub: Vec<u32>,
    stack: Vec<u32>,
    heap: BinaryHeap<Entry>,
    /// Children in the current tree, in order of settlement.
    children: Vec<Vec<u32>>,
    /// `dest_of[v]`: index of `v` among the design destinations of the
    /// current origin, or `NONE`.
    dest_of: Vec<u32>,
    /// Number of design destinations of the current origin under `v`.
    below: Vec<u32>,
}

impl Work {
    fn new(n: usize) -> Work {
        Work {
            mark: vec![0; n],
            done: vec![0; n],
            stamp: 0,
            lab: vec![f64::INFINITY; n],
            via: vec![NONE; n],
            sub: Vec::with_capacity(n),
            stack: Vec::with_capacity(n),
            heap: BinaryHeap::new(),
            children: vec![Vec::new(); n],
            dest_of: vec![NONE; n],
            below: vec![0; n],
        }
    }

    /// Children, destinations and destination counts of the tree `t`.
    fn enter(&mut self, t: &Tree, dests: &[Dest]) {
        for (k, dest) in dests.iter().enumerate() {
            self.dest_of[dest.d as usize] = k as u32;
        }
        for &v in &t.order {
            self.below[v as usize] = u32::from(self.dest_of[v as usize] != NONE);
        }
        for &v in t.order.iter().skip(1) {
            self.children[t.pred[v as usize] as usize].push(v);
        }
        for &v in t.order.iter().skip(1).rev() {
            let b = self.below[v as usize];
            self.below[t.pred[v as usize] as usize] += b;
        }
    }

    fn leave(&mut self, t: &Tree, dests: &[Dest]) {
        for &v in &t.order {
            self.children[v as usize].clear();
        }
        for dest in dests {
            self.dest_of[dest.d as usize] = NONE;
        }
    }

    /// Steps P2 and P3 for origin `o` in the current skeleton (`alive`).
    fn full(&mut self, g: &Graph, alive: &[bool], o: u32, dests: &[Dest]) -> OriginCache {
        let m = g.edges.len();
        let t = tree(g, Some(alive), o);
        self.enter(&t, dests);
        let mut contrib = vec![0.0; m];
        let mut blocked = vec![false; m];
        let mut items = Vec::new();
        for &v in t.order.iter().skip(1) {
            if self.below[v as usize] == 0 {
                continue;
            }
            let e = t.pred_edge[v as usize];
            let mut uses = Vec::new();
            match self.removal(g, alive, &t, dests, v, e, &mut uses) {
                Some(c) => contrib[e as usize] = c,
                None => blocked[e as usize] = true,
            }
            items.push(Item { e, root: v, uses });
        }
        self.leave(&t, dests);
        OriginCache {
            tree: t,
            contrib,
            blocked,
            items,
        }
    }

    /// Step P5: bring `cache` up to date after the removal of edge `r`.
    fn refresh(
        &mut self,
        g: &Graph,
        alive: &[bool],
        o: u32,
        dests: &[Dest],
        cache: &mut OriginCache,
        r: u32,
    ) {
        if cache.tree.pred_edge.contains(&r) {
            *cache = self.full(g, alive, o, dests);
            return;
        }
        // The tree is unchanged; only the searches that went through `r`.
        if !cache.items.iter().any(|it| it.uses.contains(&r)) {
            return;
        }
        let t = &cache.tree;
        self.enter(t, dests);
        for it in cache.items.iter_mut().filter(|it| it.uses.contains(&r)) {
            let e = it.e as usize;
            match self.removal(g, alive, t, dests, it.root, it.e, &mut it.uses) {
                Some(c) => (cache.contrib[e], cache.blocked[e]) = (c, false),
                None => (cache.contrib[e], cache.blocked[e]) = (0.0, true),
            }
        }
        self.leave(t, dests);
    }

    /// Step P3 for the tree edge `e` above `root`: the sum of
    /// `f̂ · (new − old)` over the design destinations under `root`, or
    /// `None` when removing `e` is not allowed. `uses` gets the edges of
    /// the shortest paths found.
    #[allow(clippy::too_many_arguments)]
    fn removal(
        &mut self,
        g: &Graph,
        alive: &[bool],
        t: &Tree,
        dests: &[Dest],
        root: u32,
        e: u32,
        uses: &mut Vec<u32>,
    ) -> Option<f64> {
        self.stamp += 1;
        let stamp = self.stamp;
        self.sub.clear();
        self.stack.clear();
        self.stack.push(root);
        while let Some(x) = self.stack.pop() {
            self.sub.push(x);
            self.mark[x as usize] = stamp;
            self.stack.extend(self.children[x as usize].iter().rev());
        }
        // Seeds: the best way into S from outside, without `e`.
        for &x in &self.sub {
            let mut best = (f64::INFINITY, NONE);
            for &(u, f) in &g.adj[x as usize] {
                if f == e || !alive[f as usize] || self.mark[u as usize] == stamp {
                    continue;
                }
                let c = t.dist[u as usize] + g.len[f as usize];
                if c < best.0 {
                    best = (c, f);
                }
            }
            (self.lab[x as usize], self.via[x as usize]) = best;
            if best.0.is_finite() {
                self.heap.push(Entry { dist: best.0, v: x });
            }
        }
        // Dijkstra restricted to S.
        while let Some(Entry { dist: dx, v: x }) = self.heap.pop() {
            if self.done[x as usize] == stamp || dx > self.lab[x as usize] {
                continue;
            }
            self.done[x as usize] = stamp;
            for &(y, f) in &g.adj[x as usize] {
                if !alive[f as usize]
                    || self.mark[y as usize] != stamp
                    || self.done[y as usize] == stamp
                {
                    continue;
                }
                let nd = dx + g.len[f as usize];
                if nd < self.lab[y as usize] {
                    self.lab[y as usize] = nd;
                    self.via[y as usize] = f;
                    self.heap.push(Entry { dist: nd, v: y });
                }
            }
        }
        uses.clear();
        uses.extend(
            self.sub
                .iter()
                .map(|&x| self.via[x as usize])
                .filter(|&f| f != NONE),
        );
        let mut sum = 0.0;
        for &x in &self.sub {
            let k = self.dest_of[x as usize];
            if k == NONE {
                continue;
            }
            let (old, new, dest) = (t.dist[x as usize], self.lab[x as usize], dests[k as usize]);
            debug_assert!(new >= old);
            if !new.is_finite() || (new > old && new > dest.cap) {
                return None;
            }
            sum += dest.w * (new - old);
        }
        Some(sum)
    }
}

/// The design pairs grouped by origin, with their weights `f̂` and caps.
fn design_groups(
    problem: &Problem,
    design: &[bool],
    max_stretch: Option<f64>,
) -> Vec<(u32, Vec<Dest>)> {
    let pairs = &problem.pairs;
    let total: f64 = pairs
        .iter()
        .zip(design)
        .filter(|(_, d)| **d)
        .map(|(p, _)| p.value)
        .sum();
    let mut groups: Vec<(u32, Vec<Dest>)> = Vec::new();
    for (p, _) in pairs.iter().zip(design).filter(|(_, d)| **d) {
        let cap = max_stretch.map_or(f64::INFINITY, |t| t * problem.dist(p.o, p.d));
        let dest = Dest {
            d: p.d,
            w: p.value / total,
            cap,
        };
        match groups.last_mut() {
            Some((o, list)) if *o == p.o => list.push(dest),
            _ => groups.push((p.o, vec![dest])),
        }
    }
    groups
}

/// The objective `J` of a skeleton (plan, section 5.3), with the design
/// pairs' weights normalized to sum 1. Infinite when a design pair has no
/// path.
pub fn objective(problem: &Problem, design: &[bool], skeleton: &Skeleton, mu: f64) -> f64 {
    assert_eq!(
        design.len(),
        problem.pairs.len(),
        "one `design` flag per pair"
    );
    let g = Graph::new(problem, skeleton);
    let ink: f64 = g.len.iter().sum();
    let mut detour = 0.0;
    for (o, dests) in design_groups(problem, design, None) {
        let t = tree(&g, None, o);
        for dest in dests {
            detour += dest.w * t.dist[dest.d as usize];
        }
    }
    if detour.is_finite() {
        ink + mu * detour
    } else {
        f64::INFINITY
    }
}

/// Greedy pruning of `start` under the objective `J`, routing only the
/// pairs with `design[p] == true`. Never disconnects a design pair.
pub fn prune(
    problem: &Problem,
    design: &[bool],
    start: &Skeleton,
    opts: &PruneOptions,
) -> Skeleton {
    prune_with(problem, design, start, opts, true)
}

/// [`prune`], with the step P5 cache (`incremental`) or without it; the
/// two give the same result, bit for bit (tested).
fn prune_with(
    problem: &Problem,
    design: &[bool],
    start: &Skeleton,
    opts: &PruneOptions,
    incremental: bool,
) -> Skeleton {
    assert_eq!(
        design.len(),
        problem.pairs.len(),
        "one `design` flag per pair"
    );
    assert!(
        opts.validate().is_ok(),
        "invalid prune options (call `PruneOptions::validate` first)"
    );
    debug_assert!(check(problem, start));
    let mu = opts.mu;
    let g = Graph::new(problem, start);
    let (n, m) = (g.n(), g.edges.len());
    let mut alive = vec![true; m];

    // P1: drop the design pairs already disconnected; J₀.
    let mut groups = design_groups(problem, design, opts.max_stretch);
    let mut j = g.len.iter().sum::<f64>();
    for (o, dests) in &mut groups {
        let t = tree(&g, None, *o);
        dests.retain(|dest| t.dist[dest.d as usize].is_finite());
        for dest in dests.iter() {
            j += mu * dest.w * t.dist[dest.d as usize];
        }
    }
    groups.retain(|(_, dests)| !dests.is_empty());
    let j0 = j;
    let tol = 1e-12 * j0;

    let mut work = Work::new(n);
    let mut caches: Vec<OriginCache> = groups
        .iter()
        .map(|(o, dests)| work.full(&g, &alive, *o, dests))
        .collect();
    let mut delta = vec![0.0f64; m];
    let mut blocked = vec![false; m];
    // P4′: bridges found so far; a bridge stays one as edges leave.
    let mut fixed = vec![false; m];
    loop {
        delta.fill(0.0);
        blocked.fill(false);
        for c in &caches {
            for e in 0..m {
                delta[e] += c.contrib[e];
                blocked[e] |= c.blocked[e];
            }
        }
        // P4.
        let mut best = (f64::INFINITY, NONE);
        for e in 0..m {
            if !alive[e] || blocked[e] || fixed[e] {
                continue;
            }
            let dj = -g.len[e] + mu * delta[e];
            if dj < best.0 {
                best = (dj, e as u32);
            }
        }
        if best.1 == NONE || best.0 >= -tol {
            break;
        }
        // P4′.
        if opts.keep_connected && is_bridge(&g, &alive, best.1) {
            fixed[best.1 as usize] = true;
            continue;
        }
        alive[best.1 as usize] = false;
        j += best.0;
        // P5.
        for ((o, dests), cache) in groups.iter().zip(&mut caches) {
            if incremental {
                work.refresh(&g, &alive, *o, dests, cache, best.1);
            } else {
                *cache = work.full(&g, &alive, *o, dests);
            }
        }
    }

    let edges: Vec<(u32, u32)> = g
        .edges
        .iter()
        .zip(&alive)
        .filter(|(_, a)| **a)
        .map(|(e, _)| *e)
        .collect();
    let s = Skeleton { edges };
    debug_assert!(check(problem, &s));
    debug_assert!(j <= j0 + tol);
    s
}

/// Whether the live edge `e` is a bridge: its ends are not connected
/// without it (depth-first search over the live edges).
fn is_bridge(g: &Graph, alive: &[bool], e: u32) -> bool {
    let (a, b) = g.edges[e as usize];
    let mut seen = vec![false; g.n()];
    let mut stack = vec![a];
    seen[a as usize] = true;
    while let Some(x) = stack.pop() {
        for &(y, f) in &g.adj[x as usize] {
            if f == e || !alive[f as usize] || seen[y as usize] {
                continue;
            }
            if y == b {
                return false;
            }
            seen[y as usize] = true;
            stack.push(y);
        }
    }
    true
}

/// Invariant (M3).
pub fn check(problem: &Problem, s: &Skeleton) -> bool {
    let n = problem.places.len() as u32;
    s.edges.windows(2).all(|w| w[0] < w[1]) && s.edges.iter().all(|&(a, b)| a < b && b < n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::tests::{Rng, cut_identity_holds, problem, random_problem};
    use crate::route::{check as check_routing, route};

    fn connected_pairs(p: &Problem, s: &Skeleton, which: &[bool]) -> bool {
        route(p, s, which)
            .paths
            .iter()
            .zip(which)
            .all(|(path, w)| !*w || path.is_some())
    }

    /// Two segments `ab` and `cd` cross at an interior point (exact for
    /// small integer coordinates).
    fn cross(p: &Problem, (a, b): (u32, u32), (c, d): (u32, u32)) -> bool {
        if a == c || a == d || b == c || b == d {
            return false;
        }
        let xy = |i: u32| (p.places[i as usize].x, p.places[i as usize].y);
        let orient = |o: (f64, f64), u: (f64, f64), v: (f64, f64)| {
            ((u.0 - o.0) * (v.1 - o.1) - (u.1 - o.1) * (v.0 - o.0)).signum()
        };
        let (pa, pb, pc, pd) = (xy(a), xy(b), xy(c), xy(d));
        let (o1, o2) = (orient(pa, pb, pc), orient(pa, pb, pd));
        let (o3, o4) = (orient(pc, pd, pa), orient(pc, pd, pb));
        o1 * o2 < 0.0 && o3 * o4 < 0.0
    }

    #[test]
    fn delaunay_degenerate_cases() {
        assert_eq!(delaunay(&problem(&[], &[])).edges, vec![]);
        assert_eq!(delaunay(&problem(&[(3.0, 4.0)], &[])).edges, vec![]);
        assert_eq!(
            delaunay(&problem(&[(3.0, 4.0), (0.0, 0.0)], &[])).edges,
            vec![(0, 1)]
        );
        // Collinear, out of order: x = 2, 0, 1, 3 → path 1, 2, 0, 3.
        let p = problem(&[(2.0, 2.0), (0.0, 0.0), (1.0, 1.0), (3.0, 3.0)], &[]);
        assert_eq!(delaunay(&p).edges, vec![(0, 2), (0, 3), (1, 2)]);
        // Vertical line, with a −0.
        let p = problem(&[(0.0, 5.0), (-0.0, 1.0), (0.0, 3.0)], &[]);
        assert_eq!(delaunay(&p).edges, vec![(0, 2), (1, 2)]);
        // All on one point.
        let p = problem(&[(1.0, 1.0), (1.0, 1.0), (1.0, 1.0)], &[]);
        assert_eq!(delaunay(&p).edges, vec![(0, 1), (1, 2)]);
        // A triangle.
        let p = problem(&[(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)], &[]);
        assert_eq!(delaunay(&p).edges, vec![(0, 1), (0, 2), (1, 2)]);
    }

    #[test]
    fn delaunay_joins_coincident_places() {
        // Two groups whose centroids coincide: 1 and 3 at (1, 1).
        let p = problem(
            &[(0.0, 0.0), (1.0, 1.0), (4.0, 0.0), (1.0, 1.0), (0.0, 4.0)],
            &[],
        );
        let s = delaunay(&p);
        assert!(check(&p, &s));
        assert!(s.edges.contains(&(1, 3)));
        let degree = |v: u32| s.edges.iter().filter(|&&(a, b)| a == v || b == v).count();
        assert!((0..5).all(|v| degree(v) >= 1));
    }

    #[test]
    fn delaunay_is_a_connected_plane_triangulation() {
        let mut rng = Rng(3);
        for k in 0..40 {
            let n = 3 + k;
            let p = random_problem(&mut rng, n, 30, 0.0);
            let s = delaunay(&p);
            assert!(check(&p, &s));
            assert!(s.edges.len() >= n - 1 && s.edges.len() <= 3 * n - 3);
            // Connected: every pair has a path.
            let all: Vec<(u32, u32, f64)> = (1..n as u32).map(|d| (0, d, 1.0)).collect();
            let q = problem(
                &p.places.iter().map(|x| (x.x, x.y)).collect::<Vec<_>>(),
                &all,
            );
            assert!(connected_pairs(&q, &s, &vec![true; all.len()]));
            for (i, &e) in s.edges.iter().enumerate() {
                for &f in &s.edges[i + 1..] {
                    assert!(!cross(&p, e, f), "{e:?} crosses {f:?}");
                }
            }
        }
    }

    #[test]
    fn keep_connected_leaves_a_spanning_tree_of_each_component() {
        let mut rng = Rng(11);
        for _ in 0..20 {
            let p = random_problem(&mut rng, 12, 60, 0.3);
            let s = delaunay(&p);
            // No design pair at all: without the guard everything leaves;
            // with it, exactly a spanning tree stays (the start is connected).
            let none = vec![false; p.pairs.len()];
            let r = prune(
                &p,
                &none,
                &s,
                &PruneOptions {
                    mu: 1.0,
                    max_stretch: None,
                    keep_connected: true,
                },
            );
            assert_eq!(r.edges.len(), p.places.len() - 1);
            let all = vec![true; p.pairs.len()];
            let routed = route(&p, &r, &all);
            assert!(routed.paths.iter().all(Option::is_some));
            // The guard never makes the design objective infinite, and the
            // reference scale is positive when there is something to route.
            let r = prune(
                &p,
                &all,
                &s,
                &PruneOptions {
                    mu: 2.0 * reference_scale(&p, &all, &s),
                    max_stretch: None,
                    keep_connected: true,
                },
            );
            assert!(objective(&p, &all, &r, 1.0).is_finite());
            assert!(reference_scale(&p, &all, &s) > 0.0);
            assert_eq!(reference_scale(&p, &none, &s), 0.0);
        }
    }

    #[test]
    fn edges_no_design_pair_uses_are_removed() {
        let mut rng = Rng(5);
        let p = random_problem(&mut rng, 10, 50, 0.5);
        let s = delaunay(&p);
        let none = vec![false; p.pairs.len()];
        let r = prune(
            &p,
            &none,
            &s,
            &PruneOptions {
                mu: 1.0,
                max_stretch: None,
                keep_connected: false,
            },
        );
        assert!(r.edges.is_empty());
        // A single design pair with a huge mu keeps exactly one shortest path.
        let mut one = none.clone();
        one[0] = true;
        let r = prune(
            &p,
            &one,
            &s,
            &PruneOptions {
                mu: 1e6,
                max_stretch: None,
                keep_connected: false,
            },
        );
        let before = route(&p, &s, &one).paths[0].clone().unwrap();
        let after = route(&p, &r, &one).paths[0].clone().unwrap();
        assert_eq!(r.edges.len(), after.len() - 1);
        let len = |x: &[u32]| crate::route::path_length(&p, x);
        assert_eq!(len(&after), len(&before));
    }

    #[test]
    fn mu_zero_leaves_a_spanning_tree() {
        let mut rng = Rng(9);
        for _ in 0..10 {
            let p = random_problem(&mut rng, 15, 60, 1.0);
            let s = delaunay(&p);
            let all = vec![true; p.pairs.len()];
            let r = prune(
                &p,
                &all,
                &s,
                &PruneOptions {
                    mu: 0.0,
                    max_stretch: None,
                    keep_connected: false,
                },
            );
            assert_eq!(r.edges.len(), p.places.len() - 1);
            assert!(connected_pairs(&p, &r, &all));
        }
    }

    #[test]
    fn pruning_keeps_design_pairs_connected_and_the_stretch() {
        let mut rng = Rng(13);
        for k in 0..30 {
            let p = random_problem(&mut rng, 6 + k % 25, 80, 0.3);
            let s = delaunay(&p);
            let design: Vec<bool> = p.pairs.iter().map(|_| rng.below(3) != 0).collect();
            let t = 1.2 + rng.unit();
            let before = route(&p, &s, &design);
            for max_stretch in [None, Some(t)] {
                let mu = [0.5, 2.0, 10.0, 50.0][rng.below(4) as usize];
                let opts = PruneOptions {
                    mu,
                    max_stretch,
                    keep_connected: false,
                };
                let r = prune(&p, &design, &s, &opts);
                assert!(check(&p, &r));
                assert!(r.edges.iter().all(|e| s.edges.binary_search(e).is_ok()));
                assert!(connected_pairs(&p, &r, &design));
                let after = route(&p, &r, &design);
                if let Some(t) = max_stretch {
                    for (q, (a, b)) in p.pairs.iter().zip(before.paths.iter().zip(&after.paths)) {
                        let (Some(a), Some(b)) = (a, b) else { continue };
                        let (la, lb) = (
                            crate::route::path_length(&p, a),
                            crate::route::path_length(&p, b),
                        );
                        let cap = t * p.dist(q.o, q.d);
                        assert!(lb <= cap || lb <= la, "{q:?}: {la} → {lb}, cap {cap}");
                    }
                }
                let j0 = objective(&p, &design, &s, mu);
                let j1 = objective(&p, &design, &r, mu);
                assert!(j1 <= j0 * (1.0 + 1e-9), "{j0} → {j1}");
                // Routing on the pruned skeleton: M4, M5 and the cut identity.
                let all = vec![true; p.pairs.len()];
                let routed = route(&p, &r, &all);
                assert!(check_routing(&p, &r, &all, &routed));
                cut_identity_holds(&p, &r, &routed, &mut rng, 10);
                // Deterministic, and the cache of step P5 changes nothing.
                assert_eq!(prune(&p, &design, &s, &opts), r);
                assert_eq!(prune_with(&p, &design, &s, &opts, false), r);
            }
        }
    }

    #[test]
    fn a_disconnected_start_is_pruned_per_component() {
        // {0, 1, 2} and {3, 4}; the pair 0 → 3 is unroutable from the start.
        let p = problem(
            &[(0.0, 0.0), (2.0, 0.0), (1.0, 2.0), (10.0, 0.0), (12.0, 0.0)],
            &[(0, 1, 1.0), (0, 3, 5.0), (3, 4, 1.0)],
        );
        let s = Skeleton {
            edges: vec![(0, 1), (0, 2), (1, 2), (3, 4)],
        };
        let design = [true, true, true];
        let r = prune(
            &p,
            &design,
            &s,
            &PruneOptions {
                mu: 1.0,
                max_stretch: None,
                keep_connected: false,
            },
        );
        assert_eq!(r.edges, vec![(0, 1), (3, 4)]);
        assert_eq!(objective(&p, &design, &r, 1.0), f64::INFINITY);
    }

    #[test]
    fn the_increment_is_exact() {
        // ΔJ of step P3 against J(G − e) − J(G) recomputed from scratch.
        let mut rng = Rng(21);
        for k in 0..40 {
            let p = random_problem(&mut rng, 4 + k % 15, 40, 0.5);
            let mut s = delaunay(&p);
            s.edges.retain(|_| rng.below(6) != 0);
            let design: Vec<bool> = p.pairs.iter().map(|_| rng.below(3) != 0).collect();
            let mu = 1.0 + rng.below(20) as f64;
            let g = Graph::new(&p, &s);
            let alive = vec![true; g.edges.len()];
            // P1 as in `prune`.
            let mut groups = design_groups(&p, &design, None);
            for (o, dests) in &mut groups {
                let t = tree(&g, None, *o);
                dests.retain(|dest| t.dist[dest.d as usize].is_finite());
            }
            let kept: Vec<bool> = {
                let r = route(&p, &s, &design);
                r.paths
                    .iter()
                    .zip(&design)
                    .map(|(x, w)| *w && x.is_some())
                    .collect()
            };
            let mut work = Work::new(p.places.len());
            let (mut delta, mut blocked) = (vec![0.0; g.edges.len()], vec![false; g.edges.len()]);
            for (o, dests) in &groups {
                let c = work.full(&g, &alive, *o, dests);
                for e in 0..g.edges.len() {
                    delta[e] += c.contrib[e];
                    blocked[e] |= c.blocked[e];
                }
            }
            // Recompute with the same normalization (over all design pairs).
            let total: f64 = p
                .pairs
                .iter()
                .zip(&design)
                .filter(|x| *x.1)
                .map(|x| x.0.value)
                .sum();
            let detour = |sk: &Skeleton| {
                let r = route(&p, sk, &kept);
                let mut sum = 0.0;
                for ((q, path), w) in p.pairs.iter().zip(&r.paths).zip(&kept) {
                    if *w {
                        sum += q.value / total
                            * path
                                .as_ref()
                                .map_or(f64::INFINITY, |x| crate::route::path_length(&p, x));
                    }
                }
                sum
            };
            let base = detour(&s);
            for e in 0..s.edges.len() {
                let mut minus = s.clone();
                minus.edges.remove(e);
                let want = detour(&minus) - base;
                if want.is_finite() {
                    assert!(!blocked[e]);
                    let dj = -g.len[e] + mu * delta[e];
                    let dj_want = -g.len[e] + mu * want;
                    assert!(
                        (dj - dj_want).abs() <= 1e-9 * (1.0 + base * mu),
                        "{dj} vs {dj_want}"
                    );
                } else {
                    assert!(blocked[e]);
                }
            }
        }
    }

    /// The optimum of `J` over all subsets of the start's edges, with the
    /// same feasibility rules as the heuristic (start feasible).
    fn optimum(
        p: &Problem,
        design: &[bool],
        s: &Skeleton,
        mu: f64,
        max_stretch: Option<f64>,
    ) -> f64 {
        let m = s.edges.len();
        let mut best = f64::INFINITY;
        for mask in 0u32..(1 << m) {
            let edges: Vec<(u32, u32)> = (0..m)
                .filter(|&k| (mask >> k) & 1 == 1)
                .map(|k| s.edges[k])
                .collect();
            let sub = Skeleton { edges };
            if let Some(t) = max_stretch {
                let r = route(p, &sub, design);
                let ok = p
                    .pairs
                    .iter()
                    .zip(&r.paths)
                    .zip(design)
                    .all(|((q, path), w)| {
                        !*w || path.as_ref().is_some_and(|x| {
                            crate::route::path_length(p, x) <= t * p.dist(q.o, q.d)
                        })
                    });
                if !ok {
                    continue;
                }
            }
            let j = objective(p, design, &sub, mu);
            if j < best {
                best = j;
            }
        }
        best
    }

    #[test]
    fn greedy_against_enumeration_on_tiny_instances() {
        let mut rng = Rng(2026);
        let mut gaps = Vec::new();
        let mut gaps_stretch = Vec::new();
        for k in 0..300 {
            let n = 3 + (k % 4);
            let p = random_problem(&mut rng, n, 20, 0.6);
            if p.pairs.is_empty() {
                continue;
            }
            let s = delaunay(&p);
            let design: Vec<bool> = p.pairs.iter().map(|_| rng.below(4) != 0).collect();
            let mu = [0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 64.0][rng.below(7) as usize];
            for max_stretch in [None, Some(1.3)] {
                if let Some(t) = max_stretch {
                    // Only when the start itself is feasible.
                    let r = route(&p, &s, &design);
                    let ok = p
                        .pairs
                        .iter()
                        .zip(&r.paths)
                        .zip(&design)
                        .all(|((q, path), w)| {
                            !*w || crate::route::path_length(&p, path.as_ref().unwrap())
                                <= t * p.dist(q.o, q.d)
                        });
                    if !ok {
                        continue;
                    }
                }
                let h = prune(
                    &p,
                    &design,
                    &s,
                    &PruneOptions {
                        mu,
                        max_stretch,
                        keep_connected: false,
                    },
                );
                let (j0, jh) = (
                    objective(&p, &design, &s, mu),
                    objective(&p, &design, &h, mu),
                );
                let jo = optimum(&p, &design, &s, mu, max_stretch);
                assert!(jh <= j0 * (1.0 + 1e-12), "greedy worsened J: {j0} → {jh}");
                assert!(jh >= jo * (1.0 - 1e-12), "below the optimum: {jh} < {jo}");
                // J = 0 only without design pairs and edges: nothing to compare.
                let gap = if jo > 0.0 { (jh - jo) / jo } else { jh };
                if max_stretch.is_some() {
                    gaps_stretch.push(gap)
                } else {
                    gaps.push(gap)
                }
            }
        }
        for (name, mut g) in [("no stretch cap", gaps), ("max_stretch 1.3", gaps_stretch)] {
            g.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let zero = g.iter().filter(|&&x| x <= 1e-12).count();
            let q = |f: f64| g[((g.len() - 1) as f64 * f) as usize];
            let mean = g.iter().sum::<f64>() / g.len() as f64;
            eprintln!(
                "gap ({name}): {} instances, {} optimal ({:.1}%), mean {:.4}%, median {:.4}%, p90 {:.4}%, \
                 p99 {:.4}%, max {:.4}%",
                g.len(),
                zero,
                100.0 * zero as f64 / g.len() as f64,
                100.0 * mean,
                100.0 * q(0.5),
                100.0 * q(0.9),
                100.0 * q(0.99),
                100.0 * q(1.0)
            );
        }
    }

    /// Timing on a realistic size; run with
    /// `cargo test --release -p milkflow -- --ignored --nocapture timing`.
    #[test]
    #[ignore]
    fn timing() {
        use std::time::Instant;
        let mut rng = Rng(150);
        let n = 150;
        let mut xy: Vec<(f64, f64)> = Vec::new();
        while xy.len() < n {
            let q = (rng.below(10_000) as f64, rng.below(10_000) as f64);
            if !xy.contains(&q) {
                xy.push(q);
            }
        }
        let w: Vec<f64> = (0..n).map(|_| 1.0 + rng.below(1000) as f64).collect();
        let mut pairs = Vec::new();
        for o in 0..n {
            for d in 0..n {
                if o != d && rng.unit() < 0.9 {
                    let (dx, dy) = (xy[o].0 - xy[d].0, xy[o].1 - xy[d].1);
                    pairs.push((
                        o as u32,
                        d as u32,
                        w[o] * w[d] / (1.0 + (dx * dx + dy * dy) / 1e6),
                    ));
                }
            }
        }
        let p = problem(&xy, &pairs);
        let t = Instant::now();
        let s = delaunay(&p);
        eprintln!(
            "delaunay: {} places, {} edges, {:?}",
            n,
            s.edges.len(),
            t.elapsed()
        );
        let design = vec![true; p.pairs.len()];
        for (mu, max_stretch) in [
            (10.0, None),
            (50.0, None),
            (200.0, None),
            (1000.0, None),
            (50.0, Some(1.5)),
        ] {
            let t = Instant::now();
            let r = prune(
                &p,
                &design,
                &s,
                &PruneOptions {
                    mu,
                    max_stretch,
                    keep_connected: false,
                },
            );
            let dt = t.elapsed();
            eprintln!(
                "prune: {} design pairs, mu {mu}, max_stretch {max_stretch:?}: {} → {} edges, J {:.0} → {:.0}, {:?}",
                p.pairs.len(),
                s.edges.len(),
                r.edges.len(),
                objective(&p, &design, &s, mu),
                objective(&p, &design, &r, mu),
                dt
            );
            let t = Instant::now();
            let slow = prune_with(
                &p,
                &design,
                &s,
                &PruneOptions {
                    mu,
                    max_stretch,
                    keep_connected: false,
                },
                false,
            );
            eprintln!("  without the P5 cache: {:?}", t.elapsed());
            assert_eq!(slow, r);
            let t = Instant::now();
            let routed = route(&p, &r, &design);
            eprintln!("  route: {} pairs, {:?}", routed.paths.len(), t.elapsed());
        }
    }
}
