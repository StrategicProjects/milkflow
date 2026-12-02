//! # Chapter 3 — Filters
//!
//! A filter is a mask over the pairs of the problem: `mask[p]` says whether
//! pair `p` is kept. Masks serve two different purposes, kept apart by the
//! caller (plan, section 5.2): which pairs *design* the skeleton and which
//! pairs are *represented* in the drawing. A filter never changes a value:
//! it only says yes or no, so the accounting of chapter 6 closes with every
//! filter (a pair not kept is `filtered` when it is not represented).
//!
//! ## Notation
//!
//! - `f_p` the value of pair `p = (o, d)`; `V = Σ_p f_p` the volume of the
//!   pairs (internal volume excluded: it is not a pair).
//! - `out(i)`, `in(i)` the pairs that leave / arrive at place `i`;
//!   `k_out(i) = |out(i)|`, `k_in(i) = |in(i)|` (degrees);
//!   `s_out(i) = Σ_{out(i)} f`, `s_in(i) = Σ_{in(i)} f` (strengths), each
//!   folded in increasing pair index.
//! - **The order.** Every filter ranks pairs by the same total order: larger
//!   value first, then smaller origin, then smaller destination. Pairs are
//!   unique by (M1), so there are no ties left and the result does not
//!   depend on the sort algorithm. "The first" below always means in this
//!   order.
//!
//! ## Algorithm K (top-k per place, the default)
//!
//! - K1. For every place, rank `out(i)`; mark the first `k`.
//! - K2. For every place, rank `in(i)`; mark the first `k`.
//! - K3. A pair is kept if marked in K1 **or** K2 (union).
//!
//! The union means a small place keeps its own largest links even when they
//! are negligible for the large place at the other end. It does not
//! guarantee any share of the place's volume: that is measured afterwards
//! (`Metrics::place_coverage_min`).
//!
//! ## Algorithm N (dominant flow; Nystuen & Dacey 1961)
//!
//! - N1. The size of a place is its arrival volume `s_in(i)` (the column
//!   total of the matrix without its diagonal: internal volume is not
//!   counted).
//! - N2. For every place `i` with `k_out(i) > 0`, its largest flow is the
//!   first pair of `out(i)`; call its destination `j`.
//! - N3. That pair is **dominant**, and kept, when `s_in(j) > s_in(i)`
//!   (strictly: between places of equal size there is no dominance).
//! - N4. The places with no dominant flow (no outgoing pair, or a largest
//!   flow towards a place not larger) are the **terminal** places
//!   ([`terminals`]): the centres of the nodal regions.
//!
//! Every place has at most one dominant flow and sizes strictly increase
//! along dominant flows, so they form a forest whose roots are the
//! terminals (no cycle is possible). It is a *design*: with the default
//! `represent: all` the other pairs are still routed on the corridors the
//! forest chose.
//!
//! ## Algorithm S (disparity backbone; Serrano, Boguñá & Vespignani 2009)
//!
//! The null model of the paper: the `k` weights of a place are a random
//! split of its strength (uniform on the simplex). The probability that a
//! normalized weight is at least `x` is then `(1 − x)^(k − 1)`, the p-value
//! of the pair at that end.
//!
//! - S1. At the origin: with `k = k_out(o)` and `x = f / s_out(o)`,
//!   `α_out(p) = ((s_out(o) − f) / s_out(o))^(k − 1)` when `k ≥ 2`, and
//!   `α_out(p) = 1` when `k = 1` (a single link carries the whole strength
//!   by necessity: the null model cannot call it significant). Degree 0 has
//!   no pair to test.
//! - S2. At the destination, the same with `in(d)`: `α_in(p)`.
//! - S3. The pair is kept when `α_out(p) < alpha` **or** `α_in(p) < alpha`
//!   (the directed version: significant for its origin or its destination;
//!   a pair whose two ends have degree 1 is never kept).
//!
//! The power is an integer power computed by repeated squaring with plain
//! multiplications ([`powi_exact_order`]): no `powf` nor `powi` (whose
//! result LLVM does not pin down across platforms), as section 6 asks.
//! `1 − x` is computed as `(s − f) / s`, which keeps its relative accuracy
//! when `x` is close to 1.
//!
//! ## Algorithm L (largest), T (threshold), C (cumulative share)
//!
//! - L. The first `n` pairs.
//! - T. The pairs with `f_p ≥ min`.
//! - C. The shortest prefix of the order whose volume, folded in that
//!   order, reaches `share · V` (`V` folded in the same order): the largest
//!   pairs until they cover the share. `share = 0` keeps nothing, `share = 1`
//!   keeps every pair.
//!
//! ## Invariants
//!
//! - Every mask has one entry per pair, and is a function of the values and
//!   indices of the pairs alone: the same problem gives the same mask, and
//!   since the problem itself is canonical (chapter 2), so does any
//!   permutation of the input (tested).
//! - Only `+ − × ÷` and comparisons enter the decisions.
//! - [`Filter::validate`] refuses every parameter outside its range; with a
//!   valid filter [`Filter::mask`] does not panic.
//!
//! ## Not guaranteed
//!
//! - **Significance is not relevance** (disparity): a pair can be
//!   statistically significant and small, or large and not significant (at
//!   a hub whose links are all large). `alpha` is a knob, not a test level
//!   with a multiple-comparison correction.
//! - The disparity p-value of a place with very many links can underflow to
//!   0, which then counts as significant for any `alpha > 0`.
//! - No filter guarantees connectivity, coverage per place or a number of
//!   segments; chapter 6 measures what came out.
//! - Dominance ignores distance and internal volume: a place whose largest
//!   flow goes to a far, larger place is attached to it.
//! - **A sparse design with every pair represented** (any filter but
//!   `top_k`, with `represent: all`) routes the pairs outside the design on
//!   a skeleton they did not shape, and some of them take long detours
//!   (REGIC in Pernambuco, `dominant`: largest stretch 45.9, against 2.0
//!   with `represent: design`). The pipeline (chapter 10) then adds a
//!   warning to `meta.warnings` when the largest stretch is above
//!   [`SPARSE_STRETCH_WARNING`], suggesting `represent: "design"`.
//!
//! ## Not provided: the net flow (plan, 5.2, F-e)
//!
//! Turning each couple of pairs into its net flow (`|f_od − f_do|` in the
//! direction of the larger) **changes values**, not a mask, and so does not
//! belong here. It was examined and left out, because it cannot be added
//! without breaking invariants that other chapters rely on:
//!
//! - the cancelled volume `2 · min(f_od, f_do)` needs a bucket of its own
//!   in the accounting (a fifth term `cancelled` in `total = routed +
//!   internal + filtered + unroutable`, invariants (M2) and (A)), and the
//!   honesty line of every renderer (SVG, TikZ, page) would have to show
//!   it, or the figure would silently drop part of the volume;
//! - in the lines mode the value of a pair is the exact fold of its
//!   category values (M6); the net of the totals is not the fold of any set
//!   of non-negative category values (the categories can point opposite
//!   ways), so the category of the cancelled volume is undefined.
//!
//! A future version would put it in chapter 2, as a transformation of the
//! problem before any filter, refused with categories, with the cancelled
//! volume recorded per place and in the accounting.
//!
//! ## References
//!
//! - J. D. Nystuen and M. F. Dacey, "A graph theory interpretation of nodal
//!   regions", Papers of the Regional Science Association 7, 1961.
//! - M. Á. Serrano, M. Boguñá and A. Vespignani, "Extracting the multiscale
//!   backbone of complex weighted networks", PNAS 106 (16), 2009.

use crate::model::{Error, Pair, Problem};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// The default `k` of the top-k filter.
/// The largest stretch above which a sparse filter with `represent: all`
/// gets a warning (see "Not guaranteed"): some represented pair runs more
/// than 4 times its straight distance.
pub const SPARSE_STRETCH_WARNING: f64 = 4.0;

pub const DEFAULT_K: usize = 3;

/// The default significance level of the disparity filter.
pub const DEFAULT_ALPHA: f64 = 0.05;

fn default_alpha() -> f64 {
    DEFAULT_ALPHA
}

/// A filter and its parameters, as the JSON door reads it:
/// `{"kind": "top_k", "k": 3}`, `{"kind": "dominant"}`,
/// `{"kind": "disparity", "alpha": 0.05}`, `{"kind": "largest", "n": 50}`,
/// `{"kind": "share", "share": 0.8}`, `{"kind": "threshold", "min": 100}`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Filter {
    /// Algorithm K. `k = 0` keeps every pair (the pipeline's convention);
    /// absent, the `k` of the options.
    TopK {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        k: Option<usize>,
    },
    /// Algorithm N.
    Dominant {},
    /// Algorithm S, with `alpha` in `[0, 1]` (default 0.05).
    Disparity {
        #[serde(default = "default_alpha")]
        alpha: f64,
    },
    /// Algorithm L.
    Largest { n: usize },
    /// Algorithm C, with `share` in `[0, 1]`.
    Share { share: f64 },
    /// Algorithm T, with `min` finite and not negative.
    Threshold { min: f64 },
}

impl Default for Filter {
    fn default() -> Self {
        Filter::TopK { k: Some(DEFAULT_K) }
    }
}

impl Filter {
    /// The name of the filter, as `kind` in JSON.
    pub fn kind(&self) -> &'static str {
        match self {
            Filter::TopK { .. } => "top_k",
            Filter::Dominant {} => "dominant",
            Filter::Disparity { .. } => "disparity",
            Filter::Largest { .. } => "largest",
            Filter::Share { .. } => "share",
            Filter::Threshold { .. } => "threshold",
        }
    }

    /// The reason the parameters are refused, if any.
    pub fn validate(&self) -> Result<(), Error> {
        match *self {
            Filter::Disparity { alpha } if !(alpha.is_finite() && (0.0..=1.0).contains(&alpha)) => {
                Err(Error(
                    "filter `disparity`: `alpha` must be between 0 and 1".into(),
                ))
            }
            Filter::Share { share } if !(share.is_finite() && (0.0..=1.0).contains(&share)) => Err(
                Error("filter `share`: `share` must be between 0 and 1".into()),
            ),
            Filter::Threshold { min } if !(min.is_finite() && min >= 0.0) => Err(Error(
                "filter `threshold`: `min` must be finite and not negative".into(),
            )),
            _ => Ok(()),
        }
    }

    /// The mask of the filter. `TopK { k: None }` uses [`DEFAULT_K`].
    /// Expects a valid filter ([`Filter::validate`]); an invalid one keeps
    /// what its comparisons let through, without panicking.
    pub fn mask(&self, problem: &Problem) -> Vec<bool> {
        match *self {
            Filter::TopK { k } => match k.unwrap_or(DEFAULT_K) {
                0 => all(problem),
                k => top_k(problem, k),
            },
            Filter::Dominant {} => dominant(problem),
            Filter::Disparity { alpha } => disparity(problem, alpha),
            Filter::Largest { n } => largest(problem, n),
            Filter::Share { share: s } => share(problem, s),
            Filter::Threshold { min } => threshold(problem, min),
        }
    }
}

fn rank(a: &Pair, b: &Pair) -> Ordering {
    b.value
        .total_cmp(&a.value)
        .then(a.o.cmp(&b.o))
        .then(a.d.cmp(&b.d))
}

/// The pair indices in the order of the chapter.
fn ranked(problem: &Problem) -> Vec<usize> {
    let mut order: Vec<usize> = (0..problem.pairs.len()).collect();
    order.sort_by(|&a, &b| rank(&problem.pairs[a], &problem.pairs[b]));
    order
}

/// `out(i)` and `in(i)` of every place, each in increasing pair index.
fn incidence(problem: &Problem) -> (Vec<Vec<usize>>, Vec<Vec<usize>>) {
    let n = problem.places.len();
    let mut out: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut inn: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (p, q) in problem.pairs.iter().enumerate() {
        out[q.o as usize].push(p);
        inn[q.d as usize].push(p);
    }
    (out, inn)
}

/// Every pair.
pub fn all(problem: &Problem) -> Vec<bool> {
    vec![true; problem.pairs.len()]
}

/// Algorithm K. `k == 0` keeps nothing.
pub fn top_k(problem: &Problem, k: usize) -> Vec<bool> {
    let mut keep = vec![false; problem.pairs.len()];
    let (mut out, mut inn) = incidence(problem);
    for list in out.iter_mut().chain(inn.iter_mut()) {
        list.sort_by(|&a, &b| rank(&problem.pairs[a], &problem.pairs[b]));
        for &p in list.iter().take(k) {
            keep[p] = true;
        }
    }
    keep
}

/// Algorithm L: the `n` largest pairs.
pub fn largest(problem: &Problem, n: usize) -> Vec<bool> {
    let mut keep = vec![false; problem.pairs.len()];
    for &p in ranked(problem).iter().take(n) {
        keep[p] = true;
    }
    keep
}

/// Algorithm T: the pairs whose value is at least `min`.
pub fn threshold(problem: &Problem, min: f64) -> Vec<bool> {
    problem.pairs.iter().map(|q| q.value >= min).collect()
}

/// Algorithm C: the largest pairs until their volume reaches `share` of the
/// volume of the pairs.
pub fn share(problem: &Problem, share: f64) -> Vec<bool> {
    let order = ranked(problem);
    let total: f64 = order.iter().map(|&p| problem.pairs[p].value).sum();
    let goal = share * total;
    let mut keep = vec![false; problem.pairs.len()];
    let mut covered = 0.0;
    for &p in &order {
        if covered >= goal {
            break;
        }
        keep[p] = true;
        covered += problem.pairs[p].value;
    }
    keep
}

/// The arrival volume of every place (step N1).
pub fn arrivals(problem: &Problem) -> Vec<f64> {
    let mut size = vec![0.0f64; problem.places.len()];
    for q in &problem.pairs {
        size[q.d as usize] += q.value;
    }
    size
}

/// The dominant flow of every place (steps N1–N3): the index of the pair,
/// or `None` for a terminal place.
pub fn dominant_flows(problem: &Problem) -> Vec<Option<usize>> {
    let size = arrivals(problem);
    let mut best: Vec<Option<usize>> = vec![None; problem.places.len()];
    for (p, q) in problem.pairs.iter().enumerate() {
        let slot = &mut best[q.o as usize];
        if slot.is_none_or(|b| rank(q, &problem.pairs[b]) == Ordering::Less) {
            *slot = Some(p);
        }
    }
    for (i, b) in best.iter_mut().enumerate() {
        if let Some(p) = *b {
            if size[problem.pairs[p].d as usize] <= size[i] {
                *b = None;
            }
        }
    }
    best
}

/// Algorithm N: the dominant flows.
pub fn dominant(problem: &Problem) -> Vec<bool> {
    let mut keep = vec![false; problem.pairs.len()];
    for p in dominant_flows(problem).into_iter().flatten() {
        keep[p] = true;
    }
    keep
}

/// Step N4: the places without a dominant flow.
pub fn terminals(problem: &Problem) -> Vec<bool> {
    dominant_flows(problem)
        .iter()
        .map(Option::is_none)
        .collect()
}

/// `base^e` by repeated squaring, with plain multiplications in a fixed
/// order: the same bits on every platform. `base^0 = 1`.
pub fn powi_exact_order(base: f64, mut e: u64) -> f64 {
    let (mut acc, mut sq) = (1.0f64, base);
    while e > 0 {
        if e & 1 == 1 {
            acc *= sq;
        }
        e >>= 1;
        if e > 0 {
            sq *= sq;
        }
    }
    acc
}

/// The p-value of one end (steps S1, S2): `((s − f) / s)^(k − 1)`, or 1
/// when `k ≤ 1` or `s` is not positive.
fn p_value(f: f64, s: f64, k: usize) -> f64 {
    if k <= 1 || s <= 0.0 {
        return 1.0;
    }
    let rest = ((s - f) / s).clamp(0.0, 1.0);
    powi_exact_order(rest, (k - 1) as u64)
}

/// The p-values `(α_out, α_in)` of every pair (steps S1, S2).
pub fn disparity_p_values(problem: &Problem) -> Vec<(f64, f64)> {
    let (out, inn) = incidence(problem);
    let strength = |list: &[usize]| list.iter().map(|&p| problem.pairs[p].value).sum::<f64>();
    let s_out: Vec<f64> = out.iter().map(|l| strength(l)).collect();
    let s_in: Vec<f64> = inn.iter().map(|l| strength(l)).collect();
    problem
        .pairs
        .iter()
        .map(|q| {
            let (o, d) = (q.o as usize, q.d as usize);
            (
                p_value(q.value, s_out[o], out[o].len()),
                p_value(q.value, s_in[d], inn[d].len()),
            )
        })
        .collect()
}

/// Algorithm S: the pairs significant at level `alpha` for their origin or
/// their destination.
pub fn disparity(problem: &Problem, alpha: f64) -> Vec<bool> {
    disparity_p_values(problem)
        .into_iter()
        .map(|(a, b)| a < alpha || b < alpha)
        .collect()
}

/// The volume of the pairs a mask keeps.
pub fn volume(problem: &Problem, mask: &[bool]) -> f64 {
    problem
        .pairs
        .iter()
        .zip(mask)
        .filter(|(_, m)| **m)
        .map(|(q, _)| q.value)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Place;

    fn problem(n: u32, pairs: &[(u32, u32, f64)]) -> Problem {
        let places = (0..n)
            .map(|i| Place {
                id: i.to_string(),
                label: i.to_string(),
                x: i as f64,
                y: 0.0,
                internal: 0.0,
                members: 1,
            })
            .collect();
        let mut pairs: Vec<Pair> = pairs
            .iter()
            .map(|&(o, d, value)| Pair { o, d, value })
            .collect();
        pairs.sort_by_key(|q| (q.o, q.d));
        let total = pairs.iter().map(|q| q.value).sum();
        Problem {
            places,
            pairs,
            total,
            internal: 0.0,
            user_edges: None,
            boundary: vec![],
            crs: None,
            units: None,
            warnings: vec![],
        }
    }

    #[test]
    fn top_k_is_the_union_of_out_and_in() {
        // 0 is a hub: its links to 1 and 2 are small for it, but 2's only one.
        let p = problem(4, &[(0, 1, 9.0), (0, 2, 1.0), (0, 3, 8.0), (3, 0, 7.0)]);
        let keep = top_k(&p, 1);
        // out: 0→1 (largest of 0), 3→0. in: 0→1, 0→2 (only arrival at 2), 0→3, 3→0.
        assert_eq!(keep, vec![true, true, true, true]);
        let p = problem(3, &[(0, 1, 9.0), (0, 2, 1.0), (1, 2, 5.0)]);
        // 0→2 is neither the largest out of 0 nor the largest into 2.
        assert_eq!(top_k(&p, 1), vec![true, false, true]);
        assert_eq!(top_k(&p, 0), vec![false; 3]);
    }

    #[test]
    fn ties_are_broken_by_index() {
        let p = problem(3, &[(0, 1, 1.0), (0, 2, 1.0), (1, 2, 1.0)]);
        assert_eq!(largest(&p, 2), vec![true, true, false]);
        assert_eq!(volume(&p, &largest(&p, 2)), 2.0);
    }

    #[test]
    fn integer_power_by_squaring() {
        assert_eq!(powi_exact_order(0.5, 0), 1.0);
        assert_eq!(powi_exact_order(0.0, 0), 1.0);
        assert_eq!(powi_exact_order(0.5, 1), 0.5);
        assert_eq!(powi_exact_order(0.5, 10), 1.0 / 1024.0);
        assert_eq!(powi_exact_order(3.0, 13), 1_594_323.0);
        assert_eq!(powi_exact_order(0.0, 7), 0.0);
        assert_eq!(powi_exact_order(1e-200, 3), 0.0); // underflow, no NaN
    }

    #[test]
    fn dominant_flow_by_hand() {
        // 0 and 1 send most to 2; 2 sends most to 3; 3 sends most to 2.
        // Sizes (arrivals): 0: 1, 1: 0, 2: 10 + 6 + 4 = 20, 3: 7 + 2 = 9.
        let p = problem(
            4,
            &[
                (0, 2, 10.0),
                (0, 3, 2.0),
                (1, 2, 6.0),
                (2, 3, 7.0),
                (2, 0, 1.0),
                (3, 2, 4.0),
            ],
        );
        // Pairs by (o, d): 0→2, 0→3, 1→2, 2→0, 2→3, 3→2.
        // 2's largest goes to 3, smaller: 2 is terminal. 3's goes to 2, larger.
        assert_eq!(dominant(&p), vec![true, false, true, false, false, true]);
        assert_eq!(terminals(&p), vec![false, false, true, false]);
        // A place without outgoing pairs is terminal; equal sizes do not dominate.
        let q = problem(3, &[(0, 1, 5.0), (1, 0, 5.0), (2, 0, 1.0)]);
        // sizes 0: 6, 1: 5. 0's largest → 1 (smaller): terminal; 1 → 0 (larger).
        assert_eq!(dominant(&q), vec![false, true, true]);
        assert_eq!(terminals(&q), vec![true, false, false]);
        let r = problem(2, &[(0, 1, 5.0), (1, 0, 5.0)]);
        assert_eq!(dominant(&r), vec![false, false]);
        assert_eq!(terminals(&r), vec![true, true]);
    }

    #[test]
    fn disparity_by_hand() {
        // Place 0 sends 8, 1, 1 to 1, 2, 3 (k = 3): α = (1 − x)².
        // 0→1: (2/10)² = 0.04; 0→2, 0→3: (9/10)² = 0.81. In-degrees are 1.
        let p = problem(4, &[(0, 1, 8.0), (0, 2, 1.0), (0, 3, 1.0)]);
        let pv = disparity_p_values(&p);
        assert_eq!(pv[0].1, 1.0);
        assert!((pv[0].0 - 0.04).abs() < 1e-15 && (pv[1].0 - 0.81).abs() < 1e-15);
        assert_eq!(disparity(&p, 0.05), vec![true, false, false]);
        assert_eq!(disparity(&p, 0.04), vec![false, false, false]); // strict
        assert_eq!(disparity(&p, 1.0), vec![true, true, true]);
        assert_eq!(disparity(&p, 0.0), vec![false; 3]);
        // Degree 1 at both ends: never significant.
        let one = problem(2, &[(0, 1, 5.0)]);
        assert_eq!(disparity(&one, 1.0), vec![false]);
    }

    #[test]
    fn share_and_threshold_by_hand() {
        let p = problem(3, &[(0, 1, 5.0), (0, 2, 3.0), (1, 2, 2.0)]);
        assert_eq!(share(&p, 0.5), vec![true, false, false]);
        assert_eq!(share(&p, 0.51), vec![true, true, false]);
        assert_eq!(share(&p, 0.8), vec![true, true, false]);
        assert_eq!(share(&p, 1.0), vec![true; 3]);
        assert_eq!(share(&p, 0.0), vec![false; 3]);
        assert_eq!(threshold(&p, 3.0), vec![true, true, false]);
        assert_eq!(threshold(&p, 0.0), vec![true; 3]);
        assert_eq!(threshold(&p, 6.0), vec![false; 3]);
    }

    #[test]
    fn filters_from_json() {
        let f: Filter = serde_json::from_str(r#"{"kind":"dominant"}"#).unwrap();
        assert_eq!(f, Filter::Dominant {});
        let f: Filter = serde_json::from_str(r#"{"kind":"disparity"}"#).unwrap();
        assert_eq!(
            f,
            Filter::Disparity {
                alpha: DEFAULT_ALPHA
            }
        );
        let f: Filter = serde_json::from_str(r#"{"kind":"top_k"}"#).unwrap();
        assert_eq!(f, Filter::TopK { k: None });
        assert!(serde_json::from_str::<Filter>(r#"{"kind":"share"}"#).is_err());
        assert!(serde_json::from_str::<Filter>(r#"{"kind":"nope"}"#).is_err());
        assert!(serde_json::from_str::<Filter>(r#"{"kind":"largest","n":3,"extra":1}"#).is_err());
        assert!(serde_json::from_str::<Filter>(r#"{"kind":"dominant","alpha":1}"#).is_err());
        assert!(Filter::Share { share: 1.5 }.validate().is_err());
        assert!(Filter::Disparity { alpha: f64::NAN }.validate().is_err());
        assert!(Filter::Threshold { min: -1.0 }.validate().is_err());
        assert!(Filter::Largest { n: 0 }.validate().is_ok());
    }
}
