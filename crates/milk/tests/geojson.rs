//! The GeoJSON output (chapter 13): one paint operation per feature, in
//! paint order, in the coordinates of the input; well-formed geometry;
//! the places on their nodes; determinism; `places[].uses` from the
//! routes; the JSON door unchanged without the option; and the opt-in
//! reproducibility checksums of `tests/geojson/`.
//!
//! `MILK_BLESS=1 cargo test -p milkflow --test geojson` rewrites
//! `tests/geojson/checksums.sha256`.

use milkflow::pipeline;
use milkflow::svg::{self, Style};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Seven places, an internal flow at `a` (a ring), a place `h` far
/// outside the boundary (an exit when framed on it).
const INPUT: &str = r#"{"crs":"local","units":"m","nodes":[
 {"id":"a","x":0,"y":0,"label":"A"},
 {"id":"b","x":10,"y":0,"label":"B"},
 {"id":"c","x":5,"y":8,"label":"C"},
 {"id":"d","x":15,"y":9,"label":"D"},
 {"id":"e","x":20,"y":2,"label":"E"},
 {"id":"f","x":8,"y":-6,"label":"F"},
 {"id":"g","x":-6,"y":6,"label":"G"},
 {"id":"h","x":60,"y":3,"label":"H"}
],
"flows":[
 {"origin":"a","destination":"b","value":500},{"origin":"b","destination":"c","value":300},
 {"origin":"c","destination":"d","value":200},{"origin":"a","destination":"d","value":100},
 {"origin":"d","destination":"e","value":250},{"origin":"f","destination":"a","value":80},
 {"origin":"g","destination":"c","value":60},{"origin":"a","destination":"a","value":30},
 {"origin":"e","destination":"h","value":120},{"origin":"b","destination":"a","value":220},
 {"origin":"g","destination":"e","value":15}
],
"boundary":[[[-8,-8],[26,-8],[26,11],[-8,11],[-8,-8]]]}"#;

/// A road network with two flowless junctions (Algorithm J).
const JUNCTIONS: &str = r#"{"nodes":[{"id":"a","x":0,"y":10},{"id":"b","x":10,"y":20},{"id":"c","x":20,"y":10},
 {"id":"d","x":10,"y":0},{"id":"x","x":10,"y":10},{"id":"y","x":15,"y":15}],
 "flows":[{"origin":"a","destination":"c","value":5},{"origin":"b","destination":"d","value":3},
          {"origin":"a","destination":"b","value":1}],
 "skeleton":[["a","x"],["x","y"],["y","b"],["y","c"],["x","d"]]}"#;

/// Lines: a leaf `a` sends `x` to the hub `b` through `m`; `c` sends `y`
/// to `b` through `m`; `m` sends `x` to `b`.
const LINES: &str = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"m","x":10,"y":0},{"id":"b","x":20,"y":1},
 {"id":"c","x":10,"y":10}],
 "flows":[{"origin":"a","destination":"b","value":10,"category":"x"},
          {"origin":"c","destination":"b","value":5,"category":"y"},
          {"origin":"m","destination":"b","value":3,"category":"x"}],
 "skeleton":[["a","m"],["m","b"],["c","m"]]}"#;

fn city() -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/cidade.json");
    std::fs::read_to_string(p).unwrap()
}

fn out(input: &str, options: &str) -> Value {
    serde_json::from_str(&pipeline::run_json(input, options).unwrap()).unwrap()
}

const KINDS: [&str; 14] = [
    "boundary",
    "casing",
    "stroke",
    "separator",
    "link_casing",
    "link",
    "line_end_casing",
    "line_end",
    "junction",
    "exit",
    "halo",
    "ring",
    "stub",
    "place",
];

fn kinds(g: &Value) -> Vec<String> {
    g["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["properties"]["kind"].as_str().unwrap().to_string())
        .collect()
}

fn count(g: &Value, kind: &str) -> usize {
    kinds(g).iter().filter(|k| *k == kind).count()
}

fn xy(p: &Value) -> [f64; 2] {
    [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]
}

/// Every structural rule of the chapter; returns the parsed collection.
fn check(text: &str, spec: &Value) -> Value {
    assert!(text.ends_with("]}\n"));
    let g: Value = serde_json::from_str(text).expect("valid JSON");
    assert_eq!(g["type"], "FeatureCollection");
    assert_eq!(g["milkflow_scene"], 1);
    assert_eq!(g["crs_name"], spec["crs"]);
    let per_px = g["per_px"].as_f64().unwrap();
    assert!(per_px.is_finite() && per_px > 0.0);
    let d = g["decimals"].as_u64().unwrap() as i32;
    let tol = 0.5 / 10f64.powi(d) + 1e-9 * per_px.max(1.0);
    assert!(tol <= per_px / 100.0 + 1e-9);
    let v = &g["view"];
    assert!(v[0][0].as_f64().unwrap() < v[1][0].as_f64().unwrap());
    assert!(v[0][1].as_f64().unwrap() < v[1][1].as_f64().unwrap());
    let nodes = spec["nodes"].as_array().unwrap();
    let mut last_rank = 0;
    for (i, f) in g["features"].as_array().unwrap().iter().enumerate() {
        let p = &f["properties"];
        assert_eq!(f["type"], "Feature");
        assert_eq!(p["order"].as_u64(), Some(i as u64));
        assert_eq!(f["id"].as_u64(), Some(i as u64));
        let kind = p["kind"].as_str().unwrap();
        let rank = KINDS.iter().position(|k| *k == kind).expect(kind);
        // The groups come in paint order: boundary, corridors, places.
        let tier = |r: usize| match r {
            0 => 0,
            1..=9 => 1,
            _ => 2,
        };
        assert!(
            tier(rank) >= tier(last_rank),
            "{kind} after {}",
            KINDS[last_rank]
        );
        last_rank = rank;
        assert_eq!(p.get("group").is_some(), tier(rank) == 1, "{kind}");
        for key in ["width", "radius", "stroke_width"] {
            if let Some(w) = p.get(key) {
                let w = w.as_f64().unwrap();
                assert!(w.is_finite() && w > 0.0, "{kind} {key} {w}");
            }
        }
        let geom = &f["geometry"];
        let c = &geom["coordinates"];
        match geom["type"].as_str().unwrap() {
            "LineString" => {
                assert!(c.as_array().unwrap().len() >= 2);
                assert!(p["width"].is_number() && p["colour"].is_string());
            }
            "Polygon" => {
                let ring = c[0].as_array().unwrap();
                assert!(ring.len() >= 4, "{kind}");
                assert_eq!(ring[0], ring[ring.len() - 1], "{kind}: closed");
                let mut a = 0.0;
                for w in ring.windows(2) {
                    let (p, q) = (xy(&w[0]), xy(&w[1]));
                    a += p[0] * q[1] - q[0] * p[1];
                }
                assert!(a >= 0.0, "{kind}: counter-clockwise");
                assert!(p.get("fill").is_some() || p.get("stroke").is_some());
            }
            "Point" => {
                assert!(p["radius"].is_number());
            }
            t => panic!("geometry {t}"),
        }
        if kind == "place" {
            let n = p["node"].as_u64().unwrap() as usize;
            let pos = xy(&nodes[n]["pos"]);
            assert_eq!(p["id"], nodes[n]["id"]);
            let centre = if geom["type"] == "Point" {
                xy(c)
            } else {
                let ring = c[0].as_array().unwrap();
                let xs: Vec<f64> = ring.iter().map(|q| xy(q)[0]).collect();
                let ys: Vec<f64> = ring.iter().map(|q| xy(q)[1]).collect();
                let mid = |v: &[f64]| {
                    (v.iter().copied().fold(f64::INFINITY, f64::min)
                        + v.iter().copied().fold(f64::NEG_INFINITY, f64::max))
                        / 2.0
                };
                [mid(&xs), mid(&ys)]
            };
            for k in 0..2 {
                assert!(
                    (centre[k] - pos[k]).abs() <= 2.0 * tol + 1e-6 * pos[k].abs(),
                    "place {n}: {centre:?} vs {pos:?}"
                );
            }
        }
    }
    g
}

fn geo(input: &str, options: &str) -> (Value, Value, Option<Value>) {
    let o = out(input, options);
    let g = check(o["geojson"].as_str().unwrap(), &o["spec"]);
    let s = o["schematic_geojson"]
        .as_str()
        .map(|t| check(t, &o["schematic_spec"]));
    (o, g, s)
}

#[test]
fn solid_corridors() {
    let (_, g, _) = geo(INPUT, r#"{"k":0,"geojson":true,"lines":"off"}"#);
    assert_eq!(g["layout"], "geographic");
    assert_eq!(g["georeferenced"], true);
    assert_eq!(g["units"], "m");
    assert!(g.get("places").is_some());
    assert!(count(&g, "boundary") == 1 && count(&g, "casing") > 0);
    assert_eq!(count(&g, "casing"), count(&g, "stroke"));
    assert!(count(&g, "ring") == 1, "the internal flow of a");
    assert_eq!(count(&g, "place"), 8);
    assert_eq!(count(&g, "separator"), 0);
    for f in g["features"].as_array().unwrap() {
        let p = &f["properties"];
        if p["kind"] == "stroke" {
            assert_eq!(p["role"], "corridor");
            assert!(p["flow_ab"].is_number() && p["segment"].is_number());
        }
    }
    // A land polygon, filled and stroked, counter-clockwise.
    let b = &g["features"][0];
    assert_eq!(b["geometry"]["type"], "Polygon");
    assert!(b["properties"]["fill"].is_string());
    let w = g["width_classes"].as_array().unwrap();
    assert!(!w.is_empty() && w.iter().all(|c| c["width"].as_f64().unwrap() > 0.0));
}

#[test]
fn split_lanes_with_separators_square_places_and_mitre() {
    let (_, g, _) = geo(
        INPUT,
        r##"{"k":0,"geojson":true,"style":{"directions":"split","direction_colours":true,"place_shape":"square","corners":"mitre","theme":"basemap"}}"##,
    );
    assert!(count(&g, "separator") > 0);
    assert_eq!(g["paper"], Value::Null);
    assert!(g["corridor_opacity"].as_f64().unwrap() < 1.0);
    let mut lanes = 0;
    for f in g["features"].as_array().unwrap() {
        let p = &f["properties"];
        if p["kind"] == "stroke" {
            assert_eq!(p["role"], "lane");
            assert!(p["ab"].is_boolean() && p["toward"].is_boolean() && p["flow"].is_number());
            assert_eq!(p["join"], "miter");
            lanes += 1;
        }
        if p["kind"] == "place" || p["kind"] == "halo" || p["kind"] == "ring" {
            assert_eq!(f["geometry"]["type"], "Polygon", "{}", p["kind"]);
        }
        if p["kind"] == "ring" {
            assert!(p.get("fill").is_none() && p["stroke_width"].is_number());
        }
    }
    assert!(lanes > count(&g, "casing") / 2);
}

#[test]
fn rails() {
    let (_, g, _) = geo(
        INPUT,
        r#"{"k":0,"geojson":true,"style":{"stroke":"rails"}}"#,
    );
    let rails = g["features"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["properties"]["role"] == "rail")
        .count();
    assert!(
        rails > count(&g, "casing"),
        "rails: several strokes per casing"
    );
}

#[test]
fn pinned_and_framed_on_the_boundary_with_exits() {
    let (o, g, s) = geo(
        INPUT,
        r#"{"k":0,"geojson":true,"schematic":true,"schematic_options":{"pin":true},"style":{"frame_on_boundary":true}}"#,
    );
    assert!(count(&g, "exit") > 0);
    // h is off the map: not drawn.
    assert_eq!(count(&g, "place"), 7);
    let s = s.expect("a pinned layout");
    assert_eq!(s["layout"], "pinned");
    assert_eq!(s["georeferenced"], true);
    assert!(count(&s, "exit") > 0);
    assert!(o["schematic_svg"].is_string());
    // The default `exits: fade`: each stroke goes on as stroked pieces.
    for f in g["features"].as_array().unwrap() {
        if f["properties"]["kind"] == "exit" {
            assert_eq!(f["geometry"]["type"], "LineString");
            assert!(f["properties"]["step"].is_u64());
        }
    }
    // With `exits: arrow`, an arrowhead: a closed triangle.
    let (_, g, _) = geo(
        INPUT,
        r#"{"k":0,"geojson":true,"style":{"frame_on_boundary":true,"exits":"arrow"}}"#,
    );
    assert!(count(&g, "exit") > 0);
    for f in g["features"].as_array().unwrap() {
        if f["properties"]["kind"] == "exit" {
            assert_eq!(f["geometry"]["coordinates"][0].as_array().unwrap().len(), 4);
        }
    }
    // A grid schematic layout is not georeferenced.
    let (_, _, s) = geo(INPUT, r#"{"k":0,"geojson":true,"schematic":true}"#);
    if let Some(s) = s {
        assert_eq!(s["layout"], "schematic");
        assert_eq!(s["georeferenced"], false);
    }
}

#[test]
fn residual_stubs() {
    let (_, g, _) = geo(INPUT, r#"{"k":1,"represent":"design","geojson":true}"#);
    assert!(count(&g, "stub") > 0);
    for f in g["features"].as_array().unwrap() {
        if f["properties"]["kind"] == "stub" {
            assert_eq!(f["properties"]["cap"], "round");
        }
    }
}

#[test]
fn square_junctions_along_their_axis() {
    let (_, g, _) = geo(
        JUNCTIONS,
        r#"{"skeleton":"input","geojson":true,"style":{"corners":"mitre"}}"#,
    );
    assert_eq!(count(&g, "junction"), 2);
    for f in g["features"].as_array().unwrap() {
        if f["properties"]["kind"] == "junction" {
            assert_eq!(f["geometry"]["type"], "Polygon");
            assert_eq!(f["geometry"]["coordinates"][0].as_array().unwrap().len(), 5);
        }
    }
    assert_eq!(g["crs_name"], Value::Null);
    let (_, g, _) = geo(JUNCTIONS, r#"{"skeleton":"input","geojson":true}"#);
    assert_eq!(count(&g, "junction"), 2);
    // Junctions are not places.
    assert_eq!(g["places"].as_array().unwrap().len(), 4);
}

#[test]
fn category_lines_connectors_and_tapers() {
    let city = city();
    let (o, g, _) = geo(&city, r#"{"geojson":true,"style":{"line_width":"flow"}}"#);
    assert!(count(&g, "link") > 0 && count(&g, "link") == count(&g, "link_casing"));
    assert_eq!(count(&g, "line_end"), count(&g, "line_end_casing"));
    let cats = g["categories"].as_array().unwrap();
    assert!(!cats.is_empty() && cats.iter().all(|c| c["colour"].is_string()));
    let spec = &o["spec"];
    let mut tapers = 0;
    let feats = g["features"].as_array().unwrap();
    for (i, f) in feats.iter().enumerate() {
        let p = &f["properties"];
        match p["kind"].as_str().unwrap() {
            "stroke" if p["role"] == "line" => {
                // The flows of the line, not the segment's.
                let k = p["segment"].as_u64().unwrap() as usize;
                let c = p["category"].as_u64().unwrap();
                let line = spec["segments"][k]["lines"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|l| l["category"].as_u64() == Some(c))
                    .unwrap();
                assert_eq!(p["flow_ab"], line["flow_ab"]);
                assert_eq!(p["flow_ba"], line["flow_ba"]);
                assert_eq!(
                    p["category_id"],
                    spec["legend"]["categories"][c as usize]["id"]
                );
            }
            "link" => {
                assert_eq!(p["segments"].as_array().unwrap().len(), 2);
                if p["piece"].as_u64().unwrap() > 0 {
                    tapers += 1;
                }
            }
            "link_casing" => {
                // The casing of a piece comes before the piece, with butt
                // ends.
                assert_eq!(p["cap"], "butt");
                assert!(
                    feats[i + 1..]
                        .iter()
                        .any(|q| q["properties"]["kind"] == "link")
                );
            }
            _ => {}
        }
    }
    assert!(tapers > 0, "a connector between lanes of different widths");
}

/// The id-indexed segment between two node ids.
fn segment(spec: &Value, a: &str, b: &str) -> u64 {
    let id = |n: &str| {
        spec["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .position(|x| x["id"] == n)
            .unwrap() as u64
    };
    let (a, b) = (id(a), id(b));
    spec["segments"]
        .as_array()
        .unwrap()
        .iter()
        .position(|g| {
            let (x, y) = (g["a"].as_u64().unwrap(), g["b"].as_u64().unwrap());
            (x, y) == (a, b) || (x, y) == (b, a)
        })
        .unwrap() as u64
}

#[test]
fn places_list_the_pieces_their_flows_use() {
    let o = out(LINES, r#"{"skeleton":"input","geojson":true}"#);
    let spec = &o["spec"];
    let g = check(o["geojson"].as_str().unwrap(), spec);
    let cat = |id: &str| {
        spec["legend"]["categories"]
            .as_array()
            .unwrap()
            .iter()
            .position(|c| c["id"] == id)
            .unwrap() as i64
    };
    let (x, y) = (cat("x"), cat("y"));
    let (am, mb, cm) = (
        segment(spec, "a", "m"),
        segment(spec, "m", "b"),
        segment(spec, "c", "m"),
    );
    let uses = |id: &str| -> BTreeSet<(u64, i64)> {
        let p = g["places"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == id)
            .unwrap();
        p["uses"]
            .as_array()
            .unwrap()
            .iter()
            .map(|u| (u[0].as_u64().unwrap(), u[1].as_i64().unwrap()))
            .collect()
    };
    // The leaf: its route to b, in its category.
    assert_eq!(uses("a"), BTreeSet::from([(am, x), (mb, x)]));
    assert_eq!(uses("c"), BTreeSet::from([(cm, y), (mb, y)]));
    // The hub: every flow that arrives.
    assert_eq!(
        uses("b"),
        BTreeSet::from([(am, x), (mb, x), (cm, y), (mb, y)])
    );
    assert_eq!(uses("m"), BTreeSet::from([(mb, x)]));
    // Sorted in the text.
    let raw = &g["places"][0]["uses"];
    let v: Vec<(u64, i64)> = raw
        .as_array()
        .unwrap()
        .iter()
        .map(|u| (u[0].as_u64().unwrap(), u[1].as_i64().unwrap()))
        .collect();
    let mut sorted = v.clone();
    sorted.sort();
    assert_eq!(v, sorted);
    // Every line stroke carries what matches it.
    for f in g["features"].as_array().unwrap() {
        let p = &f["properties"];
        if p["kind"] == "stroke" {
            assert!(p["segment"].is_number() && p["category"].is_number());
        }
    }
    // Without lines, the category is -1.
    let o = out(
        LINES,
        r#"{"skeleton":"input","geojson":true,"lines":"off"}"#,
    );
    let g: Value = serde_json::from_str(o["geojson"].as_str().unwrap()).unwrap();
    let a = &g["places"].as_array().unwrap()[0];
    assert!(a["uses"].as_array().unwrap().iter().all(|u| u[1] == -1));
    // The render of the spec alone has no `places`.
    let input = serde_json::from_str(LINES).unwrap();
    let run = pipeline::run(
        &input,
        &pipeline::Options {
            skeleton: pipeline::SkeletonSource::Input,
            ..Default::default()
        },
    )
    .unwrap();
    let alone: Value = serde_json::from_str(&milkflow::geojson::render(
        &run.spec,
        &Style::fitted(&run.spec, &run.style),
    ))
    .unwrap();
    assert!(alone.get("places").is_none());
    assert_eq!(alone["features"], g_with(&run)["features"]);
}

fn g_with(run: &pipeline::Run) -> Value {
    serde_json::from_str(&run.geojson()).unwrap()
}

#[test]
fn deterministic_and_absent_without_the_option() {
    for opts in [
        r#"{"k":0,"geojson":true,"schematic":true}"#,
        r#"{"k":0,"geojson":true,"style":{"directions":"split"}}"#,
    ] {
        assert_eq!(
            pipeline::run_json(INPUT, opts).unwrap(),
            pipeline::run_json(INPUT, opts).unwrap()
        );
    }
    let plain = pipeline::run_json(INPUT, r#"{"k":0,"schematic":true}"#).unwrap();
    assert!(!plain.contains("\"geojson\"") && !plain.contains("\"schematic_geojson\""));
    // The same bytes, then the two keys at the end.
    let with = pipeline::run_json(INPUT, r#"{"k":0,"schematic":true,"geojson":true}"#).unwrap();
    let head = &plain[..plain.len() - 1];
    assert!(with.starts_with(head));
    assert!(with[head.len()..].starts_with(",\"geojson\":"));
}

#[test]
fn unmap_inverts_map() {
    let input = serde_json::from_str(&city()).unwrap();
    let run = pipeline::run(&input, &Default::default()).unwrap();
    let scene = svg::scene(&run.spec, &Style::fitted(&run.spec, &run.style));
    let per_px = scene.per_px();
    for n in &run.spec.nodes {
        let q = scene.unmap(scene.map(n.pos));
        for k in 0..2 {
            assert!(
                (q[k] - n.pos[k]).abs() <= 1e-9 * n.pos[k].abs().max(per_px),
                "{:?} {q:?}",
                n.pos
            );
        }
    }
    // One px on the canvas is `per_px` input units.
    let a = scene.unmap((0.0, 0.0));
    let b = scene.unmap((1.0, 1.0));
    assert!(((b[0] - a[0]) - per_px).abs() < 1e-9 * per_px);
    assert!(((a[1] - b[1]) - per_px).abs() < 1e-9 * per_px);
}

// ---------------------------------------------------------------------------
// The opt-in reproducibility checksums (tests/geojson/)
// ---------------------------------------------------------------------------

fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for (a, b) in h.iter_mut().zip(v) {
            *a = a.wrapping_add(b);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[test]
fn reproducibility_checksums() {
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("geojson");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.unwrap().file_name().into_string().ok())
        .filter_map(|f| f.strip_suffix(".input.json").map(str::to_owned))
        .collect();
    names.sort();
    assert!(names.len() >= 3);
    let read = |f: String| std::fs::read_to_string(dir.join(&f)).unwrap();
    let mut lines = Vec::new();
    for name in &names {
        let o = out(
            &read(format!("{name}.input.json")),
            &read(format!("{name}.options.json")),
        );
        let g = o["geojson"].as_str().expect("options with geojson");
        check(g, &o["spec"]);
        lines.push(format!("{}  {name}.geojson", sha256(g.as_bytes())));
        if let Some(s) = o["schematic_geojson"].as_str() {
            check(s, &o["schematic_spec"]);
            lines.push(format!(
                "{}  {name}.schematic_geojson",
                sha256(s.as_bytes())
            ));
        }
    }
    let got = lines.join("\n") + "\n";
    let path = dir.join("checksums.sha256");
    if std::env::var_os("MILK_BLESS").is_some_and(|v| !v.is_empty() && v != "0") {
        std::fs::write(&path, &got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        want,
        got,
        "{}-{}: GeoJSON differs from {} (MILK_BLESS=1 to accept)",
        std::env::consts::OS,
        std::env::consts::ARCH,
        path.display()
    );
}
