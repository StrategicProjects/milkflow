//! The TikZ output (chapter 12): drawn from the same scene as the SVG
//! (the same bands, connectors, labels), well-formed LaTeX, inert labels,
//! every style option visible in the picture, nothing dropped in silence,
//! determinism, and the JSON door unchanged without the option. The
//! compilation test runs pdflatex (and lualatex) when they are on the
//! PATH, and says it skipped otherwise.

use milkflow::pipeline::{self, Options};
use milkflow::svg::{
    self, Corners, Directions, Lang, LinesStyle, Palette, PlaceShape, Stroke, Style, Theme,
};
use milkflow::tikz::{self, TikzOptions};

const INPUT: &str = r#"{"nodes":[
 {"id":"a","x":0,"y":0,"label":"A & B"},
 {"id":"b","x":10,"y":0,"label":"50%"},
 {"id":"c","x":5,"y":8,"label":"R$ 10"},
 {"id":"d","x":15,"y":9,"label":"São José_do #1"},
 {"id":"e","x":20,"y":2,"label":"{x}"},
 {"id":"f","x":8,"y":-6,"label":"~^\\"},
 {"id":"g","x":-6,"y":6,"label":"\\input{/etc/passwd} \\end{tikzpicture} }}}"}
],
"flows":[
 {"origin":"a","destination":"b","value":500},{"origin":"b","destination":"c","value":300},
 {"origin":"c","destination":"d","value":200},{"origin":"a","destination":"d","value":100},
 {"origin":"d","destination":"e","value":250},{"origin":"f","destination":"a","value":80},
 {"origin":"g","destination":"c","value":60},{"origin":"a","destination":"a","value":30}
],
"boundary":[[[-8,-8],[26,-8],[26,11],[-8,11],[-8,-8]]]}"#;

fn run(schematic: bool) -> pipeline::Run {
    let input = serde_json::from_str(INPUT).unwrap();
    pipeline::run(
        &input,
        &Options {
            k: 0,
            schematic,
            ..Default::default()
        },
    )
    .unwrap()
}

/// The synthetic city (exemplos/cidade.json): flows with a category.
fn city(style: Style) -> pipeline::Run {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/cidade.json");
    let input = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    pipeline::run(
        &input,
        &Options {
            style,
            ..Default::default()
        },
    )
    .unwrap()
}

/// Braces balanced outside comments and escapes; `\begin`/`\end` paired.
fn balanced(tex: &str) -> bool {
    let mut depth = 0i64;
    let mut chars = tex.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '%' => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

fn envs(tex: &str, what: &str) -> usize {
    tex.matches(&format!("\\{what}{{")).count()
}

fn count(text: &str, what: &str) -> usize {
    text.matches(what).count()
}

#[test]
fn the_picture_is_balanced_and_labels_are_inert() {
    let r = run(false);
    for standalone in [false, true] {
        let tex = r.tikz(&TikzOptions {
            standalone,
            ..Default::default()
        });
        assert!(balanced(&tex), "unbalanced braces");
        assert_eq!(envs(&tex, "begin"), envs(&tex, "end"));
        assert_eq!(tex.matches("\\begin{tikzpicture}").count(), 1);
        assert_eq!(tex.matches("\\end{tikzpicture}").count(), 1);
        assert!(!tex.contains("\\input"));
        assert!(tex.contains("\\textbackslash{}end\\{tikzpicture\\}"));
        assert!(tex.contains("A \\& B") && tex.contains("50\\%") && tex.contains("R\\$ 10"));
        assert!(tex.contains("São José\\_do \\#1"));
        assert_eq!(tex.starts_with("\\IfFileExists"), standalone);
        assert_eq!(
            tex.contains("\\begin{document}") && tex.ends_with("\\end{document}\n"),
            standalone
        );
        for bad in ["NaN", "nan", "inf"] {
            assert!(!tex.contains(bad), "{bad}");
        }
    }
}

/// What the SVG draws, counted in both outputs: bands, places, labels,
/// leaders, connectors, lines, legend samples of the classes.
fn same_counts(svg: &str, tex: &str, what: &str) {
    let svg_labels = count(svg, "<text class=\"label\"");
    assert_eq!(count(tex, "% label node "), svg_labels, "{what}: labels");
    assert_eq!(
        count(tex, "\\draw[milkflow leader,"),
        count(svg, "<line class=\"leader\""),
        "{what}: leaders"
    );
    assert_eq!(
        count(tex, "% segment "),
        count(svg, "<g class=\"seg\""),
        "{what}: segments"
    );
    assert_eq!(
        count(tex, "; % node "),
        count(svg, "<g class=\"place\""),
        "{what}: places"
    );
    assert_eq!(
        count(tex, "; % line ") - count(tex, "; % line end "),
        count(svg, "<path class=\"line\""),
        "{what}: lines"
    );
    // A connector is one `class="link"` element (a path, or a group of
    // tapered pieces); each end drawn over the connectors is a
    // `class="link line-end"`.
    assert_eq!(
        count(tex, "; % link "),
        count(svg, "class=\"link\""),
        "{what}: connectors"
    );
    assert_eq!(
        count(tex, "; % line end "),
        count(svg, "<path class=\"link line-end\""),
        "{what}: line ends"
    );
    let svg_strokes = count(svg, "<g class=\"seg\"");
    assert!(svg_strokes > 0, "{what}: something is drawn");
}

#[test]
fn the_picture_draws_what_the_svg_draws() {
    let cases: Vec<(&str, Style)> = vec![
        ("lines", Style::default()),
        (
            "corridors",
            Style {
                lines: LinesStyle::Off,
                ..Style::default()
            },
        ),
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
                direction_colours: true,
                ..Style::default()
            },
        ),
        (
            "smooth",
            Style {
                corners: Corners::Smooth,
                ..Style::default()
            },
        ),
    ];
    for (what, style) in cases {
        let r = city(style);
        let svg = r.svg();
        let tex = r.tikz(&TikzOptions::default());
        same_counts(&svg, &tex, what);
        // The rails and lanes: one `% rail` / `% lane` per SVG stroke.
        let rails = count(&tex, "; % rail");
        let lanes = count(&tex, "; % lane ");
        match what {
            "rails" => assert!(
                rails > count(&svg, "<g class=\"seg\""),
                "rails: several per segment"
            ),
            "split" => {
                assert!(lanes >= count(&svg, "<g class=\"seg\""));
                assert!(tex.contains("draw=milkflowtoward") && tex.contains("draw=milkflowaway"));
                assert!(count(&tex, "\\draw[milkflow separator") > 0);
            }
            _ => assert_eq!(rails + lanes, 0, "{what}"),
        }
        if what == "lines" {
            assert!(count(&tex, "; % line ") > 0 && count(&tex, "; % link ") > 0);
            assert!(tex.contains("Cor = categoria"));
        }
    }
}

#[test]
fn the_labels_are_the_svg_labels_at_the_same_places() {
    let r = city(Style::default());
    let st = Style::fitted(&r.spec, &r.style);
    let scene = svg::scene(&r.spec, &st);
    let tex = r.tikz(&TikzOptions::default());
    for l in scene.labels_placed() {
        let line = tex
            .lines()
            .find(|x| x.ends_with(&format!("% label node {}", l.node)))
            .expect("label in the picture");
        // The anchor point is the SVG's text position (shifted by the
        // inner separation for start and end anchors).
        let x = match l.anchor {
            "start" => l.x - 1.0,
            "end" => l.x + 1.0,
            _ => l.x,
        };
        assert!(
            line.contains(&format!("at ({:.2},{:.2})", x, l.y)),
            "{line}"
        );
    }
}

#[test]
fn every_style_option_changes_the_picture() {
    let base = Style {
        lines: LinesStyle::Off,
        ..Style::default()
    };
    let variants: Vec<(&str, Style)> = vec![
        ("base", base.clone()),
        (
            "dark",
            Style {
                theme: Theme::Dark,
                ..base.clone()
            },
        ),
        (
            "print",
            Style {
                theme: Theme::Print,
                ..base.clone()
            },
        ),
        (
            "basemap",
            Style {
                theme: Theme::Basemap,
                ..base.clone()
            },
        ),
        (
            "palette",
            Style {
                palette: Some(Palette::Blue),
                ..base.clone()
            },
        ),
        (
            "opacity",
            Style {
                corridor_opacity: Some(0.6),
                ..base.clone()
            },
        ),
        (
            "context",
            Style {
                context_opacity: 0.5,
                ..base.clone()
            },
        ),
        (
            "mitre",
            Style {
                corners: Corners::Mitre,
                ..base.clone()
            },
        ),
        // `smooth` rounds the bends inside a path: the geographic city
        // has none (it is checked on the schematic figure below).
        (
            "square",
            Style {
                place_shape: PlaceShape::Square,
                ..base.clone()
            },
        ),
        (
            "rails",
            Style {
                stroke: Stroke::Rails,
                ..base.clone()
            },
        ),
        (
            "rail width",
            Style {
                stroke: Stroke::Rails,
                rail_width: 2.5,
                ..base.clone()
            },
        ),
        (
            "split",
            Style {
                directions: Directions::Split,
                ..base.clone()
            },
        ),
        (
            "two colours",
            Style {
                directions: Directions::Split,
                direction_colours: true,
                ..base.clone()
            },
        ),
        (
            "lang",
            Style {
                lang: Lang::En,
                ..base.clone()
            },
        ),
        (
            "title",
            Style {
                title: "Cidade".into(),
                ..base.clone()
            },
        ),
        ("lines", Style::default()),
        (
            "line colours",
            Style {
                line_colours: vec!["#123456".into()],
                ..Style::default()
            },
        ),
    ];
    let r = city(Style::default());
    let mut seen: Vec<(&str, String)> = Vec::new();
    for (what, style) in variants {
        let st = Style::fitted(&r.spec, &style);
        let tex = tikz::render(&r.spec, &st, &TikzOptions::default());
        assert!(balanced(&tex), "{what}");
        for (other, t) in &seen {
            assert_ne!(*t, tex, "{what} draws as {other}");
        }
        seen.push((what, tex));
    }
    let esq = run(true);
    let drawn = esq.schematic.as_ref().unwrap().as_ref().unwrap();
    let round = tikz::render(
        drawn,
        &Style::fitted(drawn, &Style::default()),
        &TikzOptions::default(),
    );
    let smooth = tikz::render(
        drawn,
        &Style::fitted(
            drawn,
            &Style {
                corners: Corners::Smooth,
                ..Style::default()
            },
        ),
        &TikzOptions::default(),
    );
    assert_ne!(round, smooth, "smooth bends in the schematic figure");
    let get = |w: &str| &seen.iter().find(|(x, _)| *x == w).unwrap().1;
    assert!(get("dark").contains("milkflow background"));
    assert!(get("palette").contains("{HTML}{1F5FAD}"));
    assert!(get("opacity").contains("transparency group, opacity=0.60"));
    assert!(get("mitre").contains("line join=miter"));
    assert!(get("square").contains("rounded corners="));
    assert!(get("lang").contains("Width = volume") && get("base").contains("Espessura = volume"));
    assert!(get("line colours").contains("{HTML}{123456}"));
}

#[test]
fn what_cannot_be_drawn_is_said() {
    let r = run(false);
    let st = Style {
        accent: Some("red".into()),
        background: Some("blue}\\evil".into()),
        ..Style::fitted(&r.spec, &Style::default())
    };
    let p = tikz::picture(&r.spec, &st, &TikzOptions::default());
    assert!(
        p.notes.iter().any(|n| n.starts_with("accent \"red\"")),
        "{:?}",
        p.notes
    );
    assert!(
        p.notes
            .iter()
            .any(|n| n.starts_with("background \"blue}\\\\evil\"")),
        "{:?}",
        p.notes
    );
    for n in &p.notes {
        assert!(p.tex.contains(&format!("% Note: {n}")));
    }
    assert!(balanced(&p.tex));
    // The theme's colours stand in.
    assert!(
        p.tex
            .contains("\\definecolor{milkflowaccent}{HTML}{C9372C}")
    );
    // A character LaTeX may lack.
    let mut spec = r.spec.clone();
    spec.nodes[0].label = "Ωmega".into();
    let p = tikz::picture(
        &spec,
        &Style::fitted(&spec, &Style::default()),
        &TikzOptions::default(),
    );
    assert!(
        p.notes.iter().any(|n| n.contains("written as `?`")),
        "{:?}",
        p.notes
    );
    let p = tikz::picture(
        &spec,
        &Style::fitted(&spec, &Style::default()),
        &TikzOptions {
            keep_unicode: true,
            ..Default::default()
        },
    );
    assert!(p.notes.is_empty(), "{:?}", p.notes);
    // A plain figure has nothing to say.
    let plain = tikz::picture(
        &r.spec,
        &Style::fitted(&r.spec, &Style::default()),
        &TikzOptions::default(),
    );
    assert!(plain.notes.is_empty() && !plain.tex.contains("% Note:"));
}

#[test]
fn rendering_is_deterministic_and_respects_the_size() {
    let r = run(true);
    let o = TikzOptions {
        width_cm: 9.0,
        ..Default::default()
    };
    assert_eq!(r.tikz(&o), r.tikz(&o));
    assert_eq!(r.schematic_tikz(&o), r.schematic_tikz(&o));
    assert!(
        r.tikz(&o).lines().next().unwrap().contains(": 9.00 x "),
        "the figure is 9 cm wide"
    );
    // A tall figure is fitted by height.
    let tall = TikzOptions {
        width_cm: 30.0,
        max_height_cm: 5.0,
        ..Default::default()
    };
    let first = r.tikz(&tall);
    let first = first.lines().next().unwrap();
    assert!(first.contains(" x 5.00 cm"), "{first}");
}

#[test]
fn a_label_size_reruns_the_placement_with_it() {
    let r = city(Style::default());
    let st = Style::fitted(&r.spec, &r.style);
    let o = TikzOptions {
        label_pt: Some(9.0),
        ..Default::default()
    };
    let fs = tikz::figure_style(&r.spec, &st, &o);
    assert!(fs.font_size > st.font_size);
    let tex = tikz::render(&r.spec, &st, &o);
    // An ordinary label is 9 pt.
    assert!(
        tex.contains("\\fontsize{9.00}{10.80}"),
        "ordinary labels at 9 pt"
    );
    // The twin SVG has the same labels.
    let twin = svg::render(&r.spec, &fs);
    assert_eq!(
        count(&tex, "% label node "),
        count(&twin, "<text class=\"label\"")
    );
    // Without a size the figure is the SVG of the style itself.
    assert_eq!(
        tikz::figure_style(&r.spec, &st, &TikzOptions::default()).font_size,
        st.font_size
    );
}

#[test]
fn non_finite_geometry_writes_no_bad_number() {
    let r = run(false);
    let mut spec = r.spec.clone();
    spec.nodes[0].pos = [f64::NAN, 1.0];
    spec.nodes[1].size = f64::INFINITY;
    spec.segments[0].path[0] = [f64::INFINITY, 0.0];
    spec.boundary.push(vec![[f64::NAN, f64::NAN], [1.0, 1.0]]);
    let st = Style {
        class_widths: vec![f64::NAN, -1.0],
        radius_max: f64::NAN,
        ..Style::default()
    };
    let tex = tikz::render(
        &spec,
        &st,
        &TikzOptions {
            width_cm: f64::NAN,
            label_pt: Some(-3.0),
            ..Default::default()
        },
    );
    assert!(balanced(&tex));
    for bad in ["NaN", "nan", "inf"] {
        assert!(!tex.contains(bad), "{bad}");
    }
    // An empty spec still makes a picture.
    spec.nodes.clear();
    spec.segments.clear();
    spec.boundary.clear();
    spec.legend.width_classes.clear();
    let tex = tikz::render(&spec, &Style::default(), &TikzOptions::default());
    assert!(balanced(&tex) && tex.contains("\\end{tikzpicture}"));
}

#[test]
fn the_json_door_adds_tikz_only_when_asked() {
    let plain = pipeline::run_json(INPUT, r#"{"k":0,"schematic":true}"#).unwrap();
    let off = pipeline::run_json(INPUT, r#"{"k":0,"schematic":true,"tikz":false}"#).unwrap();
    assert_eq!(plain, off);
    assert!(!plain.contains("\"tikz\""));
    let on: serde_json::Value = serde_json::from_str(
        &pipeline::run_json(INPUT, r#"{"k":0,"schematic":true,"tikz":true}"#).unwrap(),
    )
    .unwrap();
    assert!(on["tikz"].as_str().unwrap().starts_with("% milkflow"));
    assert!(
        on["schematic_tikz"]
            .as_str()
            .unwrap()
            .contains("\\begin{tikzpicture}")
    );
    let plain: serde_json::Value = serde_json::from_str(&plain).unwrap();
    assert_eq!(on["svg"], plain["svg"]);
    assert_eq!(on["spec"], plain["spec"]);
}

/// Compiles standalone figures with pdflatex (and lualatex when found);
/// skips, saying so, when pdflatex is not on the PATH.
#[test]
fn the_standalone_document_compiles() {
    let found = |e: &str| {
        std::process::Command::new(e)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    };
    if !found("pdflatex") {
        eprintln!("skipped: pdflatex is not on PATH");
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("milk-tikz");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let o = TikzOptions {
        standalone: true,
        ..Default::default()
    };
    let r = run(true);
    std::fs::write(dir.join("geo.tex"), r.tikz(&o)).unwrap();
    std::fs::write(dir.join("esq.tex"), r.schematic_tikz(&o).unwrap()).unwrap();
    std::fs::write(dir.join("linhas.tex"), city(Style::default()).tikz(&o)).unwrap();
    let split = Style {
        lines: LinesStyle::Off,
        directions: Directions::Split,
        direction_colours: true,
        corners: Corners::Mitre,
        place_shape: PlaceShape::Square,
        ..Style::default()
    };
    std::fs::write(dir.join("sentidos.tex"), city(split).tikz(&o)).unwrap();
    for (engine, names) in [
        ("pdflatex", &["geo", "esq", "linhas", "sentidos"][..]),
        ("lualatex", &["linhas"][..]),
    ] {
        if !found(engine) {
            eprintln!("skipped: {engine} is not on PATH");
            continue;
        }
        for name in names {
            let out = std::process::Command::new(engine)
                .args([
                    "-interaction=nonstopmode",
                    "-halt-on-error",
                    "-no-shell-escape",
                    &format!("{name}.tex"),
                ])
                .current_dir(&dir)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{engine} {name}: {}",
                String::from_utf8_lossy(&out.stdout)
            );
            assert!(dir.join(format!("{name}.pdf")).exists());
        }
    }
}
