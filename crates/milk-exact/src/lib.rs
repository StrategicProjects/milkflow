//! # Chapter E1 — The optimal skeleton, by mixed-integer programming
//!
//! The pruning of chapter 4 is a greedy heuristic for a fixed-charge
//! network design problem (plan, section 5.3). This crate states that
//! problem exactly and hands it to Xingó, to *measure* the heuristic.
//!
//! ## Model
//!
//! Candidate edges `e ∈ E` (the start skeleton), each with two arcs; design
//! pairs `p = (o, d)` with weights `f̂_p` that add up to 1; `mu ≥ 0`.
//!
//! ```text
//! min   Σ_e len(e)·y_e  +  mu · Σ_p f̂_p · Σ_a len(a)·x_pa
//! s.t.  Σ_{a out of v} x_pa − Σ_{a into v} x_pa = [v = o_p] − [v = d_p]   ∀ p, v
//!       x_pa ≤ y_e(a)                                                     ∀ p, a
//!       y_e ∈ {0, 1},   0 ≤ x_pa ≤ 1
//! ```
//!
//! The `x` are continuous on purpose: with `y` fixed, the rest is one
//! shortest-path problem per pair, whose linear program has an integral
//! optimum. So the optimum of this model is the optimum of the problem with
//! indivisible paths, with far fewer integer variables. (A stretch limit
//! per pair would break this and is not modelled.)
//!
//! Design pairs with no path in the start skeleton are left out, as the
//! heuristic does.
//!
//! ## What is reported
//!
//! The solver's status, incumbent and bound, and the skeleton read from
//! `y`, whose objective is recomputed by `milkflow::skeleton::objective`: the
//! value used in every comparison is that one, not the solver's.

use milkflow::model::{Problem, Skeleton};
use milkflow::route;
use std::time::Duration;
use xingo_core::{Col, Model, Sense, Status, VarType};
use xingo_mip::MipOptions;

/// The outcome of the exact model.
#[derive(Debug, Clone)]
pub struct Exact {
    pub status: Status,
    /// The solver's incumbent value and its proven bound.
    pub obj: f64,
    pub bound: f64,
    /// The skeleton of the incumbent, when there is one.
    pub skeleton: Option<Skeleton>,
    pub cols: usize,
    pub rows: usize,
}

/// Solve the model for the design pairs of `problem` over the edges of
/// `start`. `warm` is a skeleton to start from (the heuristic's).
pub fn optimal_skeleton(
    problem: &Problem,
    design: &[bool],
    start: &Skeleton,
    mu: f64,
    warm: Option<&Skeleton>,
    time_limit: Duration,
) -> Result<Exact, String> {
    let n = problem.places.len();
    let m = start.edges.len();
    let len: Vec<f64> = start.edges.iter().map(|&(a, b)| problem.dist(a, b)).collect();

    // The design pairs that the start skeleton connects, and their weights.
    let everything = route::route(problem, start, design);
    let pairs: Vec<usize> = (0..problem.pairs.len()).filter(|&p| design[p] && everything.paths[p].is_some()).collect();
    let total: f64 = (0..problem.pairs.len()).filter(|&p| design[p]).map(|p| problem.pairs[p].value).sum();

    let mut b = Model::builder(Sense::Minimize);
    let none = std::iter::empty();
    let y: Vec<Col> = (0..m).map(|e| b.add_col(len[e], 0.0, 1.0, VarType::Binary, none.clone())).collect();
    // x[k][2e] travels a → b on edge e = (a, b); x[k][2e + 1] travels b → a.
    let mut x: Vec<Vec<Col>> = Vec::with_capacity(pairs.len());
    for &p in &pairs {
        let w = mu * problem.pairs[p].value / total;
        x.push((0..2 * m).map(|a| b.add_col(w * len[a / 2], 0.0, 1.0, VarType::Continuous, none.clone())).collect());
    }
    for (k, &p) in pairs.iter().enumerate() {
        let pair = problem.pairs[p];
        for v in 0..n as u32 {
            let mut row = Vec::new();
            for (e, &(a, c)) in start.edges.iter().enumerate() {
                if a == v {
                    row.push((x[k][2 * e], 1.0));
                    row.push((x[k][2 * e + 1], -1.0));
                } else if c == v {
                    row.push((x[k][2 * e], -1.0));
                    row.push((x[k][2 * e + 1], 1.0));
                }
            }
            let rhs = f64::from(u8::from(v == pair.o)) - f64::from(u8::from(v == pair.d));
            b.add_row(rhs, rhs, row);
        }
        for a in 0..2 * m {
            b.add_row(f64::NEG_INFINITY, 0.0, [(x[k][a], 1.0), (y[a / 2], -1.0)]);
        }
    }
    let (cols, rows) = (b.n_cols(), b.n_rows());
    let model = b.build().map_err(|e| format!("{e:?}"))?;

    let mut opts = MipOptions { time_limit: Some(time_limit), ..Default::default() };
    if let Some(w) = warm {
        // Integers given, continuous left to the solver (NaN).
        let mut point = vec![f64::NAN; cols];
        for (e, edge) in start.edges.iter().enumerate() {
            point[e] = f64::from(u8::from(w.edges.binary_search(edge).is_ok()));
        }
        opts.start = Some(point);
    }
    let sol = xingo_mip::solve(&model, &opts);
    let skeleton = (sol.x.len() == cols).then(|| Skeleton {
        edges: start.edges.iter().enumerate().filter(|(e, _)| sol.x[*e] > 0.5).map(|(_, edge)| *edge).collect(),
    });
    Ok(Exact { status: sol.status, obj: sol.obj, bound: sol.bound, skeleton, cols, rows })
}
