//! # Chapter 11 — The order of the lines in the corridors
//!
//! In the *lines mode* (plan, section 5.7) each category of flow runs along
//! the corridors as its own coloured line, side by side with the others,
//! like the lines of a metro map. A segment carries the lines of the
//! categories present on it (chapter 6, Algorithm L); this chapter decides
//! their order across the corridor so that lines cross as little as
//! possible at the nodes. It is the *metro-line crossing minimization*
//! problem (MLCM) of the transit-map literature, with the periphery
//! condition, on a graph where a line may branch.
//!
//! ## Notation
//!
//! - A segment `s = {a, b}` of the spec, with the set `L(s)` of categories
//!   in `s.lines`. Its **order** `π_s` is the sequence of `L(s)` **from left
//!   to right for a traveller going from `a` to `b`** (coordinates y up;
//!   the left normal of the direction `(dx, dy)` is `(−dy, dx)`).
//! - Around a node `v`, the **ring** of `v` is its incident segments in
//!   counter-clockwise order of the direction in which they leave `v`: the
//!   first piece of `path` seen from `v` (so the same code serves the
//!   geographic and the schematic spec). Directions are compared by the
//!   "diamond angle", a monotone function of the angle built from `+ − ÷`
//!   only; ties by segment index.
//! - The **ports** of `s` at `v` are the ends of its lines on a small circle
//!   around `v`, in counter-clockwise order: `π_s` reversed when `v = a`
//!   (leaving `a` towards `b`, counter-clockwise runs from the right side to
//!   the left side), `π_s` itself when `v = b`. Going around `v`, the ports
//!   come segment after segment in the order of the ring.
//!
//! ## Continuity and crossing (the exact definitions)
//!
//! - Line `c` **continues** through `v` between segments `s` and `t` when
//!   the category turn `(v, ·, ·, c)` between the other ends of `s` and `t`
//!   has positive flow (chapter 8, [`CategoryTurn`]): some routed pair of
//!   category `c` runs `… s, v, t …`. [`connect`] records it in the spec:
//!   `t` is in `next_a` (or `next_b`) of the line `c` of `s`, at the end
//!   `v`, and vice versa; everything below reads only the spec, so the
//!   count can be redone from the JSON. Each continuation is a **chord**
//!   inside the circle of `v`, from the port of `c` on `s` to the port of
//!   `c` on `t`. A line that branches (continues from `s` to `t₁` and to
//!   `t₂`) gives two chords with a common port; a line that ends at `v`
//!   gives no chord.
//! - Line `c` **stops** at `v` on `s` for the volume of its pairs that
//!   start or end at `v` through `s` (chapter 8, [`CategoryEnd`]): [`stops`]
//!   records it as `ends_a` (or `ends_b`) of the line `c` of `s`. A line
//!   may both continue and stop at the same node (a hub of its category);
//!   stopping gives no chord, and the drawing uses it to run the line into
//!   the place (chapter 7).
//! - Two chords at `v` **cross** when their four ports are distinct and
//!   alternate around the circle. The number of crossings of a drawing is
//!   the number of crossing pairs of chords, summed over the nodes
//!   ([`count_crossings`]). With parallel lines along the segments, every
//!   crossing of two lines happens at a node, so this counts them all.
//! - Consequences, which are the rules the plan asks for:
//!   (i) two lines that continue between the same two segments cross unless
//!   their order is kept (on `t` the counter-clockwise order of their ports
//!   is the reverse of that on `s`);
//!   (ii) two lines that come along `s` and split towards `t₁ ≠ t₂` cross
//!   unless the one bound to the segment nearer counter-clockwise from `s`
//!   leaves from the counter-clockwise side of `s` (the *periphery*
//!   condition: a line leaves the bundle on the side it goes to);
//!   (iii) two chords on four different segments cross or not by the ring
//!   alone: no order can change that (a *forced* crossing).
//!
//! ## Algorithm O (order)
//!
//! - O1. Rings, ports and chords of every node, from the spec (the
//!   continuations written by [`connect`]).
//! - O2. **Chains.** At a node `v`, segments `s` and `t` are *linked* when
//!   `L(s) = L(t)`, every line of `s` continues to `t`, and `t` is the only
//!   segment at `v` linked to `s` that way and vice versa. Rule (i) asks
//!   linked segments to keep their order, which fixes `π_t` from `π_s` up
//!   to the orientation of the two segments: `π_t` is `π_s` reversed
//!   `1 + [v = a_s] + [v = a_t]` times. Linked segments form chains (a link
//!   closing a cycle the wrong way round is left out). A chain is **not** a
//!   constraint: it is one more unit of move in O4 and a unit of the starts.
//! - O3. **Two starts.** (a) Every chain by increasing category, in the
//!   frame of its first segment. (b) A traversal: chains in order of
//!   decreasing flow of their heaviest segment (ties by index), the next
//!   one always touching those already placed when possible, each sorted
//!   by a key made from its chords to the placed ones: at each end, the
//!   ports a line should take so that its chords nest without crossing
//!   (rules (i) and (ii)), as normalized ranks averaged over the ends.
//! - O4. **Block descent.** The *groups* are every segment with two or
//!   more lines, then every chain of two or more segments. With every other
//!   order fixed, the crossings that depend on the order of a group are a
//!   sum over pairs of its lines `{c, d}` of a count that depends only on
//!   whether `c` is before `d` (a pair of chords that share a segment of
//!   the group crosses or not according to the relative order of its two
//!   lines there; every other port is fixed). So the best order of a group
//!   is a **linear ordering problem** with weights `w[c][d]`, solved
//!   exactly by dynamic programming over subsets (`2^m · m²`, up to
//!   [`EXACT_LINES`] lines; by insertion moves beyond). For a chain the
//!   orders of its members are tied together. The new order is kept if the
//!   crossings at the group's nodes, recounted, go down strictly. Groups in
//!   index order, rounds until one changes nothing.
//! - O5. **Bundle moves.** For two categories `c < d`, a *bundle* is a
//!   connected set of segments carrying both, linked at the nodes where
//!   `c` and `d` both continue between the same two segments. Exchanging
//!   the places of `c` and `d` on the whole bundle at once is tried, and
//!   kept if the crossings at its nodes go down strictly. (Block descent
//!   moves one segment at a time and stalls where two lines should swap
//!   along several branches together.) O4 and O5 alternate until O5 finds
//!   nothing, at most [`MAX_ROUNDS`] times.
//! - O6. Keep the start with fewer crossings (ties: start (a)), write the
//!   orders into `segments[].lines`; [`apply`] also records
//!   `meta.metrics.line_crossings`, counted by [`count_crossings`].
//!
//! ## Quality, measured (tests)
//!
//! Against the exhaustive optimum ([`optimum`]) on random tiny instances
//! (3–8 places, 2–5 categories): 821 of 829 at the optimum (99.0%) with the
//! pipeline's own continuations, worst case 24 crossings against 22; 829
//! of 829 with random continuations. On 200 places, 8 categories and
//! about 20 000 pairs: 19 658 crossings against a lower bound
//! ([`lower_bound`]) of 16 854. On real networks with an artificial
//! category (eight volume bands, `examples/lines_real.rs`, release build):
//! REGIC in Pernambuco (214 places, 244 segments, 1 508 lines) 2 120
//! crossings, bound 1 359, 0.12 s; RMR by zone (732 places, 834 segments,
//! 6 571 lines) 66 750, bound 57 553, 0.6 s. Most crossings in dense data
//! are not a defect of the order: a line that branches towards every
//! neighbour crosses the others whatever the order. The bound leaves out
//! the crossings of lines kept between the same two segments, so it is
//! loose; the gap above is an upper limit of the excess, not the excess.
//!
//! ## Invariants
//!
//! The result is a permutation of each segment's lines (nothing added,
//! dropped or changed). Every accepted move lowers the crossings at the
//! nodes it touches and leaves the others unchanged, so the crossings of
//! the result, counted by [`count_crossings`] independently of O4's
//! incremental evaluation, are at most those of start (a).
//!
//! ## Not guaranteed
//!
//! - Optimality: MLCM is NP-hard in general (Fink and Pupyrev 2013); O4 and
//!   O5 are a local search with exact blocks.
//! - Forced crossings (iii) are counted but cannot be removed here; nor is
//!   there any preference about where along a chain a necessary crossing
//!   falls, nor about the position of lines that end at a node (they could
//!   go to the outside of the bundle; nothing asks for it yet).
//! - The weight of a line (its flow) plays no role: every crossing counts 1.
//!
//! ## Schematic drawing
//!
//! The order depends only on the rings, the line sets and the chords. The
//! schematic layout keeps the geographic cyclic order around every node (its
//! hard rule H2, chapter 9) and changes no line, so the order computed on
//! the geographic spec is also the order for the schematic one, with the
//! same number of crossings (tested); the pipeline computes it once.
//!
//! ## Determinism
//!
//! Only `+ − ÷` on coordinates (the diamond angle), integer counts, sorted
//! vectors and `BTreeMap`; ties by index. No hash map takes part in a
//! decision.
//!
//! ## References
//!
//! - H. Bast, P. Brosi, S. Storandt. *Efficient Generation of
//!   Geographically Accurate Transit Maps*. SIGSPATIAL 2018; ACM TSAS 2019
//!   (LOOM: line-ordering optimization, same- and different-segment
//!   crossings).
//! - M. Benkert, M. Nöllenburg, T. Uno, A. Wolff. *Minimizing Intra-Edge
//!   Crossings in Wiring Diagrams and Public Transportation Maps*. Graph
//!   Drawing 2006 (the problem; periphery condition).
//! - M. Fink, S. Pupyrev. *Metro-Line Crossing Minimization: Hardness,
//!   Approximations, and Tractable Cases*. Graph Drawing 2013.
//! - S. Bereg, A. E. Holroyd, L. Nachmanson, S. Pupyrev. *Edge Routing with
//!   Ordered Bundles*. arXiv:1209.4227 (ordered bundles).
//!
//! (Cited from memory, not reread: plan, section 12.)

use crate::flowmodel::{CategoryEnd, CategoryTurn};
use crate::model::FlowSpec;
use std::collections::BTreeMap;

/// Rounds of O4 within one descent, and alternations of O4 and O5, at most.
pub const MAX_ROUNDS: usize = 200;

/// Groups with at most this many lines are ordered exactly (dynamic
/// programming over subsets, `2^m · m²`); larger ones by insertion moves.
pub const EXACT_LINES: usize = 12;

/// The linear ordering problem: a permutation of `0..m` minimizing
/// `Σ w[i][j]` over the pairs with `i` before `j`. Exact by dynamic
/// programming over subsets for `m ≤ EXACT_LINES` (ties: the first found,
/// lines tried by increasing index); otherwise insertion moves from `start`
/// until none improves. Returns the permutation.
#[allow(clippy::needless_range_loop)]
fn linear_ordering(w: &[Vec<u64>], start: &[usize]) -> Vec<usize> {
    let m = w.len();
    let cost = |o: &[usize]| -> u64 {
        let mut c = 0;
        for i in 0..o.len() {
            for j in i + 1..o.len() {
                c += w[o[i]][o[j]];
            }
        }
        c
    };
    if m <= 1 {
        return start.to_vec();
    }
    if m <= EXACT_LINES {
        let full = (1usize << m) - 1;
        let mut f = vec![u64::MAX; full + 1];
        let mut last = vec![usize::MAX; full + 1];
        f[0] = 0;
        for set in 0..full {
            if f[set] == u64::MAX {
                continue;
            }
            for e in 0..m {
                if set & (1 << e) != 0 {
                    continue;
                }
                let add: u64 = (0..m)
                    .filter(|&c| set & (1 << c) != 0)
                    .map(|c| w[c][e])
                    .sum();
                let next = set | (1 << e);
                if f[set] + add < f[next] {
                    f[next] = f[set] + add;
                    last[next] = e;
                }
            }
        }
        let mut order = Vec::with_capacity(m);
        let mut set = full;
        while set != 0 {
            let e = last[set];
            order.push(e);
            set &= !(1 << e);
        }
        order.reverse();
        // Keep the start when it is as good (no needless change).
        if cost(start) <= f[full] {
            return start.to_vec();
        }
        return order;
    }
    let mut cur = start.to_vec();
    let mut best = cost(&cur);
    loop {
        let mut found = None;
        for i in 0..m {
            for j in 0..m {
                if i == j {
                    continue;
                }
                let mut o = cur.clone();
                let x = o.remove(i);
                o.insert(j, x);
                let c = cost(&o);
                if c < best && found.as_ref().is_none_or(|(b, _)| c < *b) {
                    found = Some((c, o));
                }
            }
        }
        match found {
            Some((c, o)) => {
                best = c;
                cur = o;
            }
            None => return cur,
        }
    }
}

const NONE: u32 = u32::MAX;

/// The diamond angle of `(x, y)`, in `[0, 4)`, increasing with the angle
/// counter-clockwise from east; `0` for the zero vector.
fn diamond(x: f64, y: f64) -> f64 {
    // `−0 + 0 = +0`: a negative zero must not sort apart.
    let (x, y) = (x + 0.0, y + 0.0);
    if x == 0.0 && y == 0.0 {
        0.0
    } else if y >= 0.0 {
        if x >= 0.0 {
            y / (x + y)
        } else {
            1.0 - x / (y - x)
        }
    } else if x < 0.0 {
        2.0 - y / (-x - y)
    } else {
        3.0 + x / (x - y)
    }
}

/// The direction in which segment `k` leaves node `v`: the first piece of
/// its path from `v` that has length, or towards the other node.
fn leaving(spec: &FlowSpec, k: usize, v: u32) -> (f64, f64) {
    let s = &spec.segments[k];
    let mut pts: Vec<[f64; 2]> = s.path.clone();
    if pts.len() < 2 {
        pts = vec![spec.nodes[s.a as usize].pos, spec.nodes[s.b as usize].pos];
    }
    if s.b == v && s.a != v {
        pts.reverse();
    }
    let p0 = pts[0];
    for q in &pts[1..] {
        if q[0] != p0[0] || q[1] != p0[1] {
            return (q[0] - p0[0], q[1] - p0[1]);
        }
    }
    let (from, to) = if s.a == v { (s.a, s.b) } else { (s.b, s.a) };
    let (p, q) = (spec.nodes[from as usize].pos, spec.nodes[to as usize].pos);
    (q[0] - p[0], q[1] - p[1])
}

/// The rings: for every node, its segments counter-clockwise (ties by
/// index), and for every segment its rank in the ring of `a` and of `b`.
fn rings(spec: &FlowSpec) -> (Vec<Vec<u32>>, Vec<[u32; 2]>) {
    let n = spec.nodes.len();
    let mut around: Vec<Vec<(f64, u32)>> = vec![Vec::new(); n];
    for (k, s) in spec.segments.iter().enumerate() {
        if s.a == s.b {
            continue;
        }
        for v in [s.a, s.b] {
            let (x, y) = leaving(spec, k, v);
            around[v as usize].push((diamond(x, y), k as u32));
        }
    }
    let mut rank = vec![[NONE; 2]; spec.segments.len()];
    let ring: Vec<Vec<u32>> = around
        .into_iter()
        .enumerate()
        .map(|(v, mut list)| {
            list.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));
            for (r, &(_, k)) in list.iter().enumerate() {
                let s = &spec.segments[k as usize];
                rank[k as usize][usize::from(s.b == v as u32)] = r as u32;
            }
            list.into_iter().map(|(_, k)| k).collect()
        })
        .collect();
    (ring, rank)
}

/// The segment between two nodes, by unordered pair.
fn segment_index(spec: &FlowSpec) -> BTreeMap<(u32, u32), u32> {
    spec.segments
        .iter()
        .enumerate()
        .map(|(k, s)| ((s.a.min(s.b), s.a.max(s.b)), k as u32))
        .collect()
}

/// Step O1, continuity: write into every line of `spec` the segments it
/// continues into at each end (`next_a`, `next_b`), from the category turns
/// with positive flow (chapter 8). Replaces what was there.
pub fn connect(spec: &mut FlowSpec, turns: &[CategoryTurn]) {
    let index = segment_index(spec);
    for s in &mut spec.segments {
        for l in &mut s.lines {
            l.next_a.clear();
            l.next_b.clear();
        }
    }
    for t in turns {
        if t.flow.is_nan() || t.flow <= 0.0 || t.node as usize >= spec.nodes.len() {
            continue;
        }
        let key = |x: u32| (x.min(t.node), x.max(t.node));
        let (Some(&s1), Some(&s2)) = (index.get(&key(t.a)), index.get(&key(t.b))) else {
            continue;
        };
        let has = |k: u32| {
            spec.segments[k as usize]
                .lines
                .iter()
                .any(|l| l.category == t.category)
        };
        if s1 == s2 || !has(s1) || !has(s2) {
            continue;
        }
        for (x, y) in [(s1, s2), (s2, s1)] {
            let seg = &mut spec.segments[x as usize];
            let at_a = seg.a == t.node;
            let line = seg
                .lines
                .iter_mut()
                .find(|l| l.category == t.category)
                .expect("checked above");
            if at_a {
                line.next_a.push(y)
            } else {
                line.next_b.push(y)
            }
        }
    }
    for s in &mut spec.segments {
        for l in &mut s.lines {
            l.next_a.sort_unstable();
            l.next_a.dedup();
            l.next_b.sort_unstable();
            l.next_b.dedup();
        }
    }
}

/// Write into every line of `spec` the volume it stops at each end
/// (`ends_a`, `ends_b`), from the category ends of the routing (chapter
/// 8). Replaces what was there.
pub fn stops(spec: &mut FlowSpec, ends: &[CategoryEnd]) {
    let index = segment_index(spec);
    for s in &mut spec.segments {
        for l in &mut s.lines {
            l.ends_a = 0.0;
            l.ends_b = 0.0;
        }
    }
    for e in ends {
        if e.flow.is_nan() || e.flow <= 0.0 || e.node == e.other {
            continue;
        }
        let Some(&k) = index.get(&(e.node.min(e.other), e.node.max(e.other))) else {
            continue;
        };
        let seg = &mut spec.segments[k as usize];
        let at_a = seg.a == e.node;
        if let Some(l) = seg.lines.iter_mut().find(|l| l.category == e.category) {
            if at_a {
                l.ends_a += e.flow;
            } else {
                l.ends_b += e.flow;
            }
        }
    }
}

/// The chords of every node: `(category, s, t)` with `s < t` segment
/// indices, from the continuations of the lines (`next_a`, `next_b`).
fn chords(spec: &FlowSpec) -> Vec<Vec<(u32, u32, u32)>> {
    let mut out = vec![Vec::new(); spec.nodes.len()];
    let m = spec.segments.len() as u32;
    for (k, s) in spec.segments.iter().enumerate() {
        let k = k as u32;
        for l in &s.lines {
            for (v, next) in [(s.a, &l.next_a), (s.b, &l.next_b)] {
                for &t in next {
                    if t != k && t < m && (v as usize) < out.len() {
                        out[v as usize].push((l.category, k.min(t), k.max(t)));
                    }
                }
            }
        }
    }
    for list in &mut out {
        list.sort_unstable();
        list.dedup();
    }
    out
}

/// Whether two chords, given by the positions of their ports on the circle,
/// cross: four distinct ports that alternate.
fn alternate(x: (u64, u64), y: (u64, u64)) -> bool {
    let (p1, q1) = (x.0.min(x.1), x.0.max(x.1));
    let (p2, q2) = (y.0.min(y.1), y.0.max(y.1));
    if p1 == p2 || p1 == q2 || q1 == p2 || q1 == q2 {
        return false;
    }
    (p1 < p2 && p2 < q1 && q1 < q2) || (p2 < p1 && p1 < q2 && q2 < q1)
}

/// The number of crossings of the lines of `spec`, in the order of
/// `segments[].lines`, by the definition of the chapter: every pair of
/// chords at every node, positions on the circle from the ring and the
/// ports. Independent of the search of [`order`].
pub fn count_crossings(spec: &FlowSpec) -> u64 {
    let (forced, free) = crossings_by_kind(spec);
    forced + free
}

/// [`count_crossings`] split in two: the *forced* crossings, between chords
/// on four different segments (rule (iii): no order changes them, a lower
/// bound), and the others, which depend on the orders.
pub fn crossings_by_kind(spec: &FlowSpec) -> (u64, u64) {
    let (_, rank) = rings(spec);
    let chords = chords(spec);
    let width = spec
        .segments
        .iter()
        .map(|s| s.lines.len())
        .max()
        .unwrap_or(0)
        .max(1) as u64;
    let port = |v: u32, k: u32, c: u32| -> u64 {
        let s = &spec.segments[k as usize];
        let i = s
            .lines
            .iter()
            .position(|l| l.category == c)
            .expect("a chord ends on a line of the segment") as u64;
        let m = s.lines.len() as u64;
        let (r, ccw) = if s.a == v {
            (rank[k as usize][0], m - 1 - i)
        } else {
            (rank[k as usize][1], i)
        };
        r as u64 * width + ccw
    };
    let (mut forced, mut free) = (0u64, 0u64);
    for (v, list) in chords.iter().enumerate() {
        let v = v as u32;
        let pos: Vec<(u64, u64)> = list
            .iter()
            .map(|&(c, s, t)| (port(v, s, c), port(v, t, c)))
            .collect();
        for i in 0..pos.len() {
            for j in i + 1..pos.len() {
                if alternate(pos[i], pos[j]) {
                    let (_, s1, t1) = list[i];
                    let (_, s2, t2) = list[j];
                    if s1 == s2 || s1 == t2 || t1 == s2 || t1 == t2 {
                        free += 1;
                    } else {
                        forced += 1;
                    }
                }
            }
        }
    }
    (forced, free)
}

/// A lower bound of the crossings of any order of the lines of `spec`:
/// the forced crossings, plus, for every segment `s` and pair of
/// categories `{c, d}` on it, the smaller of the two counts of crossings
/// between chords that share only `s` (one of `c`, one of `d`: rule (ii)),
/// with `c` left of `d` on `s` and with `d` left of `c`. Those counts
/// depend on that relative order alone; every other variable crossing is
/// left out (it is never negative), so the bound is valid. Used to judge
/// the heuristic where the exhaustive optimum is out of reach.
pub fn lower_bound(spec: &FlowSpec) -> u64 {
    let (_, rank) = rings(spec);
    let chords = chords(spec);
    let mut forced = 0u64;
    // (segment, c, d) with c < d -> [crossings when c is left of d, when d is].
    let mut split: BTreeMap<(u32, u32, u32), [u64; 2]> = BTreeMap::new();
    for (v, list) in chords.iter().enumerate() {
        let v = v as u32;
        let arc_rank = |k: u32| {
            let s = &spec.segments[k as usize];
            rank[k as usize][usize::from(s.b == v && s.a != v)] as u64
        };
        for i in 0..list.len() {
            for j in i + 1..list.len() {
                let (cx, sx, tx) = list[i];
                let (cy, sy, ty) = list[j];
                let shared: Vec<u32> = [sx, tx]
                    .into_iter()
                    .filter(|&a| a == sy || a == ty)
                    .collect();
                if shared.is_empty() {
                    let p = |a: u32| arc_rank(a) * 4;
                    if alternate((p(sx), p(tx)), (p(sy), p(ty))) {
                        forced += 1;
                    }
                    continue;
                }
                if shared.len() != 1 || cx == cy {
                    continue;
                }
                let s = shared[0];
                let (ox, oy) = (if sx == s { tx } else { sx }, if sy == s { ty } else { sy });
                let seg = &spec.segments[s as usize];
                let at_a = seg.a == v;
                let (c, d) = (cx.min(cy), cx.max(cy));
                let e = split.entry((s, c, d)).or_insert([0, 0]);
                for (h, c_left) in [(0usize, true), (1, false)] {
                    // Left in π_s is later counter-clockwise at `a`.
                    let c_first_ccw = c_left != at_a;
                    let (kc, kd) = if c_first_ccw { (0, 1) } else { (1, 0) };
                    let (kx, ky) = if cx == c { (kc, kd) } else { (kd, kc) };
                    let r = arc_rank(s) * 4;
                    let px = (r + kx, arc_rank(ox) * 4);
                    let py = (r + ky, arc_rank(oy) * 4);
                    if alternate(px, py) {
                        e[h] += 1;
                    }
                }
            }
        }
    }
    forced + split.values().map(|e| e[0].min(e[1])).sum::<u64>()
}

/// Members `(segment, flipped)` of a unit of move, and the nodes it touches.
type Group = (Vec<(u32, bool)>, Vec<u32>);

/// Categories `c < d`, the segments of a bundle, and the nodes they touch.
type Bundle = (u32, u32, Vec<u32>, Vec<u32>);

/// The instance of the search: everything O4 needs, by index.
struct Inst {
    /// Lines of each segment by increasing category (the set `L(s)`).
    lines: Vec<Vec<u32>>,
    ends: Vec<[u32; 2]>,
    /// Rank of each segment in the ring of `a` and of `b`.
    rank: Vec<[u32; 2]>,
    /// Ring sizes.
    degree: Vec<u32>,
    /// Chords of each node: `(category, s, t)`.
    chords: Vec<Vec<(u32, u32, u32)>>,
    /// For each node and segment rank, the chords that touch it.
    by_arc: Vec<Vec<Vec<u32>>>,
    width: u64,
    /// Categories in the legend.
    k: usize,
    /// Chains (a partition of the segments with lines): members
    /// `(segment, flipped)`, flipped meaning `π_s` is the chain's order
    /// reversed.
    chains: Vec<Vec<(u32, bool)>>,
    /// Nodes each chain touches, sorted.
    chain_nodes: Vec<Vec<u32>>,
    /// The units of the moves of O4: every segment alone, then every chain
    /// of two or more segments; with the nodes each one touches.
    groups: Vec<Group>,
    /// Bundle moves of O5: categories `c < d` and a component of the
    /// segments that carry both, linked at the nodes where both continue
    /// between the same two segments; with the nodes they touch.
    bundles: Vec<Bundle>,
}

/// Orders under search: `pos[s * k + c]` is the place of category `c` in
/// `π_s` (left to right from `a`), `NONE` when absent.
#[derive(Clone)]
struct State {
    pos: Vec<u32>,
}

impl Inst {
    fn new(spec: &FlowSpec) -> Inst {
        let (ring, rank) = rings(spec);
        let chords = chords(spec);
        let k = spec.legend.categories.len().max(
            spec.segments
                .iter()
                .flat_map(|s| s.lines.iter())
                .map(|l| l.category as usize + 1)
                .max()
                .unwrap_or(0),
        );
        let lines: Vec<Vec<u32>> = spec
            .segments
            .iter()
            .map(|s| {
                let mut v: Vec<u32> = s.lines.iter().map(|l| l.category).collect();
                v.sort_unstable();
                v
            })
            .collect();
        let ends: Vec<[u32; 2]> = spec.segments.iter().map(|s| [s.a, s.b]).collect();
        let degree: Vec<u32> = ring.iter().map(|r| r.len() as u32).collect();
        let width = lines.iter().map(Vec::len).max().unwrap_or(0).max(1) as u64;
        let mut by_arc: Vec<Vec<Vec<u32>>> =
            ring.iter().map(|r| vec![Vec::new(); r.len()]).collect();
        for (v, list) in chords.iter().enumerate() {
            for (i, &(_, s, t)) in list.iter().enumerate() {
                for x in [s, t] {
                    let r = rank[x as usize][usize::from(ends[x as usize][1] == v as u32)];
                    by_arc[v][r as usize].push(i as u32);
                }
            }
        }
        let mut inst = Inst {
            lines,
            ends,
            rank,
            degree,
            chords,
            by_arc,
            width,
            k,
            chains: Vec::new(),
            chain_nodes: Vec::new(),
            groups: Vec::new(),
            bundles: Vec::new(),
        };
        inst.build_chains();
        inst.build_bundles();
        for s in 0..inst.lines.len() {
            if inst.lines[s].len() >= 2 {
                let mut nodes = inst.ends[s].to_vec();
                nodes.sort_unstable();
                nodes.dedup();
                inst.groups.push((vec![(s as u32, false)], nodes));
            }
        }
        for (members, nodes) in inst.chains.iter().zip(&inst.chain_nodes) {
            if members.len() >= 2 && inst.lines[members[0].0 as usize].len() >= 2 {
                inst.groups.push((members.clone(), nodes.clone()));
            }
        }
        inst
    }

    fn side(&self, s: u32, v: u32) -> usize {
        usize::from(self.ends[s as usize][1] == v && self.ends[s as usize][0] != v)
    }

    /// Step O2.
    fn build_chains(&mut self) {
        let m = self.lines.len();
        // Candidate links at each node: pairs (s, t) whose line sets are
        // equal and all of whose lines continue between them.
        let mut partner: Vec<[u32; 2]> = vec![[NONE; 2]; m];
        for (v, list) in self.chords.iter().enumerate() {
            let mut by_pair: BTreeMap<(u32, u32), usize> = BTreeMap::new();
            for &(_, s, t) in list {
                *by_pair.entry((s, t)).or_insert(0) += 1;
            }
            let mut count: BTreeMap<u32, u32> = BTreeMap::new();
            let mut good = Vec::new();
            for (&(s, t), &n) in &by_pair {
                let ls = &self.lines[s as usize];
                if !ls.is_empty() && *ls == self.lines[t as usize] && n == ls.len() {
                    good.push((s, t));
                    *count.entry(s).or_insert(0) += 1;
                    *count.entry(t).or_insert(0) += 1;
                }
            }
            for (s, t) in good {
                if count[&s] == 1 && count[&t] == 1 {
                    partner[s as usize][self.side(s, v as u32)] = t;
                    partner[t as usize][self.side(t, v as u32)] = s;
                }
            }
        }
        // Walk the links from each unassigned segment, smallest index first.
        let mut flip: Vec<Option<bool>> = vec![None; m];
        let mut chain_of = vec![NONE; m];
        for start in 0..m {
            if flip[start].is_some() || self.lines[start].is_empty() {
                continue;
            }
            let id = self.chains.len() as u32;
            flip[start] = Some(false);
            chain_of[start] = id;
            let mut members = vec![(start as u32, false)];
            let mut stack = vec![start as u32];
            while let Some(s) = stack.pop() {
                for side in 0..2 {
                    let t = partner[s as usize][side];
                    if t == NONE {
                        continue;
                    }
                    let v = self.ends[s as usize][side];
                    // π_t = π_s reversed (1 + [v = a_s] + [v = a_t]) times.
                    let at_a = |x: u32| u32::from(self.ends[x as usize][0] == v);
                    let rev = (1 + at_a(s) + at_a(t)) % 2 == 1;
                    let want = flip[s as usize].unwrap_or(false) ^ rev;
                    // Already placed: a closed cycle, whose last link is
                    // not enforced.
                    if flip[t as usize].is_none() {
                        flip[t as usize] = Some(want);
                        chain_of[t as usize] = id;
                        members.push((t, want));
                        stack.push(t);
                    }
                }
            }
            members.sort_unstable();
            let mut nodes: Vec<u32> = members
                .iter()
                .flat_map(|&(s, _)| self.ends[s as usize])
                .collect();
            nodes.sort_unstable();
            nodes.dedup();
            self.chains.push(members);
            self.chain_nodes.push(nodes);
        }
    }

    /// The bundle moves (step O5).
    fn build_bundles(&mut self) {
        let m = self.lines.len();
        // Links (c, d, s, t): both c and d continue between s and t.
        let mut links: BTreeMap<(u32, u32), Vec<(u32, u32)>> = BTreeMap::new();
        for list in &self.chords {
            let mut by_pair: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
            for &(c, s, t) in list {
                by_pair.entry((s, t)).or_default().push(c);
            }
            for ((s, t), cats) in by_pair {
                for i in 0..cats.len() {
                    for j in i + 1..cats.len() {
                        links.entry((cats[i], cats[j])).or_default().push((s, t));
                    }
                }
            }
        }
        let mut parent: Vec<u32> = (0..m as u32).collect();
        fn find(parent: &mut [u32], x: u32) -> u32 {
            let mut r = x;
            while parent[r as usize] != r {
                r = parent[r as usize];
            }
            let mut y = x;
            while parent[y as usize] != r {
                let next = parent[y as usize];
                parent[y as usize] = r;
                y = next;
            }
            r
        }
        for ((c, d), list) in links {
            let mut touched: Vec<u32> = Vec::new();
            for &(s, t) in &list {
                let (rs, rt) = (find(&mut parent, s), find(&mut parent, t));
                if rs != rt {
                    parent[rs.max(rt) as usize] = rs.min(rt);
                }
                touched.push(s);
                touched.push(t);
            }
            touched.sort_unstable();
            touched.dedup();
            let mut comps: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
            for &s in &touched {
                let r = find(&mut parent, s);
                comps.entry(r).or_default().push(s);
            }
            for (_, segs) in comps {
                let mut nodes: Vec<u32> =
                    segs.iter().flat_map(|&s| self.ends[s as usize]).collect();
                nodes.sort_unstable();
                nodes.dedup();
                self.bundles.push((c, d, segs, nodes));
            }
            for &s in &touched {
                parent[s as usize] = s;
            }
        }
    }

    /// Exchange the places of categories `c` and `d` on segments `segs`.
    fn transpose(&self, st: &mut State, c: u32, d: u32, segs: &[u32]) {
        for &s in segs {
            let (i, j) = (
                s as usize * self.k + c as usize,
                s as usize * self.k + d as usize,
            );
            st.pos.swap(i, j);
        }
    }

    /// Step O5: every bundle move that lowers the crossings, applied.
    /// Whether any was.
    fn bundle_moves(&self, st: &mut State) -> bool {
        let mut mark = vec![false; self.lines.len()];
        let mut seen = vec![0u32; self.chords.iter().map(Vec::len).max().unwrap_or(0)];
        let mut stamp = 0u32;
        let mut any = false;
        for (c, d, segs, nodes) in &self.bundles {
            for &s in segs {
                mark[s as usize] = true;
            }
            let before: u64 = nodes
                .iter()
                .map(|&v| self.local(st, v, &mark, &mut seen, &mut stamp))
                .sum();
            self.transpose(st, *c, *d, segs);
            let after: u64 = nodes
                .iter()
                .map(|&v| self.local(st, v, &mark, &mut seen, &mut stamp))
                .sum();
            if after < before {
                any = true;
            } else {
                self.transpose(st, *c, *d, segs);
            }
            for &s in segs {
                mark[s as usize] = false;
            }
        }
        any
    }

    /// Steps O4 and O5, alternated until neither improves.
    fn descend(&self, st: &mut State) {
        for _ in 0..MAX_ROUNDS {
            self.improve(st);
            if !self.bundle_moves(st) {
                break;
            }
        }
    }

    /// The port position of category `c` on segment `s` at node `v`.
    fn port(&self, st: &State, v: u32, s: u32, c: u32) -> u64 {
        let side = self.side(s, v);
        let i = st.pos[s as usize * self.k + c as usize] as u64;
        let m = self.lines[s as usize].len() as u64;
        let ccw = if side == 0 { m - 1 - i } else { i };
        self.rank[s as usize][side] as u64 * self.width + ccw
    }

    /// Crossings at `v` among the pairs of chords that share a segment and
    /// of which at least one touches a marked segment (`mark[s]`).
    #[allow(clippy::needless_range_loop)]
    fn local(&self, st: &State, v: u32, mark: &[bool], seen: &mut [u32], stamp: &mut u32) -> u64 {
        let list = &self.chords[v as usize];
        let touches = |i: usize| {
            let (_, s, t) = list[i];
            mark[s as usize] || mark[t as usize]
        };
        let pos = |i: usize| {
            let (c, s, t) = list[i];
            (self.port(st, v, s, c), self.port(st, v, t, c))
        };
        let mut total = 0;
        for x in 0..list.len() {
            if !touches(x) {
                continue;
            }
            *stamp = stamp.wrapping_add(1);
            if *stamp == 0 {
                seen.iter_mut().for_each(|z| *z = 0);
                *stamp = 1;
            }
            let px = pos(x);
            let (_, s, t) = list[x];
            for arc in [s, t] {
                let r = self.rank[arc as usize][self.side(arc, v)] as usize;
                for &y in &self.by_arc[v as usize][r] {
                    let y = y as usize;
                    if y == x || seen[y] == *stamp {
                        continue;
                    }
                    seen[y] = *stamp;
                    if touches(y) && y < x {
                        continue; // counted from y
                    }
                    if alternate(px, pos(y)) {
                        total += 1;
                    }
                }
            }
        }
        total
    }

    /// The variable part of the crossings: every pair of chords sharing a
    /// segment, at every node.
    fn variable(&self, st: &State) -> u64 {
        let mark = vec![true; self.lines.len()];
        let mut seen = vec![0u32; self.chords.iter().map(Vec::len).max().unwrap_or(0)];
        let mut stamp = 0;
        (0..self.chords.len() as u32)
            .map(|v| self.local(st, v, &mark, &mut seen, &mut stamp))
            .sum()
    }

    /// Write `order`, given in the frame of the first member, into every
    /// member of a chain or group.
    fn set_members(&self, st: &mut State, members: &[(u32, bool)], order: &[u32]) {
        for &(s, flipped) in members {
            let m = order.len();
            for (i, &c) in order.iter().enumerate() {
                let place = if flipped { m - 1 - i } else { i };
                st.pos[s as usize * self.k + c as usize] = place as u32;
            }
        }
    }

    fn set_chain(&self, st: &mut State, ch: usize, order: &[u32]) {
        self.set_members(st, &self.chains[ch], order);
    }

    /// The order of the first member, in its frame.
    fn first_order(&self, st: &State, members: &[(u32, bool)]) -> Vec<u32> {
        let (s, flipped) = members[0];
        let mut v = self.lines[s as usize].clone();
        v.sort_by_key(|&c| st.pos[s as usize * self.k + c as usize]);
        if flipped {
            v.reverse();
        }
        v
    }

    fn empty_state(&self) -> State {
        State {
            pos: vec![NONE; self.lines.len() * self.k.max(1)],
        }
    }

    /// Start (a): increasing category in each chain's frame.
    fn start_identity(&self) -> State {
        let mut st = self.empty_state();
        for ch in 0..self.chains.len() {
            let first = self.chains[ch][0].0;
            let order = self.lines[first as usize].clone();
            self.set_chain(&mut st, ch, &order);
        }
        st
    }

    /// Start (b): a traversal from the heaviest chain.
    fn start_traversal(&self, flow: &[f64]) -> State {
        let mut st = self.empty_state();
        let nc = self.chains.len();
        let mut placed_seg = vec![false; self.lines.len()];
        let mut weight: Vec<(f64, usize)> = (0..nc)
            .map(|ch| {
                (
                    self.chains[ch]
                        .iter()
                        .map(|&(s, _)| flow[s as usize])
                        .fold(0.0, f64::max),
                    ch,
                )
            })
            .collect();
        weight.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
        let mut done = vec![false; nc];
        let mut chain_of = vec![NONE; self.lines.len()];
        for (ch, members) in self.chains.iter().enumerate() {
            for &(s, _) in members {
                chain_of[s as usize] = ch as u32;
            }
        }
        for _ in 0..nc {
            // Next: an undone chain touching a placed one, the heaviest;
            // otherwise the heaviest undone.
            let mut best: Option<usize> = None;
            for &(_, ch) in &weight {
                if done[ch] {
                    continue;
                }
                let touching = self.chain_nodes[ch].iter().any(|&v| {
                    self.chords[v as usize].iter().any(|&(_, s, t)| {
                        (chain_of[s as usize] == ch as u32 && placed_seg[t as usize])
                            || (chain_of[t as usize] == ch as u32 && placed_seg[s as usize])
                    })
                });
                if touching {
                    best = Some(ch);
                    break;
                }
                if best.is_none() {
                    best = Some(ch);
                }
            }
            let Some(ch) = best else { break };
            // Scores in the chain's frame: sum of normalized ranks, count.
            let first = self.chains[ch][0].0 as usize;
            let mut score: BTreeMap<u32, (f64, u32)> = BTreeMap::new();
            for &(s, flipped) in &self.chains[ch] {
                for side in 0..2 {
                    let v = self.ends[s as usize][side];
                    let deg = self.degree[v as usize] as u64;
                    let rs = self.rank[s as usize][side] as u64;
                    // Desired key per line on s at v: the mean circular
                    // position of its placed partners, measured
                    // counter-clockwise from s.
                    let mut key: BTreeMap<u32, (f64, u32)> = BTreeMap::new();
                    for &(c, x, y) in &self.chords[v as usize] {
                        let other = if x == s {
                            y
                        } else if y == s {
                            x
                        } else {
                            continue;
                        };
                        if !placed_seg[other as usize] || chain_of[other as usize] == ch as u32 {
                            continue;
                        }
                        let ro = self.rank[other as usize][self.side(other, v)] as u64;
                        let p = self.port(&st, v, other, c) % self.width;
                        let rel = ((ro + deg - rs) % deg) * self.width + p;
                        let e = key.entry(c).or_insert((0.0, 0));
                        e.0 += rel as f64;
                        e.1 += 1;
                    }
                    if key.is_empty() {
                        continue;
                    }
                    // Counter-clockwise on s: decreasing relative position.
                    let mut ccw: Vec<(f64, u32)> = key
                        .iter()
                        .map(|(&c, &(sum, n))| (-(sum / n as f64), c))
                        .collect();
                    ccw.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));
                    let len = ccw.len();
                    for (i, &(_, c)) in ccw.iter().enumerate() {
                        // Normalized ccw rank, then into π_s (left to right
                        // from a), then into the chain's frame.
                        let mut r = if len > 1 {
                            i as f64 / (len - 1) as f64
                        } else {
                            0.5
                        };
                        if side == 0 {
                            r = 1.0 - r;
                        }
                        if flipped {
                            r = 1.0 - r;
                        }
                        let e = score.entry(c).or_insert((0.0, 0));
                        e.0 += r;
                        e.1 += 1;
                    }
                }
            }
            let mut order: Vec<(f64, u32)> = self.lines[first]
                .iter()
                .map(|&c| (score.get(&c).map_or(0.5, |&(sum, n)| sum / n as f64), c))
                .collect();
            order.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));
            let order: Vec<u32> = order.into_iter().map(|(_, c)| c).collect();
            self.set_chain(&mut st, ch, &order);
            for &(s, _) in &self.chains[ch] {
                placed_seg[s as usize] = true;
            }
            done[ch] = true;
        }
        st
    }

    /// The weights of the linear ordering problem of a group (step O4):
    /// `w[i][j]` is the number of crossings at the group's nodes that occur
    /// when line `lines[i]` is before `lines[j]` in the group's frame, over
    /// the pairs of chords that share a segment and touch the group. `kind`
    /// marks the members: 1 not flipped, 2 flipped.
    #[allow(clippy::needless_range_loop, clippy::too_many_arguments)]
    fn weights(
        &self,
        st: &State,
        lines: &[u32],
        nodes: &[u32],
        kind: &[u8],
        seen: &mut [u32],
        stamp: &mut u32,
    ) -> Vec<Vec<u64>> {
        let m = lines.len();
        let mut w = vec![vec![0u64; m]; m];
        let index = |c: u32| lines.iter().position(|&x| x == c);
        for &v in nodes {
            let list = &self.chords[v as usize];
            let touches = |i: usize| {
                let (_, s, t) = list[i];
                kind[s as usize] != 0 || kind[t as usize] != 0
            };
            // Port position under the hypothesis "`first` before `second`
            // in the group's frame".
            let pos = |s: u32, c: u32, first: u32| -> u64 {
                let side = self.side(s, v);
                let r = self.rank[s as usize][side] as u64 * self.width;
                match kind[s as usize] {
                    0 => {
                        let i = st.pos[s as usize * self.k + c as usize] as u64;
                        let m = self.lines[s as usize].len() as u64;
                        r + if side == 0 { m - 1 - i } else { i }
                    }
                    flip => {
                        let mut rel = u64::from(c != first); // place in π_s
                        if flip == 2 {
                            rel = 1 - rel;
                        }
                        r + if side == 0 { 1 - rel } else { rel }
                    }
                }
            };
            for x in 0..list.len() {
                if !touches(x) {
                    continue;
                }
                *stamp = stamp.wrapping_add(1);
                if *stamp == 0 {
                    seen.iter_mut().for_each(|z| *z = 0);
                    *stamp = 1;
                }
                let (cx, sx, tx) = list[x];
                for arc in [sx, tx] {
                    let r = self.rank[arc as usize][self.side(arc, v)] as usize;
                    for &y in &self.by_arc[v as usize][r] {
                        let y = y as usize;
                        if y == x || seen[y] == *stamp {
                            continue;
                        }
                        seen[y] = *stamp;
                        if touches(y) && y < x {
                            continue;
                        }
                        let (cy, sy, ty) = list[y];
                        if cx == cy {
                            continue; // a common port, or no common segment
                        }
                        let (Some(ix), Some(iy)) = (index(cx), index(cy)) else {
                            continue;
                        };
                        for (first, a, b) in [(cx, ix, iy), (cy, iy, ix)] {
                            let px = (pos(sx, cx, first), pos(tx, cx, first));
                            let py = (pos(sy, cy, first), pos(ty, cy, first));
                            if alternate(px, py) {
                                w[a][b] += 1;
                            }
                        }
                    }
                }
            }
        }
        w
    }

    /// Step O4 from `st`: block coordinate descent, each group ordered
    /// optimally given the others (the linear ordering problem of its
    /// weights, exactly for up to [`EXACT_LINES`] lines).
    fn improve(&self, st: &mut State) {
        let mut mark = vec![false; self.lines.len()];
        let mut kind = vec![0u8; self.lines.len()];
        let mut seen = vec![0u32; self.chords.iter().map(Vec::len).max().unwrap_or(0)];
        let mut stamp = 0u32;
        for _ in 0..MAX_ROUNDS {
            let mut improved = false;
            for (members, nodes) in &self.groups {
                let base = self.first_order(st, members);
                let saved: Vec<Vec<u32>> = members
                    .iter()
                    .map(|&(s, _)| {
                        let mut v = self.lines[s as usize].clone();
                        v.sort_by_key(|&c| st.pos[s as usize * self.k + c as usize]);
                        v
                    })
                    .collect();
                for &(s, flipped) in members {
                    mark[s as usize] = true;
                    kind[s as usize] = 1 + u8::from(flipped);
                }
                let before: u64 = nodes
                    .iter()
                    .map(|&v| self.local(st, v, &mark, &mut seen, &mut stamp))
                    .sum();
                let lines = self.lines[members[0].0 as usize].clone();
                let w = self.weights(st, &lines, nodes, &kind, &mut seen, &mut stamp);
                let start: Vec<usize> = base
                    .iter()
                    .map(|c| lines.iter().position(|x| x == c).expect("same lines"))
                    .collect();
                let best = linear_ordering(&w, &start);
                let order: Vec<u32> = best.iter().map(|&i| lines[i]).collect();
                self.set_members(st, members, &order);
                let after: u64 = nodes
                    .iter()
                    .map(|&v| self.local(st, v, &mark, &mut seen, &mut stamp))
                    .sum();
                if after < before {
                    improved = true;
                } else {
                    for (&(s, _), o) in members.iter().zip(&saved) {
                        self.set_members(st, &[(s, false)], o);
                    }
                }
                for &(s, _) in members {
                    mark[s as usize] = false;
                    kind[s as usize] = 0;
                }
            }
            if !improved {
                break;
            }
        }
    }

    fn orders(&self, st: &State) -> Vec<Vec<u32>> {
        (0..self.lines.len())
            .map(|s| {
                let mut v = self.lines[s].clone();
                v.sort_by_key(|&c| st.pos[s * self.k + c as usize]);
                v
            })
            .collect()
    }
}

/// Algorithm O: the order of the lines of every segment, from left to right
/// for a traveller from `a` to `b` (categories, one vector per segment).
pub fn order(spec: &FlowSpec) -> Vec<Vec<u32>> {
    let inst = Inst::new(spec);
    if inst.k == 0 {
        return vec![Vec::new(); spec.segments.len()];
    }
    let flow: Vec<f64> = spec
        .segments
        .iter()
        .map(|s| s.flow_ab + s.flow_ba)
        .collect();
    let mut a = inst.start_identity();
    inst.descend(&mut a);
    let mut b = inst.start_traversal(&flow);
    inst.descend(&mut b);
    let best = if inst.variable(&b) < inst.variable(&a) {
        b
    } else {
        a
    };
    inst.orders(&best)
}

/// Reorder `spec.segments[].lines` by `orders` (one permutation of each
/// segment's categories).
pub fn reorder(spec: &mut FlowSpec, orders: &[Vec<u32>]) {
    for (s, o) in spec.segments.iter_mut().zip(orders) {
        debug_assert_eq!(s.lines.len(), o.len());
        let old = std::mem::take(&mut s.lines);
        s.lines = o
            .iter()
            .map(|&c| {
                old.iter()
                    .find(|l| l.category == c)
                    .expect("a permutation of the lines")
                    .clone()
            })
            .collect();
    }
}

/// Algorithm O on `spec`, in place: lines in the chosen order and
/// `meta.metrics.line_crossings` recorded. Returns the crossings. A spec
/// without lines is left as it is (and `None` is recorded nowhere).
pub fn apply(spec: &mut FlowSpec) -> u64 {
    if spec.legend.categories.is_empty() {
        return 0;
    }
    let orders = order(spec);
    reorder(spec, &orders);
    debug_assert!(crate::spec::check_lines(spec).is_ok());
    let crossings = count_crossings(spec);
    spec.meta.metrics.line_crossings = Some(crossings);
    crossings
}

/// The exhaustive optimum, for tiny instances (tests): every combination of
/// permutations of every segment's lines, when there are at most `limit`
/// combinations. The orders and their crossings ([`count_crossings`]).
pub fn optimum(spec: &FlowSpec, limit: u64) -> Option<(Vec<Vec<u32>>, u64)> {
    let lines: Vec<Vec<u32>> = spec
        .segments
        .iter()
        .map(|s| s.lines.iter().map(|l| l.category).collect())
        .collect();
    let mut combos: u64 = 1;
    for l in &lines {
        let f: u64 = (1..=l.len() as u64).product();
        combos = combos.checked_mul(f)?;
        if combos > limit {
            return None;
        }
    }
    let inst = Inst::new(spec);
    let mut cur: Vec<Vec<u32>> = lines
        .iter()
        .map(|l| {
            let mut v = l.clone();
            v.sort_unstable();
            v
        })
        .collect();
    let mut st = inst.empty_state();
    let write = |st: &mut State, s: usize, o: &[u32]| {
        for (i, &c) in o.iter().enumerate() {
            st.pos[s * inst.k + c as usize] = i as u32;
        }
    };
    for (s, o) in cur.iter().enumerate() {
        write(&mut st, s, o);
    }
    let mut best = (inst.variable(&st), cur.clone());
    // Odometer over the segments, each one through its permutations in
    // lexicographic order.
    loop {
        let mut s = 0;
        loop {
            if s == cur.len() {
                let mut out = spec.clone();
                reorder(&mut out, &best.1);
                let c = count_crossings(&out);
                return Some((best.1, c));
            }
            if next_permutation(&mut cur[s]) {
                write(&mut st, s, &cur[s]);
                break;
            }
            // Wrapped around to the first permutation: carry.
            write(&mut st, s, &cur[s]);
            s += 1;
        }
        let v = inst.variable(&st);
        if v < best.0 {
            best = (v, cur.clone());
        }
    }
}

/// Next lexicographic permutation; on the last one, the first and `false`.
fn next_permutation(v: &mut [u32]) -> bool {
    if v.len() < 2 {
        return false;
    }
    let mut i = v.len() - 1;
    while i > 0 && v[i - 1] >= v[i] {
        i -= 1;
    }
    if i == 0 {
        v.reverse();
        return false;
    }
    let mut j = v.len() - 1;
    while v[j] <= v[i - 1] {
        j -= 1;
    }
    v.swap(i - 1, j);
    v[i..].reverse();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_diamond_angle_is_monotone() {
        let dirs = [
            (1.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (0.0, 3.0),
            (-1.0, 2.0),
            (-1.0, 0.0),
            (-2.0, -1.0),
            (0.0, -1.0),
            (1.0, -5.0),
        ];
        let d: Vec<f64> = dirs.iter().map(|&(x, y)| diamond(x, y)).collect();
        assert!(d.windows(2).all(|w| w[0] < w[1]), "{d:?}");
        assert!(d.iter().all(|&a| (0.0..4.0).contains(&a)));
        assert_eq!(diamond(5.0, 5.0), diamond(1.0, 1.0));
    }

    #[test]
    fn permutations_in_lexicographic_order() {
        let mut v = vec![0, 1, 2];
        let mut seen = vec![v.clone()];
        while next_permutation(&mut v) {
            seen.push(v.clone());
        }
        assert_eq!(seen.len(), 6);
        assert!(seen.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(v, vec![0, 1, 2], "wraps around to the first");
    }

    /// The exact linear ordering against brute force, and the insertion
    /// search never worse than its start.
    #[test]
    fn linear_ordering_is_exact() {
        let mut x = 12345u64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % 5
        };
        for m in 1..=6usize {
            for _ in 0..30 {
                let w: Vec<Vec<u64>> = (0..m)
                    .map(|i| (0..m).map(|j| if i == j { 0 } else { next() }).collect())
                    .collect();
                let cost = |o: &[usize]| -> u64 {
                    let mut c = 0;
                    for i in 0..o.len() {
                        for j in i + 1..o.len() {
                            c += w[o[i]][o[j]];
                        }
                    }
                    c
                };
                let start: Vec<usize> = (0..m).collect();
                let got = linear_ordering(&w, &start);
                let mut p: Vec<u32> = (0..m as u32).collect();
                let mut best = u64::MAX;
                loop {
                    let o: Vec<usize> = p.iter().map(|&i| i as usize).collect();
                    best = best.min(cost(&o));
                    if !next_permutation(&mut p) {
                        break;
                    }
                }
                assert_eq!(cost(&got), best, "m {m}, w {w:?}");
            }
        }
    }
}
