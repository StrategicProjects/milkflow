//! The adversarial set (plan, section 3, and phase 1's acceptance: "no
//! adversarial case ends in a panic or in a silently invalid drawing").
//!
//! Every case is a deterministic generator of an [`Input`]; the whole
//! pipeline runs on it under several option sets (with and without
//! `group`, pruned Delaunay and a user skeleton where it makes sense) and
//! every run goes through `common::check_outcome`: invariants M1–M5, the
//! accounting, finite numbers, a well-formed SVG and a JSON without NaN.
//!
//! Tests marked `#[ignore = "defeito: …"]` reproduce defects of the library;
//! they are expected to fail until it is fixed.

mod common;

use common::*;
use milkflow::model::{InNode, Input};
use milkflow::problem;
use std::sync::mpsc;
use std::time::Duration;

/// Runs every variant and returns the outcomes.
fn all_variants(name: &str, input: &Input, group: bool, user: bool) -> Vec<Outcome> {
    variants(group, user)
        .iter()
        .map(|o| run_checked(name, input, o))
        .collect()
}

// ---------------------------------------------------------------------------
// Generators
// ---------------------------------------------------------------------------

fn equal_weights() -> Input {
    let mut rng = Rng(1);
    let mut i = random_input(&mut rng, 25, 200, 0.5);
    for f in &mut i.flows {
        f.value = 1.0;
    }
    i
}

/// Nodes on the line y = (2/3) x + 1, given out of order, every pair.
fn collinear(n: usize) -> Input {
    let mut rng = Rng(2);
    let mut nodes: Vec<InNode> = (0..n)
        .map(|k| node(&format!("c{k:02}"), 3.0 * k as f64, 2.0 * k as f64 + 1.0))
        .collect();
    rng.shuffle(&mut nodes);
    let mut flows = Vec::new();
    for a in &nodes {
        for b in &nodes {
            if a.id != b.id && rng.below(3) == 0 {
                flows.push(flow(&a.id, &b.id, 1.0 + rng.below(50) as f64));
            }
        }
    }
    input(nodes, flows)
}

/// Pairs of nodes on exactly the same point, others closer than the
/// quantum, and a group whose centroid falls on an ungrouped node.
fn coincident() -> Input {
    let q = problem::QUANTUM;
    let nodes = vec![
        node("a1", 0.0, 0.0),
        node("a2", 0.0, 0.0),
        node("a3", q / 4.0, -q / 4.0),
        node("b1", 10.0, 0.0),
        node("b2", 10.0, 0.0),
        node("c", 5.0, 8.0),
        grouped("g1", 0.0, 10.0, "G"),
        grouped("g2", 10.0, 10.0, "G"),
        node("m", 5.0, 10.0), // on the centroid of G
        node("z", 5.0, 3.0),
    ];
    let flows = vec![
        flow("a1", "a2", 5.0), // internal once merged
        flow("a1", "b1", 3.0),
        flow("a2", "b2", 4.0),
        flow("a3", "c", 2.0),
        flow("b2", "a3", 1.0),
        flow("g1", "c", 6.0),
        flow("g2", "c", 6.0),
        flow("m", "a1", 7.0),
        flow("z", "m", 2.0),
        flow("c", "z", 1.0),
    ];
    let mut i = input(nodes, flows);
    i.skeleton = Some(vec![
        ["a1".into(), "b1".into()],
        ["a2".into(), "c".into()],
        ["b2".into(), "c".into()],
        ["c".into(), "m".into()],
        ["m".into(), "g1".into()],
        ["z".into(), "a3".into()],
    ]);
    i
}

/// A regular `side × side` grid, every pair with the same value: as many
/// exact ties of distance and of value as possible.
fn grid(side: usize) -> Input {
    let mut nodes = Vec::new();
    for r in 0..side {
        for c in 0..side {
            nodes.push(node(&format!("g{r}{c}"), 10.0 * c as f64, 10.0 * r as f64));
        }
    }
    let mut rng = Rng(4);
    let mut flows = Vec::new();
    for a in &nodes {
        for b in &nodes {
            if a.id != b.id && rng.below(4) == 0 {
                flows.push(flow(&a.id, &b.id, 10.0));
            }
        }
    }
    input(nodes, flows)
}

/// A hub with `leaves` leaves on a circle, flows hub ↔ leaf and a few
/// between leaves.
fn star(leaves: usize) -> Input {
    let mut nodes = vec![labelled("hub", 0.0, 0.0, "Centro")];
    for k in 0..leaves {
        let t = 2.0 * std::f64::consts::PI * k as f64 / leaves as f64;
        nodes.push(node(
            &format!("leaf{k:02}"),
            (1000.0 * t.cos()).round(),
            (1000.0 * t.sin()).round(),
        ));
    }
    let mut flows = Vec::new();
    for k in 0..leaves {
        let leaf = format!("leaf{k:02}");
        flows.push(flow("hub", &leaf, 100.0 + k as f64));
        flows.push(flow(&leaf, "hub", 50.0 + 2.0 * k as f64));
        flows.push(flow(
            &leaf,
            &format!("leaf{:02}", (k + leaves / 2) % leaves),
            1.0 + k as f64,
        ));
    }
    let mut i = input(nodes, flows);
    i.skeleton = Some(
        (0..leaves)
            .map(|k| ["hub".to_string(), format!("leaf{k:02}")])
            .collect(),
    );
    i
}

/// Two clusters of 10 nodes far apart; flows inside each and, optionally,
/// between them. The user skeleton only joins nodes inside each cluster.
fn archipelagos(between: bool) -> Input {
    let mut rng = Rng(6);
    let mut nodes = Vec::new();
    for (tag, ox, oy) in [("w", 0.0, 0.0), ("e", 10_000.0, 7_000.0)] {
        for k in 0..10 {
            nodes.push(grouped(
                &format!("{tag}{k}"),
                ox + rng.below(300) as f64,
                oy + rng.below(300) as f64,
                &format!("{tag}{}", k % 3),
            ));
        }
    }
    let mut flows = Vec::new();
    for a in &nodes {
        for b in &nodes {
            let same = a.id[..1] == b.id[..1];
            if a.id != b.id && (same || between) && rng.below(3) == 0 {
                flows.push(flow(&a.id, &b.id, 1.0 + rng.below(30) as f64));
            }
        }
    }
    let mut i = input(nodes, flows);
    let mut skel = Vec::new();
    for tag in ["w", "e"] {
        for k in 1..10 {
            skel.push([format!("{tag}{}", k - 1), format!("{tag}{k}")]);
        }
    }
    i.skeleton = Some(skel);
    i
}

/// Two clouds joined by a single bridge node; heavy flows across.
fn bottleneck() -> Input {
    let mut rng = Rng(7);
    let mut nodes = vec![node("bridge", 500.0, 0.0)];
    for k in 0..12 {
        nodes.push(node(
            &format!("l{k:02}"),
            rng.below(200) as f64,
            rng.below(400) as f64 - 200.0,
        ));
        nodes.push(node(
            &format!("r{k:02}"),
            800.0 + rng.below(200) as f64,
            rng.below(400) as f64 - 200.0,
        ));
    }
    let mut flows = Vec::new();
    for k in 0..12 {
        flows.push(flow(
            &format!("l{k:02}"),
            &format!("r{:02}", (k * 5) % 12),
            100.0 + k as f64,
        ));
        flows.push(flow(
            &format!("r{k:02}"),
            &format!("l{:02}", (k * 7) % 12),
            80.0,
        ));
        flows.push(flow(
            &format!("l{k:02}"),
            &format!("l{:02}", (k + 1) % 12),
            3.0,
        ));
    }
    let mut i = input(nodes, flows);
    let mut skel = vec![
        ["l00".to_string(), "bridge".to_string()],
        ["bridge".to_string(), "r00".to_string()],
    ];
    for k in 1..12 {
        skel.push([format!("l{:02}", k - 1), format!("l{k:02}")]);
        skel.push([format!("r{:02}", k - 1), format!("r{k:02}")]);
    }
    i.skeleton = Some(skel);
    i
}

/// Values from 1e-6 to 1e6 (12 orders of magnitude).
fn magnitudes() -> Input {
    let mut rng = Rng(8);
    let mut i = random_input(&mut rng, 20, 500, 0.4);
    for (k, f) in i.flows.iter_mut().enumerate() {
        f.value = 10f64.powi((k % 13) as i32 - 6) * (1.0 + (k % 7) as f64 / 7.0);
    }
    i
}

/// Coordinates shifted to UTM-like values (x ≈ 2.8e5, y ≈ 9.1e6), or scaled
/// to about 1e7 in both axes.
fn huge_coordinates(scaled: bool) -> Input {
    let mut rng = Rng(9);
    let mut i = random_input(&mut rng, 30, 1000, 0.3);
    for n in &mut i.nodes {
        if scaled {
            n.x *= 1e4;
            n.y *= 1e4;
        } else {
            n.x = 280_000.0 + n.x * 57.3;
            n.y = 9_100_000.0 + n.y * 61.7;
        }
    }
    i
}

/// Coordinates scaled by `factor` (below the quantum, the places merge).
fn scaled_down(factor: f64) -> Input {
    let mut rng = Rng(10);
    let mut i = random_input(&mut rng, 15, 100, 0.4);
    for n in &mut i.nodes {
        n.x *= factor;
        n.y *= factor;
    }
    i
}

fn special_labels() -> Input {
    let labels = [
        "São José & <Cia> \"Ltda\" 'x'",
        "]]> <!-- não é comentário --> <![CDATA[ x ]]>",
        "Ελληνικά · 日本語 · العربية · עברית",
        "emoji 🚇🚌 e combinação e\u{301}",
        "tab\there\nnova linha\rretorno",
        "controle \u{1}\u{7}\u{1b} fim",
        "   ",
        "",
        "&amp; já escapado &#38; &lt;",
        "\u{202E}rtl override\u{202C}",
    ];
    let nodes: Vec<InNode> = labels
        .iter()
        .enumerate()
        .map(|(k, l)| {
            let mut n = labelled(
                &format!("<id{k}&\"'>"),
                (k % 4) as f64 * 40.0,
                (k / 4) as f64 * 35.0,
                l,
            );
            n.group = Some(format!(
                "grupo <{}> & \"{}\"",
                k % 3,
                l.chars().take(3).collect::<String>()
            ));
            n
        })
        .collect();
    let mut flows = Vec::new();
    for a in 0..nodes.len() {
        for b in 0..nodes.len() {
            if a != b && (a + 2 * b) % 3 == 0 {
                flows.push(flow(&nodes[a].id, &nodes[b].id, (1 + a * b) as f64));
            }
        }
    }
    let mut i = input(nodes, flows);
    i.crs = Some("EPSG:<31985> & \"x\"".into());
    i.units = Some("m²".into());
    i
}

// ---------------------------------------------------------------------------
// The cases
// ---------------------------------------------------------------------------

#[test]
fn equal_weights_everywhere() {
    for out in all_variants("equal weights", &equal_weights(), false, false) {
        // All values equal: a single width class.
        assert!(out.spec.legend.width_classes.len() <= 5);
    }
}

#[test]
fn collinear_nodes() {
    for n in [3, 4, 15] {
        let i = collinear(n);
        let outs = all_variants("collinear", &i, false, false);
        for out in &outs {
            // A line has n − 1 Delaunay edges (Algorithm D, step D1).
            assert_eq!(
                out.start.as_ref().map(|s| s.edges.len()),
                out.start.as_ref().map(|_| n - 1)
            );
        }
    }
    // Vertical, horizontal, and almost collinear (one node a quantum off).
    let q = problem::QUANTUM;
    for nodes in [
        vec![
            node("a", 0.0, 0.0),
            node("b", 0.0, 5.0),
            node("c", 0.0, -3.0),
            node("d", -0.0, 9.0),
        ],
        vec![
            node("a", 0.0, 1.0),
            node("b", 5.0, 1.0),
            node("c", -3.0, 1.0),
        ],
        vec![
            node("a", 0.0, 0.0),
            node("b", 1000.0, 0.0),
            node("c", 500.0, q),
            node("d", 250.0, 0.0),
        ],
    ] {
        let ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
        let flows = ids
            .iter()
            .flat_map(|a| {
                ids.iter()
                    .filter(move |b| *b != a)
                    .map(move |b| flow(a, b, 2.0))
            })
            .collect();
        all_variants("collinear (axis)", &input(nodes, flows), false, false);
    }
}

#[test]
fn coincident_nodes() {
    let i = coincident();
    for out in all_variants("coincident", &i, true, true) {
        assert!(out.problem.warnings.iter().any(|w| w.contains("coincide")));
        // Merged pairs' flow became internal: never lost.
        assert!(out.spec.meta.accounting.internal >= 5.0);
    }
    // Every node on the same point.
    let nodes: Vec<InNode> = (0..6).map(|k| node(&format!("p{k}"), 3.0, 4.0)).collect();
    let flows = vec![
        flow("p0", "p1", 1.0),
        flow("p2", "p5", 2.0),
        flow("p3", "p3", 4.0),
    ];
    let out = run_checked("all on one point", &input(nodes, flows), &Opts::default());
    assert_eq!(out.problem.places.len(), 1);
    assert_eq!(out.spec.meta.accounting.internal, 7.0);
}

#[test]
fn regular_grid_with_ties() {
    let i = grid(7);
    let outs = all_variants("grid", &i, false, false);
    // Every square of the grid is cocircular: the triangulation must still
    // be plane (no two edges cross).
    for out in &outs {
        assert_eq!(
            crossings(&out.problem, out.start.as_ref().unwrap()),
            0,
            "the Delaunay start crosses itself"
        );
    }
    // Ties are broken deterministically: the same run twice gives the same bytes.
    let again = run_checked("grid", &i, &Opts::default());
    assert_eq!(outs[0].json, again.json);
    assert_eq!(outs[0].svg, again.svg);
}

#[test]
fn star_with_forty_leaves() {
    let i = star(40);
    for out in all_variants("star", &i, false, true) {
        if let Some(start) = &out.start {
            assert_eq!(crossings(&out.problem, start), 0);
        }
        let degree = |v: u32| {
            out.skeleton
                .edges
                .iter()
                .filter(|&&(a, b)| a == v || b == v)
                .count()
        };
        let hub = out
            .problem
            .places
            .iter()
            .position(|p| p.id == "hub")
            .unwrap() as u32;
        assert!(degree(hub) >= 1);
    }
}

#[test]
fn disconnected_archipelagos() {
    for between in [false, true] {
        let i = archipelagos(between);
        for out in all_variants("archipelagos", &i, true, true) {
            let a = out.spec.meta.accounting;
            let user = out.start.is_none();
            // The user skeleton has no corridor between the islands: the
            // flows across are unroutable, and accounted as such.
            if user && between && out.represent.iter().all(|r| *r) && !out.problem.pairs.is_empty()
            {
                assert!(a.unroutable > 0.0, "{a:?}");
            }
            if !between {
                // Nothing crosses: no segment between the islands.
                for g in &out.spec.segments {
                    let (pa, pb) = (
                        &out.problem.places[g.a as usize],
                        &out.problem.places[g.b as usize],
                    );
                    assert_eq!(
                        pa.x < 5000.0,
                        pb.x < 5000.0,
                        "segment across an empty strait"
                    );
                }
            }
        }
    }
}

#[test]
fn single_bridge_bottleneck() {
    let i = bottleneck();
    for out in all_variants("bottleneck", &i, false, true) {
        if out.start.is_none() {
            // Every pair across goes through the bridge.
            let bridge = out
                .problem
                .places
                .iter()
                .position(|p| p.id == "bridge")
                .unwrap() as u32;
            for (q, path) in out.problem.pairs.iter().zip(&out.routing.paths) {
                let (o, d) = (
                    &out.problem.places[q.o as usize].id,
                    &out.problem.places[q.d as usize].id,
                );
                if o[..1] != d[..1] {
                    if let Some(path) = path {
                        assert!(path.contains(&bridge));
                    }
                }
            }
        }
    }
}

#[test]
fn twelve_orders_of_magnitude() {
    for out in all_variants("magnitudes", &magnitudes(), false, false) {
        assert!(out.spec.legend.width_classes.len() <= 5);
        let a = out.spec.meta.accounting;
        assert!(a.total > 1e6 && a.total < 1e8);
    }
}

#[test]
fn huge_coordinates_like_utm() {
    for scaled in [false, true] {
        let i = huge_coordinates(scaled);
        let outs = all_variants("huge coordinates", &i, false, false);
        // Same topology as the unshifted instance? At least: no merge.
        for out in outs {
            assert_eq!(out.problem.places.len(), 30);
            assert!(out.problem.warnings.is_empty());
        }
    }
}

#[test]
fn tiny_coordinates() {
    // 1e-2 per unit: still distinct after quantization (quantum ≈ 9.8e-4).
    for out in all_variants("small coordinates", &scaled_down(1e-2), false, false) {
        assert_eq!(out.problem.places.len(), 15);
    }
    // 1e-6 per unit: below the quantum, everything collapses on one point,
    // with a warning, and the volume becomes internal (see the report).
    for out in all_variants("tiny coordinates", &scaled_down(1e-6), false, false) {
        assert_eq!(out.problem.places.len(), 1);
        assert!(!out.problem.warnings.is_empty());
        assert_eq!(
            out.spec.meta.accounting.internal,
            out.spec.meta.accounting.total
        );
    }
}

#[test]
fn tiny_instances() {
    // No node at all.
    let out = run_checked("empty", &input(vec![], vec![]), &Opts::default());
    assert!(out.spec.nodes.is_empty() && out.spec.segments.is_empty());
    // One node, with and without a self flow.
    for flows in [vec![], vec![flow("a", "a", 3.0)]] {
        let i = input(vec![labelled("a", 1.0, 2.0, "Único")], flows);
        for o in variants(true, false) {
            let out = run_checked("one node", &i, &o);
            assert_eq!(out.spec.nodes.len(), 1);
            assert!(out.spec.segments.is_empty());
        }
    }
    // Two nodes, both directions.
    let i = input(
        vec![node("a", 0.0, 0.0), node("b", 3.0, 4.0)],
        vec![flow("a", "b", 2.0), flow("b", "a", 1.0)],
    );
    for out in all_variants("two nodes", &i, false, false) {
        assert_eq!(out.spec.segments.len(), 1);
        assert_eq!(out.spec.meta.accounting.routed, 3.0);
        assert_eq!(out.spec.meta.metrics.stretch_max, 1.0);
    }
    // No flow; only zero flows; only self flows.
    let nodes = || {
        (0..5)
            .map(|k| node(&format!("n{k}"), k as f64, (k * k) as f64))
            .collect::<Vec<_>>()
    };
    let none = run_checked("no flows", &input(nodes(), vec![]), &Opts::default());
    assert_eq!(none.spec.meta.accounting.total, 0.0);
    assert!(none.svg.contains("0% do volume"));
    let zeros = run_checked(
        "zero flows",
        &input(nodes(), vec![flow("n0", "n1", 0.0), flow("n2", "n1", 0.0)]),
        &Opts::default(),
    );
    assert!(zeros.problem.pairs.is_empty());
    let selfs: Vec<_> = (0..5)
        .map(|k| flow(&format!("n{k}"), &format!("n{k}"), 1.0 + k as f64))
        .collect();
    for out in all_variants("only self flows", &input(nodes(), selfs), true, false) {
        let a = out.spec.meta.accounting;
        assert_eq!((a.total, a.internal, a.routed), (15.0, 15.0, 0.0));
    }
}

#[test]
fn one_group_takes_everything() {
    let mut rng = Rng(12);
    let mut i = random_input(&mut rng, 20, 100, 0.5);
    for n in &mut i.nodes {
        n.group = Some("tudo".into());
    }
    i.skeleton = Some(chain_skeleton(&i));
    let total: f64 = i.flows.iter().map(|f| f.value).sum();
    for out in all_variants("one group", &i, true, true) {
        let a = out.spec.meta.accounting;
        if out.problem.places.len() == 1 {
            assert_eq!(a.internal, total);
            assert!(out.spec.segments.is_empty());
            assert_eq!(out.spec.nodes[0].members, 20);
        }
    }
    // Weights given for every member: the centroid uses them.
    let mut w = input(
        vec![grouped("a", 0.0, 0.0, "g"), grouped("b", 10.0, 0.0, "g")],
        vec![flow("a", "b", 1.0)],
    );
    w.nodes[0].weight = Some(3.0);
    w.nodes[1].weight = Some(1.0);
    let out = run_checked(
        "weighted group",
        &w,
        &Opts {
            group: true,
            ..Opts::default()
        },
    );
    assert_eq!(out.problem.places[0].x, 2.5);
    // Zero weights everywhere: plain mean, no division by zero.
    w.nodes[0].weight = Some(0.0);
    w.nodes[1].weight = Some(0.0);
    let out = run_checked(
        "zero-weight group",
        &w,
        &Opts {
            group: true,
            ..Opts::default()
        },
    );
    assert_eq!(out.problem.places[0].x, 5.0);
}

#[test]
fn labels_with_xml_and_unicode() {
    let i = special_labels();
    for out in all_variants("special labels", &i, true, false) {
        let text = unescape(&out.svg);
        assert!(!out.svg.contains("<Cia>"));
        if !out.problem.places.is_empty() && !out.spec.segments.is_empty() {
            // At least one label or tooltip went through intact.
            assert!(out.spec.nodes.iter().any(|n| text.contains(n.label.trim())));
        }
    }
}

#[test]
fn json_input_round_trip() {
    // The same instance through JSON, with every optional field.
    let text = r#"{
        "crs": "EPSG:31985", "units": "m", "additive": true,
        "nodes": [
            {"id": "a", "x": 0, "y": 0, "label": "A", "weight": 2, "group": "w"},
            {"id": "b", "x": 4, "y": 0, "group": "w"},
            {"id": "c", "x": 2, "y": 3}
        ],
        "flows": [
            {"origin": "a", "destination": "c", "value": 5, "category": "x"},
            {"origin": "c", "destination": "b", "value": 1.5},
            {"origin": "a", "destination": "b", "value": 2}
        ],
        "skeleton": [["a", "c"], ["c", "b"]],
        "boundary": [[[-1, -1], [5, -1], [5, 4], [-1, 4], [-1, -1]], [[0, 0]]]
    }"#;
    let i: Input = serde_json::from_str(text).unwrap();
    for out in all_variants("json", &i, true, true) {
        assert_eq!(out.spec.crs.as_deref(), Some("EPSG:31985"));
        assert_eq!(out.spec.meta.accounting.total, 8.5);
    }
}

// ---------------------------------------------------------------------------
// Invalid input: a structured error, never a panic
// ---------------------------------------------------------------------------

#[test]
fn invalid_input_is_an_error() {
    let ok = || {
        input(
            vec![node("a", 0.0, 0.0), node("b", 1.0, 0.0)],
            vec![flow("a", "b", 1.0)],
        )
    };
    let mut cases: Vec<(&str, Input)> = Vec::new();
    let mut i = ok();
    i.flows.push(flow("a", "zz", 1.0));
    cases.push(("unknown destination", i));
    let mut i = ok();
    i.flows.push(flow("zz", "a", 1.0));
    cases.push(("unknown origin", i));
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, -0.0001] {
        let mut i = ok();
        i.flows[0].value = v;
        cases.push(("bad value", i));
    }
    for v in [f64::NAN, f64::INFINITY] {
        let mut i = ok();
        i.nodes[1].x = v;
        cases.push(("bad x", i));
        let mut i = ok();
        i.nodes[0].y = v;
        cases.push(("bad y", i));
    }
    for w in [f64::NAN, -1.0, f64::INFINITY] {
        let mut i = ok();
        i.nodes[0].weight = Some(w);
        cases.push(("bad weight", i));
    }
    let mut i = ok();
    i.nodes.push(node("a", 5.0, 5.0));
    cases.push(("duplicate id", i));
    let mut i = ok();
    i.nodes.push(node("", 5.0, 5.0));
    cases.push(("empty id", i));
    let mut i = ok();
    i.additive = false;
    cases.push(("non-additive", i));
    let mut i = ok();
    i.skeleton = Some(vec![["a".into(), "nowhere".into()]]);
    cases.push(("unknown skeleton node", i));
    for (what, i) in cases {
        for group in [false, true] {
            let e = problem::build(&i, group).expect_err(what);
            assert!(!e.0.is_empty(), "{what}: empty message");
        }
    }
    // The user skeleton option without a skeleton.
    assert!(
        run(
            &ok(),
            &Opts {
                user_skeleton: true,
                ..Opts::default()
            }
        )
        .is_err()
    );
    // JSON that does not match the schema is a serde error, not a panic.
    for bad in [
        r#"{"nodes": [], "flows": [{"origin": "a"}]}"#,
        r#"{"nodes": [{"id": "a", "x": "zero", "y": 0}], "flows": []}"#,
        r#"{"nodes": [{"id": 1, "x": 0, "y": 0}], "flows": []}"#,
        r#"{"flows": []}"#,
        r#"{"nodes": [], "flows": [], "skeleton": [["a"]]}"#,
        r#"{"nodes": [{"id": "a", "x": 1e400, "y": 0}], "flows": []}"#,
    ] {
        assert!(serde_json::from_str::<Input>(bad).is_err(), "{bad}");
    }
}

// ---------------------------------------------------------------------------
// Defects (expected to fail until fixed; see the report)
// ---------------------------------------------------------------------------

/// Runs `f` on a thread and fails if it does not finish in `secs`.
fn within<T: Send + 'static>(secs: u64, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(secs))
        .expect("did not finish in time (infinite loop?)")
}

#[test]
fn group_named_like_a_node_is_refused() {
    // Two places would share the id `x`: the build refuses.
    let i = input(
        vec![
            grouped("a", 0.0, 0.0, "x"),
            grouped("b", 2.0, 0.0, "x"),
            node("x", 10.0, 5.0),
            node("c", 5.0, 9.0),
        ],
        vec![
            flow("a", "x", 4.0),
            flow("x", "c", 2.0),
            flow("c", "b", 1.0),
        ],
    );
    assert!(milkflow::problem::build(&i, true).is_err());
    // Without grouping the names do not clash.
    assert!(milkflow::problem::build(&i, false).is_ok());
}

#[test]
fn merge_of_coincident_nodes_depends_on_input_order() {
    let make = |order: &[usize]| {
        let all = [
            node("b", 0.0, 0.0),
            node("a", 0.0, 0.0),
            node("c", 4.0, 3.0),
        ];
        let nodes = order.iter().map(|&k| all[k].clone()).collect();
        input(nodes, vec![flow("a", "c", 1.0), flow("c", "b", 2.0)])
    };
    let one = run_checked("coincident, order 1", &make(&[0, 1, 2]), &Opts::default());
    let two = run_checked("coincident, order 2", &make(&[1, 0, 2]), &Opts::default());
    assert_eq!(
        one.json, two.json,
        "the canonical input must not depend on the order of the nodes"
    );
}

#[test]
fn very_large_coordinates_are_not_merged() {
    let i = input(
        vec![
            node("a", 1e16, 0.0),
            node("b", 2e16, 0.0),
            node("c", 3e16, 1e16),
        ],
        vec![flow("a", "b", 1.0), flow("b", "c", 1.0)],
    );
    let out = run(&i, &Opts::default());
    match out {
        Err(_) => {} // refusing is acceptable
        Ok(out) => {
            check_outcome(&out).unwrap();
            assert_eq!(
                out.problem.places.len(),
                3,
                "distinct nodes were merged: {:?}",
                out.problem.warnings
            );
        }
    }
}

#[test]
fn coordinates_near_the_float_limit_are_refused_or_kept_finite() {
    let i = input(
        vec![
            node("a", 0.0, 0.0),
            node("b", 1e306, 0.0),
            node("c", 0.0, 1.0),
        ],
        vec![flow("a", "b", 1.0)],
    );
    let r = std::panic::catch_unwind(|| run(&i, &Opts::default()));
    match r {
        Err(_) => panic!("the pipeline panicked"),
        Ok(Err(_)) => {}
        Ok(Ok(out)) => check_outcome(&out).unwrap(),
    }
}

#[test]
fn overflowing_total_is_an_error() {
    let i = input(
        vec![
            node("a", 0.0, 0.0),
            node("b", 1.0, 0.0),
            node("c", 0.0, 1.0),
        ],
        vec![flow("a", "b", 1e308), flow("a", "c", 1e308)],
    );
    let r = std::panic::catch_unwind(|| run(&i, &Opts::default()));
    match r {
        Err(_) => panic!("the pipeline panicked"),
        Ok(Err(_)) => {}
        Ok(Ok(out)) => check_outcome(&out).unwrap(),
    }
}

#[test]
fn subnormal_values_do_not_hang() {
    // The minimal reproduction: the class breaks alone.
    let b = within(5, || milkflow::spec::breaks(&[5e-324, 1.0]));
    assert!(b.len() < milkflow::spec::MAX_CLASSES);
    // And through the whole pipeline.
    let i = input(
        vec![
            node("a", 0.0, 0.0),
            node("b", 1.0, 0.0),
            node("c", 0.0, 1.0),
        ],
        vec![flow("a", "b", 5e-324), flow("a", "c", 1.0)],
    );
    let out = within(10, move || {
        run(
            &i,
            &Opts {
                k: 0,
                ..Opts::default()
            },
        )
        .map(|o| check_outcome(&o))
    });
    out.unwrap().unwrap();
}

#[test]
fn noncharacters_are_dropped_from_the_svg() {
    let i = input(
        vec![
            labelled("a", 0.0, 0.0, "fim\u{FFFF}"),
            labelled("b", 1.0, 0.0, "x\u{FFFE}y"),
        ],
        vec![flow("a", "b", 1.0)],
    );
    let out = run(&i, &Opts::default()).unwrap();
    check_svg(&out.svg).unwrap();
}

#[test]
fn huge_volumes_are_printed_correctly() {
    let i = input(
        vec![node("a", 0.0, 0.0), node("b", 1.0, 0.0)],
        vec![flow("a", "b", 1e20), flow("b", "a", 3e20)],
    );
    let out = run_checked("huge volumes", &i, &Opts::default());
    assert!(
        !out.svg.contains("18.446.744.073.709.551.615"),
        "saturated u64 in the tooltips"
    );
}
