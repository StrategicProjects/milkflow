//! The interactive page (chapter 11): self-contained, well formed, its
//! data consistent with the run, and deterministic.

mod common;

use common::*;
use milkflow::html::{self, PageOptions};
use milkflow::model::Input;
use milkflow::pipeline::{self, Options, Run};

/// Largest page for the synthetic case of 150 places, bytes (measured:
/// 388 kB for 5 595 routed pairs).
const SIZE_150: usize = 600_000;

fn run_of(input: &Input, schematic: bool) -> Run {
    let opts = Options {
        schematic,
        ..Default::default()
    };
    pipeline::run(input, &opts).expect("the run succeeds")
}

fn page_of(input: &Input, run: &Run) -> String {
    let group = run.spec.meta.params["group"].as_bool().unwrap_or(false);
    let opts = PageOptions {
        members: html::group_members(input, &run.problem, group),
        ..Default::default()
    };
    html::page(run, &opts)
}

/// The text between `open` and the next `close`.
fn between<'a>(s: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let a = s.find(open)? + open.len();
    let b = s[a..].find(close)? + a;
    Some(&s[a..b])
}

fn data(page: &str) -> serde_json::Value {
    let json = between(
        page,
        "<script type=\"application/json\" id=\"milk-data\">",
        "</script>",
    )
    .expect("data block");
    assert!(
        !json.contains('<') && !json.contains('>'),
        "the data block must escape angle brackets"
    );
    serde_json::from_str(json).expect("the data block is JSON")
}

/// The inlined figures.
fn figures(page: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = page;
    while let Some(a) = rest.find("<svg") {
        let b = rest[a..].find("</svg>").expect("closed svg") + a + "</svg>".len();
        out.push(&rest[a..b]);
        rest = &rest[b..];
    }
    out
}

/// HTML structure: tags balanced (void elements excepted), the contents of
/// `script` and `style` skipped, one `html`, `head` and `body`.
fn check_html(page: &str) -> Result<(), String> {
    const VOID: [&str; 6] = ["meta", "input", "br", "img", "link", "hr"];
    if !page.starts_with("<!DOCTYPE html>") {
        return Err("no doctype".into());
    }
    let mut stack: Vec<String> = Vec::new();
    let mut rest = page;
    while let Some(i) = rest.find('<') {
        rest = &rest[i + 1..];
        if rest.starts_with('!') {
            rest = &rest[rest.find('>').ok_or("unterminated declaration")? + 1..];
            continue;
        }
        let end = rest.find('>').ok_or("unterminated tag")?;
        let tag = &rest[..end];
        rest = &rest[end + 1..];
        if let Some(name) = tag.strip_prefix('/') {
            match stack.pop() {
                Some(open) if open == name.trim() => continue,
                other => return Err(format!("</{name}> closes {other:?}")),
            }
        }
        let name: String = tag
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        if name.is_empty() {
            return Err(format!("bad tag <{tag}>"));
        }
        if tag.ends_with('/') || VOID.contains(&name.as_str()) {
            continue;
        }
        if name == "script" || name == "style" {
            let close = format!("</{name}>");
            let k = rest
                .find(&close)
                .ok_or_else(|| format!("unclosed <{name}>"))?;
            rest = &rest[k + close.len()..];
            continue;
        }
        stack.push(name);
    }
    if !stack.is_empty() {
        return Err(format!("unclosed: {stack:?}"));
    }
    for t in ["<html", "<head>", "<body>"] {
        if page.matches(t).count() != 1 {
            return Err(format!("{t} must appear once"));
        }
    }
    Ok(())
}

fn sample(n: usize, seed: u64) -> Input {
    let mut rng = Rng(seed);
    random_input(&mut rng, n, 1000, 0.25)
}

#[test]
fn page_is_self_contained_and_well_formed() {
    let input = sample(30, 11);
    let run = run_of(&input, true);
    assert!(
        matches!(run.schematic, Some(Ok(_))),
        "the sample has a schematic layout"
    );
    let page = page_of(&input, &run);
    check_html(&page).unwrap();
    // No external resource: the only URL is the SVG namespace.
    let stripped = page.replace("http://www.w3.org/2000/svg", "");
    assert!(
        !stripped.contains("http://") && !stripped.contains("https://"),
        "external URL in the page"
    );
    assert!(!page.contains("<link") && !page.contains(" src=") && !page.contains("@import"));
    assert!(
        !page.contains("eval(") && !page.contains("innerHTML") && !page.contains("new Function")
    );
    // Two figures, each well formed, with unique ids.
    let figs = figures(&page);
    assert_eq!(figs.len(), 2);
    for f in &figs {
        check_svg(f).unwrap();
    }
    assert!(
        page.contains("id=\"mapa-geo\"")
            && page.contains("id=\"mapa-esq\"")
            && !page.contains("url(#mapa)")
    );
    // The hooks the script relies on: every segment and every place.
    for f in &figs {
        for g in &run.spec.segments {
            let hook = format!(
                "<g class=\"seg\" data-seg=\"{}\" data-a=\"{}\" data-b=\"{}\" data-d=\"M",
                g.id, g.a, g.b
            );
            assert!(f.contains(&hook), "missing {hook}");
        }
        for (i, n) in run.spec.nodes.iter().enumerate() {
            if n.kind == "place" {
                assert!(
                    f.contains(&format!("<g class=\"place\" data-node=\"{i}\">")),
                    "place {i} has no hook"
                );
            }
        }
        assert!(f.contains("<text class=\"label\" data-node=\""));
    }
    let d = data(&page);
    assert_eq!(d["views"].as_array().unwrap().len(), 2);
    assert_eq!(
        d["nodes"]["label"].as_array().unwrap().len(),
        run.spec.nodes.len()
    );
}

#[test]
fn the_page_without_schematic_has_one_figure_and_no_switch() {
    let input = sample(12, 3);
    let run = run_of(&input, false);
    let page = page_of(&input, &run);
    check_html(&page).unwrap();
    assert_eq!(figures(&page).len(), 1);
    assert!(!page.contains("data-view=\"esq\""));
    assert_eq!(data(&page)["views"].as_array().unwrap().len(), 1);
}

#[test]
fn hostile_labels_do_not_break_the_page() {
    let evil = "</script><script>alert(1)</script><!--";
    let nodes = vec![
        labelled("a", 0.0, 0.0, evil),
        labelled("b", 10.0, 0.0, "B & \"C\" 'D'"),
        labelled("c", 5.0, 8.0, "\u{2028}linha"),
        node("d", 15.0, 9.0),
    ];
    let flows = vec![
        flow("a", "b", 5.0),
        flow("b", "c", 3.0),
        flow("c", "d", 2.0),
        flow("a", "d", 1.0),
        flow("d", "a", 4.0),
    ];
    let input = input(nodes, flows);
    let mut opts = Options {
        k: 0,
        ..Default::default()
    };
    opts.style.title = evil.to_string();
    let run = pipeline::run(&input, &opts).unwrap();
    let page = html::page(&run, &PageOptions::default());
    check_html(&page).unwrap();
    // Exactly the two script elements of the page.
    assert_eq!(page.matches("<script").count(), 2);
    assert_eq!(page.matches("</script>").count(), 2);
    assert!(!page.contains("<!--"));
    let d = data(&page);
    assert_eq!(d["title"], evil);
    let labels: Vec<&str> = d["nodes"]["label"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(labels.contains(&evil) && labels.contains(&"\u{2028}linha"));
    for f in figures(&page) {
        check_svg(f).unwrap();
    }
}

/// The pairs of the data block against the run: volume, connectivity.
fn check_pairs(run: &Run, d: &serde_json::Value) {
    let segs = &d["segs"];
    let ends: Vec<(u64, u64)> = segs["a"]
        .as_array()
        .unwrap()
        .iter()
        .zip(segs["b"].as_array().unwrap())
        .map(|(a, b)| (a.as_u64().unwrap(), b.as_u64().unwrap()))
        .collect();
    let p = &d["pairs"];
    let col = |k: &str| -> Vec<serde_json::Value> { p[k].as_array().unwrap().clone() };
    let (o, dd, v, len, seg) = (col("o"), col("d"), col("v"), col("len"), col("seg"));
    let acc = &run.spec.meta.accounting;
    assert_eq!(o.len(), acc.pairs_routed);
    let sum: f64 = v.iter().map(|x| x.as_f64().unwrap()).sum();
    assert!(
        (sum - acc.routed).abs() <= 1e-6 * acc.routed.max(1.0),
        "pairs sum {sum}, routed {}",
        acc.routed
    );
    let mut through = vec![0u64; ends.len()];
    let mut at = 0usize;
    for k in 0..o.len() {
        let mut cur = o[k].as_u64().unwrap();
        let n = len[k].as_u64().unwrap() as usize;
        assert!(n >= 1);
        for s in &seg[at..at + n] {
            let s = s.as_u64().unwrap() as usize;
            assert!(s < ends.len(), "segment {s} does not exist");
            through[s] += 1;
            let (a, b) = ends[s];
            cur = if cur == a {
                b
            } else if cur == b {
                a
            } else {
                panic!("pair {k}: segment {s} does not continue the path at {cur}")
            };
        }
        assert_eq!(
            cur,
            dd[k].as_u64().unwrap(),
            "pair {k} does not end at its destination"
        );
        at += n;
    }
    assert_eq!(at, seg.len());
    let counted: Vec<u64> = segs["pairs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_u64().unwrap())
        .collect();
    assert_eq!(counted, through);
    // The per-segment loads are the sums of the pairs through them.
    let mut load = vec![0.0f64; ends.len()];
    at = 0;
    for k in 0..o.len() {
        let n = len[k].as_u64().unwrap() as usize;
        for s in &seg[at..at + n] {
            load[s.as_u64().unwrap() as usize] += v[k].as_f64().unwrap();
        }
        at += n;
    }
    for (s, g) in run.spec.segments.iter().enumerate() {
        let want = g.flow_ab + g.flow_ba;
        assert!(
            (load[s] - want).abs() <= 1e-5 * want.max(1.0),
            "segment {s}: {} vs {want}",
            load[s]
        );
    }
}

#[test]
fn embedded_pairs_add_up_and_follow_the_segments() {
    for (seed, n) in [(1u64, 8usize), (2, 25), (3, 60)] {
        let input = sample(n, seed);
        for opts in [
            Options::default(),
            Options {
                k: 1,
                represent: pipeline::Represent::Design,
                ..Default::default()
            },
            Options {
                k: 0,
                mu: 0.0,
                ..Default::default()
            },
        ] {
            let run = pipeline::run(&input, &opts).unwrap();
            check_pairs(&run, &data(&html::page(&run, &PageOptions::default())));
        }
    }
}

#[test]
fn groups_list_their_members() {
    let nodes = vec![
        grouped("a1", 0.0, 0.0, "Oeste"),
        grouped("a2", 1.0, 0.0, "Oeste"),
        labelled("b", 10.0, 0.0, "Beta"),
        node("c", 5.0, 8.0),
    ];
    let flows = vec![
        flow("a1", "b", 5.0),
        flow("a2", "c", 3.0),
        flow("b", "c", 2.0),
        flow("a1", "a2", 1.0),
    ];
    let input = input(nodes, flows);
    let run = pipeline::run(
        &input,
        &Options {
            group: true,
            k: 0,
            ..Default::default()
        },
    )
    .unwrap();
    let page = page_of(&input, &run);
    let d = data(&page);
    let i = d["nodes"]["label"]
        .as_array()
        .unwrap()
        .iter()
        .position(|l| l == "Oeste")
        .unwrap();
    assert_eq!(d["nodes"]["names"][i], serde_json::json!(["a1", "a2"]));
    assert_eq!(d["nodes"]["members"][i], 2);
    check_pairs(&run, &d);
}

#[test]
fn the_page_is_deterministic() {
    let input = sample(40, 7);
    let a = page_of(&input, &run_of(&input, true));
    let b = page_of(&input, &run_of(&input, true));
    assert_eq!(a, b);
}

#[test]
fn the_page_of_150_places_stays_small() {
    let input = sample(150, 21);
    let run = run_of(&input, false);
    let page = page_of(&input, &run);
    let pairs = run.spec.meta.accounting.pairs_routed;
    assert!(pairs > 4000, "the case should be dense: {pairs} pairs");
    assert!(
        page.len() < SIZE_150,
        "page of {} bytes for {pairs} pairs (ceiling {SIZE_150})",
        page.len()
    );
    check_pairs(&run, &data(&page));
}

#[test]
fn an_empty_input_still_makes_a_page() {
    let input = input(vec![], vec![]);
    let run = run_of(&input, true);
    let page = html::page(&run, &PageOptions::default());
    check_html(&page).unwrap();
    let d = data(&page);
    assert_eq!(d["pairs"]["o"].as_array().unwrap().len(), 0);
}
