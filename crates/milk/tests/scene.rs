//! The scene of chapter 7 (`svg::scene`), the geometric layer that the
//! SVG and the TikZ writers share: a map framed on the boundary draws
//! nothing outside the canvas, and in the modes where bundles are
//! obstacles (lines, split lanes, rails) no label lies on a bundle.
//!
//! The public data files (`rmr_municipios.json`, `regic_pe.json`) are used
//! when found in `MILK_DATA`, `data/` or `../../../data/` of the
//! workspace; otherwise those cases are skipped, saying so.

use milkflow::pipeline::{self, Options};
use milkflow::svg::{self, Directions, Exits, LinesStyle, Rect, Scene, Stroke, Style, Xy};
use std::path::PathBuf;

fn workspace() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(name: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("MILK_DATA")
        .map(PathBuf::from)
        .into_iter()
        .collect();
    dirs.push(workspace().join("data"));
    dirs.push(workspace().join("../../../data"));
    dirs.into_iter().map(|d| d.join(name)).find(|p| p.is_file())
}

fn run_file(path: &std::path::Path, opts: Options) -> pipeline::Run {
    let input = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    pipeline::run(&input, &opts).unwrap()
}

/// Everything the scene draws stays on the canvas: every stroke with its
/// half width, every symbol with its halo, labels, leaders, arrowheads.
fn check_on_canvas(scene: &Scene, what: &str) {
    let (w, h) = scene.size();
    let inside = |p: Xy, r: f64, kind: &str| {
        assert!(
            p.0 - r >= -1e-6 && p.0 + r <= w + 1e-6 && p.1 - r >= -1e-6 && p.1 + r <= h + 1e-6,
            "{what}: {kind} at ({:.1}, {:.1}) ± {r:.1} leaves the canvas {w:.1} × {h:.1}",
            p.0,
            p.1
        );
    };
    for b in scene.bands() {
        for (pts, cw) in &b.casings {
            pts.iter().for_each(|p| inside(*p, cw / 2.0, "casing"));
        }
        for s in &b.strokes {
            s.pts
                .iter()
                .for_each(|p| inside(*p, s.width / 2.0, "stroke"));
        }
    }
    for l in scene.links() {
        for (c, lw) in &l.pieces {
            c.sample()
                .iter()
                .for_each(|p| inside(*p, lw / 2.0 + 1.0, "connector"));
        }
    }
    for e in scene.exits() {
        e.triangle()
            .iter()
            .for_each(|p| inside(*p, 0.0, "arrowhead"));
    }
    for b in scene.bands() {
        for e in &b.exits {
            e.pts
                .iter()
                .for_each(|p| inside(*p, e.width / 2.0, "end past the boundary"));
        }
    }
    for d in scene.discs().iter().flatten() {
        inside((d.x, d.y), d.ring + 1.8, "symbol");
        if let Some((a, b)) = d.stub {
            inside(a, 0.8, "stub");
            inside(b, 0.8, "stub");
        }
    }
    for l in scene.labels_placed() {
        inside((l.halo.x0, l.halo.y0), 0.0, "label");
        inside((l.halo.x1, l.halo.y1), 0.0, "label");
        if let Some((a, b)) = l.leader {
            inside(a, 1.3, "leader");
            inside(b, 1.3, "leader");
        }
    }
}

const FAR: &str = r#"{"nodes":[
 {"id":"a","x":0,"y":0,"label":"Alfa"},{"id":"b","x":10,"y":0,"label":"Beta"},
 {"id":"c","x":5,"y":9,"label":"Gama"},{"id":"d","x":10,"y":10,"label":"Delta"},
 {"id":"x","x":80,"y":60,"label":"Longe"},{"id":"y","x":-50,"y":-40,"label":"Fora"}],
"flows":[
 {"origin":"a","destination":"b","value":500},{"origin":"b","destination":"c","value":300},
 {"origin":"c","destination":"d","value":200},{"origin":"d","destination":"x","value":900},
 {"origin":"x","destination":"a","value":400},{"origin":"y","destination":"a","value":300},
 {"origin":"y","destination":"x","value":50}],
"boundary":[[[-1,-1],[11,-1],[11,11],[-1,11],[-1,-1]]]}"#;

#[test]
fn a_map_framed_on_the_boundary_draws_nothing_off_the_canvas() {
    let input = serde_json::from_str(FAR).unwrap();
    for (directions, stroke, exits) in [Directions::Sum, Directions::Split]
        .into_iter()
        .flat_map(|d| [Stroke::Solid, Stroke::Rails].map(|s| (d, s)))
        .flat_map(|(d, s)| [Exits::Arrow, Exits::Dashed, Exits::Fade].map(|e| (d, s, e)))
    {
        {
            let style = Style {
                frame_on_boundary: true,
                directions,
                stroke,
                exits,
                ..Style::default()
            };
            let r = pipeline::run(
                &input,
                &Options {
                    k: 0,
                    style,
                    ..Default::default()
                },
            )
            .unwrap();
            let st = Style::fitted(&r.spec, &r.style);
            let scene = svg::scene(&r.spec, &st);
            let what = format!("{directions:?} {stroke:?} {exits:?}");
            check_on_canvas(&scene, &what);
            assert_eq!(scene.places_outside(), 2, "{what}");
            let ends = scene.bands().iter().map(|b| b.exits.len()).sum::<usize>();
            assert_eq!(
                (scene.exits().is_empty(), ends == 0),
                (exits != Exits::Arrow, exits == Exits::Arrow),
                "{what}: the corridors that leave end with an arrow, dashed or fading"
            );
            let svg = r.svg();
            assert!(svg.contains("2 lugares fora do quadro"), "{what}");
            assert_eq!(
                svg.contains("<g class=\"exits\""),
                exits == Exits::Arrow,
                "{what}"
            );
            // The pairs figure stops its lines at the same edge.
            let view = scene.view().unwrap();
            let pairs = r.pairs_svg(&vec![true; r.problem.pairs.len()]);
            for line in pairs
                .lines()
                .filter(|l| l.starts_with("<line x1=") && l.contains("<title>"))
            {
                let num = |k: &str| -> f64 {
                    let i = line.find(&format!(" {k}=\"")).unwrap() + k.len() + 3;
                    line[i..].split('"').next().unwrap().parse().unwrap()
                };
                for p in [(num("x1"), num("y1")), (num("x2"), num("y2"))] {
                    assert!(
                        view.pad_by(0.1).holds(p),
                        "{what}: pair line end {p:?} off the map"
                    );
                }
            }
        }
    }
    // Without the option, every place is drawn and nothing is cut.
    let r = pipeline::run(
        &input,
        &Options {
            k: 0,
            ..Default::default()
        },
    )
    .unwrap();
    let scene = svg::scene(&r.spec, &Style::fitted(&r.spec, &r.style));
    assert_eq!(scene.places_outside(), 0);
    assert!(scene.exits().is_empty() && scene.view().is_none());
    check_on_canvas(&scene, "unframed");
}

#[test]
fn regic_framed_on_the_boundary_stays_on_the_canvas() {
    let Some(path) = data("regic_pe.json") else {
        eprintln!("skipped: regic_pe.json not found (set MILK_DATA)");
        return;
    };
    let opts: Options = serde_json::from_str(
        r#"{"filter":{"kind":"dominant"},"represent":"design","style":{"frame_on_boundary":true,"max_labels":40}}"#,
    )
    .unwrap();
    let r = run_file(&path, opts);
    let scene = svg::scene(&r.spec, &Style::fitted(&r.spec, &r.style));
    check_on_canvas(&scene, "regic");
    assert!(scene.places_outside() > 0);
    // The default `exits: fade`: no arrowhead, the strokes go on.
    assert!(scene.exits().is_empty());
    assert!(scene.bands().iter().any(|b| !b.exits.is_empty()));
}

/// Whether the polyline, `w` wide, meets the rectangle.
fn meets(r: &Rect, pts: &[Xy], w: f64) -> bool {
    let r = Rect {
        x0: r.x0 - w / 2.0,
        y0: r.y0 - w / 2.0,
        x1: r.x1 + w / 2.0,
        y1: r.y1 + w / 2.0,
    };
    pts.windows(2).any(|s| {
        let (a, b) = (s[0], s[1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for (p, q) in [
            (-dx, a.0 - r.x0),
            (dx, r.x1 - a.0),
            (-dy, a.1 - r.y0),
            (dy, r.y1 - a.1),
        ] {
            if p == 0.0 {
                if q < 0.0 {
                    return false;
                }
            } else {
                let t = q / p;
                if p < 0.0 {
                    t0 = t0.max(t);
                } else {
                    t1 = t1.min(t);
                }
                if t0 > t1 {
                    return false;
                }
            }
        }
        true
    })
}

/// No label's text (its halo inset by 1 px) meets a stroke, a connector
/// or the end of a line.
fn check_labels_off_bundles(scene: &Scene, what: &str) {
    let mut n = 0;
    for l in scene.labels_placed() {
        let text = Rect {
            x0: l.halo.x0 + 1.0,
            y0: l.halo.y0 + 1.0,
            x1: l.halo.x1 - 1.0,
            y1: l.halo.y1 - 1.0,
        };
        for b in scene.bands() {
            for s in &b.strokes {
                assert!(
                    !meets(&text, &s.pts, s.width),
                    "{what}: label {:?} on segment {}",
                    l.text,
                    b.segment
                );
            }
        }
        for k in scene.links() {
            for (c, w) in &k.pieces {
                assert!(
                    !meets(&text, &c.sample(), *w),
                    "{what}: label {:?} on a connector at node {}",
                    l.text,
                    k.node
                );
            }
        }
        for e in scene.line_ends() {
            assert!(
                !meets(&text, &e.pts, e.width),
                "{what}: label {:?} on a line end",
                l.text
            );
        }
        n += 1;
    }
    assert!(n > 0, "{what}: some label is placed");
}

#[test]
fn no_label_lies_on_a_bundle() {
    let city = workspace().join("exemplos/cidade.json");
    let styles = [
        ("lines", Style::default()),
        (
            "rails",
            Style {
                lines: LinesStyle::Off,
                stroke: Stroke::Rails,
                ..Style::default()
            },
        ),
        (
            "split",
            Style {
                lines: LinesStyle::Off,
                directions: Directions::Split,
                ..Style::default()
            },
        ),
    ];
    for (what, style) in &styles {
        for schematic in [false, true] {
            let r = run_file(
                &city,
                Options {
                    style: style.clone(),
                    schematic,
                    ..Default::default()
                },
            );
            let scene = svg::scene(&r.spec, &Style::fitted(&r.spec, &r.style));
            check_labels_off_bundles(&scene, &format!("city {what}"));
            if let Some(Ok(drawn)) = &r.schematic {
                let base = Style {
                    frame_on_boundary: false,
                    ..r.style.clone()
                };
                let scene = svg::scene(drawn, &Style::fitted(drawn, &base));
                check_labels_off_bundles(&scene, &format!("city schematic {what}"));
            }
        }
    }
    match data("rmr_municipios.json") {
        Some(rmr) => {
            for (what, style) in &styles[1..] {
                let r = run_file(
                    &rmr,
                    Options {
                        style: style.clone(),
                        ..Default::default()
                    },
                );
                let scene = svg::scene(&r.spec, &Style::fitted(&r.spec, &r.style));
                check_labels_off_bundles(&scene, &format!("rmr {what}"));
            }
        }
        None => eprintln!("skipped: rmr_municipios.json not found (set MILK_DATA)"),
    }
}

#[test]
fn the_scene_is_what_the_svg_draws() {
    let city = workspace().join("exemplos/cidade.json");
    let r = run_file(&city, Options::default());
    let st = Style::fitted(&r.spec, &r.style);
    let scene = svg::scene(&r.spec, &st);
    let svg = r.svg();
    let lines: usize = scene.bands().iter().map(|b| b.strokes.len()).sum();
    assert_eq!(svg.matches("<path class=\"line\"").count(), lines);
    assert_eq!(
        svg.matches("<text class=\"label\"").count(),
        scene.labels_placed().len()
    );
    assert_eq!(svg.matches("class=\"link\"").count(), scene.links().len());
    assert_eq!(
        svg.matches("class=\"link line-end\"").count(),
        scene.line_ends().len()
    );
    assert!(svg.contains(&scene.honesty()));
    let (w, h) = scene.size();
    assert!(svg.starts_with(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.1}\" height=\"{h:.1}\""
    )));
}
