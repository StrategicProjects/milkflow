//! The lines mode (chapters 2, 5, 6, 8 and 11): categories in the problem,
//! loads and lines by category, and the order of the lines across the
//! corridors.
//!
//! Hand-made cases fix the definition of a crossing; random tiny instances
//! compare the heuristic with the exhaustive optimum (the rate and the
//! worst case are printed: `cargo test --test lines -- --nocapture`).

mod common;

use common::*;
use milkflow::flowmodel::CategoryTurn;
use milkflow::lanes;
use milkflow::model::{
    Accounting, FlowSpec, Input, Legend, LegendCategory, Meta, Metrics, OTHER, SpecLine, SpecNode,
    SpecSegment,
};
use milkflow::pipeline::{self, Options};
use milkflow::{problem, spec};
use std::time::Instant;

fn cat(o: &str, d: &str, value: f64, c: Option<&str>) -> milkflow::model::InFlow {
    milkflow::model::InFlow {
        category: c.map(Into::into),
        ..flow(o, d, value)
    }
}

/// A random input whose flows have one of `k` categories (`c0`, `c1`, …),
/// some without category when `some_none`.
fn categorized(seed: u64, n: usize, k: u64, some_none: bool) -> Input {
    let mut rng = Rng(seed);
    let density = [0.2, 0.5, 0.9][rng.below(3) as usize];
    let mut i = random_input(&mut rng, n, 1000, density);
    for f in &mut i.flows {
        let c = rng.below(k + u64::from(some_none));
        f.category = (c < k).then(|| format!("c{c}"));
    }
    i
}

// ---------------------------------------------------------------------------
// Chapter 2: categories in the problem
// ---------------------------------------------------------------------------

#[test]
fn category_values_add_up_to_the_pair_exactly() {
    let i = input(
        vec![
            node("a", 0.0, 0.0),
            node("b", 10.0, 0.0),
            node("c", 5.0, 8.0),
        ],
        vec![
            cat("a", "b", 0.1, Some("bus")),
            cat("a", "b", 0.2, Some("car")),
            cat("a", "b", 0.7, None),
            cat("a", "b", 0.3, Some("bus")),
            cat("b", "c", 2.0, Some("car")),
            cat("a", "a", 5.0, Some("bus")),
            cat("c", "a", 0.0, Some("walk")),
        ],
    );
    let (p, c) = problem::build_categorized(&i, false, 8).unwrap();
    let c = c.expect("categories");
    // `walk` has no volume; the flow without category is `other`, last.
    assert_eq!(c.ids, vec!["bus".to_string(), "car".into(), OTHER.into()]);
    assert_eq!(c.labels[2], "other");
    assert_eq!(c.values[0], vec![(0, 0.1 + 0.3), (1, 0.2), (2, 0.7)]);
    assert_eq!(p.pairs[0].value, 0.1 + 0.3 + 0.2 + 0.7);
    assert_eq!(c.volume, vec![5.0 + 0.1 + 0.3, 0.2 + 2.0, 0.7]);
    assert!(problem::check_categories(&p, &c));
    // Without categories in the input: none, and the same problem as `build`.
    let plain = input(
        i.nodes.clone(),
        i.flows
            .iter()
            .map(|f| flow(&f.origin, &f.destination, f.value))
            .collect(),
    );
    let (q, none) = problem::build_categorized(&plain, false, 8).unwrap();
    assert!(none.is_none());
    assert_eq!(q.pairs, problem::build(&plain, false).unwrap().pairs);
}

#[test]
fn too_many_categories_are_merged_into_other() {
    let nodes = vec![node("a", 0.0, 0.0), node("b", 10.0, 0.0)];
    // Volumes: c0 1, c1 2, …, c9 10; `none` 0.5 without category.
    let mut flows: Vec<_> = (0..10)
        .map(|k| cat("a", "b", (k + 1) as f64, Some(&format!("c{k}"))))
        .collect();
    flows.push(cat("b", "a", 0.5, None));
    let (p, c) =
        problem::build_categorized(&input(nodes.clone(), flows.clone()), false, 4).unwrap();
    let c = c.unwrap();
    // The 3 largest named categories stay, the rest goes to `other`.
    assert_eq!(
        c.ids,
        vec!["c7".to_string(), "c8".into(), "c9".into(), OTHER.into()]
    );
    assert_eq!(
        c.merged,
        (0..7).map(|k| format!("c{k}")).collect::<Vec<_>>()
    );
    assert_eq!(c.volume[3], 1.0 + 2.0 + 3.0 + 4.0 + 5.0 + 6.0 + 7.0 + 0.5);
    assert!(
        p.warnings.iter().any(|w| w.contains("merged into `other`")),
        "{:?}",
        p.warnings
    );
    assert!(problem::check_categories(&p, &c));
    // Exactly at the limit: nothing merged, no warning.
    let (p, c) =
        problem::build_categorized(&input(nodes.clone(), flows.clone()), false, 11).unwrap();
    assert_eq!(c.unwrap().len(), 11);
    assert!(p.warnings.is_empty());
    // Ties in volume: the smaller id stays.
    let tie = vec![
        cat("a", "b", 1.0, Some("y")),
        cat("a", "b", 1.0, Some("x")),
        cat("a", "b", 1.0, Some("z")),
    ];
    let (_, c) = problem::build_categorized(&input(nodes, tie), false, 2).unwrap();
    assert_eq!(c.unwrap().ids, vec!["x".to_string(), OTHER.into()]);
}

#[test]
fn categories_survive_grouping_and_permutation() {
    let mut rng = Rng(42);
    for seed in 0..20 {
        let mut i = categorized(seed, 12, 5, true);
        for (k, nd) in i.nodes.iter_mut().enumerate() {
            if k % 3 == 0 {
                nd.group = Some(format!("G{}", k % 2));
            }
        }
        for f in &mut i.flows {
            f.value = f.value / 7.0 + 0.1;
        }
        let (p, c) = problem::build_categorized(&i, true, 4).unwrap();
        let c = c.unwrap();
        assert!(problem::check_categories(&p, &c));
        let mut j = i.clone();
        rng.shuffle(&mut j.nodes);
        rng.shuffle(&mut j.flows);
        let (q, d) = problem::build_categorized(&j, true, 4).unwrap();
        assert_eq!(p.pairs, q.pairs);
        assert_eq!(Some(c), d);
    }
}

// ---------------------------------------------------------------------------
// Chapters 5, 6, 8: loads, lines, legend, turns
// ---------------------------------------------------------------------------

fn opts() -> Options {
    Options::default()
}

#[test]
fn lines_add_up_to_the_segments_and_the_legend_to_the_routed_volume() {
    for seed in 0..30 {
        let n = [3, 5, 8, 15, 30][seed as usize % 5];
        let mut i = categorized(100 + seed, n, 1 + seed % 9, seed % 2 == 0);
        if seed % 3 == 0 {
            for f in &mut i.flows {
                f.value = f.value / 3.0 + 0.01;
            }
        }
        for o in [
            opts(),
            Options {
                k: 1,
                represent: pipeline::Represent::Design,
                ..opts()
            },
            Options {
                max_categories: 3,
                ..opts()
            },
        ] {
            let run = pipeline::run(&i, &o).unwrap();
            let s = &run.spec;
            spec::check_lines(s).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
            let named = i
                .flows
                .iter()
                .any(|f| f.value > 0.0 && f.category.is_some());
            assert_eq!(run.categories.is_some(), named, "seed {seed}");
            if !named {
                assert!(s.legend.categories.is_empty() && s.meta.metrics.line_crossings.is_none());
                continue;
            }
            assert!(!s.legend.categories.is_empty());
            assert!(s.legend.categories.len() <= o.max_categories);
            assert!(s.segments.iter().all(|g| !g.lines.is_empty()));
            assert!(s.meta.metrics.line_crossings.is_some());
            // Per category, the cut identity of the plan (5.5 iii) on the
            // singletons: what leaves a place minus what enters it.
            let cats = run.categories.as_ref().unwrap();
            for c in 0..cats.len() as u32 {
                let mut bal = vec![0.0f64; s.nodes.len()];
                for g in &s.segments {
                    if let Some(l) = g.lines.iter().find(|l| l.category == c) {
                        bal[g.a as usize] += l.flow_ab - l.flow_ba;
                        bal[g.b as usize] += l.flow_ba - l.flow_ab;
                    }
                }
                let mut want = vec![0.0f64; s.nodes.len()];
                for (p, list) in cats.values.iter().enumerate() {
                    if run.routing.paths[p].is_some() {
                        let q = run.problem.pairs[p];
                        let v = list.iter().find(|x| x.0 == c).map_or(0.0, |x| x.1);
                        want[q.o as usize] += v;
                        want[q.d as usize] -= v;
                    }
                }
                for (x, y) in bal.iter().zip(&want) {
                    assert!(
                        (x - y).abs() <= 1e-9 * run.problem.total.max(1.0),
                        "seed {seed}, category {c}"
                    );
                }
            }
            // Turns by category add up to the turns.
            for t in &run.turns {
                let sum: f64 = run
                    .category_turns
                    .iter()
                    .filter(|u| (u.node, u.a, u.b) == (t.node, t.a, t.b))
                    .map(|u| u.flow)
                    .sum();
                assert!((sum - t.flow).abs() <= 1e-9 * t.flow.max(1.0));
            }
            // At each end of each line, what it stops there and what turns
            // through there add up to what it carries (invariant (T) by
            // category), and it continues where some of it turns.
            for g in &s.segments {
                for l in &g.lines {
                    let all = l.flow_ab + l.flow_ba;
                    for (v, other, ends, next) in [
                        (g.a, g.b, l.ends_a, &l.next_a),
                        (g.b, g.a, l.ends_b, &l.next_b),
                    ] {
                        let through: f64 = run
                            .category_turns
                            .iter()
                            .filter(|u| {
                                u.node == v
                                    && u.category == l.category
                                    && (u.a == other || u.b == other)
                            })
                            .map(|u| u.flow)
                            .sum();
                        assert!(
                            (ends + through - all).abs() <= 1e-9 * all.max(1.0),
                            "seed {seed}: {ends} + {through} vs {all}"
                        );
                        assert_eq!(through > 0.0, !next.is_empty(), "seed {seed}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_line_can_stop_at_a_hub_and_go_on() {
    // a — b — c in a row: bus from a to c passes b; bus from a to b stops
    // there; car only passes.
    let i = input(
        vec![
            node("a", 0.0, 0.0),
            node("b", 10.0, 0.0),
            node("c", 20.0, 0.0),
        ],
        vec![
            cat("a", "c", 5.0, Some("bus")),
            cat("a", "b", 3.0, Some("bus")),
            cat("a", "c", 2.0, Some("car")),
        ],
    );
    let run = pipeline::run(&i, &Options { k: 0, ..opts() }).unwrap();
    let s = &run.spec;
    spec::check_lines(s).unwrap();
    let b = s.nodes.iter().position(|n| n.id == "b").unwrap() as u32;
    let ab = s
        .segments
        .iter()
        .find(|g| (g.a == b || g.b == b) && g.lines.len() == 2)
        .expect("the segment a–b");
    let bus = s
        .legend
        .categories
        .iter()
        .position(|c| c.id == "bus")
        .unwrap() as u32;
    let at_b = |l: &milkflow::model::SpecLine| {
        if ab.b == b {
            (l.ends_b, l.next_b.len())
        } else {
            (l.ends_a, l.next_a.len())
        }
    };
    for l in &ab.lines {
        let (ends, next) = at_b(l);
        assert_eq!(next, 1, "{l:?}");
        if l.category == bus {
            assert_eq!(ends, 3.0);
        } else {
            assert_eq!(ends, 0.0);
        }
    }
    // In the JSON only the stopping volume shows, where there is one.
    let json = serde_json::to_string(s).unwrap();
    assert!(json.contains("\"ends_a\":") || json.contains("\"ends_b\":"));
    // The figure: the bus gets a branch into b besides its connector; the
    // car, all through, does not.
    let st = Style::fitted(s, &run.style);
    let sc = svg::scene(s, &st);
    let ends: Vec<_> = sc.line_ends().iter().filter(|e| e.node == b).collect();
    assert!(ends.iter().any(|e| e.cat == bus));
    assert!(ends.iter().all(|e| e.cat == bus));
    let d = sc.discs()[b as usize].as_ref().unwrap();
    for e in ends {
        let q = e.pts[e.pts.len() - 1];
        assert!((q.0 - d.x).abs() < 1e-9 && (q.1 - d.y).abs() < 1e-9);
    }
    assert!(sc.links().iter().any(|l| l.node == b && l.cat == bus));
}

#[test]
fn without_categories_or_with_lines_off_nothing_changes() {
    for seed in 0..12 {
        let i = categorized(200 + seed, 6 + seed as usize * 3, 4, true);
        let plain = input(
            i.nodes.clone(),
            i.flows
                .iter()
                .map(|f| flow(&f.origin, &f.destination, f.value))
                .collect(),
        );
        let text = |x: &Input| {
            serde_json::to_string(&serde_json::json!({
            "nodes": x.nodes.iter().map(|n| serde_json::json!({"id": n.id, "x": n.x, "y": n.y})).collect::<Vec<_>>(),
            "flows": x.flows.iter().map(|f| serde_json::json!({"origin": f.origin, "destination": f.destination, "value": f.value, "category": f.category})).collect::<Vec<_>>(),
        })).unwrap()
        };
        let base = pipeline::run_json(&text(&plain), r#"{"lines":"off"}"#).unwrap();
        assert_eq!(
            base,
            pipeline::run_json(&text(&plain), "").unwrap(),
            "auto without categories"
        );
        assert_eq!(
            base,
            pipeline::run_json(&text(&i), r#"{"lines":"off"}"#).unwrap(),
            "categories with lines off"
        );
        assert!(
            !base.contains("\"lines\"")
                && !base.contains("\"categories\"")
                && !base.contains("line_crossings")
        );
        let with = pipeline::run_json(&text(&i), "").unwrap();
        assert!(
            with.contains("\"lines\":[")
                && with.contains("\"categories\":[")
                && with.contains("line_crossings")
        );
    }
}

// ---------------------------------------------------------------------------
// Chapter 11: crossings, by hand
// ---------------------------------------------------------------------------

/// A spec of `nodes` (positions), `segs` (`a`, `b`, categories left to right
/// from `a`) and `k` categories.
fn mk(nodes: &[(f64, f64)], segs: &[(u32, u32, &[u32])], k: u32) -> FlowSpec {
    let nodes: Vec<SpecNode> = nodes
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| SpecNode {
            id: format!("n{i}"),
            kind: "place",
            geo: [x, y],
            pos: [x, y],
            size: 0.0,
            internal: 0.0,
            residual_out: 0.0,
            residual_in: 0.0,
            label: format!("n{i}"),
            members: 1,
        })
        .collect();
    let segments = segs
        .iter()
        .enumerate()
        .map(|(id, &(a, b, cats))| SpecSegment {
            id: id as u32,
            a,
            b,
            path: vec![nodes[a as usize].pos, nodes[b as usize].pos],
            flow_ab: cats.len() as f64,
            flow_ba: 0.0,
            class: 0,
            lines: cats
                .iter()
                .map(|&category| SpecLine {
                    category,
                    flow_ab: 1.0,
                    flow_ba: 0.0,
                    next_a: vec![],
                    next_b: vec![],
                    ends_a: 0.0,
                    ends_b: 0.0,
                })
                .collect(),
        })
        .collect();
    FlowSpec {
        version: "test",
        crs: None,
        units: None,
        meta: Meta {
            params: serde_json::Value::Null,
            accounting: Accounting::default(),
            metrics: Metrics::default(),
            warnings: vec![],
            aggregation: None,
        },
        nodes,
        segments,
        legend: Legend {
            width_classes: vec![],
            categories: (0..k)
                .map(|c| LegendCategory {
                    id: format!("c{c}"),
                    label: format!("c{c}"),
                    total: 0.0,
                })
                .collect(),
        },
        boundary: vec![],
    }
}

/// `spec` with the continuations of `turns`.
fn wired(mut spec: FlowSpec, turns: &[CategoryTurn]) -> FlowSpec {
    lanes::connect(&mut spec, turns);
    spec::check_lines(&spec).unwrap();
    spec
}

/// Category `c` continues through `node` between its neighbours `x`, `y`.
fn turn(node: u32, x: u32, y: u32, c: u32) -> CategoryTurn {
    CategoryTurn {
        node,
        a: x.min(y),
        b: x.max(y),
        category: c,
        flow: 1.0,
    }
}

fn with_order(spec: &FlowSpec, seg: usize, order: &[u32]) -> FlowSpec {
    let mut s = spec.clone();
    let mut o: Vec<Vec<u32>> = s
        .segments
        .iter()
        .map(|g| g.lines.iter().map(|l| l.category).collect())
        .collect();
    o[seg] = order.to_vec();
    lanes::reorder(&mut s, &o);
    s
}

#[test]
fn two_lines_that_must_cross() {
    // A cross: centre 0, west 1, east 2, north 3, south 4. Line 0 goes
    // west–east, line 1 north–south: one crossing whatever the order.
    let s = mk(
        &[(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, -1.0)],
        &[(0, 1, &[0]), (0, 2, &[0]), (0, 3, &[1]), (0, 4, &[1])],
        2,
    );
    let t = [turn(0, 1, 2, 0), turn(0, 3, 4, 1)];
    let s = wired(s, &t);
    assert_eq!(lanes::count_crossings(&s), 1);
    assert_eq!(lanes::optimum(&s, 1000).unwrap().1, 1);
    let mut h = s.clone();
    assert_eq!(lanes::apply(&mut h), 1);
    assert_eq!(h.meta.metrics.line_crossings, Some(1));
}

#[test]
fn two_lines_along_the_same_segments_keep_their_order() {
    // A straight line 1 — 0 — 2 (west, centre, east), both lines through.
    // Segments (0, 1) and (0, 2) both start at the centre: for a traveller
    // from 0, segment (0, 1) runs west and (0, 2) east. Left of west is
    // south, left of east is north: line 0 on the south side all along is
    // `[0, 1]` on (0, 1) and `[1, 0]` on (0, 2).
    let s = mk(
        &[(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0)],
        &[(0, 1, &[0, 1]), (0, 2, &[1, 0])],
        2,
    );
    let t = [turn(0, 1, 2, 0), turn(0, 1, 2, 1)];
    let s = wired(s, &t);
    assert_eq!(lanes::count_crossings(&s), 0);
    assert_eq!(lanes::count_crossings(&with_order(&s, 1, &[0, 1])), 1);
    // The same with the second segment oriented the other way, (2, 0):
    // a traveller from 2 runs west, so the south side is on the left.
    let s = wired(
        mk(
            &[(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0)],
            &[(0, 1, &[0, 1]), (2, 0, &[0, 1])],
            2,
        ),
        &t,
    );
    assert_eq!(lanes::count_crossings(&s), 0);
    let mut h = with_order(&s, 0, &[1, 0]);
    assert_eq!(lanes::count_crossings(&h), 1);
    assert_eq!(lanes::apply(&mut h), 0);
}

#[test]
fn lines_that_split_leave_on_their_side() {
    // West 1 — centre 0, then line 0 goes north (3) and line 1 south (4).
    // A traveller from 1 to 0 runs east: north is on the left. Segment
    // (1, 0) has a = 1.
    let s = mk(
        &[(0.0, 0.0), (-1.0, 0.0), (0.0, 0.0), (0.0, 1.0), (0.0, -1.0)],
        &[(1, 0, &[0, 1]), (0, 3, &[0]), (0, 4, &[1])],
        2,
    );
    let t = [turn(0, 1, 3, 0), turn(0, 1, 4, 1)];
    let s = wired(s, &t);
    assert_eq!(
        lanes::count_crossings(&s),
        0,
        "line 0 on the north (left) side"
    );
    assert_eq!(lanes::count_crossings(&with_order(&s, 0, &[1, 0])), 1);
    let mut h = with_order(&s, 0, &[1, 0]);
    assert_eq!(lanes::apply(&mut h), 0);
    assert_eq!(
        h.segments[0]
            .lines
            .iter()
            .map(|l| l.category)
            .collect::<Vec<_>>(),
        vec![0, 1]
    );
}

#[test]
fn a_line_that_branches_and_one_that_ends() {
    // Line 0 comes from the west and branches north and east; line 1 comes
    // from the west and ends at the centre. Ends and branches give no
    // crossing by themselves.
    let s = mk(
        &[(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
        &[(1, 0, &[0, 1]), (0, 2, &[0]), (0, 3, &[0])],
        2,
    );
    let t = [turn(0, 1, 2, 0), turn(0, 1, 3, 0)];
    let s = wired(s, &t);
    assert_eq!(lanes::count_crossings(&s), 0);
    assert_eq!(lanes::count_crossings(&with_order(&s, 0, &[1, 0])), 0);
}

#[test]
fn a_cycle() {
    // A square 0 (0,0), 1 (1,0), 2 (1,1), 3 (0,1) with two lines around it
    // and through every corner: concentric, no crossing. Segments in the
    // same direction of travel (0→1→2→3→0) keep the same order.
    let xy = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let segs: [(u32, u32, &[u32]); 4] = [
        (0, 1, &[0, 1]),
        (1, 2, &[0, 1]),
        (2, 3, &[0, 1]),
        (3, 0, &[0, 1]),
    ];
    let s = mk(&xy, &segs, 2);
    let t: Vec<CategoryTurn> = (0..4u32)
        .flat_map(|v| {
            [
                turn(v, (v + 3) % 4, (v + 1) % 4, 0),
                turn(v, (v + 3) % 4, (v + 1) % 4, 1),
            ]
        })
        .collect();
    let s = wired(s, &t);
    assert_eq!(lanes::count_crossings(&s), 0);
    // One segment reversed: the pair swaps at both of its ends.
    let twisted = with_order(&s, 2, &[1, 0]);
    assert_eq!(lanes::count_crossings(&twisted), 2);
    let mut h = twisted.clone();
    assert_eq!(lanes::apply(&mut h), 0);
    // A cycle with a twist the plane forces: a third line crosses the
    // ring at corner 0 (from a node inside to one outside).
    let xy5 = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (0.5, 0.5),
        (-1.0, -1.0),
    ];
    let mut segs5: Vec<(u32, u32, &[u32])> = segs.to_vec();
    segs5.push((0, 4, &[2]));
    segs5.push((0, 5, &[2]));
    let s = mk(&xy5, &segs5, 3);
    let mut t5 = t.clone();
    t5.push(turn(0, 4, 5, 2));
    let s = wired(s, &t5);
    let (_, best) = lanes::optimum(&s, 100_000).unwrap();
    assert_eq!(best, 2, "line 2 crosses both ring lines at corner 0");
    let mut h = s.clone();
    assert_eq!(lanes::apply(&mut h), best);
}

// ---------------------------------------------------------------------------
// Chapter 11: the heuristic against the exhaustive optimum
// ---------------------------------------------------------------------------

/// One family of tiny instances: the pipeline's own (shortest paths on a
/// pruned or dense skeleton), or the same skeletons with random
/// continuations (each category continues through each turn of the
/// routing with probability 1/2: lines that branch and end anywhere).
fn tiny(seed: u64, random_turns: bool) -> Option<(FlowSpec, Vec<CategoryTurn>)> {
    let mut rng = Rng(seed);
    let n = 3 + rng.below(6) as usize; // 3..=8 places
    let k = 2 + rng.below(4); // 2..=5 categories
    let i = categorized(9000 + seed, n, k, false);
    if i.flows.is_empty() {
        return None;
    }
    let o = Options {
        k: (seed % 3) as usize,
        mu: [4.0, 20.0, 0.5][(seed % 3) as usize],
        ..opts()
    };
    let run = pipeline::run(&i, &o).unwrap();
    let mut t = run.category_turns.clone();
    let mut spec = run.spec;
    if random_turns {
        t.retain(|_| rng.below(2) == 0);
        lanes::connect(&mut spec, &t);
    }
    Some((spec, t))
}

#[test]
fn heuristic_against_the_exhaustive_optimum() {
    for random_turns in [false, true] {
        let (mut total, mut optimal, mut worst, mut excess, mut skipped, mut forced) =
            (0, 0, (0u64, 0u64, 0u64), 0u64, 0, 0u64);
        for seed in 0..1000u64 {
            let Some((mut s, _)) = tiny(seed, random_turns) else {
                continue;
            };
            let Some((_, best)) = lanes::optimum(&s, 300_000) else {
                skipped += 1;
                continue;
            };
            assert!(
                lanes::lower_bound(&s) <= best,
                "seed {seed}: the lower bound is above the optimum"
            );
            let got = lanes::apply(&mut s);
            assert_eq!(got, lanes::count_crossings(&s));
            assert!(got >= best, "seed {seed}: below the optimum?");
            forced += lanes::crossings_by_kind(&s).0;
            total += 1;
            if got == best {
                optimal += 1;
            } else {
                excess += got - best;
                if got - best > worst.1 - worst.2 {
                    worst = (seed, got, best);
                }
            }
        }
        println!(
            "lines ({}): heuristic = optimum in {optimal} of {total} tiny instances ({:.1}%); total excess {excess} \
             crossings; worst: seed {} with {} against {}; {forced} forced crossings in all; {skipped} skipped (too many \
             combinations)",
            if random_turns {
                "random continuations"
            } else {
                "pipeline"
            },
            100.0 * optimal as f64 / total as f64,
            worst.0,
            worst.1,
            worst.2
        );
        assert!(total >= 500, "too few instances: {total}");
        assert!(
            optimal * 100 >= total * 97,
            "the heuristic should reach the optimum in at least 97% of the tiny instances"
        );
    }
}

// ---------------------------------------------------------------------------
// Determinism, permutation, schematic, time
// ---------------------------------------------------------------------------

#[test]
fn the_schematic_drawing_keeps_the_order_and_the_crossings() {
    let mut checked = 0;
    for seed in 0..12u64 {
        let i = categorized(400 + seed, [6, 10, 16, 25][seed as usize % 4], 5, true);
        let run = pipeline::run(
            &i,
            &Options {
                schematic: true,
                ..opts()
            },
        )
        .unwrap();
        let Some(Ok(sch)) = &run.schematic else {
            continue;
        };
        checked += 1;
        let geo: Vec<Vec<u32>> = run
            .spec
            .segments
            .iter()
            .map(|g| g.lines.iter().map(|l| l.category).collect())
            .collect();
        let again = lanes::order(sch);
        assert_eq!(
            geo, again,
            "seed {seed}: the order computed on the schematic drawing differs"
        );
        assert_eq!(
            sch.meta.metrics.line_crossings, run.spec.meta.metrics.line_crossings,
            "seed {seed}"
        );
        assert_eq!(
            lanes::count_crossings(sch),
            lanes::count_crossings(&run.spec)
        );
    }
    assert!(checked >= 6, "only {checked} schematic layouts");
}

#[test]
fn two_hundred_places_and_eight_categories() {
    let i = categorized(5150, 200, 12, true);
    let t0 = Instant::now();
    let run = pipeline::run(&i, &opts()).unwrap();
    let total = t0.elapsed();
    let s = &run.spec;
    let t1 = Instant::now();
    let orders = lanes::order(s);
    let order_time = t1.elapsed();
    let lines: usize = s.segments.iter().map(|g| g.lines.len()).sum();
    let (forced, free) = lanes::crossings_by_kind(s);
    let bound = lanes::lower_bound(s);
    assert!(bound <= s.meta.metrics.line_crossings.unwrap());
    println!(
        "lines, 200 places: {} pairs, {} segments, {} lines, {} categories, {} crossings ({forced} forced, {free} by \
         the order; lower bound {bound}); pipeline {:.2?}, ordering {:.2?}",
        run.problem.pairs.len(),
        s.segments.len(),
        lines,
        s.legend.categories.len(),
        s.meta.metrics.line_crossings.unwrap(),
        total,
        order_time
    );
    assert_eq!(s.legend.categories.len(), 8);
    assert_eq!(orders.len(), s.segments.len());
    // Generous: debug builds are slow.
    assert!(order_time.as_secs_f64() < 60.0);
}

// ---------------------------------------------------------------------------
// Chapter 7: drawing the lines
// ---------------------------------------------------------------------------

use milkflow::svg::{self, LineWidth, Style};

type Pt = (f64, f64);
/// A drawn line: segment id, category, points of `d`, stroke width.
type DrawnLine = (u32, u32, Vec<Pt>, f64);
/// A drawn connector: node, category, first point, last point.
type DrawnLink = (u32, u32, Pt, Pt);

/// The lines drawn in `svg`, in the order of the document.
fn drawn_lines(svg: &str) -> Vec<DrawnLine> {
    let attr = |tag: &str, name: &str| -> String {
        let k = tag.find(&format!(" {name}=\"")).unwrap() + name.len() + 3;
        tag[k..k + tag[k..].find('"').unwrap()].to_string()
    };
    let mut out = Vec::new();
    let mut seg = 0u32;
    for tag in svg.split('<').skip(1) {
        if tag.starts_with("g class=\"seg\"") {
            seg = attr(tag, "data-seg").parse().unwrap();
        } else if tag.starts_with("path class=\"line\"") {
            out.push((
                seg,
                attr(tag, "data-cat").parse().unwrap(),
                points(&attr(tag, "d")),
                attr(tag, "stroke-width").parse().unwrap(),
            ));
        }
    }
    out
}

/// The connectors drawn in `svg`: (node, category, first point, last
/// point) — a tapered one is a group of pieces, from the first piece's
/// start to the last one's end.
fn drawn_links(svg: &str) -> Vec<DrawnLink> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(i) = rest.find("class=\"link\" ") {
        let open = &rest[..i];
        let is_group = open.ends_with("<g ");
        let after = &rest[i..];
        let num = |name: &str| -> u32 {
            let k = after.find(&format!("{name}=\"")).unwrap() + name.len() + 2;
            after[k..k + after[k..].find('"').unwrap()].parse().unwrap()
        };
        let (node, cat) = (num("data-node"), num("data-cat"));
        let body = if is_group {
            &after[..after.find("</g>").unwrap()]
        } else {
            &after[..after.find("/>").unwrap()]
        };
        let ds: Vec<Vec<(f64, f64)>> = body
            .split(" d=\"")
            .skip(1)
            .map(|x| points(&x[..x.find('"').unwrap()]))
            .collect();
        out.push((node, cat, ds[0][0], *ds.last().unwrap().last().unwrap()));
        rest = &after[1..];
    }
    out
}

/// The points of a path's data (the numbers, two by two).
fn points(d: &str) -> Vec<(f64, f64)> {
    let v: Vec<f64> = d
        .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .filter(|x| !x.is_empty())
        .map(|x| x.parse().unwrap())
        .collect();
    v.chunks(2).map(|c| (c[0], c[1])).collect()
}

#[test]
fn the_first_line_is_on_the_left_of_the_traveller() {
    // One segment drawn west to east, three lines: the first of `lines` is
    // the northernmost (smallest canvas y), then in order. Drawn east to
    // west (a on the east), the first is the southernmost.
    for (a, b, flip) in [(0u32, 1u32, false), (1, 0, true)] {
        let s = mk(&[(0.0, 0.0), (10.0, 0.0)], &[(a, b, &[2, 0, 1])], 3);
        let svg = svg::render(&s, &Style::default());
        let lines = drawn_lines(&svg);
        assert_eq!(lines.iter().map(|l| l.1).collect::<Vec<_>>(), vec![2, 0, 1]);
        // Each line ends at both places, so it converges to their centres
        // at its ends (at most 40% of its lane each): its lane is read in
        // the middle fifth, where the bands are horizontal.
        let y_at = |pts: &[(f64, f64)], x: f64| -> f64 {
            pts.windows(2)
                .find(|w| (w[0].0 - x) * (w[1].0 - x) <= 0.0 && w[0].0 != w[1].0)
                .map(|w| w[0].1 + (w[1].1 - w[0].1) * (x - w[0].0) / (w[1].0 - w[0].0))
                .expect("a piece across x")
        };
        let mid = |pts: &[(f64, f64)]| {
            let (x0, x1) = (pts[0].0, pts[pts.len() - 1].0);
            [0.4, 0.5, 0.6].map(|t| y_at(pts, x0 + (x1 - x0) * t))
        };
        let y: Vec<f64> = lines.iter().map(|l| mid(&l.2)[1]).collect();
        for l in &lines {
            let m = mid(&l.2);
            assert!(m.iter().all(|y| (y - m[0]).abs() < 0.11), "{l:?}");
            // Both ends at the same height: the centres of the places.
            let (p, q) = (l.2[0], l.2[l.2.len() - 1]);
            assert!((p.1 - q.1).abs() < 0.11, "{l:?}");
        }
        // The three ends meet at each place.
        for end in [0usize, 1] {
            let at = |l: &DrawnLine| if end == 0 { l.2[0] } else { l.2[l.2.len() - 1] };
            let p = at(&lines[0]);
            assert!(lines.iter().all(|l| {
                let q = at(l);
                (p.0 - q.0).abs() < 0.11 && (p.1 - q.1).abs() < 0.11
            }));
        }
        let gap = 3.0 + 1.0;
        for k in 1..3 {
            let d = if flip {
                y[k - 1] - y[k]
            } else {
                y[k] - y[k - 1]
            };
            assert!((d - gap).abs() < 0.11, "{a}→{b}: {y:?}");
        }
    }
}

#[test]
fn flow_widths_add_up_to_the_class_width() {
    let mut s = mk(
        &[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)],
        &[(0, 1, &[0, 1, 2]), (1, 2, &[0, 1])],
        3,
    );
    for (k, line) in s.segments[0].lines.iter_mut().enumerate() {
        line.flow_ab = [1.0, 30.0, 100.0][k];
    }
    s.segments[0].class = 4;
    s.segments[1].class = 0;
    let style = Style {
        line_width: LineWidth::Flow,
        ..Style::default()
    };
    let lines = drawn_lines(&svg::render(&s, &style));
    for (seg, class) in [(0u32, 4usize), (1, 0)] {
        let w: Vec<f64> = lines.iter().filter(|l| l.0 == seg).map(|l| l.3).collect();
        assert_eq!(w.len(), s.segments[seg as usize].lines.len());
        let sum: f64 = w.iter().sum();
        assert!(
            (sum - style.class_widths[class]).abs() <= 0.005 * w.len() as f64,
            "segment {seg}: {w:?}"
        );
    }
    // Wider for more volume, never below 0.8 px when the class allows.
    let w: Vec<f64> = lines.iter().filter(|l| l.0 == 0).map(|l| l.3).collect();
    assert!(w[0] >= 0.8 && w[0] < w[1] && w[1] < w[2], "{w:?}");
    // Fixed widths: every line as wide as class 1.
    assert!(
        drawn_lines(&svg::render(&s, &Style::default()))
            .iter()
            .all(|l| l.3 == Style::default().class_widths[1])
    );
}

#[test]
fn one_connector_per_continuation_joining_the_ends_of_the_line() {
    // West 1 — centre 0; line 0 goes on north (3) and east (2), line 1
    // ends at the centre, line 2 goes on south (4).
    let s = mk(
        &[
            (0.0, 0.0),
            (-10.0, 0.0),
            (10.0, 0.0),
            (0.0, 10.0),
            (0.0, -10.0),
        ],
        &[(1, 0, &[0, 1, 2]), (0, 2, &[0]), (0, 3, &[0]), (0, 4, &[2])],
        3,
    );
    let s = wired(s, &[turn(0, 1, 2, 0), turn(0, 1, 3, 0), turn(0, 1, 4, 2)]);
    for style in [
        Style::default(),
        Style {
            corners: svg::Corners::Mitre,
            ..Style::default()
        },
        Style {
            line_width: LineWidth::Flow,
            ..Style::default()
        },
    ] {
        let svg = svg::render(&s, &style);
        let lines = drawn_lines(&svg);
        let links = drawn_links(&svg);
        let mut got: Vec<(u32, u32)> = links.iter().map(|l| (l.0, l.1)).collect();
        got.sort();
        assert_eq!(got, vec![(0, 0), (0, 0), (0, 2)], "{:?}", style.corners);
        let line = |seg: u32, c: u32| &lines.iter().find(|l| l.0 == seg && l.1 == c).unwrap().2;
        let near =
            |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 0.11 && (p.1 - q.1).abs() < 0.11;
        // Each connector leaves the end at the node of segment 0's lane
        // (its `b`, the centre) and reaches the start of the other lane.
        for (_, c, from, to) in &links {
            let into = *line(0, *c).last().unwrap();
            let outs: Vec<(f64, f64)> = [1u32, 2, 3]
                .iter()
                .filter_map(|&t| lines.iter().find(|l| l.0 == t && l.1 == *c))
                .map(|l| l.2[0])
                .collect();
            assert!(near(*from, into), "{from:?} vs {into:?}");
            assert!(outs.iter().any(|&q| near(*to, q)), "{to:?} vs {outs:?}");
        }
        // Line 1 ends at the centre: no connector, and it stops at the
        // symbol, short of the node.
        let end = *line(0, 1).last().unwrap();
        let centre = *line(1, 0).first().unwrap();
        assert!(end.0 < centre.0, "{end:?}");
    }
}

#[test]
fn every_run_draws_its_lines_and_connectors() {
    for seed in 0..12 {
        let i = categorized(
            300 + seed,
            [5, 9, 15, 25][seed as usize % 4],
            1 + seed % 6,
            seed % 2 == 0,
        );
        let o = Options {
            schematic: seed % 3 == 0,
            ..opts()
        };
        let run = pipeline::run(&i, &o).unwrap();
        let s = &run.spec;
        if s.legend.categories.is_empty() {
            continue;
        }
        let svg = run.svg();
        let lines = drawn_lines(&svg);
        for g in &s.segments {
            let mine: Vec<u32> = lines.iter().filter(|l| l.0 == g.id).map(|l| l.1).collect();
            assert_eq!(
                mine,
                g.lines.iter().map(|l| l.category).collect::<Vec<_>>(),
                "seed {seed}, segment {}",
                g.id
            );
        }
        // A connector per continuation: each one is listed at both ends.
        let ends: usize = s
            .segments
            .iter()
            .flat_map(|g| &g.lines)
            .map(|l| l.next_a.len() + l.next_b.len())
            .sum();
        assert_eq!(drawn_links(&svg).len() * 2, ends, "seed {seed}");
        assert_eq!(svg, run.svg(), "deterministic");
        if let Some(Ok(sch)) = &run.schematic {
            let t = svg::render(sch, &Style::fitted(sch, &run.style));
            assert_eq!(
                drawn_lines(&t).len(),
                sch.segments.iter().map(|g| g.lines.len()).sum::<usize>()
            );
        }
    }
}
