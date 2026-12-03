//! # Chapter 6 — Accounting, metrics and the FlowSpec
//!
//! Turns a routed problem into the drawing contract, and says what happened
//! to every unit of input volume (plan, sections 5.5 and 8).
//!
//! ## Accounting (Algorithm A)
//!
//! Every pair falls in exactly one bucket:
//!
//! - A1. routed: it is represented and has a path;
//! - A2. unroutable: it is represented and the skeleton has no path for it;
//! - A3. filtered: it is not represented.
//!
//! With the internal volume of the places, `total = routed + internal +
//! filtered + unroutable` (invariant (A), checked on return). Coverage is
//! `routed / total`, each pair counted once: the sum of the segment loads
//! is **not** a coverage, since a pair that runs through three segments
//! would count three times.
//!
//! ## Width classes (Algorithm W)
//!
//! Widths come in at most [`MAX_CLASSES`] classes whose breaks are round
//! numbers of the series 1, 2, 5 × 10ᵏ, so that the legend reads well.
//!
//! - W1. `lo`, `hi`: the smallest and the largest segment flow (both
//!   directions summed) among the segments with flow.
//! - W2. Candidates: the values of the series strictly between `lo` and `hi`.
//! - W3. With more than `MAX_CLASSES − 1` candidates, keep that many, evenly
//!   spaced in the list (the series is roughly geometric, so this is evenly
//!   spaced in the logarithm).
//! - W4. The class of a flow is the number of breaks not above it.
//! - W5. **Isolated places of an aggregation** ([`fit_classes`], chapter
//!   2b, A5): when `aggregate` merged places and left some isolated (a far
//!   capital, an island), W1–W3 run on the segments with no end at an
//!   isolated place, if any: the few, often tiny flows that reach those
//!   places do not stretch the classes of the region. Every segment then
//!   takes the class of its flow by W4 (below `lo`, the first class; above
//!   `hi`, the last), and the legend's extremes stay the smallest and the
//!   largest flow of all the segments, so the first and the last class
//!   cover them. Without isolated places nothing changes.
//!
//! The breaks depend on the figure's own data: two figures are comparable
//! only if drawn with the same legend. Classes hide differences inside a
//! class; `Metrics::classes_used` says how many are actually in use.
//!
//! Only `+ − × ÷` and comparisons are used (no `powf`, no logarithm), so the
//! classes are the same on every platform.
//!
//! ## Lines (Algorithm L), in [`add_lines`]
//!
//! With categories (chapter 2, Algorithm C) and the loads by category of
//! chapter 5 (Algorithm K):
//!
//! - L1. Each segment gets one [`SpecLine`] per category with load on its
//!   edge, by increasing category (chapter 11 then sets their order across
//!   the corridor).
//! - L2. The legend gets one [`LegendCategory`] per category, in index
//!   order, with the routed volume of the category: the sum, over the
//!   routed pairs in index order, of the pair's value in that category.
//! - (Then `lanes::connect` fills the continuations `next_a`, `next_b` of
//!   every line from the category turns, `lanes::stops` the volumes
//!   `ends_a`, `ends_b` each line stops at its ends from the category
//!   ends, and `lanes::apply` orders them.)
//!
//! Invariants, checked by [`check_lines`]: (M7) of chapter 1 — the lines of
//! a segment add up exactly to `flow_ab` and `flow_ba` (Algorithm K, step
//! K2, made them so), every line has flow, no category appears twice; and
//! the legend totals add up to `accounting.routed` within `1e-9` relative
//! (both are sums of the same values in different orders); a continuation
//! names another segment at the same node, whose line of the same category
//! names this one back; `ends_a`, `ends_b` are finite, not negative and at
//! most the line's volume (within `1e-9` relative).
//!
//! A spec without categories has no lines, an empty `legend.categories` and
//! no `metrics.line_crossings`: its JSON is that of a spec built before
//! lines existed, byte for byte.
//!
//! ## Junctions (Algorithm J), in [`mark_junctions`]
//!
//! The plan (sections 1 and 4.2) keeps two kinds of node apart: a *place*,
//! where flows start or end, and a *junction*, where corridors only meet.
//! With the Delaunay skeleton every node is a place the user listed, so
//! there are none. With the user's skeleton (plan 5.3, option E-c: a road
//! or transit network) the network has its own nodes, crossings and forks
//! that are nobody's origin or destination. So, with `skeleton: input`:
//!
//! - J1. A node is a junction when no flow starts or ends at it — it is in
//!   no pair and has no internal volume, so its `size`, `internal` and
//!   residuals are all 0 — and at least one drawn segment touches it.
//! - J2. `kind` becomes `"junction"` and `metrics.junctions` counts them.
//!
//! Nothing else changes: ids, order, positions, segments and the routing are
//! those of before, and the renderers draw a junction as a dot (never a
//! place, never labelled). A flowless node off the drawn network stays a
//! place. Without junctions, `metrics.junctions` is absent from the JSON, so
//! every spec without them is byte for byte that of before.

use crate::model::{
    Accounting, Categories, FlowSpec, Legend, LegendCategory, Meta, Metrics, Problem, Routing,
    Skeleton, SpecLine, SpecNode, SpecSegment, WidthClass,
};
use crate::route::CategoryLoad;

pub const MAX_CLASSES: usize = 5;

/// Algorithm A.
pub fn accounting(problem: &Problem, represent: &[bool], routing: &Routing) -> Accounting {
    let mut a = Accounting {
        total: problem.total,
        internal: problem.internal,
        pairs: problem.pairs.len(),
        ..Default::default()
    };
    for (p, q) in problem.pairs.iter().enumerate() {
        match (represent[p], routing.paths[p].is_some()) {
            (true, true) => {
                a.routed += q.value;
                a.pairs_routed += 1;
            }
            (true, false) => a.unroutable += q.value,
            (false, _) => a.filtered += q.value,
        }
    }
    debug_assert!(
        (a.total - a.routed - a.internal - a.filtered - a.unroutable).abs()
            <= 1e-9 * a.total.max(1.0),
        "invariant (A): the buckets must add up to the total"
    );
    a
}

/// Algorithm W, steps W1–W3: the breaks between classes, increasing.
pub fn breaks(flows: &[f64]) -> Vec<f64> {
    let positive = flows.iter().copied().filter(|f| *f > 0.0);
    let (lo, hi) = positive.fold((f64::INFINITY, 0.0f64), |(lo, hi), f| {
        (lo.min(f), hi.max(f))
    });
    if hi <= lo {
        return Vec::new(); // no flow, or a single value: one class
    }
    // Below the smallest normal number the walk of W2 would underflow to
    // zero and never end.
    let lo = lo.max(f64::MIN_POSITIVE);
    // W2. Walk the series upward from a power of ten below `lo`.
    let mut decade = 1.0f64;
    while decade > lo {
        decade /= 10.0;
    }
    while decade * 10.0 <= lo {
        decade *= 10.0;
    }
    let mut candidates = Vec::new();
    'series: loop {
        for m in [1.0, 2.0, 5.0] {
            let v = m * decade;
            if v >= hi {
                break 'series;
            }
            if v > lo {
                candidates.push(v);
            }
        }
        decade *= 10.0;
    }
    // W3.
    let want = MAX_CLASSES - 1;
    if candidates.len() <= want {
        return candidates;
    }
    (1..=want)
        .map(|j| candidates[(j * (candidates.len() + 1) / (want + 1)) - 1])
        .collect()
}

/// Algorithm W, step W5: refit the width classes of `spec` (its
/// segments' `class`, the legend's `width_classes`, `classes_used`) to the
/// segments with both ends at places marked in `core` (by node index). A
/// no-op when every segment has both ends in `core`, or none has.
pub fn fit_classes(spec: &mut FlowSpec, core: &[bool]) {
    let carried = |s: &SpecSegment| s.flow_ab + s.flow_ba;
    let inner: Vec<f64> = spec
        .segments
        .iter()
        .filter(|s| core[s.a as usize] && core[s.b as usize])
        .map(carried)
        .collect();
    if inner.is_empty() || inner.len() == spec.segments.len() {
        return;
    }
    let breaks = breaks(&inner);
    for s in &mut spec.segments {
        s.class = class_of(s.flow_ab + s.flow_ba, &breaks);
    }
    let (lo, hi) = spec
        .segments
        .iter()
        .map(carried)
        .fold((f64::INFINITY, 0.0f64), |(lo, hi), f| {
            (lo.min(f), hi.max(f))
        });
    let mut width_classes = Vec::new();
    let mut edge = lo;
    for (c, &b) in breaks.iter().enumerate() {
        width_classes.push(WidthClass {
            class: c as u8,
            min: edge,
            max: b,
        });
        edge = b;
    }
    width_classes.push(WidthClass {
        class: breaks.len() as u8,
        min: edge,
        max: hi,
    });
    spec.legend.width_classes = width_classes;
    let mut used: Vec<u8> = spec.segments.iter().map(|s| s.class).collect();
    used.sort_unstable();
    used.dedup();
    spec.meta.metrics.classes_used = used.len();
}

/// Algorithm W, step W4.
pub fn class_of(flow: f64, breaks: &[f64]) -> u8 {
    breaks.iter().filter(|b| **b <= flow).count() as u8
}

/// Build the drawing contract. `input_nodes` is the number of nodes the user
/// gave (before aggregation); `params` is recorded as is.
pub fn build(
    problem: &Problem,
    skeleton: &Skeleton,
    routing: &Routing,
    represent: &[bool],
    input_nodes: usize,
    params: serde_json::Value,
) -> FlowSpec {
    let n = problem.places.len();
    let accounting = accounting(problem, represent, routing);

    // Nodes: what starts or ends at each place, drawn or not.
    let (mut size, mut res_out, mut res_in) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let (mut stretch_sum, mut stretch_weight, mut stretch_max) = (0.0, 0.0, 0.0f64);
    for (p, q) in problem.pairs.iter().enumerate() {
        let (o, d) = (q.o as usize, q.d as usize);
        match &routing.paths[p] {
            Some(path) if represent[p] => {
                size[o] += q.value;
                size[d] += q.value;
                let length: f64 = path.windows(2).map(|w| problem.dist(w[0], w[1])).sum();
                let straight = problem.dist(q.o, q.d);
                if straight > 0.0 {
                    let s = length / straight;
                    stretch_sum += q.value * s;
                    stretch_weight += q.value;
                    stretch_max = stretch_max.max(s);
                }
            }
            _ => {
                res_out[o] += q.value;
                res_in[d] += q.value;
            }
        }
    }
    let nodes: Vec<SpecNode> = problem
        .places
        .iter()
        .enumerate()
        .map(|(i, pl)| SpecNode {
            id: pl.id.clone(),
            kind: "place",
            geo: [pl.x, pl.y],
            pos: [pl.x, pl.y],
            size: size[i],
            internal: pl.internal,
            residual_out: res_out[i],
            residual_in: res_in[i],
            label: pl.label.clone(),
            members: pl.members,
        })
        .collect();

    // Segments: the skeleton edges that carry something.
    let carried: Vec<f64> = routing.load.iter().map(|l| l[0] + l[1]).collect();
    let breaks = breaks(&carried);
    let mut segments = Vec::new();
    let mut drawn_length = 0.0;
    for (e, &(a, b)) in skeleton.edges.iter().enumerate() {
        if carried[e] <= 0.0 {
            continue;
        }
        drawn_length += problem.dist(a, b);
        segments.push(SpecSegment {
            id: segments.len() as u32,
            a,
            b,
            path: vec![nodes[a as usize].pos, nodes[b as usize].pos],
            flow_ab: routing.load[e][0],
            flow_ba: routing.load[e][1],
            class: class_of(carried[e], &breaks),
            lines: Vec::new(),
        });
    }

    // Legend: one class per interval between breaks, from the smallest to
    // the largest flow drawn.
    let lo = carried
        .iter()
        .copied()
        .filter(|f| *f > 0.0)
        .fold(f64::INFINITY, f64::min);
    let hi = carried.iter().copied().fold(0.0, f64::max);
    let mut width_classes = Vec::new();
    if !segments.is_empty() {
        let mut edge = lo;
        for (c, &b) in breaks.iter().enumerate() {
            width_classes.push(WidthClass {
                class: c as u8,
                min: edge,
                max: b,
            });
            edge = b;
        }
        width_classes.push(WidthClass {
            class: breaks.len() as u8,
            min: edge,
            max: hi,
        });
    }
    let mut used: Vec<u8> = segments.iter().map(|s| s.class).collect();
    used.sort_unstable();
    used.dedup();

    // Coverage of each place's own volume.
    let mut shares: Vec<f64> = (0..n)
        .filter_map(|i| {
            let own = size[i] + res_out[i] + res_in[i];
            (own > 0.0).then(|| size[i] / own)
        })
        .collect();
    shares.sort_by(f64::total_cmp);
    let metrics = Metrics {
        input_nodes,
        places: n,
        segments: segments.len(),
        drawn_length,
        stretch_mean: if stretch_weight > 0.0 {
            stretch_sum / stretch_weight
        } else {
            0.0
        },
        stretch_max,
        place_coverage_min: shares.first().copied().unwrap_or(0.0),
        place_coverage_median: shares.get(shares.len() / 2).copied().unwrap_or(0.0),
        classes_used: used.len(),
        line_crossings: None,
        junctions: 0,
    };

    FlowSpec {
        version: "0.1",
        crs: problem.crs.clone(),
        units: problem.units.clone(),
        meta: Meta {
            params,
            accounting,
            metrics,
            warnings: problem.warnings.clone(),
            aggregation: None,
        },
        nodes,
        segments,
        legend: Legend {
            width_classes,
            categories: Vec::new(),
        },
        boundary: problem.boundary.clone(),
    }
}

/// Algorithm J: mark as junctions the nodes of `spec` (built from
/// `problem`) where no flow starts or ends and some drawn segment arrives.
/// The caller applies it with the user's skeleton only.
pub fn mark_junctions(spec: &mut FlowSpec, problem: &Problem) {
    let n = spec.nodes.len();
    let mut flow = vec![false; n];
    for q in &problem.pairs {
        flow[q.o as usize] = true;
        flow[q.d as usize] = true;
    }
    let mut drawn = vec![false; n];
    for s in &spec.segments {
        drawn[s.a as usize] = true;
        drawn[s.b as usize] = true;
    }
    let mut count = 0;
    for (i, node) in spec.nodes.iter_mut().enumerate() {
        if !flow[i] && node.internal == 0.0 && drawn[i] {
            debug_assert!(node.size == 0.0 && node.residual_in == 0.0 && node.residual_out == 0.0);
            node.kind = "junction";
            count += 1;
        }
    }
    spec.meta.metrics.junctions = count;
}

/// Algorithm L. `by_category[e]` are the category loads of skeleton edge
/// `e` (`route::loads_by_category`); `routing` must hold the refolded loads
/// the spec was built from.
pub fn add_lines(
    spec: &mut FlowSpec,
    categories: &Categories,
    skeleton: &Skeleton,
    by_category: &[Vec<CategoryLoad>],
    represent: &[bool],
    routing: &Routing,
) {
    // L1.
    for seg in &mut spec.segments {
        let key = (seg.a.min(seg.b), seg.a.max(seg.b));
        let Ok(e) = skeleton.edges.binary_search(&key) else {
            continue;
        };
        let swap = seg.a > seg.b;
        seg.lines = by_category[e]
            .iter()
            .map(|&(category, l)| {
                let (ab, ba) = if swap { (l[1], l[0]) } else { (l[0], l[1]) };
                SpecLine {
                    category,
                    flow_ab: ab,
                    flow_ba: ba,
                    next_a: Vec::new(),
                    next_b: Vec::new(),
                    ends_a: 0.0,
                    ends_b: 0.0,
                }
            })
            .collect();
    }
    // L2.
    let mut total = vec![0.0f64; categories.len()];
    for (p, list) in categories.values.iter().enumerate() {
        if represent[p] && routing.paths[p].is_some() {
            for &(c, v) in list {
                total[c as usize] += v;
            }
        }
    }
    spec.legend.categories = (0..categories.len())
        .map(|c| LegendCategory {
            id: categories.ids[c].clone(),
            label: categories.labels[c].clone(),
            total: total[c],
        })
        .collect();
    debug_assert!(check_lines(spec).is_ok(), "{:?}", check_lines(spec));
}

/// The invariants of Algorithm L, with the reason of the first violation.
pub fn check_lines(spec: &FlowSpec) -> Result<(), String> {
    let k = spec.legend.categories.len() as u32;
    for seg in &spec.segments {
        if seg.lines.is_empty() {
            if k > 0 && seg.flow_ab + seg.flow_ba > 0.0 {
                return Err(format!("segment {} carries flow and has no line", seg.id));
            }
            continue;
        }
        let mut sorted = seg.lines.clone();
        sorted.sort_by_key(|l| l.category);
        if sorted.windows(2).any(|w| w[0].category == w[1].category) {
            return Err(format!("segment {}: a category appears twice", seg.id));
        }
        if sorted.iter().any(|l| {
            l.category >= k
                || !(l.flow_ab >= 0.0 && l.flow_ba >= 0.0)
                || l.flow_ab + l.flow_ba <= 0.0
        }) {
            return Err(format!(
                "segment {}: a line out of range or without flow",
                seg.id
            ));
        }
        let fold = |f: fn(&SpecLine) -> f64| {
            sorted
                .iter()
                .skip(1)
                .fold(f(&sorted[0]), |acc, l| acc + f(l))
        };
        let (ab, ba) = (fold(|l| l.flow_ab), fold(|l| l.flow_ba));
        if ab != seg.flow_ab || ba != seg.flow_ba {
            return Err(format!(
                "segment {}: lines add up to ({ab}, {ba}), not ({}, {})",
                seg.id, seg.flow_ab, seg.flow_ba
            ));
        }
    }
    // Stops: finite, not negative, within the line's volume.
    for seg in &spec.segments {
        for l in &seg.lines {
            let all = l.flow_ab + l.flow_ba;
            if [l.ends_a, l.ends_b]
                .iter()
                .any(|&e| !e.is_finite() || e < 0.0 || e > all * (1.0 + 1e-9))
            {
                return Err(format!(
                    "segment {}: line {} stops more than it carries",
                    seg.id, l.category
                ));
            }
        }
    }
    // Continuations: to another segment at the same node that carries the
    // same category and names this one back.
    for (k, seg) in spec.segments.iter().enumerate() {
        for l in &seg.lines {
            for (v, next) in [(seg.a, &l.next_a), (seg.b, &l.next_b)] {
                for &t in next {
                    let Some(other) = spec.segments.get(t as usize).filter(|_| t as usize != k)
                    else {
                        return Err(format!(
                            "segment {k}: line {} continues into a bad segment {t}",
                            l.category
                        ));
                    };
                    let back = other
                        .lines
                        .iter()
                        .find(|x| x.category == l.category)
                        .is_some_and(|x| {
                            (other.a == v && x.next_a.contains(&(k as u32)))
                                || (other.b == v && x.next_b.contains(&(k as u32)))
                        });
                    if !back {
                        return Err(format!(
                            "segment {k}: line {} continues into {t}, which does not continue back",
                            l.category
                        ));
                    }
                }
            }
        }
    }
    let sum: f64 = spec.legend.categories.iter().map(|c| c.total).sum();
    let routed = spec.meta.accounting.routed;
    if k > 0 && (sum - routed).abs() > 1e-9 * routed.max(1.0) {
        return Err(format!(
            "the legend totals add up to {sum}, the routed volume is {routed}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Pair, Place};

    #[test]
    fn breaks_are_round_and_at_most_four() {
        assert_eq!(breaks(&[]), Vec::<f64>::new());
        assert_eq!(breaks(&[7.0, 7.0]), Vec::<f64>::new());
        assert_eq!(breaks(&[3.0, 40.0]), vec![5.0, 10.0, 20.0]);
        let b = breaks(&[12.0, 98_000.0]);
        assert_eq!(b.len(), MAX_CLASSES - 1);
        assert!(b.windows(2).all(|w| w[0] < w[1]) && b[0] > 12.0 && b[3] < 98_000.0);
        assert_eq!(breaks(&[0.03, 0.4]), vec![0.05, 0.1, 0.2]);
    }

    #[test]
    fn class_is_the_number_of_breaks_not_above() {
        let b = [5.0, 10.0, 20.0];
        assert_eq!(
            [3.0, 5.0, 9.9, 10.0, 40.0].map(|f| class_of(f, &b)),
            [0, 1, 1, 2, 3]
        );
    }

    #[test]
    fn the_buckets_add_up_and_sizes_ignore_what_passes_through() {
        // A line 0 — 1 — 2; the pair 0→2 runs through 1.
        let places = (0..3)
            .map(|i| Place {
                id: i.to_string(),
                label: i.to_string(),
                x: i as f64,
                y: 0.0,
                internal: if i == 1 { 4.0 } else { 0.0 },
                members: 1,
            })
            .collect();
        let pairs = vec![
            Pair {
                o: 0,
                d: 1,
                value: 1.0,
            },
            Pair {
                o: 0,
                d: 2,
                value: 10.0,
            },
            Pair {
                o: 2,
                d: 0,
                value: 2.0,
            },
        ];
        let problem = Problem {
            places,
            pairs,
            total: 17.0,
            internal: 4.0,
            user_edges: None,
            boundary: vec![],
            crs: None,
            units: None,
            warnings: vec![],
        };
        let skeleton = Skeleton {
            edges: vec![(0, 1), (1, 2)],
        };
        let represent = [false, true, true];
        let routing = Routing {
            paths: vec![None, Some(vec![0, 1, 2]), None],
            load: vec![[10.0, 0.0], [10.0, 0.0]],
        };
        let spec = build(
            &problem,
            &skeleton,
            &routing,
            &represent,
            3,
            serde_json::Value::Null,
        );
        let a = spec.meta.accounting;
        assert_eq!(
            (a.routed, a.internal, a.filtered, a.unroutable),
            (10.0, 4.0, 1.0, 2.0)
        );
        assert_eq!(a.total, a.routed + a.internal + a.filtered + a.unroutable);
        // Place 1 only sees traffic passing: its size is 0.
        assert_eq!(
            spec.nodes.iter().map(|n| n.size).collect::<Vec<_>>(),
            vec![10.0, 0.0, 10.0]
        );
        assert_eq!(
            (
                spec.nodes[0].residual_out,
                spec.nodes[0].residual_in,
                spec.nodes[2].residual_out
            ),
            (1.0, 2.0, 2.0)
        );
        assert_eq!(spec.segments.len(), 2);
        assert_eq!(spec.meta.metrics.stretch_max, 1.0);
        assert_eq!(spec.legend.width_classes.len(), 1);
    }

    #[test]
    fn flowless_nodes_of_the_network_are_junctions() {
        // A crossroads 4 between 0, 1, 2, 3; flows 0→2 and 1→3 pass through
        // it; node 5 has no flow and no drawn segment.
        let xy = [
            (0.0, 1.0),
            (1.0, 2.0),
            (2.0, 1.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (5.0, 5.0),
        ];
        let places = xy
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| Place {
                id: i.to_string(),
                label: i.to_string(),
                x,
                y,
                internal: 0.0,
                members: 1,
            })
            .collect();
        let pairs = vec![
            Pair {
                o: 0,
                d: 2,
                value: 3.0,
            },
            Pair {
                o: 1,
                d: 3,
                value: 2.0,
            },
        ];
        let problem = Problem {
            places,
            pairs,
            total: 5.0,
            internal: 0.0,
            user_edges: None,
            boundary: vec![],
            crs: None,
            units: None,
            warnings: vec![],
        };
        let skeleton = Skeleton {
            edges: vec![(0, 4), (1, 4), (2, 4), (3, 4), (4, 5)],
        };
        let routing = Routing {
            paths: vec![Some(vec![0, 4, 2]), Some(vec![1, 4, 3])],
            load: vec![[3.0, 0.0], [2.0, 0.0], [0.0, 3.0], [0.0, 2.0], [0.0, 0.0]],
        };
        let mut spec = build(
            &problem,
            &skeleton,
            &routing,
            &[true, true],
            6,
            serde_json::Value::Null,
        );
        let before = serde_json::to_string(&spec).unwrap();
        assert!(!before.contains("junctions"));
        mark_junctions(&mut spec, &problem);
        let kinds: Vec<&str> = spec.nodes.iter().map(|v| v.kind).collect();
        assert_eq!(
            kinds,
            ["place", "place", "place", "place", "junction", "place"]
        );
        assert_eq!(spec.meta.metrics.junctions, 1);
        assert!(
            serde_json::to_string(&spec)
                .unwrap()
                .contains(r#""junctions":1"#)
        );
    }
}
