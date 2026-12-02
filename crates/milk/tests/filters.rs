//! The filters of chapter 3 through the whole pipeline, and the options of
//! the JSON door (chapter 10): hand cases with a known result, properties
//! on random instances, adversarial inputs, compatibility of the old
//! options, and a deterministic fuzz of `run_json` (no option may panic).

mod common;

use common::*;
use milkflow::filter::{self, Filter};
use milkflow::model::{Input, Problem};
use milkflow::pipeline::{self, Options, Represent};
use milkflow::{problem, route};

/// Every filter kind, with ordinary parameters.
fn kinds() -> Vec<Filter> {
    vec![
        Filter::TopK { k: Some(1) },
        Filter::TopK { k: Some(0) },
        Filter::Dominant {},
        Filter::Disparity { alpha: 0.05 },
        Filter::Disparity { alpha: 0.5 },
        Filter::Largest { n: 5 },
        Filter::Share { share: 0.8 },
        Filter::Threshold { min: 500.0 },
    ]
}

fn instance(seed: u64, n: usize) -> Input {
    let mut rng = Rng(seed);
    let density = [0.05, 0.3, 0.9][rng.below(3) as usize];
    random_input(&mut rng, n, 1000, density)
}

/// The accounting closes and the routing is valid (plan, 5.5).
fn check_run(name: &str, run: &pipeline::Run) {
    let p = &run.problem;
    assert!(problem::check(p), "{name}: M1/M2");
    assert!(
        route::check(p, &run.skeleton, &run.represent, &run.routing),
        "{name}: M4/M5"
    );
    let a = run.spec.meta.accounting;
    let sum = a.routed + a.internal + a.filtered + a.unroutable;
    assert!(
        (a.total - sum).abs() <= 1e-9 * a.total.max(1.0),
        "{name}: {a:?}"
    );
    let filtered: f64 = p
        .pairs
        .iter()
        .zip(&run.represent)
        .filter(|(_, r)| !**r)
        .map(|(q, _)| q.value)
        .sum();
    assert!(
        (a.filtered - filtered).abs() <= 1e-9 * a.total.max(1.0),
        "{name}: filtered {a:?}"
    );
    check_spec_numbers(&run.spec).unwrap_or_else(|e| panic!("{name}: {e}"));
}

fn degrees(p: &Problem) -> (Vec<usize>, Vec<usize>) {
    let n = p.places.len();
    let (mut kout, mut kin) = (vec![0; n], vec![0; n]);
    for q in &p.pairs {
        kout[q.o as usize] += 1;
        kin[q.d as usize] += 1;
    }
    (kout, kin)
}

// ---------------------------------------------------------------------------
// Hand cases
// ---------------------------------------------------------------------------

/// A nodal structure in the manner of Nystuen & Dacey (1961): a capital,
/// two regional centres, four towns that look to their centre, and two
/// villages that talk mostly to each other.
fn hierarchy() -> Input {
    let nodes = vec![
        node("cap", 0.0, 0.0),
        node("r1", -50.0, 10.0),
        node("r2", 50.0, -10.0),
        node("t1", -70.0, 30.0),
        node("t2", -60.0, -20.0),
        node("t3", 70.0, 20.0),
        node("t4", 65.0, -35.0),
        node("v1", 0.0, 80.0),
        node("v2", 10.0, 90.0),
    ];
    let flows = vec![
        // The capital's largest flow goes to a smaller place: terminal.
        flow("cap", "r1", 40.0),
        flow("cap", "r2", 30.0),
        // Centres look to the capital.
        flow("r1", "cap", 120.0),
        flow("r1", "t1", 15.0),
        flow("r2", "cap", 100.0),
        flow("r2", "t4", 12.0),
        // Towns look to their centre, and a little to the capital.
        flow("t1", "r1", 50.0),
        flow("t1", "cap", 20.0),
        flow("t2", "r1", 40.0),
        flow("t3", "r2", 35.0),
        flow("t3", "cap", 10.0),
        flow("t4", "r2", 45.0),
        // Two villages: v1's largest goes to v2, v2's to v1. Sizes 9 and 8:
        // v2 → v1 is dominant (v1 larger), v1 → v2 is not.
        flow("v1", "v2", 8.0),
        flow("v2", "v1", 9.0),
        flow("v1", "cap", 3.0),
    ];
    input(nodes, flows)
}

#[test]
fn dominant_flow_shows_the_hierarchy() {
    let i = hierarchy();
    let opts = Options {
        filter: Some(Filter::Dominant {}),
        represent: Represent::Design,
        ..Default::default()
    };
    let run = pipeline::run(&i, &opts).unwrap();
    check_run("hierarchy", &run);
    let p = &run.problem;
    let name = |q: &milkflow::model::Pair| {
        format!(
            "{}>{}",
            p.places[q.o as usize].id, p.places[q.d as usize].id
        )
    };
    let kept: Vec<String> = p
        .pairs
        .iter()
        .zip(&run.design)
        .filter(|(_, k)| **k)
        .map(|(q, _)| name(q))
        .collect();
    assert_eq!(
        kept,
        [
            "r1>cap", "r2>cap", "t1>r1", "t2>r1", "t3>r2", "t4>r2", "v2>v1"
        ]
    );
    let ends: Vec<&str> = p
        .places
        .iter()
        .zip(filter::terminals(p))
        .filter(|(_, t)| *t)
        .map(|(pl, _)| pl.id.as_str())
        .collect();
    assert_eq!(ends, ["cap", "v1"]);
    // The dominant flows form a forest: sizes increase along them.
    let size = filter::arrivals(p);
    for (q, _) in p.pairs.iter().zip(&run.design).filter(|(_, k)| **k) {
        assert!(size[q.d as usize] > size[q.o as usize]);
    }
    // Represented = design: only those 7 pairs are drawn.
    assert_eq!(run.spec.meta.accounting.pairs_routed, 7);
}

#[test]
fn disparity_through_the_pipeline() {
    // A hub that sends almost everything to one place, and a uniform one.
    let i = input(
        vec![
            node("a", 0.0, 0.0),
            node("b", 10.0, 0.0),
            node("c", 0.0, 10.0),
            node("d", 10.0, 10.0),
            node("e", 5.0, 20.0),
        ],
        vec![
            flow("a", "b", 97.0),
            flow("a", "c", 1.0),
            flow("a", "d", 1.0),
            flow("a", "e", 1.0),
            flow("e", "b", 5.0),
            flow("e", "c", 5.0),
            flow("e", "d", 5.0),
        ],
    );
    let run = pipeline::run(
        &i,
        &Options {
            filter: Some(Filter::Disparity { alpha: 0.05 }),
            ..Default::default()
        },
    )
    .unwrap();
    check_run("disparity", &run);
    // a→b: at a, x = 0.97 and k = 4: 0.03³ ≈ 2.7e-5; at b (k = 2), 5/102.
    // The others of a: 0.99³ ≈ 0.97; at c and d (k = 2): 5/6 and 1/6; those
    // of e (k = 3, x = 1/3): (2/3)² ≈ 0.44; e→b at b: 97/102. Only a→b.
    let pv = filter::disparity_p_values(&run.problem);
    let kept: Vec<bool> = pv.iter().map(|&(o, d)| o < 0.05 || d < 0.05).collect();
    assert_eq!(kept, run.design);
    assert!(run.design[0]);
    assert_eq!(run.design.iter().filter(|k| **k).count(), 1);
}

// ---------------------------------------------------------------------------
// Properties
// ---------------------------------------------------------------------------

#[test]
fn filter_properties_on_random_instances() {
    for seed in 0..30u64 {
        let n = [2, 3, 5, 8, 13, 21][(seed % 6) as usize];
        let i = instance(500 + seed, n);
        let p = problem::build(&i, false).unwrap();
        let (kout, kin) = degrees(&p);
        let v: f64 = p.pairs.iter().map(|q| q.value).sum();
        for f in kinds() {
            let m = f.mask(&p);
            assert_eq!(m.len(), p.pairs.len());
            assert_eq!(m, f.mask(&p), "{seed} {f:?}: not deterministic");
            // Permuting the input changes nothing.
            let mut shuffled = i.clone();
            let mut rng = Rng(seed);
            rng.shuffle(&mut shuffled.flows);
            rng.shuffle(&mut shuffled.nodes);
            assert_eq!(
                f.mask(&problem::build(&shuffled, false).unwrap()),
                m,
                "{seed} {f:?}: permutation"
            );
        }
        // Disparity, alpha = 1: exactly the pairs with an end of degree > 1.
        let all_but_lonely: Vec<bool> = p
            .pairs
            .iter()
            .map(|q| kout[q.o as usize] > 1 || kin[q.d as usize] > 1)
            .collect();
        assert_eq!(filter::disparity(&p, 1.0), all_but_lonely, "seed {seed}");
        assert!(filter::disparity(&p, 0.0).iter().all(|k| !k));
        assert!(
            filter::disparity(&p, 1e-300).iter().all(|k| !k),
            "seed {seed}"
        );
        // Smaller alpha keeps a subset.
        let (a, b) = (filter::disparity(&p, 0.3), filter::disparity(&p, 0.05));
        assert!(a.iter().zip(&b).all(|(x, y)| *x || !*y));
        // Share covers at least the share, and one pair less would not.
        for s in [0.0, 0.1, 0.5, 0.8, 0.95, 1.0] {
            let m = filter::share(&p, s);
            let got = filter::volume(&p, &m);
            assert!(
                got >= s * v * (1.0 - 1e-12),
                "seed {seed} share {s}: {got} of {v}"
            );
            if let Some(smallest) = p
                .pairs
                .iter()
                .zip(&m)
                .filter(|(_, k)| **k)
                .map(|(q, _)| q.value)
                .reduce(f64::min)
            {
                assert!(
                    got - smallest < s * v * (1.0 + 1e-12),
                    "seed {seed} share {s}: not the shortest prefix"
                );
            }
            // It is a prefix of the order: the same as `largest` with its count.
            let count = m.iter().filter(|k| **k).count();
            assert_eq!(m, filter::largest(&p, count));
        }
        // Threshold.
        for t in [0.0, 1.0, 500.0, 1000.0, 2000.0] {
            let m = filter::threshold(&p, t);
            assert!(p.pairs.iter().zip(&m).all(|(q, k)| *k == (q.value >= t)));
        }
        // Dominant: at most one per origin, sizes increase, terminals are the
        // places without one.
        let size = filter::arrivals(&p);
        let dom = filter::dominant(&p);
        let ends = filter::terminals(&p);
        let mut per_origin = vec![0; p.places.len()];
        for (q, _) in p.pairs.iter().zip(&dom).filter(|(_, k)| **k) {
            per_origin[q.o as usize] += 1;
            assert!(size[q.d as usize] > size[q.o as usize]);
            // It is the largest flow of its origin.
            assert!(
                p.pairs
                    .iter()
                    .filter(|r| r.o == q.o)
                    .all(|r| r.value <= q.value)
            );
        }
        for (i, &c) in per_origin.iter().enumerate() {
            assert!(c <= 1);
            assert_eq!(ends[i], c == 0, "seed {seed} place {i}");
        }
        if !p.pairs.is_empty() {
            assert!(ends.iter().any(|t| *t), "a forest has a root");
        }
    }
}

#[test]
fn the_accounting_closes_with_every_filter() {
    for seed in 0..12u64 {
        let n = [3, 6, 12, 20][(seed % 4) as usize];
        let i = instance(900 + seed, n);
        for f in kinds() {
            for represent in [Represent::All, Represent::Design] {
                let opts = Options {
                    filter: Some(f),
                    represent,
                    ..Default::default()
                };
                let run = pipeline::run(&i, &opts).unwrap_or_else(|e| panic!("{seed} {f:?}: {e}"));
                check_run(&format!("{seed} {f:?} {represent:?}"), &run);
                assert_eq!(run.design, f.mask(&run.problem));
                if represent == Represent::Design {
                    assert_eq!(run.represent, run.design);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Adversarial
// ---------------------------------------------------------------------------

#[test]
fn adversarial_inputs_for_every_filter() {
    let line = |n: usize| {
        (0..n)
            .map(|k| node(&format!("p{k}"), k as f64 * 3.0, (k % 2) as f64))
            .collect::<Vec<_>>()
    };
    let cases: Vec<(&str, Input)> = vec![
        ("no flow", input(line(4), vec![])),
        ("one pair", input(line(2), vec![flow("p0", "p1", 7.0)])),
        ("only internal", input(line(2), vec![flow("p0", "p0", 7.0)])),
        ("equal values", {
            let mut f = Vec::new();
            for o in 0..5 {
                for d in 0..5 {
                    if o != d {
                        f.push(flow(&format!("p{o}"), &format!("p{d}"), 1.0));
                    }
                }
            }
            input(line(5), f)
        }),
        ("star of degree 1 leaves", {
            let f = (1..8)
                .map(|k| flow(&format!("p{k}"), "p0", k as f64))
                .collect();
            input(line(8), f)
        }),
        (
            "an isolated place",
            input(line(4), vec![flow("p0", "p1", 1.0), flow("p1", "p2", 1.0)]),
        ),
        (
            "twelve orders of magnitude",
            input(
                line(3),
                vec![
                    flow("p0", "p1", 1e12),
                    flow("p0", "p2", 1.0),
                    flow("p2", "p1", 1e-3),
                ],
            ),
        ),
        (
            "subnormal",
            input(
                line(3),
                vec![
                    flow("p0", "p1", 1e-310),
                    flow("p0", "p2", 1e-310),
                    flow("p1", "p2", 5e-324),
                ],
            ),
        ),
    ];
    let mut extra = kinds();
    extra.extend([
        Filter::Largest { n: 0 },
        Filter::Largest { n: usize::MAX },
        Filter::Share { share: 0.0 },
        Filter::Share { share: 1.0 },
        Filter::Threshold { min: 0.0 },
        Filter::Disparity { alpha: 1.0 },
        Filter::Disparity { alpha: 0.0 },
    ]);
    for (name, i) in &cases {
        for f in &extra {
            for represent in [Represent::All, Represent::Design] {
                let opts = Options {
                    filter: Some(*f),
                    represent,
                    ..Default::default()
                };
                let run = pipeline::run(i, &opts).unwrap_or_else(|e| panic!("{name} {f:?}: {e}"));
                check_run(&format!("{name} {f:?}"), &run);
            }
        }
    }
    // Equal values: ties by index, so dominance is decided by the smallest
    // destination, and no place is larger than another: all terminal.
    let p = problem::build(&cases[3].1, false).unwrap();
    assert!(filter::dominant(&p).iter().all(|k| !k));
    // Degree 1 at both ends: disparity never keeps it.
    let p = problem::build(&cases[1].1, false).unwrap();
    assert_eq!(filter::disparity(&p, 1.0), vec![false]);
    assert_eq!(filter::dominant(&p), vec![true]); // p1 receives 7, p0 nothing
    // Star into p0: in-degree 7, out-degrees 1: only the destination tests.
    let p = problem::build(&cases[4].1, false).unwrap();
    let pv = filter::disparity_p_values(&p);
    assert!(pv.iter().all(|&(o, _)| o == 1.0));
    assert!(pv.iter().all(|&(_, d)| d < 1.0));
}

// ---------------------------------------------------------------------------
// The JSON door: compatibility, invalid options, fuzz
// ---------------------------------------------------------------------------

const SMALL: &str = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":10,"y":0},{"id":"c","x":5,"y":8},{"id":"d","x":15,"y":9},{"id":"e","x":-4,"y":12}],
    "flows":[{"origin":"a","destination":"b","value":5},{"origin":"b","destination":"c","value":3},
             {"origin":"c","destination":"d","value":2},{"origin":"a","destination":"d","value":1},
             {"origin":"e","destination":"a","value":4},{"origin":"d","destination":"e","value":6},
             {"origin":"b","destination":"a","value":2}]}"#;

fn json(s: &str) -> serde_json::Value {
    serde_json::from_str(s).unwrap()
}

#[test]
fn old_options_give_the_same_bytes() {
    let base = pipeline::run_json(SMALL, "").unwrap();
    assert_eq!(pipeline::run_json(SMALL, r#"{"k":3}"#).unwrap(), base);
    assert_eq!(
        pipeline::run_json(SMALL, r#"{"html":false,"schematic_options":null}"#).unwrap(),
        base
    );
    let v = json(&base);
    assert!(v["spec"]["meta"]["params"].get("filter").is_none());
    assert_eq!(v["spec"]["meta"]["params"]["k"], 3);
    assert!(v.get("html").is_none());
    // The same filter, said the new way: the same drawing, `filter` in params.
    for opts in [
        r#"{"filter":{"kind":"top_k"}}"#,
        r#"{"filter":{"kind":"top_k","k":3}}"#,
        r#"{"k":3,"filter":{"kind":"top_k","k":3}}"#,
    ] {
        let w = json(&pipeline::run_json(SMALL, opts).unwrap());
        assert_eq!(w["svg"], v["svg"], "{opts}");
        assert_eq!(w["spec"]["segments"], v["spec"]["segments"]);
        assert_eq!(
            w["spec"]["meta"]["params"]["filter"],
            json(r#"{"kind":"top_k","k":3}"#)
        );
        assert!(w["spec"]["meta"]["params"].get("k").is_none());
    }
    // `k` alone still works, and `k = 0` is "all" in both spellings.
    let k0 = json(&pipeline::run_json(SMALL, r#"{"k":0}"#).unwrap());
    let f0 = json(&pipeline::run_json(SMALL, r#"{"filter":{"kind":"top_k","k":0}}"#).unwrap());
    assert_eq!(k0["svg"], f0["svg"]);
}

#[test]
fn new_outputs_and_options() {
    let v = json(&pipeline::run_json(SMALL, r#"{"html":true}"#).unwrap());
    assert!(v["html"].as_str().unwrap().starts_with("<!DOCTYPE html>"));
    let v = json(&pipeline::run_json(SMALL, r#"{"filter":{"kind":"dominant"}}"#).unwrap());
    assert_eq!(
        v["spec"]["meta"]["params"]["filter"],
        json(r#"{"kind":"dominant"}"#)
    );
    let v = json(&pipeline::run_json(SMALL, r#"{"filter":{"kind":"disparity"}}"#).unwrap());
    assert_eq!(v["spec"]["meta"]["params"]["filter"]["alpha"], 0.05);
    let opts = r#"{"schematic":true,"schematic_options":{"sector_slack":2,"spacing":0.3,"bridge_cap":0,"w_bend":5}}"#;
    let v = json(&pipeline::run_json(SMALL, opts).unwrap());
    if let Some(s) = v["schematic_spec"].as_object() {
        let rec = &s["meta"]["params"]["schematic"];
        assert_eq!(rec["sector_slack"], 2);
        assert_eq!(rec["weights"]["bend"], 5.0);
    } else {
        assert!(v["schematic_error"].is_string());
    }
}

/// The pinned layout: nodes where they are, the boundary kept, every piece
/// along one of the eight directions unless the segment is drawn straight.
/// Found in review: a small `radius_max` with an internal flow panicked
/// (reversed bounds of the ring), and a huge value overflowed the width
/// of a line.
#[test]
fn small_radius_and_huge_values_do_not_break_the_drawing() {
    let ring = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":5,"y":0}],
        "flows":[{"origin":"a","destination":"a","value":1},{"origin":"a","destination":"b","value":1}]}"#;
    let v = json(&pipeline::run_json(ring, r#"{"style":{"radius_max":1}}"#).unwrap());
    assert!(v["svg"].is_string());
    let huge = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":5,"y":0},{"id":"c","x":0,"y":5},{"id":"d","x":5,"y":5}],
        "flows":[{"origin":"a","destination":"b","value":1,"category":"x"},{"origin":"c","destination":"d","value":1e308,"category":"y"}],
        "skeleton":[["a","b"],["c","d"]]}"#;
    let v = json(
        &pipeline::run_json(
            huge,
            r#"{"skeleton":"input","style":{"line_width":"flow"}}"#,
        )
        .unwrap(),
    );
    let svg = v["svg"].as_str().unwrap();
    assert!(!svg.contains("stroke-width=\"0.00\""), "a line of no width");
    assert!(!svg.contains("NaN") && !svg.contains("\"inf\""));
}

/// Stations: two segments leaving a node in the same direction are drawn
/// side by side, with horizontal and vertical pieces alone in an
/// orthogonal layout.
#[test]
fn stations_lay_shared_ports_side_by_side() {
    let input = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":100,"y":0},{"id":"c","x":200,"y":0}],
        "flows":[{"origin":"a","destination":"b","value":100},{"origin":"a","destination":"c","value":100}],
        "skeleton":[["a","b"],["a","c"]]}"#;
    let opts = r#"{"skeleton":"input","schematic":true,"schematic_options":{"pin":true,"orthogonal":true},"style":{"corners":"mitre"}}"#;
    let v = json(&pipeline::run_json(input, opts).unwrap());
    let svg = v["schematic_svg"].as_str().unwrap();
    let mut paths = 0;
    for seg in svg.split("class=\"seg\"").skip(1) {
        let d = seg
            .split(" d=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let pts: Vec<(f64, f64)> = d
            .split(['M', 'L'])
            .filter(|t| !t.trim().is_empty())
            .map(|t| {
                let mut it = t.split_whitespace().map(|x| x.parse::<f64>().unwrap());
                (it.next().unwrap(), it.next().unwrap())
            })
            .collect();
        for w in pts.windows(2) {
            let (dx, dy) = ((w[1].0 - w[0].0).abs(), (w[1].1 - w[0].1).abs());
            assert!(dx.min(dy) < 0.06, "a slanted piece: {w:?}");
        }
        paths += 1;
    }
    assert_eq!(paths, 2);
}

/// `fade` leaves the widest class alone, lightens the thinner ones in the
/// SVG and the TikZ figure, and changes nothing else when it is 0.
#[test]
fn fade_lightens_the_thinner_classes() {
    let input = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":10,"y":3},{"id":"c","x":4,"y":9},{"id":"d","x":12,"y":12},{"id":"e","x":-3,"y":7}],
        "flows":[{"origin":"a","destination":"b","value":500},{"origin":"b","destination":"c","value":40},{"origin":"c","destination":"d","value":3},
                 {"origin":"a","destination":"e","value":2},{"origin":"e","destination":"c","value":20},{"origin":"a","destination":"d","value":1}]}"#;
    let run = |style: &str| {
        json(
            &pipeline::run_json(input, &format!(r#"{{"k":0,"tikz":true,"style":{style}}}"#))
                .unwrap(),
        )
    };
    let (plain, zero, faded) = (run("{}"), run(r#"{"fade":0}"#), run(r#"{"fade":0.6}"#));
    assert_eq!(plain["svg"], zero["svg"]);
    assert_eq!(plain["tikz"], zero["tikz"]);
    let colours = |v: &serde_json::Value| {
        let svg = v["svg"].as_str().unwrap().to_string();
        let mut seen: Vec<String> = svg
            .split("stroke=\"#")
            .skip(1)
            .map(|t| t[..6].to_string())
            .collect();
        seen.sort();
        seen.dedup();
        seen.len()
    };
    assert!(colours(&faded) > colours(&plain));
    assert!(faded["svg"].as_str().unwrap().contains("#C9372C"));
    assert!(faded["tikz"].as_str().unwrap().contains("milkflowfade0"));
    assert!(!plain["tikz"].as_str().unwrap().contains("milkflowfade"));
    assert!(pipeline::run_json(input, r#"{"style":{"fade":1.5}}"#).is_err());
}

/// With `orthogonal`, a pinned layout has horizontal and vertical pieces
/// alone, and bevelled corners keep the ends of every path.
#[test]
fn orthogonal_pinned_layout_has_no_diagonal() {
    let input = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":10,"y":3},{"id":"c","x":4,"y":9},{"id":"d","x":12,"y":12},{"id":"e","x":-3,"y":7}],
        "flows":[{"origin":"a","destination":"b","value":5},{"origin":"b","destination":"c","value":4},{"origin":"c","destination":"d","value":3},
                 {"origin":"a","destination":"e","value":2},{"origin":"e","destination":"c","value":2},{"origin":"a","destination":"d","value":1}]}"#;
    for corners in ["round", "smooth", "bevel"] {
        let opts = format!(
            r#"{{"schematic":true,"k":0,"schematic_options":{{"pin":true,"orthogonal":true}},"style":{{"corners":"{corners}"}}}}"#
        );
        let v = json(&pipeline::run_json(input, &opts).unwrap());
        assert!(v["schematic_svg"].is_string(), "{}", v["schematic_error"]);
        let pin = &v["schematic_spec"];
        assert_eq!(pin["meta"]["params"]["schematic"]["orthogonal"], true);
        let mut pieces = 0;
        for s in pin["segments"].as_array().unwrap() {
            let path: Vec<[f64; 2]> = s["path"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()])
                .collect();
            for w in path.windows(2) {
                let (dx, dy) = ((w[1][0] - w[0][0]).abs(), (w[1][1] - w[0][1]).abs());
                assert!(dx.min(dy) <= 1e-9 * dx.max(dy), "{w:?}");
                pieces += 1;
            }
        }
        assert!(pieces > 6);
    }
    let err = pipeline::run_json(
        input,
        r#"{"schematic":true,"schematic_options":{"orthogonal":true}}"#,
    );
    assert!(err.is_err() || json(&err.unwrap())["schematic_error"].is_string());
}

#[test]
fn pinned_layout_keeps_the_places_and_bends_the_segments() {
    let input = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":10,"y":3},{"id":"c","x":4,"y":9},{"id":"d","x":12,"y":12},{"id":"e","x":-3,"y":7}],
        "flows":[{"origin":"a","destination":"b","value":5},{"origin":"b","destination":"c","value":4},{"origin":"c","destination":"d","value":3},
                 {"origin":"a","destination":"e","value":2},{"origin":"e","destination":"c","value":2},{"origin":"a","destination":"d","value":1}],
        "boundary":[[[-5,-2],[14,-2],[14,14],[-5,14],[-5,-2]]]}"#;
    let opts = r#"{"schematic":true,"k":0,"schematic_options":{"pin":true}}"#;
    let v = json(&pipeline::run_json(input, opts).unwrap());
    let (geo, pin) = (&v["spec"], &v["schematic_spec"]);
    assert!(v["schematic_svg"].is_string(), "{}", v["schematic_error"]);
    assert_eq!(pin["meta"]["params"]["schematic"]["pin"], true);
    assert_eq!(pin["boundary"], geo["boundary"]);
    for (g, p) in geo["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .zip(pin["nodes"].as_array().unwrap())
    {
        assert_eq!(g["geo"], p["pos"]);
    }
    let mut bent = 0;
    for (g, s) in geo["segments"]
        .as_array()
        .unwrap()
        .iter()
        .zip(pin["segments"].as_array().unwrap())
    {
        assert_eq!(
            (&g["flow_ab"], &g["flow_ba"], &g["class"]),
            (&s["flow_ab"], &s["flow_ba"], &s["class"])
        );
        let path: Vec<[f64; 2]> = s["path"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()])
            .collect();
        let nodes = pin["nodes"].as_array().unwrap();
        let end = |k: &str| {
            let p = &nodes[s[k].as_u64().unwrap() as usize]["pos"];
            [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]
        };
        assert_eq!((path[0], path[path.len() - 1]), (end("a"), end("b")));
        if path.len() > 2 {
            bent += 1;
            for w in path.windows(2) {
                let (dx, dy) = ((w[1][0] - w[0][0]).abs(), (w[1][1] - w[0][1]).abs());
                let big = dx.max(dy);
                assert!(
                    dx.min(dy) <= 1e-9 * big || (dx - dy).abs() <= 1e-9 * big,
                    "piece {w:?} is not octilinear"
                );
            }
        }
    }
    assert!(bent > 0, "some segment is bent");
    // Same input, same bytes.
    assert_eq!(
        pipeline::run_json(input, opts).unwrap(),
        pipeline::run_json(input, opts).unwrap()
    );
}

#[test]
fn invalid_options_are_errors() {
    for opts in [
        r#"{"filter":{"kind":"nope"}}"#,
        r#"{"filter":"dominant"}"#,
        r#"{"filter":{"kind":"share"}}"#,
        r#"{"filter":{"kind":"share","share":1.5}}"#,
        r#"{"filter":{"kind":"share","share":-0.1}}"#,
        r#"{"filter":{"kind":"disparity","alpha":2}}"#,
        r#"{"filter":{"kind":"threshold","min":-1}}"#,
        r#"{"filter":{"kind":"largest","n":-1}}"#,
        r#"{"filter":{"kind":"dominant","alpha":0.1}}"#,
        r#"{"filter":{"kind":"top_k","k":2},"k":5}"#,
        r#"{"filter":{"kind":"dominant"},"k":5}"#,
        r#"{"schematic_options":{"sector_slack":5}}"#,
        r#"{"schematic_options":{"fallback_slack":9}}"#,
        r#"{"schematic_options":{"spacing":-1}}"#,
        r#"{"schematic_options":{"bridge_cap":0.5}}"#,
        r#"{"schematic_options":{"w_bend":1e9}}"#,
        r#"{"schematic_options":{"spread":2}}"#,
        r#"{"schematic_options":{"max_side":10}}"#,
        r#"{"schematic_options":{"unknown":1}}"#,
        r#"{"html":"yes"}"#,
        r#"{"mu":1e308}"#,
    ] {
        let r = std::panic::catch_unwind(|| pipeline::run_json(SMALL, opts));
        assert!(matches!(r, Ok(Err(_))), "{opts}: {r:?}");
    }
}

/// A value for an option key: plausible most of the time, sometimes not.
fn value(rng: &mut Rng, key: &str) -> serde_json::Value {
    use serde_json::json;
    let wild = [
        json!(-1),
        json!(0),
        json!(1e308),
        json!(-1e-300),
        json!("x"),
        json!(null),
        json!([1]),
        json!({}),
        json!(true),
    ];
    if rng.below(5) == 0 {
        return wild[rng.below(wild.len() as u64) as usize].clone();
    }
    match key {
        "k" => json!(rng.below(5)),
        "mu" => json!([0.0, 0.5, 4.0, 50.0, 1e6][rng.below(5) as usize]),
        "max_stretch" => json!([1.0, 1.2, 3.0, 1e-9][rng.below(4) as usize]),
        "group" | "schematic" | "html" | "tikz" => json!(rng.below(4) == 0),
        "represent" => json!(["all", "design"][rng.below(2) as usize]),
        "lines" => json!(["auto", "off"][rng.below(2) as usize]),
        "max_categories" => json!(rng.below(70)),
        "filter" => {
            let kinds = [
                "top_k",
                "dominant",
                "disparity",
                "largest",
                "share",
                "threshold",
                "other",
            ];
            let kind = kinds[rng.below(kinds.len() as u64) as usize];
            let mut f = serde_json::Map::new();
            f.insert("kind".into(), json!(kind));
            let param = ["k", "alpha", "n", "share", "min", "zzz"][rng.below(6) as usize];
            let v = [
                json!(0),
                json!(0.3),
                json!(1),
                json!(3),
                json!(1e300),
                json!(-2),
                json!(0.999),
            ][rng.below(7) as usize]
                .clone();
            if rng.below(3) > 0 {
                f.insert(param.into(), v);
            }
            serde_json::Value::Object(f)
        }
        "schematic_options" => {
            let keys = [
                "sector_slack",
                "fallback_slack",
                "spacing",
                "bridge_cap",
                "spread",
                "w_length",
                "w_bend",
                "w_bend_flow",
                "w_displacement",
                "radius",
            ];
            let mut f = serde_json::Map::new();
            for _ in 0..rng.below(4) {
                let k = keys[rng.below(keys.len() as u64) as usize];
                let v = [
                    json!(0),
                    json!(1),
                    json!(2),
                    json!(4),
                    json!(0.5),
                    json!(1000),
                    json!(5),
                    json!(1e-12),
                ][rng.below(8) as usize]
                    .clone();
                f.insert(k.into(), v);
            }
            serde_json::Value::Object(f)
        }
        _ => json!(1),
    }
}

#[test]
fn fuzz_run_json_never_panics() {
    let keys = [
        "k",
        "mu",
        "max_stretch",
        "group",
        "represent",
        "lines",
        "max_categories",
        "filter",
        "schematic",
        "schematic_options",
        "html",
        "tikz",
        "bogus",
    ];
    let inputs = [SMALL.to_string(), serde_json::to_string(&serde_json::json!({
        "nodes": [{"id":"a","x":0,"y":0},{"id":"b","x":1e9,"y":0},{"id":"c","x":0,"y":1e-3},{"id":"d","x":0,"y":0}],
        "flows": [{"origin":"a","destination":"b","value":1e300},{"origin":"b","destination":"a","value":1e300},
                  {"origin":"c","destination":"d","value":5e-324},{"origin":"a","destination":"b","value":1, "category":"x"}]
    })).unwrap()];
    let mut rng = Rng(20261201);
    let (mut ok, mut err) = (0, 0);
    for round in 0..400 {
        let mut opts = serde_json::Map::new();
        for _ in 0..1 + rng.below(4) {
            let key = keys[rng.below(keys.len() as u64) as usize];
            opts.insert(key.into(), value(&mut rng, key));
        }
        let text = serde_json::Value::Object(opts).to_string();
        let input = &inputs[round % inputs.len()];
        match std::panic::catch_unwind(|| pipeline::run_json(input, &text)) {
            Ok(Ok(out)) => {
                ok += 1;
                assert!(serde_json::from_str::<serde_json::Value>(&out).is_ok());
            }
            Ok(Err(_)) => err += 1,
            Err(_) => panic!("round {round}: run_json panicked with options {text}"),
        }
    }
    // Both branches are exercised.
    assert!(ok > 50 && err > 50, "ok {ok}, err {err}");
}

// ---------------------------------------------------------------------------
// The warning of a sparse design with every pair represented
// ---------------------------------------------------------------------------

#[test]
fn a_sparse_filter_with_every_pair_warns_of_long_detours() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/cidade.json");
    let input = std::fs::read_to_string(&path).unwrap();
    let warned = |opts: &str| -> (bool, f64) {
        let v = json(&pipeline::run_json(&input, opts).unwrap());
        let w = v["spec"]["meta"]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w.as_str().unwrap().contains("represent `design`"));
        (
            w,
            v["spec"]["meta"]["metrics"]["stretch_max"]
                .as_f64()
                .unwrap(),
        )
    };
    // `dominant` with every pair: the detours are long, and it is said.
    let (w, s) = warned(r#"{"filter":{"kind":"dominant"},"lines":"off"}"#);
    assert!(w && s > filter::SPARSE_STRETCH_WARNING, "{s}");
    // The same design, only its pairs drawn: no warning.
    let (w, s) = warned(r#"{"filter":{"kind":"dominant"},"represent":"design","lines":"off"}"#);
    assert!(!w && s <= filter::SPARSE_STRETCH_WARNING, "{s}");
    // The default filter never warns, even above the limit.
    let (w, s) = warned(r#"{"lines":"off"}"#);
    assert!(!w && s > filter::SPARSE_STRETCH_WARNING, "{s}");
    let (w, _) = warned(r#"{"filter":{"kind":"top_k","k":1},"lines":"off"}"#);
    assert!(!w);
    // Under the limit: no warning.
    let (w, s) = warned(r#"{"filter":{"kind":"threshold","min":0},"lines":"off"}"#);
    assert_eq!(w, s > filter::SPARSE_STRETCH_WARNING);
}
