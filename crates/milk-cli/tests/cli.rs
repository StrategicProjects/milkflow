//! The `milkflow` command line, run as a process: bad input ends with a non-zero
//! exit code and a message on stderr, never a panic; good input writes the
//! four files.

#[path = "../../milk/tests/common/mod.rs"]
mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_milkflow");

/// A fresh directory under the target's temporary directory.
fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("milk-cli-tests")
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write(dir: &Path, file: &str, text: &str) -> PathBuf {
    let p = dir.join(file);
    std::fs::write(&p, text).unwrap();
    p
}

fn milk(args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .output()
        .expect("the binary runs")
}

/// Non-zero exit, a `milk:` message on stderr containing `needle`, no panic.
fn fails_cleanly(out: &Output, needle: &str) {
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "expected a failure; stderr: {err}");
    assert_ne!(
        out.status.code(),
        Some(101),
        "exit code 101 is a panic: {err}"
    );
    assert!(!err.contains("panicked"), "panic: {err}");
    assert!(err.starts_with("milkflow: "), "stderr: {err}");
    assert!(
        err.contains(needle),
        "stderr {err:?} should mention {needle:?}"
    );
}

const GOOD: &str = r#"{
  "crs": "EPSG:31985", "units": "m",
  "nodes": [
    {"id": "a", "x": 0, "y": 0, "label": "Alfa", "group": "w"},
    {"id": "b", "x": 10, "y": 0, "label": "Beta", "group": "w"},
    {"id": "c", "x": 5, "y": 8, "label": "Gama"},
    {"id": "d", "x": 20, "y": 6, "label": "Delta & <Cia>"}
  ],
  "flows": [
    {"origin": "a", "destination": "b", "value": 10},
    {"origin": "a", "destination": "c", "value": 7},
    {"origin": "c", "destination": "d", "value": 3},
    {"origin": "d", "destination": "a", "value": 2},
    {"origin": "b", "destination": "d", "value": 5}
  ],
  "skeleton": [["a", "c"], ["c", "d"], ["b", "c"]],
  "boundary": [[[-2, -2], [22, -2], [22, 10], [-2, 10], [-2, -2]]]
}"#;

#[test]
fn missing_file() {
    let d = scratch("missing");
    let path = d.join("nope.json");
    fails_cleanly(&milk(&[path.to_str().unwrap()]), "nope.json");
}

#[test]
fn invalid_json() {
    let d = scratch("invalid-json");
    for (k, text) in [
        "{",
        "not json",
        r#"{"nodes": [], "flows": [{"origin": 1}]}"#,
        r#"{"nodes": [{"id": "a"}], "flows": []}"#,
        "",
    ]
    .iter()
    .enumerate()
    {
        let p = write(&d, &format!("bad{k}.json"), text);
        fails_cleanly(
            &milk(&[p.to_str().unwrap(), "--out", d.to_str().unwrap()]),
            "bad",
        );
    }
}

#[test]
fn bad_options() {
    let d = scratch("options");
    let p = write(&d, "in.json", GOOD);
    let p = p.to_str().unwrap();
    let out = d.to_str().unwrap();
    fails_cleanly(&milk(&[p, "--frobnicate"]), "unknown option --frobnicate");
    fails_cleanly(&milk(&[]), "usage");
    fails_cleanly(&milk(&["--group"]), "usage");
    for (opt, value) in [
        ("--k", "-1"),
        ("--k", "três"),
        ("--mu", "-1"),
        ("--mu", "inf"),
        ("--mu", "NaN"),
        ("--mu", "x"),
        ("--max-stretch", "x"),
        ("--skeleton", "magic"),
        ("--represent", "some"),
        ("--frame", "none"),
        ("--labels", "-3"),
        ("--theme", "neon"),
        ("--theme", "Dark"),
        ("--directions", "both"),
        ("--stroke", "dashed"),
        ("--opacity", "0"),
        ("--opacity", "1.5"),
        ("--opacity", "-0.2"),
        ("--opacity", "NaN"),
        ("--opacity", "x"),
        ("--palette", "pink"),
        ("--palette", "Blue"),
        ("--corners", "square"),
        ("--corner-radius", "-1"),
        ("--corner-radius", "NaN"),
        ("--corner-radius", "x"),
        ("--place-shape", "pill"),
        ("--exits", "dots"),
        ("--exits", "Arrow"),
        ("--rail-width", "0"),
        ("--rail-width", "-1"),
        ("--rail-width", "inf"),
        ("--rail-gap", "-0.5"),
        ("--rail-gap", "x"),
        ("--max-rails", "0"),
        ("--max-rails", "-2"),
        ("--max-rails", "1.5"),
    ] {
        fails_cleanly(&milk(&[p, "--out", out, opt, value]), opt);
    }
    // An option missing its value.
    fails_cleanly(&milk(&[p, "--mu"]), "--mu");
}

#[test]
fn bad_max_stretch_is_an_error() {
    let d = scratch("max-stretch");
    let p = write(&d, "in.json", GOOD);
    for value in ["0", "-1", "NaN", "inf"] {
        fails_cleanly(
            &milk(&[
                p.to_str().unwrap(),
                "--out",
                d.to_str().unwrap(),
                "--max-stretch",
                value,
            ]),
            "--max-stretch",
        );
    }
}

#[test]
fn invalid_input_data() {
    let d = scratch("data");
    let out = d.to_str().unwrap();
    let non_additive = GOOD.replacen("\"crs\"", "\"additive\": false, \"crs\"", 1);
    let p = write(&d, "pct.json", &non_additive);
    fails_cleanly(&milk(&[p.to_str().unwrap(), "--out", out]), "non-additive");

    let unknown = GOOD.replace("\"destination\": \"b\"", "\"destination\": \"zz\"");
    let p = write(&d, "unknown.json", &unknown);
    fails_cleanly(
        &milk(&[p.to_str().unwrap(), "--out", out]),
        "unknown destination `zz`",
    );

    let negative = GOOD.replace("\"value\": 10", "\"value\": -10");
    let p = write(&d, "negative.json", &negative);
    fails_cleanly(&milk(&[p.to_str().unwrap(), "--out", out]), "not negative");

    let duplicate = GOOD.replace("{\"id\": \"b\"", "{\"id\": \"a\"");
    let p = write(&d, "duplicate.json", &duplicate);
    fails_cleanly(
        &milk(&[p.to_str().unwrap(), "--out", out]),
        "duplicate node id `a`",
    );

    // `--skeleton input` on an input without a skeleton.
    let v: serde_json::Value = serde_json::from_str(GOOD).unwrap();
    let mut v = v.as_object().unwrap().clone();
    v.remove("skeleton");
    let p = write(&d, "noskel.json", &serde_json::to_string(&v).unwrap());
    fails_cleanly(
        &milk(&[p.to_str().unwrap(), "--out", out, "--skeleton", "input"]),
        "no skeleton",
    );
    // No file is written on failure.
    assert!(!d.join("noskel-spec.json").exists());
}

#[test]
fn output_directory_that_is_a_file() {
    let d = scratch("out-is-file");
    let p = write(&d, "in.json", GOOD);
    let blocker = write(&d, "blocker", "x");
    fails_cleanly(
        &milk(&[p.to_str().unwrap(), "--out", blocker.to_str().unwrap()]),
        "blocker",
    );
}

/// The four files, each valid, for several option sets.
#[test]
fn happy_path_writes_four_files() {
    let d = scratch("happy");
    let p = write(&d, "entrada.json", GOOD);
    let p = p.to_str().unwrap();
    let runs: [(&str, Vec<&str>); 3] = [
        ("entrada", vec![]),
        (
            "g",
            vec![
                "--name",
                "g",
                "--group",
                "--k",
                "1",
                "--mu",
                "0.5",
                "--max-stretch",
                "1.5",
                "--represent",
                "design",
            ],
        ),
        (
            "u",
            vec![
                "--name",
                "u",
                "--skeleton",
                "input",
                "--frame",
                "boundary",
                "--labels",
                "0",
                "--title",
                "Título <&>",
            ],
        ),
    ];
    for (name, extra) in runs {
        let out_dir = d.join("out");
        let mut args = vec![p, "--out", out_dir.to_str().unwrap()];
        args.extend(extra);
        let out = milk(&args);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{name}: {stderr}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.starts_with(name) && stdout.contains("em corredores"),
            "{stdout}"
        );
        for suffix in ["corredores.svg", "todas.svg", "filtradas.svg"] {
            let path = out_dir.join(format!("{name}-{suffix}"));
            let svg = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            common::check_svg(&svg).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        }
        let json = std::fs::read_to_string(out_dir.join(format!("{name}-spec.json"))).unwrap();
        common::check_json(&json).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        let a = &v["meta"]["accounting"];
        let f = |k: &str| a[k].as_f64().unwrap();
        assert!(
            (f("total") - f("routed") - f("internal") - f("filtered") - f("unroutable")).abs()
                < 1e-9
        );
        assert_eq!(f("total"), 27.0);
        if name == "u" {
            assert_eq!(v["meta"]["params"]["skeleton"], "input");
            let svg = std::fs::read_to_string(out_dir.join("u-corredores.svg")).unwrap();
            assert!(svg.contains("Título &lt;&amp;&gt;"));
        }
    }
    // Same input, same bytes.
    let again = d.join("again");
    assert!(
        milk(&[p, "--out", again.to_str().unwrap()])
            .status
            .success()
    );
    for suffix in ["corredores.svg", "todas.svg", "filtradas.svg", "spec.json"] {
        let a = std::fs::read(d.join("out").join(format!("entrada-{suffix}"))).unwrap();
        let b = std::fs::read(again.join(format!("entrada-{suffix}"))).unwrap();
        assert_eq!(a, b, "{suffix} differs between two runs");
    }
}

#[test]
fn empty_input_is_drawn() {
    let d = scratch("empty");
    let p = write(&d, "vazio.json", r#"{"nodes": [], "flows": []}"#);
    let out = milk(&[p.to_str().unwrap(), "--out", d.to_str().unwrap()]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    common::check_svg(&std::fs::read_to_string(d.join("vazio-corredores.svg")).unwrap()).unwrap();
}

/// The style options reach the drawing; rails with split lanes is refused.
#[test]
fn style_options() {
    let d = scratch("style");
    let p = write(&d, "in.json", GOOD);
    let p = p.to_str().unwrap();
    let out = d.join("out");
    let o = out.to_str().unwrap();
    fails_cleanly(
        &milk(&[p, "--out", o, "--stroke", "rails", "--directions", "split"]),
        "--stroke rails cannot be combined with --directions split",
    );
    fails_cleanly(&milk(&[p, "--out", o, "--theme"]), "--theme");
    let svg = |args: &[&str], name: &str| {
        let mut all = vec![p, "--out", o, "--name", name];
        all.extend(args);
        let r = milk(&all);
        assert!(
            r.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
        let svg = std::fs::read_to_string(out.join(format!("{name}-corredores.svg"))).unwrap();
        common::check_svg(&svg).unwrap_or_else(|e| panic!("{name}: {e}"));
        svg
    };
    let plain = svg(&[], "plain");
    assert!(
        plain.contains("<g class=\"seg\" data-seg=\"0\"")
            && plain.contains("<g class=\"place\" data-node=\"0\">")
    );
    assert!(!plain.contains("<g opacity="));
    let mut drawn = vec![plain.clone()];
    for theme in ["light", "dark", "print", "basemap"] {
        let s = svg(&["--theme", theme], theme);
        if theme == "light" {
            assert_eq!(s.replace("light", "plain"), plain);
            continue;
        }
        assert!(!drawn.contains(&s), "{theme}");
        drawn.push(s);
    }
    assert!(drawn[1].contains("fill=\"#16181B\""));
    assert!(drawn[3].contains("<g opacity=\"0.85\">"));
    let split = svg(&["--directions", "split"], "split");
    assert!(split.contains("cada faixa é um sentido; mão direita"));
    assert!(
        svg(&["--directions", "sum", "--stroke", "solid"], "sum").replace("sum", "plain") == plain
    );
    let rails = svg(&["--stroke", "rails"], "rails");
    assert!(rails.contains("stroke-width=\"1.60\""));
    let half = svg(&["--opacity", "0.5", "--theme", "basemap"], "half");
    assert!(half.contains("<g opacity=\"0.50\">") && !half.contains("<g opacity=\"0.85\">"));
    let full = svg(&["--opacity", "1"], "full");
    assert_eq!(full.replace("full", "plain"), plain);

    // Palettes, corners, shapes, colours per direction and rail parameters.
    for (args, needle) in [
        (
            &["--direction-colours"][..],
            "--direction-colours needs --directions split",
        ),
        (
            &["--corner-radius", "8"][..],
            "--corner-radius needs --corners smooth or bevel",
        ),
        (
            &["--corners", "mitre", "--corner-radius", "8"][..],
            "--corner-radius needs --corners smooth or bevel",
        ),
        (&["--rail-width", "2"][..], "need --stroke rails"),
        (&["--rail-gap", "2"][..], "need --stroke rails"),
        (
            &["--max-rails", "2", "--directions", "split"][..],
            "need --stroke rails",
        ),
    ] {
        let mut all = vec![p, "--out", o];
        all.extend(args);
        fails_cleanly(&milk(&all), needle);
    }
    let red = svg(&["--palette", "red"], "red");
    assert_eq!(red.replace("red", "plain"), plain);
    let blue = svg(&["--palette", "blue"], "blue");
    assert!(blue.contains("stroke=\"#1F5FAD\"") && !blue.contains("#C9372C"));
    let dark = svg(&["--palette", "green", "--theme", "dark"], "dark-green");
    assert!(dark.contains("stroke=\"#4CC38A\""));
    let two = svg(&["--directions", "split", "--direction-colours"], "two");
    assert!(
        two.contains("rumo a ") && two.contains("saindo de ") && two.contains("class=\"filete\"")
    );
    let mitre = svg(&["--corners", "mitre"], "mitre");
    assert!(mitre.contains("stroke-linejoin=\"miter\""));
    let smooth = svg(&["--corners", "smooth", "--corner-radius", "30"], "smooth");
    assert!(smooth.contains("<g class=\"seg\""));
    assert_eq!(svg(&["--corners", "round"], "plain"), plain);
    let square = svg(&["--place-shape", "square"], "square");
    assert!(square.contains("<g class=\"place\" data-node=\"0\"><rect "));
    let rails = svg(
        &[
            "--stroke",
            "rails",
            "--rail-width",
            "2.5",
            "--rail-gap",
            "0.5",
            "--max-rails",
            "2",
        ],
        "rails2",
    );
    assert!(rails.contains("stroke-width=\"2.50\"") && !rails.contains("stroke-width=\"1.60\""));
}

/// `--exits`: how a segment cut at the edge of a map framed on the
/// boundary ends.
#[test]
fn exits_option() {
    let d = scratch("exits");
    let far = GOOD.replace(
        r#"{"id": "d", "x": 20, "y": 6, "label": "Delta & <Cia>"}"#,
        r#"{"id": "d", "x": 90, "y": 60, "label": "Delta & <Cia>"}"#,
    );
    assert_ne!(far, GOOD);
    let p = write(&d, "longe.json", &far);
    let o = d.join("out");
    let (p, o) = (p.to_str().unwrap(), o.to_str().unwrap());
    let svg = |exits: Option<&str>, name: &str| {
        let mut args = vec![p, "--out", o, "--name", name, "--frame", "boundary"];
        if let Some(e) = exits {
            args.extend(["--exits", e]);
        }
        let out = milk(&args);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        std::fs::read_to_string(d.join("out").join(format!("{name}-corredores.svg")))
            .unwrap()
            .replace(name, "X")
    };
    let arrow = svg(Some("arrow"), "arrow");
    assert!(arrow.contains("<g class=\"exits\""));
    let dashed = svg(Some("dashed"), "dashed");
    assert!(dashed.contains("class=\"exit\"") && dashed.contains("stroke-dasharray"));
    assert!(!dashed.contains("<g class=\"exits\""));
    let fade = svg(Some("fade"), "fade");
    assert!(fade.contains("class=\"exit\"") && !fade.contains("stroke-dasharray"));
    assert_eq!(svg(None, "default"), fade, "fade is the default");
    fails_cleanly(&milk(&[p, "--out", o, "--exits", "dots"]), "--exits");
}

#[test]
fn html_writes_one_self_contained_page() {
    let d = scratch("html");
    let p = write(&d, "pagina.json", GOOD);
    let out_dir = d.join("out");
    let args = [
        p.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--html",
        "--schematic",
        "--group",
    ];
    let out = milk(&args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let page = std::fs::read_to_string(out_dir.join("pagina.html")).expect("the page is written");
    assert!(page.starts_with("<!DOCTYPE html>") && page.trim_end().ends_with("</html>"));
    assert!(page.contains("<script type=\"application/json\" id=\"milk-data\">"));
    let stripped = page.replace("http://www.w3.org/2000/svg", "");
    assert!(!stripped.contains("http://") && !stripped.contains("https://"));
    // The label with markup arrives escaped, the group with its members.
    assert!(
        page.contains("Delta &amp; &lt;Cia&gt;")
            && page.contains("Delta \\u0026 \\u003cCia\\u003e")
    );
    assert!(page.contains("[\"Alfa\",\"Beta\"]"));
    // The other files are still written; without --html there is no page.
    assert!(out_dir.join("pagina-corredores.svg").exists());
    let plain = d.join("plain");
    assert!(
        milk(&[p.to_str().unwrap(), "--out", plain.to_str().unwrap()])
            .status
            .success()
    );
    assert!(!plain.join("pagina.html").exists());
    // Same input, same bytes.
    let again = d.join("again");
    let mut args2 = args;
    args2[2] = again.to_str().unwrap();
    assert!(milk(&args2).status.success());
    assert_eq!(
        page,
        std::fs::read_to_string(again.join("pagina.html")).unwrap()
    );
}

#[test]
fn aggregate_options() {
    let d = scratch("aggregate");
    let p = write(&d, "agregado.json", GOOD);
    let p = p.to_str().unwrap();
    let out_dir = d.join("out");
    let o = out_dir.to_str().unwrap();
    // a: 19, b: 15, c: 10, d: 10 of volume; to 3 places, d kept.
    let out = milk(&[
        p,
        "--out",
        o,
        "--html",
        "--aggregate",
        "3",
        "--aggregate-keep",
        "d",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let summary = String::from_utf8_lossy(&out.stdout);
    assert!(summary.contains("agregação    3 lugares"), "{summary}");
    let spec: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out_dir.join("agregado-spec.json")).unwrap())
            .unwrap();
    let ids: Vec<&str> = spec["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids.len(), 3);
    assert!(ids.contains(&"d"));
    assert_eq!(
        spec["meta"]["params"]["aggregate"],
        serde_json::json!({"to": 3, "keep": ["d"], "method": "ward"})
    );
    // The other method is recorded too.
    let g = d.join("gravity");
    assert!(
        milk(&[
            p,
            "--out",
            g.to_str().unwrap(),
            "--aggregate",
            "3",
            "--aggregate-method",
            "gravity"
        ])
        .status
        .success()
    );
    let spec_g: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(g.join("agregado-spec.json")).unwrap())
            .unwrap();
    assert_eq!(spec_g["meta"]["params"]["aggregate"]["method"], "gravity");
    // The page names the members of the merged place.
    let page = std::fs::read_to_string(out_dir.join("agregado.html")).unwrap();
    let members = spec["meta"]["aggregation"]["members"].as_object().unwrap();
    assert_eq!(members.len(), 1);
    // Nothing to merge: the same files as without the option.
    let plain = d.join("plain");
    let same = d.join("same");
    assert!(
        milk(&[p, "--out", plain.to_str().unwrap()])
            .status
            .success()
    );
    assert!(
        milk(&[p, "--out", same.to_str().unwrap(), "--aggregate", "4"])
            .status
            .success()
    );
    for f in ["agregado-spec.json", "agregado-corredores.svg"] {
        assert_eq!(
            std::fs::read(plain.join(f)).unwrap(),
            std::fs::read(same.join(f)).unwrap(),
            "{f}"
        );
    }
    assert!(page.contains("\"names\":[["));
    // Refusals.
    fails_cleanly(&milk(&[p, "--aggregate", "3", "--group"]), "--group");
    fails_cleanly(&milk(&[p, "--aggregate-keep", "a"]), "needs --aggregate");
    fails_cleanly(&milk(&[p, "--aggregate", "x"]), "--aggregate");
    fails_cleanly(
        &milk(&[p, "--aggregate-method", "ward"]),
        "needs --aggregate",
    );
    fails_cleanly(
        &milk(&[p, "--aggregate", "3", "--aggregate-method", "nearest"]),
        "--aggregate-method",
    );
    fails_cleanly(&milk(&[p, "--aggregate", "0"]), "at least 1");
    fails_cleanly(
        &milk(&[p, "--aggregate", "1", "--aggregate-keep", "a,d"]),
        "`keep`",
    );
    fails_cleanly(
        &milk(&[p, "--aggregate", "2", "--aggregate-keep", "zz"]),
        "`zz`",
    );
}

/// Without the `pdf` feature, `--pdf` is refused before any work, and the
/// message says how to build with it.
#[cfg(not(feature = "pdf"))]
#[test]
fn pdf_without_the_feature_says_how_to_build_it() {
    let d = scratch("pdf-off");
    let p = write(&d, "entrada.json", GOOD);
    let o = d.join("out");
    let out = milk(&[p.to_str().unwrap(), "--out", o.to_str().unwrap(), "--pdf"]);
    fails_cleanly(&out, "--features pdf");
    assert!(!o.exists(), "nothing is written");
}

/// The text between `key` and the next `]`, as numbers (`/MediaBox [...]`).
#[cfg(feature = "pdf")]
fn pdf_numbers(pdf: &[u8], key: &str) -> Vec<f64> {
    let text = String::from_utf8_lossy(pdf);
    let at = text.find(key).unwrap_or_else(|| panic!("no {key}"));
    let rest = &text[at + key.len()..];
    rest[..rest.find(']').unwrap()]
        .trim_start_matches([' ', '['])
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect()
}

/// `--pdf` writes one vector page per figure, the size of the SVG drawn
/// with the Go widths, with its labels as text; the `.svg` files are the
/// same bytes as without `--pdf`.
#[cfg(feature = "pdf")]
#[test]
fn pdf_writes_one_page_the_size_of_the_figure() {
    let d = scratch("pdf");
    let p = write(&d, "entrada.json", GOOD);
    let o = d.join("out");
    let plain = d.join("plain");
    let args = |dir: &Path, pdf: bool| {
        let mut v = vec![
            p.to_str().unwrap().to_string(),
            "--out".into(),
            dir.to_str().unwrap().to_string(),
            "--schematic".into(),
        ];
        if pdf {
            v.push("--pdf".into());
        }
        v
    };
    for (dir, pdf) in [(&o, true), (&plain, false)] {
        let a = args(dir, pdf);
        let out = milk(&a.iter().map(String::as_str).collect::<Vec<_>>());
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    assert!(!plain.join("entrada.pdf").exists());
    for (stem, figure) in [
        ("entrada", "entrada-corredores"),
        ("entrada-esquematico", "entrada-esquematico"),
    ] {
        let pdf = std::fs::read(o.join(format!("{stem}.pdf"))).expect("the PDF is written");
        assert!(pdf.starts_with(b"%PDF-"), "{stem}");
        let text = String::from_utf8_lossy(&pdf);
        let pages = text.matches("/Type /Page").count() - text.matches("/Type /Pages").count();
        assert_eq!(pages, 1, "{stem}: one page");
        assert!(text.contains("/Count 1"), "{stem}");
        // The page is the SVG's width and height, 1 px = 1 pt. The PDF's
        // figure is laid out with the Go widths, so its height may differ
        // from the Helvetica SVG's by the legend rows; the width is the
        // canvas the fitting chose, the same for both here.
        let svg = std::fs::read_to_string(o.join(format!("{figure}.svg"))).unwrap();
        let vb: Vec<f64> = {
            let at = svg.find("viewBox=\"").unwrap() + 9;
            svg[at..at + svg[at..].find('"').unwrap()]
                .split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect()
        };
        let mb = pdf_numbers(&pdf, "/MediaBox");
        assert_eq!(mb.len(), 4, "{stem}: {mb:?}");
        assert_eq!((mb[0], mb[1]), (0.0, 0.0));
        assert!((mb[2] - vb[2]).abs() < 0.5, "{stem}: {mb:?} vs {vb:?}");
        assert!(
            mb[3] > 0.0 && (mb[3] - vb[3]).abs() <= 60.0,
            "{stem}: {mb:?} vs {vb:?}"
        );
        // The labels are text in the embedded Go font, not outlines.
        assert!(
            text.contains("/FontFile2") && text.contains("Go-Regular"),
            "{stem}"
        );
        // The SVG files do not change with --pdf.
        for f in std::fs::read_dir(&plain).unwrap() {
            let f = f.unwrap().path();
            let name = f.file_name().unwrap();
            assert_eq!(
                std::fs::read(&f).unwrap(),
                std::fs::read(o.join(name)).unwrap(),
                "{name:?}"
            );
        }
    }
}

#[test]
fn tikz_writes_a_picture_or_a_standalone_document() {
    let d = scratch("tikz");
    let p = write(&d, "entrada.json", GOOD);
    let p = p.to_str().unwrap();
    let ok = |args: &[&str]| {
        let out = milk(args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    // The value is optional: `--tikz` before the input file takes none.
    let pic = d.join("pic");
    ok(&[
        "--tikz",
        p,
        "--out",
        pic.to_str().unwrap(),
        "--skeleton",
        "input",
        "--schematic",
    ]);
    let tex = std::fs::read_to_string(pic.join("entrada.tex")).unwrap();
    assert!(tex.contains("\\begin{tikzpicture}") && !tex.contains("\\documentclass"));
    assert!(tex.contains("Delta \\& \\textless{}Cia\\textgreater{}"));
    assert!(
        !pic.join("entrada-esquematico.svg").exists()
            || pic.join("entrada-esquematico.tex").exists()
    );
    // `picture` is the default spelled out; same bytes.
    let pic2 = d.join("pic2");
    ok(&[
        p,
        "--out",
        pic2.to_str().unwrap(),
        "--skeleton",
        "input",
        "--schematic",
        "--tikz",
        "picture",
    ]);
    assert_eq!(
        tex,
        std::fs::read_to_string(pic2.join("entrada.tex")).unwrap()
    );
    // Standalone, narrower.
    let sa = d.join("sa");
    ok(&[
        p,
        "--out",
        sa.to_str().unwrap(),
        "--tikz",
        "standalone",
        "--tikz-width",
        "8",
        "--tikz-font",
        "6",
    ]);
    let tex = std::fs::read_to_string(sa.join("entrada.tex")).unwrap();
    assert!(
        tex.contains("\\documentclass[border=2pt]{standalone}")
            && tex.ends_with("\\end{document}\n")
    );
    assert!(tex.contains(": 8.00 x "), "8 cm wide");
    // Type at 6 pt: the legend is 0.95 of it.
    assert!(tex.contains("\\fontsize{5.70}{6.84}"), "labels at 6 pt");
    // Without the option, no .tex.
    let none = d.join("none");
    ok(&[p, "--out", none.to_str().unwrap()]);
    assert!(!none.join("entrada.tex").exists());
}

#[test]
fn tikz_bad_values_are_errors() {
    let d = scratch("tikz-bad");
    let p = write(&d, "in.json", GOOD);
    let (p, out) = (p.to_str().unwrap(), d.to_str().unwrap());
    fails_cleanly(&milk(&[p, "--out", out, "--tikz", "pdf"]), "--tikz");
    fails_cleanly(&milk(&[p, "--out", out, "--tikz", "Standalone"]), "--tikz");
    for v in ["0", "1", "NaN", "x", "500"] {
        fails_cleanly(
            &milk(&[p, "--out", out, "--tikz", "--tikz-width", v]),
            "--tikz-width",
        );
    }
    for v in ["0", "NaN", "100"] {
        fails_cleanly(&milk(&[p, "--out", out, "--tikz-font", v]), "--tikz-font");
    }
    fails_cleanly(&milk(&[p, "--out", out, "--tikz-width"]), "--tikz-width");
}

#[test]
fn filters_and_schematic_options() {
    let d = scratch("filters");
    let p = write(&d, "entrada.json", GOOD);
    let p = p.to_str().unwrap();
    let out_dir = d.join("out");
    let o = out_dir.to_str().unwrap();
    for (name, extra) in [
        ("dom", vec!["--filter", "dominant"]),
        ("disp", vec!["--filter", "disparity", "--alpha", "0.5"]),
        (
            "big",
            vec!["--filter", "largest", "--n", "2", "--represent", "design"],
        ),
        ("share", vec!["--filter", "share", "--share", "0.8"]),
        ("min", vec!["--filter", "threshold", "--min", "2"]),
        ("top", vec!["--filter", "top_k", "--k", "1"]),
        (
            "esq",
            vec![
                "--schematic",
                "--sector-slack",
                "2",
                "--fallback-slack",
                "3",
                "--spacing",
                "0.3",
                "--bridge-cap",
                "0",
            ],
        ),
    ] {
        let mut args = vec![p, "--out", o, "--name", name];
        args.extend(extra);
        let out = milk(&args);
        assert!(
            out.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let json = std::fs::read_to_string(out_dir.join(format!("{name}-spec.json"))).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        if name != "esq" {
            assert!(v["meta"]["params"]["filter"]["kind"].is_string(), "{name}");
        }
        if name == "dom" {
            assert!(String::from_utf8_lossy(&out.stdout).contains("terminais"));
        }
    }
    fails_cleanly(
        &milk(&[p, "--out", o, "--filter", "nope"]),
        "unknown filter",
    );
    fails_cleanly(&milk(&[p, "--out", o, "--filter", "share"]), "--share");
    fails_cleanly(
        &milk(&[p, "--out", o, "--filter", "share", "--share", "2"]),
        "share",
    );
    fails_cleanly(
        &milk(&[p, "--out", o, "--filter", "dominant", "--k", "5"]),
        "top_k",
    );
    fails_cleanly(
        &milk(&[p, "--out", o, "--sector-slack", "9"]),
        "sector_slack",
    );
    fails_cleanly(&milk(&[p, "--out", o, "--spacing", "x"]), "--spacing");
}

/// `GOOD` with a category on every flow (`bus` or `car`).
fn with_categories() -> String {
    let mut k = 0;
    GOOD.lines()
        .map(|l| {
            if l.contains("\"origin\"") {
                k += 1;
                l.replace(
                    "}",
                    &format!(
                        ", \"category\": \"{}\"}}",
                        if k % 2 == 0 { "bus" } else { "car" }
                    ),
                )
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn line_and_language_options() {
    let d = scratch("lines");
    let plain = write(&d, "plain.json", GOOD);
    let cats = write(&d, "cats.json", &with_categories());
    let (plain, cats) = (plain.to_str().unwrap(), cats.to_str().unwrap());
    let out = d.join("out");
    let o = out.to_str().unwrap();
    let svg = |input: &str, args: &[&str], name: &str| {
        let mut all = vec![input, "--out", o, "--name", name];
        all.extend(args);
        let r = milk(&all);
        assert!(
            r.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
        let svg = std::fs::read_to_string(out.join(format!("{name}-corredores.svg"))).unwrap();
        common::check_svg(&svg).unwrap_or_else(|e| panic!("{name}: {e}"));
        svg
    };
    // Categories are drawn as lines by default; `--lines off` draws the
    // corridors.
    let lines = svg(cats, &[], "l");
    assert!(lines.contains("class=\"line\" data-cat=\"0\"") && lines.contains("Cor = categoria"));
    let off = svg(cats, &["--lines", "off"], "off");
    assert!(!off.contains("class=\"line\"") && off.contains("Espessura = volume"));
    assert_eq!(
        off.replace("off", "x"),
        svg(plain, &[], "x").replace("off", "x")
    );
    // Widths and colours.
    let flow = svg(cats, &["--line-width", "flow"], "flow");
    assert!(flow.contains("Espessura = volume") && flow != lines.replace("l-", "flow-"));
    assert_eq!(svg(cats, &["--line-width", "fixed"], "l"), lines);
    let col = svg(cats, &["--line-colours", "#112233, #ABC"], "col");
    assert!(col.contains("stroke=\"#112233\"") && col.contains("stroke=\"#ABC\""));
    // English: no Portuguese left in the fixed texts; Portuguese is the default.
    let en = svg(cats, &["--lang", "en"], "en");
    assert!(
        en.contains("Colour = category")
            && en.contains("of the volume in")
            && !en.contains("do volume em")
    );
    assert_eq!(svg(cats, &["--lang", "pt"], "l"), lines);
    let en_plain = svg(plain, &["--lang", "en"], "enp");
    assert!(en_plain.contains("Width = volume") && !en_plain.contains("Espessura"));
    // The page follows the language.
    let r = milk(&[cats, "--out", o, "--name", "page", "--html", "--lang", "en"]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let page = std::fs::read_to_string(out.join("page.html")).unwrap();
    assert!(
        page.contains("<html lang=\"en\">")
            && page.contains("Find a place")
            && page.contains("\"lang\":\"en\"")
    );
    assert!(page.contains("\"cats\":{"));

    // Nonsense is refused, clearly.
    for (input, args, needle) in [
        (
            cats,
            &["--directions", "split"][..],
            "--directions split and --stroke rails need --lines off",
        ),
        (
            cats,
            &["--stroke", "rails"][..],
            "--directions split and --stroke rails need --lines off",
        ),
        (
            cats,
            &["--lines", "off", "--line-width", "flow"][..],
            "need lines (not --lines off)",
        ),
        (
            cats,
            &["--lines", "off", "--line-colours", "#000"][..],
            "need lines (not --lines off)",
        ),
        (
            plain,
            &["--line-width", "flow"][..],
            "need flows with a category",
        ),
        (
            plain,
            &["--line-colours", "#000"][..],
            "need flows with a category",
        ),
        (
            cats,
            &["--line-colours", "red"][..],
            "--line-colours: \"red\" is not a colour",
        ),
        (cats, &["--line-colours", "#12345"][..], "is not a colour"),
        (cats, &["--line-width", "wide"][..], "--line-width"),
        (cats, &["--lang", "xx"][..], "--lang"),
    ] {
        let mut all = vec![input, "--out", o];
        all.extend(args);
        fails_cleanly(&milk(&all), needle);
    }
    // Split lanes and rails stay available with `--lines off`.
    assert!(
        svg(cats, &["--lines", "off", "--directions", "split"], "split")
            .contains("cada faixa é um sentido")
    );
}

#[test]
fn group_by_level() {
    // Four zones in two municipalities in one region: one file, three figures.
    let d = scratch("levels");
    let p = write(
        &d,
        "niveis.json",
        r#"{"nodes": [
            {"id": "z1", "x": 0, "y": 0, "groups": {"municipio": "m1", "regiao": "r"}},
            {"id": "z2", "x": 2, "y": 1, "groups": {"municipio": "m1", "regiao": "r"}},
            {"id": "z3", "x": 10, "y": 0, "groups": {"municipio": "m2", "regiao": "r"}},
            {"id": "z4", "x": 12, "y": 2, "groups": {"municipio": "m2", "regiao": "r"}}],
          "flows": [{"origin": "z1", "destination": "z2", "value": 4}, {"origin": "z1", "destination": "z3", "value": 3},
                    {"origin": "z4", "destination": "z2", "value": 2}, {"origin": "z3", "destination": "z4", "value": 1}]}"#,
    );
    let p = p.to_str().unwrap();
    let out = d.join("out");
    let o = out.to_str().unwrap();
    let mut internal = Vec::new();
    for (name, level) in [
        ("zona", None),
        ("municipio", Some("municipio")),
        ("regiao", Some("regiao")),
    ] {
        let mut args = vec![p, "--out", o, "--name", name];
        if let Some(l) = level {
            args.extend(["--group", l]);
        }
        let run = milk(&args);
        assert!(
            run.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let v: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(out.join(format!("{name}-spec.json"))).unwrap(),
        )
        .unwrap();
        let a = &v["meta"]["accounting"];
        assert_eq!(a["total"], 10.0);
        internal.push(a["internal"].as_f64().unwrap());
        assert_eq!(
            v["meta"]["params"]["group"],
            level.map_or(serde_json::json!(false), |l| serde_json::json!(l))
        );
    }
    assert_eq!(internal, [0.0, 5.0, 10.0]);
    // A level that no node has.
    fails_cleanly(
        &milk(&[p, "--out", o, "--group", "estado"]),
        "level `estado`",
    );
    // The value is optional: `--group` before another option or the input.
    assert!(milk(&["--group", p, "--out", o]).status.success());
}
