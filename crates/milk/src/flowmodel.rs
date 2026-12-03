//! # Chapter 8 — The analytic model: what the drawing cannot hold
//!
//! The drawing keeps loads; the relations live here (plan, section 4.3).
//! Phase 1 starts with the one quantity the schematic layout needs.
//!
//! ## Turns
//!
//! A routed pair whose path reads `… a, v, b …` *continues* through `v`
//! from the segment `{a, v}` to the segment `{v, b}`. The turn `(v, a, b)`,
//! stored with `a < b`, carries the sum of the values of all such pairs, in
//! both directions of travel. It measures how much a bend at `v` between
//! those two segments would be seen: the layout keeps the heavy turns
//! straight (plan, end of section 5.6).
//!
//! Invariant (T): for every place `v` and neighbour `a`, the turns at `v`
//! that involve `a` add up to the load of the segment `{a, v}` minus the
//! volume of the pairs that start or end at `v` through that segment.
//!
//! ## Turns by category
//!
//! With categories (chapter 2, Algorithm C), [`category_turns`] splits each
//! turn by category: the turn `(v, a, b, c)` carries the category-`c` values
//! (M6) of the routed pairs whose path reads `… a, v, b …` (either way).
//! Summed in pair order, like the turns. Invariant (T) holds category by
//! category, with the category loads of `route::loads_by_category`. A
//! category turn with positive flow is what chapter 11 calls a
//! *continuation* of line `c` through `v`.
//!
//! ## Ends by category
//!
//! [`category_ends`] gives the other term of (T): `(v, a, c)` carries the
//! category-`c` values of the routed pairs whose path starts at `v` and
//! goes on to `a`, or arrives at `v` from `a`. With the category turns at
//! `v` that involve `a`, it adds up to the category load of the segment
//! `{a, v}`. Chapter 11 records it as the volume a line *stops* at a node.

use crate::model::{Categories, Problem, Routing};
use std::collections::BTreeMap;

/// The volume that continues through `node` between its neighbours `a` and
/// `b` (place indices, `a < b`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn {
    pub node: u32,
    pub a: u32,
    pub b: u32,
    pub flow: f64,
}

/// All the turns of a routing, sorted by `(node, a, b)`.
pub fn turns(problem: &Problem, routing: &Routing) -> Vec<Turn> {
    let mut sum: BTreeMap<(u32, u32, u32), f64> = BTreeMap::new();
    for (pair, path) in problem.pairs.iter().zip(&routing.paths) {
        let Some(path) = path else { continue };
        for w in path.windows(3) {
            *sum.entry((w[1], w[0].min(w[2]), w[0].max(w[2])))
                .or_insert(0.0) += pair.value;
        }
    }
    sum.into_iter()
        .map(|((node, a, b), flow)| Turn { node, a, b, flow })
        .collect()
}

/// The volume of category `category` that continues through `node`
/// between its neighbours `a` and `b` (place indices, `a < b`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CategoryTurn {
    pub node: u32,
    pub a: u32,
    pub b: u32,
    pub category: u32,
    pub flow: f64,
}

/// All the turns of a routing by category, sorted by `(node, a, b,
/// category)`; only positive flows.
pub fn category_turns(
    problem: &Problem,
    categories: &Categories,
    routing: &Routing,
) -> Vec<CategoryTurn> {
    let mut sum: BTreeMap<(u32, u32, u32, u32), f64> = BTreeMap::new();
    for (p, path) in routing.paths.iter().enumerate() {
        let Some(path) = path else { continue };
        debug_assert!(p < problem.pairs.len());
        for w in path.windows(3) {
            for &(c, v) in &categories.values[p] {
                *sum.entry((w[1], w[0].min(w[2]), w[0].max(w[2]), c))
                    .or_insert(0.0) += v;
            }
        }
    }
    sum.into_iter()
        .filter(|(_, f)| *f > 0.0)
        .map(|((node, a, b, category), flow)| CategoryTurn {
            node,
            a,
            b,
            category,
            flow,
        })
        .collect()
}

/// The volume of category `category` whose pairs start or end at `node`
/// on the segment to its neighbour `other` (place indices): what the
/// line of that category on that segment *stops* at `node`, in both
/// directions of travel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CategoryEnd {
    pub node: u32,
    pub other: u32,
    pub category: u32,
    pub flow: f64,
}

/// All the category ends of a routing, sorted by `(node, other,
/// category)`; only positive flows. With the category turns they account
/// for the category load of every segment end (invariant (T)).
pub fn category_ends(
    problem: &Problem,
    categories: &Categories,
    routing: &Routing,
) -> Vec<CategoryEnd> {
    let mut sum: BTreeMap<(u32, u32, u32), f64> = BTreeMap::new();
    for (p, path) in routing.paths.iter().enumerate() {
        let Some(path) = path else { continue };
        debug_assert!(p < problem.pairs.len());
        let n = path.len();
        if n < 2 {
            continue;
        }
        for (node, other) in [(path[0], path[1]), (path[n - 1], path[n - 2])] {
            for &(c, v) in &categories.values[p] {
                *sum.entry((node, other, c)).or_insert(0.0) += v;
            }
        }
    }
    sum.into_iter()
        .filter(|(_, f)| *f > 0.0)
        .map(|((node, other, category), flow)| CategoryEnd {
            node,
            other,
            category,
            flow,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Skeleton;
    use crate::route::route;
    use crate::route::tests::{Rng, random_problem};
    use crate::skeleton::delaunay;

    #[test]
    fn turns_account_for_what_passes_through() {
        let mut rng = Rng(3);
        for _ in 0..20 {
            let p = random_problem(&mut rng, 14, 80, 0.4);
            let s: Skeleton = delaunay(&p);
            let all = vec![true; p.pairs.len()];
            let r = route(&p, &s, &all);
            let t = turns(&p, &r);
            assert!(
                t.windows(2)
                    .all(|w| (w[0].node, w[0].a, w[0].b) < (w[1].node, w[1].a, w[1].b))
            );
            // Invariant (T), for every (place, neighbour).
            for (e, &(x, y)) in s.edges.iter().enumerate() {
                let load = r.load[e][0] + r.load[e][1];
                for (v, a) in [(x, y), (y, x)] {
                    let through: f64 = t
                        .iter()
                        .filter(|u| u.node == v && (u.a == a || u.b == a))
                        .map(|u| u.flow)
                        .sum();
                    let ends: f64 = p
                        .pairs
                        .iter()
                        .zip(&r.paths)
                        .filter_map(|(q, path)| {
                            let path = path.as_ref()?;
                            let first = path.len() >= 2 && path[0] == v && path[1] == a;
                            let last = path.len() >= 2
                                && path[path.len() - 1] == v
                                && path[path.len() - 2] == a;
                            (first || last).then_some(q.value)
                        })
                        .sum();
                    assert!((through + ends - load).abs() <= 1e-9 * load.max(1.0));
                }
            }
        }
    }
}
