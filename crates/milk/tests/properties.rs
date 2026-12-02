//! Properties of the whole pipeline on random instances (plan, sections 5.5,
//! 6 "Reprodutibilidade" and 8), from 2 to 60 places.
//!
//! Every instance is drawn from a seeded generator, so a failure names the
//! seed that reproduces it.

mod common;

use common::*;
use milkflow::model::Input;
use milkflow::{route, skeleton};

/// A random instance of `n` places; with `groups`, about half of the nodes
/// belong to one of four groups. Integer values, so that every sum is exact.
fn instance(seed: u64, n: usize, groups: bool) -> Input {
    let mut rng = Rng(seed);
    let density = [0.05, 0.2, 0.5, 0.9][rng.below(4) as usize];
    let side = [30, 1000, 100_000][rng.below(3) as usize];
    let mut i = random_input(&mut rng, n, side, density);
    if groups {
        for nd in &mut i.nodes {
            if rng.below(2) == 0 {
                nd.group = Some(format!("G{}", rng.below(4)));
            }
        }
    }
    i
}

fn sizes() -> impl Iterator<Item = (u64, usize)> {
    // (seed, places): small ones often, two of each of 40 and 60.
    (0..24u64).map(|k| {
        (
            1000 + k,
            [2, 3, 4, 5, 7, 10, 15, 25, 40, 60][(k % 10) as usize],
        )
    })
}

/// The option sets the properties are checked under.
fn option_sets() -> Vec<Opts> {
    vec![
        Opts::default(),
        Opts {
            group: true,
            ..Opts::default()
        },
        Opts {
            k: 1,
            represent_all: false,
            keep_connected: false,
            mu: 10.0,
            ..Opts::default()
        },
        Opts {
            k: 2,
            mu: 1.0,
            max_stretch: Some(1.4),
            ..Opts::default()
        },
        Opts {
            k: 0,
            mu: 0.5,
            keep_connected: false,
            ..Opts::default()
        },
    ]
}

/// Plan, section 5.5 (iii): for every set S of places, the oriented balance
/// of the loads across the cut equals that of the routed pairs crossing it.
fn cut_identity(out: &Outcome, rng: &mut Rng, trials: usize) {
    let (p, s, r) = (&out.problem, &out.skeleton, &out.routing);
    let n = p.places.len();
    for t in 0..trials {
        // Random sets, and also every singleton (the node balance).
        let inside: Vec<bool> = if t < n {
            (0..n).map(|v| v == t).collect()
        } else {
            (0..n).map(|_| rng.below(2) == 1).collect()
        };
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
            if path.is_some() {
                match (inside[q.o as usize], inside[q.d as usize]) {
                    (true, false) => by_pairs += q.value,
                    (false, true) => by_pairs -= q.value,
                    _ => {}
                }
            }
        }
        assert!(
            (by_loads - by_pairs).abs() <= 1e-9 * p.total.max(1.0),
            "cut: {by_loads} vs {by_pairs}"
        );
    }
}

#[test]
fn accounting_sizes_residuals_and_the_cut_identity() {
    let mut rng = Rng(77);
    for (seed, n) in sizes() {
        for (g, o) in option_sets().into_iter().enumerate() {
            let i = instance(seed, n, o.group);
            let name = format!("seed {seed}, n {n}, options #{g}");
            let out = run_checked(&name, &i, &o);
            let (p, f) = (&out.problem, &out.spec);
            cut_identity(&out, &mut rng, p.places.len() + 20);

            // size = routed volume that starts or ends at the place; the
            // residuals = the volume that does and is not routed.
            let m = p.places.len();
            let (mut size, mut res_out, mut res_in) = (vec![0.0; m], vec![0.0; m], vec![0.0; m]);
            for (k, q) in p.pairs.iter().enumerate() {
                let (o_, d_) = (q.o as usize, q.d as usize);
                if out.routing.paths[k].is_some() {
                    size[o_] += q.value;
                    size[d_] += q.value;
                } else {
                    res_out[o_] += q.value;
                    res_in[d_] += q.value;
                }
            }
            for (v, nd) in f.nodes.iter().enumerate() {
                assert_eq!(nd.size, size[v], "{name}: size of {}", nd.id);
                assert_eq!(
                    nd.residual_out, res_out[v],
                    "{name}: residual_out of {}",
                    nd.id
                );
                assert_eq!(
                    nd.residual_in, res_in[v],
                    "{name}: residual_in of {}",
                    nd.id
                );
                assert_eq!(nd.internal, p.places[v].internal);
                assert!(nd.size >= 0.0 && nd.residual_in >= 0.0 && nd.residual_out >= 0.0);
            }
            let a = f.meta.accounting;
            let sum_size: f64 = f.nodes.iter().map(|nd| nd.size).sum();
            assert!(
                (sum_size - 2.0 * a.routed).abs() <= 1e-9 * a.total.max(1.0),
                "{name}: Σ size ≠ 2 routed"
            );
            let not_routed = a.filtered + a.unroutable;
            let (sum_out, sum_in): (f64, f64) = (
                f.nodes.iter().map(|nd| nd.residual_out).sum(),
                f.nodes.iter().map(|nd| nd.residual_in).sum(),
            );
            assert!(
                (sum_out - not_routed).abs() <= 1e-9 * a.total.max(1.0),
                "{name}: Σ residual_out"
            );
            assert!(
                (sum_in - not_routed).abs() <= 1e-9 * a.total.max(1.0),
                "{name}: Σ residual_in"
            );
            let internal: f64 = f.nodes.iter().map(|nd| nd.internal).sum();
            assert!((internal - a.internal).abs() <= 1e-9 * a.total.max(1.0));

            // The segments are exactly the skeleton edges with load.
            let loaded = out
                .routing
                .load
                .iter()
                .filter(|l| l[0] + l[1] > 0.0)
                .count();
            assert_eq!(f.segments.len(), loaded, "{name}");
            for g in &f.segments {
                let e = out
                    .skeleton
                    .edges
                    .binary_search(&(g.a, g.b))
                    .expect("a segment is a skeleton edge");
                assert_eq!([g.flow_ab, g.flow_ba], out.routing.load[e]);
            }
            // Coverage per place lies in [0, 1].
            let mt = &f.meta.metrics;
            assert!(
                (0.0..=1.0).contains(&mt.place_coverage_min)
                    && mt.place_coverage_min <= mt.place_coverage_median
            );
            assert!(
                mt.stretch_max == 0.0 || mt.stretch_max >= 1.0 - 1e-12,
                "{name}: stretch below 1"
            );
        }
    }
}

#[test]
fn pruning_guarantees_of_chapter_four() {
    for (seed, n) in sizes() {
        for o in option_sets().into_iter().filter(|o| !o.user_skeleton) {
            let i = instance(seed, n, o.group);
            let name = format!("seed {seed}, n {n}, {o:?}");
            let out = run_light_checked(&name, &i, &o);
            let (p, start, s) = (&out.problem, out.start.as_ref().unwrap(), &out.skeleton);
            let design = &out.design;
            // Plane start (integer coordinates without groups: exact test).
            if !o.group {
                assert_eq!(
                    crossings(p, start),
                    0,
                    "{name}: the Delaunay start crosses itself"
                );
            }
            // J never increases (the weight is the one `prune` received).
            let mu = o.mu * skeleton::reference_scale(p, design, start);
            let (j0, j1) = (
                skeleton::objective(p, design, start, mu),
                skeleton::objective(p, design, s, mu),
            );
            assert!(
                j1 <= j0 * (1.0 + 1e-9) || !j0.is_finite(),
                "{name}: J {j0} → {j1}"
            );
            // Every design pair connected in the start stays connected, and
            // the stretch rule holds.
            let before = route::route(p, start, design);
            let after = route::route(p, s, design);
            for (k, q) in p.pairs.iter().enumerate() {
                if !design[k] {
                    continue;
                }
                let (Some(b), a) = (&before.paths[k], &after.paths[k]) else {
                    continue;
                };
                let a = a
                    .as_ref()
                    .unwrap_or_else(|| panic!("{name}: design pair {q:?} disconnected"));
                if let Some(t) = o.max_stretch {
                    let (lb, la) = (route::path_length(p, b), route::path_length(p, a));
                    assert!(
                        la <= t * p.dist(q.o, q.d) || la <= lb,
                        "{name}: stretch rule broken for {q:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn keep_connected_routes_every_pair_on_a_delaunay_start() {
    for (seed, n) in sizes() {
        for group in [false, true] {
            let i = instance(seed, n, group);
            for k in [1, 3] {
                let o = Opts {
                    group,
                    k,
                    mu: 20.0,
                    ..Opts::default()
                };
                let out = run_light_checked(&format!("seed {seed}"), &i, &o);
                // The Delaunay start is connected; the guard keeps it so.
                let a = out.spec.meta.accounting;
                assert_eq!(
                    a.unroutable, 0.0,
                    "seed {seed}, n {n}, group {group}, k {k}: {a:?}"
                );
                assert_eq!(a.pairs_routed, a.pairs);
            }
        }
    }
}

/// Plan, section 6, level 1 ("entrada canônica"): permuting the nodes, the
/// flows and the user skeleton does not change a single byte of the spec
/// nor of the SVG. Integer values here (exact sums); see the next test for
/// fractional ones.
#[test]
fn permuting_the_input_changes_nothing() {
    let mut rng = Rng(5150);
    for (seed, n) in sizes() {
        for o in [
            Opts::default(),
            Opts {
                group: true,
                k: 1,
                ..Opts::default()
            },
            Opts {
                user_skeleton: true,
                ..Opts::default()
            },
        ] {
            let mut i = instance(seed, n, o.group);
            // Duplicate pairs and self flows, so that the sums are exercised.
            let extra: Vec<_> = i.flows.iter().step_by(3).cloned().collect();
            i.flows.extend(extra);
            if let Some(nd) = i.nodes.first() {
                i.flows.push(flow(&nd.id, &nd.id, 7.0));
            }
            i.skeleton = Some(chain_skeleton(&i));
            let base = run_checked("permutation base", &i, &o);
            for _ in 0..3 {
                let mut j = i.clone();
                rng.shuffle(&mut j.nodes);
                rng.shuffle(&mut j.flows);
                if let Some(sk) = &mut j.skeleton {
                    rng.shuffle(sk);
                    for e in sk.iter_mut() {
                        if rng.below(2) == 0 {
                            e.swap(0, 1);
                        }
                    }
                }
                let other = run_checked("permuted", &j, &o);
                assert_eq!(
                    base.json, other.json,
                    "seed {seed}, n {n}, {o:?}: spec changed under permutation"
                );
                assert_eq!(
                    base.svg, other.svg,
                    "seed {seed}, n {n}, {o:?}: SVG changed under permutation"
                );
                assert_eq!(base.svg_all, other.svg_all);
            }
        }
    }
}

/// The same with fractional values: floating-point sums depend on the order
/// of the terms, and `problem::build` adds the flows in input order.
#[test]
fn permuting_fractional_input_changes_nothing() {
    let mut rng = Rng(99);
    let mut failures = Vec::new();
    for (seed, n) in sizes().filter(|(_, n)| *n >= 5) {
        for group in [false, true] {
            let mut i = instance(seed, n, group);
            for f in &mut i.flows {
                f.value = f.value / 7.0 + 0.1;
            }
            let extra: Vec<_> = i.flows.iter().step_by(2).cloned().collect();
            i.flows.extend(extra);
            let o = Opts {
                group,
                ..Opts::default()
            };
            let base = run_checked("fractional base", &i, &o);
            let mut j = i.clone();
            rng.shuffle(&mut j.nodes);
            rng.shuffle(&mut j.flows);
            let other = run_checked("fractional permuted", &j, &o);
            if base.json != other.json {
                failures.push(format!("seed {seed}, n {n}, group {group}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "spec changed under permutation in {} cases: {failures:?}",
        failures.len()
    );
}

/// The same with categories (the lines mode, chapter 11): categories,
/// flows without category, duplicates, fractional values, merged
/// categories, the schematic drawing; through `pipeline::run_json`, so that
/// the lines, the legend and the order of the lines are all compared.
#[test]
fn permuting_an_input_with_categories_changes_nothing() {
    fn text(i: &Input) -> String {
        serde_json::to_string(&serde_json::json!({
            "nodes": i.nodes.iter().map(|n| serde_json::json!({"id": n.id, "x": n.x, "y": n.y, "group": n.group})).collect::<Vec<_>>(),
            "flows": i.flows.iter().map(|f| serde_json::json!({
                "origin": f.origin, "destination": f.destination, "value": f.value, "category": f.category,
            })).collect::<Vec<_>>(),
        }))
        .unwrap()
    }
    let mut rng = Rng(4242);
    for (seed, n) in sizes().filter(|(_, n)| (4..=25).contains(n)) {
        let mut i = instance(seed, n, seed % 2 == 0);
        for f in &mut i.flows {
            let c = rng.below(7);
            f.category = (c < 6).then(|| format!("cat{c}"));
            if seed % 3 == 0 {
                f.value = f.value / 7.0 + 0.1;
            }
        }
        let extra: Vec<_> = i.flows.iter().step_by(3).cloned().collect();
        i.flows.extend(extra);
        let options = [
            r#"{}"#,
            r#"{"max_categories":3,"k":1,"group":true}"#,
            r#"{"schematic":true}"#,
        ][seed as usize % 3];
        let base = milkflow::pipeline::run_json(&text(&i), options).unwrap();
        let named = i
            .flows
            .iter()
            .any(|f| f.value > 0.0 && f.category.is_some());
        assert_eq!(base.contains("\"line_crossings\""), named, "seed {seed}");
        let mut j = i.clone();
        rng.shuffle(&mut j.nodes);
        rng.shuffle(&mut j.flows);
        assert_eq!(
            base,
            milkflow::pipeline::run_json(&text(&j), options).unwrap(),
            "seed {seed}, n {n}: changed under permutation"
        );
    }
}

#[test]
fn the_same_input_gives_the_same_bytes() {
    for (seed, n) in sizes().step_by(3) {
        let i = instance(seed, n, true);
        for o in option_sets() {
            let (a, b) = (run_checked("once", &i, &o), run_checked("twice", &i, &o));
            assert_eq!(a.json, b.json);
            assert_eq!(a.svg, b.svg);
            assert_eq!(a.svg_same_ink, b.svg_same_ink);
        }
    }
}

/// Does a larger `mu` (more weight on the detour) ever give fewer segments
/// or fewer skeleton edges? Nothing in chapter 4 promises it: the greedy
/// pruning follows a different path for each `mu`. This test measures and
/// reports; it asserts only what *is* promised (more `mu` never makes the
/// result's own objective worse than the start's).
#[test]
fn larger_mu_and_the_number_of_segments() {
    let mus = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 64.0];
    let (mut runs, mut drops_edges, mut drops_segments) = (0, Vec::new(), Vec::new());
    for (seed, n) in (0..40u64).map(|k| (3000 + k, 4 + (k as usize % 22))) {
        let i = instance(seed, n, false);
        for k in [1, 3] {
            let mut prev: Option<(f64, usize, usize)> = None;
            for &mu in &mus {
                let out = run_light_checked(
                    "mu sweep",
                    &i,
                    &Opts {
                        k,
                        mu,
                        ..Opts::default()
                    },
                );
                let (edges, segs) = (out.skeleton.edges.len(), out.spec.segments.len());
                if let Some((m0, e0, s0)) = prev {
                    if edges < e0 {
                        drops_edges.push(format!(
                            "seed {seed} n {n} k {k}: mu {m0}→{mu}: edges {e0}→{edges}"
                        ));
                    }
                    if segs < s0 {
                        drops_segments.push(format!(
                            "seed {seed} n {n} k {k}: mu {m0}→{mu}: segments {s0}→{segs}"
                        ));
                    }
                }
                prev = Some((mu, edges, segs));
                runs += 1;
            }
        }
    }
    eprintln!(
        "mu sweep: {runs} runs; skeleton edges fell {} times, segments fell {} times when mu grew",
        drops_edges.len(),
        drops_segments.len()
    );
    for d in drops_edges.iter().chain(&drops_segments).take(12) {
        eprintln!("  {d}");
    }
}
