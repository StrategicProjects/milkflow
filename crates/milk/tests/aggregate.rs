//! The automatic spatial aggregation (chapter 2b, option `aggregate`):
//! determinism under permutation, conservation of the volume, identity
//! when nothing is merged, `keep`, the refusals, the degenerate inputs and
//! the public data of the site (`site/data/regic_pe.json`,
//! `site/data/rmr_municipios.json`, `site/data/rmr_municipios_linhas.json`).

use milkflow::pipeline::run_json;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn site_data(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../site/data")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn run(input: &str, options: &Value) -> Value {
    serde_json::from_str(&run_json(input, &options.to_string()).unwrap()).unwrap()
}

fn err(input: &str, options: &Value) -> String {
    run_json(input, &options.to_string()).unwrap_err().0
}

/// A permutation of the nodes and of the flows of `input` (a small LCG,
/// no dependency).
fn shuffled(input: &str, seed: u64) -> String {
    let mut v: Value = serde_json::from_str(input).unwrap();
    let mut s = seed;
    let mut next = |n: usize| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((s >> 33) as usize) % n
    };
    for key in ["nodes", "flows"] {
        let list = v[key].as_array_mut().unwrap();
        for i in (1..list.len()).rev() {
            let j = next(i + 1);
            list.swap(i, j);
        }
    }
    v.to_string()
}

fn ids(out: &Value) -> Vec<String> {
    out["spec"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["id"].as_str().unwrap().to_string())
        .collect()
}

/// Accounting closes, and the volume is that of the run without the option.
fn conserved(out: &Value, plain: &Value) {
    let a = &out["spec"]["meta"]["accounting"];
    let t = a["total"].as_f64().unwrap();
    assert_eq!(a["total"], plain["spec"]["meta"]["accounting"]["total"]);
    let sum: f64 = ["routed", "internal", "filtered", "unroutable"]
        .iter()
        .map(|k| a[k].as_f64().unwrap())
        .sum();
    assert!((sum - t).abs() <= 1e-9 * t.max(1.0), "{a}");
    // Internal volume of the places = accounting.internal.
    let internal: f64 = out["spec"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["internal"].as_f64().unwrap())
        .sum();
    let ai = a["internal"].as_f64().unwrap();
    assert!((internal - ai).abs() <= 1e-9 * t.max(1.0));
    // Every input node in exactly one place.
    let members: u64 = out["spec"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["members"].as_u64().unwrap())
        .sum();
    assert_eq!(
        members as usize,
        out["spec"]["meta"]["metrics"]["input_nodes"]
            .as_u64()
            .unwrap() as usize
    );
}

#[test]
fn regic_to_30_is_deterministic_and_conserves_the_volume() {
    for method in ["ward", "gravity"] {
        regic_to_30(method);
    }
}

fn regic_to_30(method: &str) {
    let input = site_data("regic_pe.json");
    let opts = json!({"k": 1, "aggregate": {"to": 30, "method": method}, "html": true});
    let out = run(&input, &opts);
    let plain = run(&input, &json!({"k": 1}));
    // 30 groups plus the 8 places without a near neighbour (the capitals
    // of other states, Natal, Fernando de Noronha), which stay alone and do
    // not count, as the warning says.
    assert_eq!(out["spec"]["nodes"].as_array().unwrap().len(), 38);
    let w = out["spec"]["meta"]["warnings"].as_array().unwrap();
    assert!(
        w.iter().any(|w| w
            .as_str()
            .unwrap()
            .starts_with("aggregate: 8 place(s) without a near neighbour")),
        "{w:?}"
    );
    let ids_out = ids(&out);
    for remote in ["3550308", "5300108", "2605459"] {
        assert!(ids_out.iter().any(|i| i == remote), "{remote} alone");
    }
    conserved(&out, &plain);
    assert_eq!(
        out["spec"]["meta"]["params"]["aggregate"],
        json!({"to": 30, "method": method})
    );
    // Internal volume grew: flows inside groups.
    assert!(
        out["spec"]["meta"]["accounting"]["internal"]
            .as_f64()
            .unwrap()
            > plain["spec"]["meta"]["accounting"]["internal"]
                .as_f64()
                .unwrap()
    );
    // Provenance: every member list sorted, disjoint, holding its place,
    // and listing exactly the places with more than one member.
    let agg = out["spec"]["meta"]["aggregation"]["members"]
        .as_object()
        .unwrap();
    let mut seen = BTreeSet::new();
    for n in out["spec"]["nodes"].as_array().unwrap() {
        let id = n["id"].as_str().unwrap();
        let m = n["members"].as_u64().unwrap();
        match agg.get(id) {
            Some(list) => {
                let list: Vec<&str> = list
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap())
                    .collect();
                assert_eq!(list.len() as u64, m);
                assert!(list.windows(2).all(|w| w[0] < w[1]));
                assert!(list.contains(&id));
                for x in list {
                    assert!(seen.insert(x.to_string()));
                }
            }
            None => assert_eq!(m, 1),
        }
    }
    // The representative keeps its label and its position.
    let input_v: Value = serde_json::from_str(&input).unwrap();
    for n in out["spec"]["nodes"].as_array().unwrap() {
        let src = input_v["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["id"] == n["id"])
            .unwrap();
        assert_eq!(n["label"], src["label"]);
        for (k, c) in ["x", "y"].iter().enumerate() {
            let q = (src[c].as_f64().unwrap() * 1024.0).round() / 1024.0;
            assert_eq!(n["geo"][k].as_f64().unwrap(), q);
        }
    }
    // The page lists the member names of the groups.
    let html = out["html"].as_str().unwrap();
    assert!(html.contains("\"names\":[["));
    // Permuting the input changes no byte.
    let text = run_json(&input, &opts.to_string()).unwrap();
    for seed in [1, 2] {
        assert_eq!(
            run_json(&shuffled(&input, seed), &opts.to_string()).unwrap(),
            text,
            "seed {seed}"
        );
    }
}

#[test]
fn the_isolated_places_do_not_stretch_the_classes() {
    // REGIC to 30: the isolated places keep tiny flows (Maceió–Aracaju 1.9
    // thousand, Natal–Carpina 2.6 thousand). The breaks come from the
    // segments between places that are not isolated (W5); the first class
    // still covers the smallest flow of all.
    let input = site_data("regic_pe.json");
    for method in ["ward", "gravity"] {
        let out = run(
            &input,
            &json!({"k": 1, "aggregate": {"to": 30, "method": method}}),
        );
        let spec = &out["spec"];
        let classes = spec["legend"]["width_classes"].as_array().unwrap();
        let flows: Vec<f64> = spec["segments"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["flow_ab"].as_f64().unwrap() + s["flow_ba"].as_f64().unwrap())
            .collect();
        let lo = flows.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = flows.iter().copied().fold(0.0, f64::max);
        assert_eq!(classes[0]["min"].as_f64().unwrap(), lo);
        assert_eq!(classes.last().unwrap()["max"].as_f64().unwrap(), hi);
        assert!(lo < 2000.0, "{method}: {lo}");
        // The first break is above what the tiny flows would give (5000).
        assert!(
            classes[0]["max"].as_f64().unwrap() >= 10_000.0,
            "{method}: {classes:?}"
        );
        // Each segment in the class of its flow.
        for (s, f) in spec["segments"].as_array().unwrap().iter().zip(&flows) {
            let c = &classes[s["class"].as_u64().unwrap() as usize];
            let first = c["class"] == 0;
            let last = c == classes.last().unwrap();
            assert!(first || *f >= c["min"].as_f64().unwrap());
            assert!(last || *f < c["max"].as_f64().unwrap());
        }
    }
}

#[test]
fn nothing_merged_is_the_run_without_the_option() {
    let regic = site_data("regic_pe.json");
    let rmr = site_data("rmr_municipios_linhas.json");
    for (input, base) in [
        (&regic, json!({"k": 1, "html": true})),
        (&rmr, json!({"html": true})),
    ] {
        let n = serde_json::from_str::<Value>(input).unwrap()["nodes"]
            .as_array()
            .unwrap()
            .len();
        let plain = run_json(input, &base.to_string()).unwrap();
        for method in ["ward", "gravity"] {
            // REGIC has 8 isolated places, which do not count: `to` from n − 8
            // up merges nothing.
            let isolated = if std::ptr::eq(input, &regic) { 8 } else { 0 };
            for to in [n - isolated, n, 10 * n] {
                let mut o = base.clone();
                o["aggregate"] = json!({"to": to, "method": method});
                assert_eq!(run_json(input, &o.to_string()).unwrap(), plain, "to {to}");
            }
            let mut o = base.clone();
            o["aggregate"] = json!({"to": n - isolated - 1, "method": method});
            assert_ne!(run_json(input, &o.to_string()).unwrap(), plain);
        }
    }
    // Coincident nodes count once: 3 nodes, 2 places, `to: 2` merges nothing.
    let input = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":0,"y":0},{"id":"c","x":5,"y":0}],
        "flows":[{"origin":"a","destination":"c","value":2},{"origin":"b","destination":"c","value":1}]}"#;
    assert_eq!(
        run_json(input, r#"{"aggregate":{"to":2}}"#).unwrap(),
        run_json(input, "").unwrap()
    );
}

#[test]
fn rmr_keeps_what_it_is_told_to_keep() {
    for method in ["ward", "gravity"] {
        rmr_keeps(method);
    }
}

fn rmr_keeps(method: &str) {
    let input = site_data("rmr_municipios.json");
    let plain = run(&input, &json!({}));
    // Jaboatão and Olinda kept, down to 3 places.
    let keep = ["2607901", "2609600"];
    let out = run(
        &input,
        &json!({"aggregate": {"to": 3, "keep": ["2609600", "2607901", "2609600"], "method": method}}),
    );
    conserved(&out, &plain);
    let places = ids(&out);
    assert_eq!(places.len(), 3);
    for k in keep {
        assert!(places.iter().any(|p| p == k), "{k} in {places:?}");
    }
    // Recorded sorted and without repetition.
    assert_eq!(
        out["spec"]["meta"]["params"]["aggregate"],
        json!({"to": 3, "keep": ["2607901", "2609600"], "method": method})
    );
    // Down to the kept ones alone.
    let out = run(
        &input,
        &json!({"aggregate": {"to": 2, "keep": keep, "method": method}}),
    );
    assert_eq!(ids(&out), keep);
    // With one place, everything is internal.
    let out = run(&input, &json!({"aggregate": {"to": 1, "method": method}}));
    assert_eq!(ids(&out), ["2611606"]); // Recife, the heaviest
    let a = &out["spec"]["meta"]["accounting"];
    assert_eq!(a["internal"], a["total"]);
    assert!(out["spec"]["segments"].as_array().unwrap().is_empty());
}

#[test]
fn categories_follow_the_flows() {
    let input = site_data("rmr_municipios_linhas.json");
    let plain = run(&input, &json!({}));
    for to in [8, 4, 2] {
        let out = run(&input, &json!({"aggregate": {"to": to}, "schematic": true}));
        conserved(&out, &plain);
        let spec = &out["spec"];
        // Lines of a segment add up to it (M7), legend totals to routed.
        for s in spec["segments"].as_array().unwrap() {
            let lines = s["lines"].as_array().unwrap();
            let ab: f64 = lines.iter().map(|l| l["flow_ab"].as_f64().unwrap()).sum();
            let f = s["flow_ab"].as_f64().unwrap();
            assert!((ab - f).abs() <= 1e-9 * f.max(1.0));
        }
        let legend: f64 = spec["legend"]["categories"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["total"].as_f64().unwrap())
            .sum();
        let routed = spec["meta"]["accounting"]["routed"].as_f64().unwrap();
        assert!((legend - routed).abs() <= 1e-9 * routed.max(1.0));
    }
}

#[test]
fn refusals() {
    let input = site_data("rmr_municipios.json");
    let grouped = r#"{"nodes":[{"id":"a","x":0,"y":0,"group":"g","groups":{"m":"g"}},{"id":"b","x":5,"y":0}],
        "flows":[{"origin":"a","destination":"b","value":1}]}"#;
    assert!(err(grouped, &json!({"group": true, "aggregate": {"to": 1}})).contains("`group`"));
    assert!(err(grouped, &json!({"group": "m", "aggregate": {"to": 1}})).contains("`group`"));
    assert!(err(&input, &json!({"aggregate": {"to": 0}})).contains("at least 1"));
    assert!(
        err(
            &input,
            &json!({"aggregate": {"to": 1, "keep": ["2611606", "2609600"]}})
        )
        .contains("smaller than the number of nodes in `keep`")
    );
    assert!(err(&input, &json!({"aggregate": {"to": 3, "keep": ["nope"]}})).contains("`nope`"));
    assert!(err(&input, &json!({"aggregate": {"to": 3, "min_share": 0.1}})).contains("min_share"));
    assert!(run_json(&input, r#"{"aggregate":{"to":-1}}"#).is_err());
    assert!(run_json(&input, r#"{"aggregate":{}}"#).is_err());
    assert!(run_json(&input, r#"{"aggregate":5}"#).is_err());
    assert!(
        err(
            &input,
            &json!({"aggregate": {"to": 3, "method": "nearest"}})
        )
        .contains("nearest")
    );
    // An unknown keep id is an error even when nothing would be merged.
    assert!(err(&input, &json!({"aggregate": {"to": 99, "keep": ["nope"]}})).contains("`nope`"));
}

#[test]
fn degenerate_inputs() {
    // Collinear places: the triangulation is the path.
    let line = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":1,"y":0},{"id":"c","x":2,"y":0},{"id":"d","x":10,"y":0}],
        "flows":[{"origin":"a","destination":"b","value":5},{"origin":"c","destination":"d","value":1}]}"#;
    // d, 8 away, is isolated (more than 4 times the median edge, 1).
    let out = run(line, &json!({"aggregate": {"to": 2}}));
    assert_eq!(ids(&out), ["a", "b", "d"]);
    assert_eq!(
        out["spec"]["meta"]["aggregation"]["members"],
        json!({"b": ["b", "c"]})
    );
    // Down to one besides d; then nothing more can merge.
    let out = run(line, &json!({"aggregate": {"to": 1}}));
    assert_eq!(ids(&out), ["a", "d"]);
    // Coincident nodes: merged first (B3), then aggregated as one place; the
    // provenance lists both.
    let same = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":0,"y":0},{"id":"c","x":5,"y":0},{"id":"d","x":5,"y":5}],
        "flows":[{"origin":"a","destination":"c","value":2},{"origin":"b","destination":"c","value":1},
                 {"origin":"d","destination":"c","value":9}]}"#;
    let out = run(same, &json!({"aggregate": {"to": 2}}));
    let w = out["spec"]["meta"]["warnings"].as_array().unwrap();
    assert!(w.iter().any(|w| w.as_str().unwrap().contains("coincide")));
    assert_eq!(
        out["spec"]["meta"]["aggregation"]["members"],
        json!({"c": ["a", "b", "c"]})
    );
    // No flow at all (zero masses): defined, and permutation-proof.
    let zero = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":1,"y":0},{"id":"c","x":0,"y":1},{"id":"d","x":1,"y":1}],
        "flows":[{"origin":"a","destination":"b","value":0}]}"#;
    let out = run_json(zero, r#"{"aggregate":{"to":2}}"#).unwrap();
    for seed in [1, 2, 3, 4] {
        assert_eq!(
            run_json(&shuffled(zero, seed), r#"{"aggregate":{"to":2}}"#).unwrap(),
            out
        );
    }
    let out: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(ids(&out).len(), 2);
    // A remote place, far from everything (an island): it has no near
    // neighbour, stays alone, does not count in `to`, and the run says so.
    let island = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":10,"y":0},{"id":"c","x":5,"y":8},{"id":"z","x":1000,"y":1000}],
        "flows":[{"origin":"a","destination":"b","value":5},{"origin":"b","destination":"c","value":3},
                 {"origin":"z","destination":"a","value":1}]}"#;
    let plain = run(island, &json!({}));
    let out = run(
        island,
        &json!({"aggregate": {"to": 1, "method": "gravity"}}),
    );
    assert_eq!(ids(&out), ["b", "z"]);
    let out = run(island, &json!({"aggregate": {"to": 1}}));
    conserved(&out, &plain);
    assert_eq!(ids(&out), ["b", "z"]);
    let w = out["spec"]["meta"]["warnings"].as_array().unwrap();
    assert!(w.iter().any(|w| {
        w.as_str()
            .unwrap()
            .contains("1 place(s) without a near neighbour")
    }));
    // Two groups that cannot merge: the run stops above `to` and says why.
    let apart = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":1,"y":0},{"id":"c","x":100,"y":0},{"id":"d","x":101,"y":0}],
        "flows":[{"origin":"a","destination":"d","value":1},{"origin":"b","destination":"c","value":2}]}"#;
    let out = run(apart, &json!({"aggregate": {"to": 1}}));
    assert_eq!(ids(&out).len(), 2);
    let w = out["spec"]["meta"]["warnings"].as_array().unwrap();
    assert!(
        w.iter().any(|w| w
            .as_str()
            .unwrap()
            .starts_with("aggregate: 2 places remain")),
        "{w:?}"
    );
    // Two places, to one: everything internal.
    let two = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":1,"y":0}],
        "flows":[{"origin":"a","destination":"b","value":5},{"origin":"b","destination":"b","value":1}]}"#;
    let out = run(two, &json!({"aggregate": {"to": 1}}));
    assert_eq!(ids(&out), ["b"]); // b: 5 + 2 × 1 > a: 5
    assert_eq!(out["spec"]["meta"]["accounting"]["internal"], 6.0);
}
