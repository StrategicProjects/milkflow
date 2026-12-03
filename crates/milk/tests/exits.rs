//! The ends of segments cut at the edge of a map framed on the boundary
//! (`Style::exits`, chapter 7, "Framing on the boundary"): `arrow` draws
//! the former figure to the byte, `dashed` and `fade` draw no arrowhead
//! and continue every stroke past the crossing, inside the view, in the
//! SVG, the TikZ picture and the GeoJSON alike.

mod common;

use common::sha256;
use milkflow::pipeline::{self, Options};
use milkflow::svg::{self, Corners, Directions, Exits, Role, Scene, Stroke, Style, Theme, Xy};
use milkflow::{geojson, tikz};
use serde_json::Value;
use std::path::PathBuf;

/// Places inside a square boundary and two far outside it.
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

/// The same with categories: the lines mode.
const FAR_LINES: &str = r#"{"nodes":[
 {"id":"a","x":0,"y":0,"label":"Alfa"},{"id":"b","x":10,"y":0,"label":"Beta"},
 {"id":"c","x":5,"y":9,"label":"Gama"},{"id":"d","x":10,"y":10,"label":"Delta"},
 {"id":"x","x":80,"y":60,"label":"Longe"},{"id":"y","x":-50,"y":-40,"label":"Fora"}],
"flows":[
 {"origin":"a","destination":"b","value":500,"category":"p"},
 {"origin":"b","destination":"c","value":300,"category":"q"},
 {"origin":"c","destination":"d","value":200,"category":"p"},
 {"origin":"d","destination":"x","value":900,"category":"p"},
 {"origin":"d","destination":"x","value":400,"category":"q"},
 {"origin":"c","destination":"x","value":300,"category":"r"},
 {"origin":"x","destination":"a","value":400,"category":"q"},
 {"origin":"y","destination":"a","value":300,"category":"r"},
 {"origin":"y","destination":"a","value":200,"category":"p"}],
"boundary":[[[-1,-1],[11,-1],[11,11],[-1,11],[-1,-1]]]}"#;

fn tests_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests")
}

/// `options` (JSON) with `style.exits` set to `exits`.
fn with_exits(options: &str, exits: &str) -> String {
    let mut o: Value = serde_json::from_str(options).unwrap();
    let style = o
        .as_object_mut()
        .unwrap()
        .entry("style")
        .or_insert_with(|| Value::Object(Default::default()));
    style["exits"] = Value::String(exits.into());
    o.to_string()
}

/// With `exits: arrow`, the SVG, TikZ and GeoJSON of `FAR` framed on the
/// boundary, frozen when the option was added (the arrow path of the scene
/// is the former code; the GeoJSON digests below prove it on references
/// written before).
#[test]
fn arrow_digests_of_the_three_renderers_are_frozen() {
    let r = run(
        FAR,
        Style {
            frame_on_boundary: true,
            exits: Exits::Arrow,
            ..Style::default()
        },
    );
    let st = Style::fitted(&r.spec, &r.style);
    let svg = svg::render(&r.spec, &st);
    let tex = tikz::render(&r.spec, &st, &Default::default());
    let geo = geojson::render(&r.spec, &st);
    assert!(svg.contains("<g class=\"exits\""));
    for (what, text, want) in [
        (
            "svg",
            &svg,
            "a04eb6a1334c1467755de0defae3acd2e9be823326a06c25e3fc1ff2961a0f97",
        ),
        (
            "tikz",
            &tex,
            "28c6eba7dc68f03017b1b4809465aae950fabcd0343a82c06901d558746f3f4f",
        ),
        (
            "geojson",
            &geo,
            "a9541a650b1d89a010611e5d73f059bd1794054d9fc09a69bcd0f280495f25b6",
        ),
    ] {
        assert_eq!(sha256(text.as_bytes()), want, "{what}");
    }
}

/// With `exits: arrow`, the boundary-framed references written before the
/// option existed come out byte for byte: their digests are frozen here
/// (those of `tests/geojson/checksums.sha256` before the default changed).
#[test]
fn arrow_draws_exactly_the_former_figure() {
    let frozen = [
        (
            "geojson/faixas",
            "geojson",
            "1d50fd9059041514eda49207320eb427d10e888cc54900ae9299431fe2c2c46f",
        ),
        (
            "geojson/faixas",
            "schematic_geojson",
            "cee2282915a0fb22d47af0b691366448c0fe98a42de9f0b23999b4fa849f3999",
        ),
    ];
    for (case, key, want) in frozen {
        let read = |suffix: &str| {
            std::fs::read_to_string(tests_dir().join(format!("{case}{suffix}"))).unwrap()
        };
        let options = with_exits(&read(".options.json"), "arrow");
        let out: Value =
            serde_json::from_str(&pipeline::run_json(&read(".input.json"), &options).unwrap())
                .unwrap();
        let text = out[key].as_str().unwrap();
        // The case has arrowheads: what the option changes.
        assert!(text.contains(r#""kind":"exit""#), "{case} {key}: no exit");
        assert_eq!(sha256(text.as_bytes()), want, "{case} {key}");
    }
}

fn scene_of<'a>(spec: &'a milkflow::model::FlowSpec, style: &Style) -> Scene<'a> {
    svg::scene(spec, &Style::fitted(spec, style))
}

fn run(input: &str, style: Style) -> pipeline::Run {
    let input = serde_json::from_str(input).unwrap();
    pipeline::run(
        &input,
        &Options {
            k: 0,
            style,
            ..Default::default()
        },
    )
    .unwrap()
}

fn dist(a: Xy, b: Xy) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// Distance from `p` to the polyline.
fn off_line(p: Xy, line: &[Xy]) -> f64 {
    line.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            dist(p, (a.0 + t * dx, a.1 + t * dy))
        })
        .fold(f64::INFINITY, f64::min)
}

/// Every stroke mode, theme, corners and fading the ends must survive.
fn styles(exits: Exits) -> Vec<(String, &'static str, Style)> {
    let mut v = Vec::new();
    let base = Style {
        frame_on_boundary: true,
        exits,
        ..Style::default()
    };
    for (what, directions, stroke, two) in [
        ("solid", Directions::Sum, Stroke::Solid, false),
        ("rails", Directions::Sum, Stroke::Rails, false),
        ("split", Directions::Split, Stroke::Solid, false),
        ("split two colours", Directions::Split, Stroke::Solid, true),
    ] {
        for corners in [
            Corners::Round,
            Corners::Mitre,
            Corners::Smooth,
            Corners::Bevel,
        ] {
            v.push((
                format!("{what} {corners:?}"),
                FAR,
                Style {
                    directions,
                    stroke,
                    direction_colours: two,
                    corners,
                    ..base.clone()
                },
            ));
        }
    }
    for theme in [Theme::Light, Theme::Dark, Theme::Print, Theme::Basemap] {
        v.push((
            format!("solid {theme:?} faded translucent"),
            FAR,
            Style {
                theme,
                fade: 0.6,
                corridor_opacity: Some(0.7),
                ..base.clone()
            },
        ));
    }
    for corners in [Corners::Round, Corners::Mitre, Corners::Smooth] {
        v.push((
            format!("lines {corners:?}"),
            FAR_LINES,
            Style {
                corners,
                ..base.clone()
            },
        ));
    }
    v
}

#[test]
fn dashed_and_fading_ends_have_no_head_start_at_the_cut_and_stay_in_view() {
    for exits in [Exits::Dashed, Exits::Fade] {
        for (what, input, style) in styles(exits) {
            let what = format!("{exits:?} {what}");
            let r = run(input, style.clone());
            let scene = scene_of(&r.spec, &r.style);
            assert!(scene.exits().is_empty(), "{what}: an arrowhead");
            let view = scene.view().unwrap().pad_by(1e-6);
            let bands = scene.bands();
            let ends: Vec<_> = bands.iter().flat_map(|b| &b.exits).collect();
            assert!(!ends.is_empty(), "{what}: no end past the boundary");
            assert_eq!(scene.lines_mode(), input == FAR_LINES, "{what}");
            let round = scene.style().corners != Corners::Mitre;
            let boundary: Vec<Vec<Xy>> =
                scene.boundary_lines().into_iter().map(|(l, _)| l).collect();
            for b in &bands {
                for e in &b.exits {
                    assert!(e.pts.len() >= 2, "{what}");
                    for p in &e.pts {
                        assert!(view.holds(*p), "{what}: {p:?} off the view");
                    }
                    assert_eq!(e.dash.is_some(), exits == Exits::Dashed, "{what}");
                    assert_eq!(e.step.is_some(), exits == Exits::Fade, "{what}");
                    // The stroke it continues: same role, width, ending
                    // where the end begins (dashed: one cap and one gap
                    // short of it, along the band).
                    let start = e.pts[0];
                    let gap = match e.dash {
                        Some((_, off)) => off + if round { e.width / 2.0 } else { 0.0 },
                        None => 0.0,
                    };
                    let first = e.step.is_none_or(|(i, _)| i == 0);
                    if first {
                        let near = b
                            .strokes
                            .iter()
                            .filter(|s| s.role == e.role && s.width == e.width)
                            .flat_map(|s| [s.pts[0], s.pts[s.pts.len() - 1]])
                            .map(|q| (dist(q, start) - gap).abs())
                            .fold(f64::INFINITY, f64::min);
                        assert!(
                            near < 0.05,
                            "{what}: the end starts {near} px from its stroke"
                        );
                    }
                    // A solid band crosses the boundary where its end begins.
                    if first && e.role == Role::Corridor && e.step.is_some() {
                        let d = boundary
                            .iter()
                            .map(|l| off_line(start, l))
                            .fold(f64::INFINITY, f64::min);
                        assert!(d < 0.05, "{what}: the end starts {d} px off the boundary");
                    }
                }
                // Fading: each piece a step further towards the paper.
                for w in b.exits.windows(2) {
                    if let (Some((i, n)), Some((j, m))) = (w[0].step, w[1].step) {
                        if j == i + 1 {
                            assert_eq!(n, m, "{what}");
                            assert_ne!(w[0].colour, w[1].colour, "{what}");
                        }
                    }
                }
            }
        }
    }
}

/// The three writers draw the ends of each kind, and draw them the same
/// way twice.
#[test]
fn every_renderer_draws_every_kind_of_end() {
    for (exits, name) in [
        (Exits::Arrow, "arrow"),
        (Exits::Dashed, "dashed"),
        (Exits::Fade, "fade"),
    ] {
        for input in [FAR, FAR_LINES] {
            let style = Style {
                frame_on_boundary: true,
                exits,
                corridor_opacity: Some(0.8),
                ..Style::default()
            };
            let r = run(input, style);
            let st = Style::fitted(&r.spec, &r.style);
            let svg = svg::render(&r.spec, &st);
            assert_eq!(svg, svg::render(&r.spec, &st), "{name}: deterministic");
            let tex = tikz::render(&r.spec, &st, &Default::default());
            let geo = geojson::render(&r.spec, &st);
            let g: Value = serde_json::from_str(&geo).unwrap();
            let exit_features: Vec<&Value> = g["features"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|f| f["properties"]["kind"] == "exit")
                .collect();
            assert!(!exit_features.is_empty(), "{name}: GeoJSON");
            match exits {
                Exits::Arrow => {
                    assert!(svg.contains("<g class=\"exits\""), "{name}");
                    assert!(!svg.contains("class=\"exit\"") && !svg.contains("line exit"));
                    assert!(tex.contains("\\fill[milkflow exit"), "{name}");
                    assert!(
                        exit_features
                            .iter()
                            .all(|f| f["geometry"]["type"] == "Polygon")
                    );
                }
                _ => {
                    assert!(!svg.contains("<g class=\"exits\""), "{name}: a head");
                    assert!(
                        svg.contains("class=\"exit\"") || svg.contains("class=\"line exit\""),
                        "{name}: SVG"
                    );
                    assert!(tex.contains("\\draw[milkflow exit"), "{name}: TikZ");
                    assert!(!tex.contains("\\fill[milkflow exit"), "{name}: TikZ head");
                    // Inside the translucent group, before the places.
                    let group = svg.find("<g opacity=").unwrap();
                    let first = svg
                        .find(" exit\"")
                        .or_else(|| svg.find("\"exit\""))
                        .unwrap();
                    assert!(group < first, "{name}");
                    for f in &exit_features {
                        let p = &f["properties"];
                        assert_eq!(f["geometry"]["type"], "LineString", "{name}");
                        assert_eq!(p["cap"], "butt", "{name}");
                        assert!(p["width"].is_number() && p["colour"].is_string());
                        if exits == Exits::Dashed {
                            assert!(svg.contains("stroke-dasharray"), "{name}");
                            assert!(tex.contains("dash pattern=on"), "{name}");
                            let d = p["dash"].as_array().unwrap();
                            assert!(d.len() == 2 && d.iter().all(|x| x.as_f64().unwrap() > 0.0));
                        } else {
                            assert!(p["step"].as_u64().unwrap() < p["steps"].as_u64().unwrap());
                            assert!(p.get("dash").is_none());
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn exits_is_read_from_json_and_checked() {
    for (json, e) in [
        ("arrow", Exits::Arrow),
        ("dashed", Exits::Dashed),
        ("fade", Exits::Fade),
    ] {
        let st: Style = serde_json::from_str(&format!(r#"{{"exits":"{json}"}}"#)).unwrap();
        assert_eq!(st.exits, e);
    }
    assert_eq!(Style::default().exits, Exits::Fade);
    assert_eq!(Exits::default(), Exits::Fade);
    for bad in [
        r#"{"exits":"Arrow"}"#,
        r#"{"exits":"dots"}"#,
        r#"{"exits":1}"#,
        r#"{"exits":null}"#,
    ] {
        assert!(serde_json::from_str::<Style>(bad).is_err(), "{bad}");
    }
    // Through the JSON door.
    let bad = pipeline::run_json(FAR, r#"{"style":{"exits":"dots"}}"#);
    assert!(bad.is_err());
}
