//! `milkflow` — the command line: one input, three figures.
//!
//! ```text
//! milkflow INPUT.json [--out DIR] [--name NAME] [--group [LEVEL]]
//!                 [--aggregate K] [--aggregate-keep ID,ID,...]
//!                 [--aggregate-method ward|gravity] [--k N] [--mu X]
//!                 [--max-stretch T] [--skeleton delaunay|input]
//!                 [--represent all|design] [--title TEXT] [--labels N]
//!                 [--frame all|boundary] [--schematic] [--html] [--geojson] [--pdf]
//!                 [--theme light|dark|print|basemap] [--directions sum|split]
//!                 [--stroke solid|rails] [--opacity X]
//!                 [--tikz [picture|standalone]] [--tikz-width CM] [--tikz-font PT]
//!                 [--palette red|blue|green|amber|purple|graphite]
//!                 [--direction-colours] [--corners round|mitre|smooth|bevel]
//!                 [--corner-radius PX] [--fade X] [--place-shape circle|square]
//!                 [--exits arrow|dashed|fade]
//!                 [--rail-width PX] [--rail-gap PX] [--max-rails N]
//!                 [--lines auto|off] [--max-categories N]
//!                 [--filter top_k|dominant|disparity|largest|share|threshold]
//!                 [--alpha A] [--n N] [--share S] [--min V]
//!                 [--sector-slack N] [--fallback-slack N] [--spacing X]
//!                 [--bridge-cap X] [--pin] [--ortho]
//!                 [--line-width fixed|flow] [--line-colours "#RGB,#RRGGBB,..."]
//!                 [--lang pt|en|es|fr]
//! ```
//!
//! `--filter` chooses the pairs that design the skeleton (chapter 3; default
//! `top_k`, with `--k`): `dominant` (Nystuen & Dacey), `disparity` (with
//! `--alpha`, default 0.05), `largest` (with `--n`), `share` (with `--share`
//! in `[0, 1]`), `threshold` (with `--min`). With `dominant` the summary
//! lists the terminal places. `--sector-slack`, `--fallback-slack`,
//! `--spacing` and `--bridge-cap` are options of the schematic layout
//! (`SchematicOptions`, the ranges there). `--pin` (implies `--schematic`)
//! keeps every place at its geographic position and only bends the segments
//! to 0°, 45° and 90°, over the boundary: closer to the map, without the
//! guarantees of the grid layout. `--ortho` (implies `--pin`) bends them to
//! horizontal and vertical pieces alone. With `--corners smooth` the bends
//! are arcs of `--corner-radius`; with `--corners bevel` they are cut by a
//! straight piece that starts `--corner-radius` before the bend.
//!
//! `--lines auto` (the default) draws one line per category when the flows
//! have a `category`, at most `--max-categories` of them (default 8).
//! `--line-width` sets the width of each line: `fixed` (default, the same
//! for every line, as on a metro map) or `flow` (the corridor's class
//! width shared among its lines by their flow). `--line-colours` fixes the
//! colour of each category, in the order of the legend (`#RGB` or
//! `#RRGGBB`, separated by commas); the others take the theme's palette.
//! Both need lines: they are refused with `--lines off` or when no flow
//! has a category. The lines take the room across the corridor that
//! `--directions split` and `--stroke rails` use, so these two are refused
//! when lines are drawn (use `--lines off` to draw them).
//!
//! `--group` merges the nodes that share a `group`; `--group LEVEL`, the
//! nodes that share a group at that level of their `groups` (`{"zona": …,
//! "municipio": …}`): one input file, one figure per level. The value is
//! optional, read as for `--tikz` (not when it starts with `--` or ends
//! with `.json`).
//!
//! `--aggregate K` merges the places automatically, by proximity, until `K`
//! remain besides the places without a near neighbour, which stay alone
//! (chapter 2b of the library): each group is drawn at and named after its
//! heaviest place. `--aggregate-keep` lists, separated by
//! commas, node ids never absorbed (they may absorb others);
//! `--aggregate-method` chooses the step: `ward` (default, the neighbouring
//! pair of least Ward cost) or `gravity` (the lightest group joins the
//! neighbour of largest mass / distance²). Both need `--aggregate`. Not
//! with `--group`.
//!
//! `--lang` is the language of the fixed texts of the figures and of the
//! interactive page (default `pt`).
//!
//! `--opacity` is the opacity of the corridors, in `(0, 1]` (the theme's
//! when absent: 1, or 0.85 with `--theme basemap`). `--stroke rails` with
//! `--directions split` is refused: the lanes of the two directions are
//! drawn solid. `--direction-colours` needs `--directions split`;
//! `--corner-radius` needs `--corners smooth`; `--rail-width`, `--rail-gap`
//! and `--max-rails` need `--stroke rails`. `--rail-width` is positive,
//! `--rail-gap` and `--corner-radius` not negative, `--max-rails` at least 1.
//! `--fade X` (0 to 0.9) fades the segments towards the paper by volume
//! (`X × (1 − (volume / largest)^¼)`): the largest not at all.
//! `--exits` is how a segment cut at the edge of a map framed with
//! `--frame boundary` ends past the boundary: `fade` (default, each line
//! fades into the paper), `dashed` (each line goes on dashed) or `arrow`
//! (an arrowhead, the former look).
//!
//! Writes, in `DIR` (default `out`):
//!
//! - `NAME-corredores.svg`: the corridor figure;
//! - `NAME-todas.svg`: every pair as a straight line;
//! - `NAME-filtradas.svg`: the largest pairs as straight lines, as many as
//!   the corridor figure has segments (the fair comparison: same ink);
//! - `NAME-spec.json`: the FlowSpec;
//! - with `--schematic`, `NAME-esquematico.svg` and `NAME-esquematico-spec.json`:
//!   the octilinear layout of chapter 9. When no valid layout is found the
//!   two files are not written and the summary says why;
//! - with `--html`, `NAME.html`: the interactive page (the corridor figure,
//!   and the schematic one when there is a layout), self-contained;
//! - with `--tikz`, `NAME.tex`: the corridor figure as a `tikzpicture`
//!   (chapter 12) to `\input` in a LaTeX document; with `--tikz
//!   standalone`, a complete `standalone` document instead, which
//!   `pdflatex` or `lualatex` compile (`tools/pdf.sh`). With a schematic
//!   layout, also `NAME-esquematico.tex`. `--tikz-width` is the width of
//!   the figure in cm (default 14), `--tikz-font` the size of an ordinary
//!   label in pt (default: the SVG's type scaled with the figure, so the
//!   picture is the SVG figure; a size reruns the label placement with
//!   it). What the picture cannot draw as asked is printed as a warning
//!   (`aviso (tikz): ...`). The value after `--tikz` is optional:
//!   the next argument is taken as its value unless it starts with `--` or
//!   ends with `.json`; any value other than `picture` or `standalone` is
//!   an error;
//! - with `--geojson`, `NAME.geojson`: the corridor figure as GeoJSON
//!   (chapter 13), every paint operation in paint order, in the
//!   coordinates of the input (not longitude and latitude unless the input
//!   is); with a schematic layout, also `NAME-esquematico.geojson`;
//! - with `--pdf`, `NAME.pdf`: the corridor figure as a vector PDF, one
//!   page the size of the SVG (1 px = 1 pt), the labels as text in the Go
//!   font embedded by `rpic-render`; with a schematic layout, also
//!   `NAME-esquematico.pdf`. The figure is laid out again for it with the
//!   Go font's widths (`FontProfile::Go`), so the labels fit their halos;
//!   the `.svg` files keep the Helvetica widths. Only in a build with the
//!   `pdf` feature (`cargo install milkflow-cli --features pdf`); without
//!   it `--pdf` is an error. `tools/pdf.sh` is the LaTeX route (TikZ).

use milkflow::model::{Error, Input};
use milkflow::pipeline::{self, Options, Represent, SkeletonSource};
use milkflow::{filter, html, schematize, svg, tikz};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

struct Args {
    input: PathBuf,
    out: PathBuf,
    name: Option<String>,
    group: bool,
    /// `--group LEVEL`: aggregate by that level of the nodes' `groups`.
    group_level: Option<String>,
    aggregate: Option<usize>,
    aggregate_keep: Option<Vec<String>>,
    aggregate_method: Option<milkflow::aggregate::Method>,
    k: usize,
    mu: f64,
    max_stretch: Option<f64>,
    user_skeleton: bool,
    represent_all: bool,
    title: Option<String>,
    labels: Option<usize>,
    frame_on_boundary: bool,
    schematic: bool,
    html: bool,
    geojson: bool,
    pdf: bool,
    theme: svg::Theme,
    directions: svg::Directions,
    stroke: svg::Stroke,
    opacity: Option<f64>,
    /// `None`: no TikZ; `Some(true)`: standalone document.
    tikz: Option<bool>,
    tikz_width: f64,
    tikz_font: Option<f64>,
    palette: Option<svg::Palette>,
    direction_colours: bool,
    corners: svg::Corners,
    corner_radius: Option<f64>,
    fade: Option<f64>,
    place_shape: svg::PlaceShape,
    exits: svg::Exits,
    rail_width: Option<f64>,
    rail_gap: Option<f64>,
    max_rails: Option<usize>,
    lines: pipeline::Lines,
    max_categories: usize,
    filter: Option<String>,
    alpha: Option<f64>,
    n: Option<usize>,
    share: Option<f64>,
    min: Option<f64>,
    schematic_options: Option<schematize::SchematicOptions>,
    line_width: Option<svg::LineWidth>,
    line_colours: Option<Vec<String>>,
    lang: svg::Lang,
}

fn parse() -> Result<Args, Error> {
    let mut a = Args {
        input: PathBuf::new(),
        out: PathBuf::from("out"),
        name: None,
        group: false,
        group_level: None,
        aggregate: None,
        aggregate_keep: None,
        aggregate_method: None,
        k: 3,
        mu: 4.0,
        max_stretch: None,
        user_skeleton: false,
        represent_all: true,
        title: None,
        labels: None,
        frame_on_boundary: false,
        schematic: false,
        html: false,
        geojson: false,
        pdf: false,
        theme: svg::Theme::Light,
        directions: svg::Directions::Sum,
        stroke: svg::Stroke::Solid,
        opacity: None,
        tikz: None,
        tikz_width: 14.0,
        tikz_font: None,
        palette: None,
        direction_colours: false,
        corners: svg::Corners::Round,
        corner_radius: None,
        fade: None,
        place_shape: svg::PlaceShape::Circle,
        exits: svg::Exits::default(),
        rail_width: None,
        rail_gap: None,
        max_rails: None,
        lines: pipeline::Lines::Auto,
        max_categories: milkflow::problem::MAX_CATEGORIES,
        filter: None,
        alpha: None,
        n: None,
        share: None,
        min: None,
        schematic_options: None,
        line_width: None,
        line_colours: None,
        lang: svg::Lang::Pt,
    };
    let mut it = std::env::args().skip(1).peekable();
    let mut input = None;
    let bad = |what: &str| Error(format!("invalid or missing value for {what}"));
    while let Some(arg) = it.next() {
        let mut value = |what: &str| it.next().ok_or_else(|| bad(what));
        match arg.as_str() {
            "--out" => a.out = PathBuf::from(value("--out")?),
            "--name" => a.name = Some(value("--name")?),
            "--group" => {
                a.group = true;
                let takes = it.peek().is_some_and(|v| {
                    !v.starts_with("--") && !v.to_ascii_lowercase().ends_with(".json")
                });
                if takes {
                    a.group_level = it.next();
                }
            }
            "--aggregate" => {
                a.aggregate = Some(
                    value("--aggregate")?
                        .parse()
                        .map_err(|_| bad("--aggregate"))?,
                )
            }
            "--aggregate-method" => {
                a.aggregate_method = Some(match value("--aggregate-method")?.as_str() {
                    "ward" => milkflow::aggregate::Method::Ward,
                    "gravity" => milkflow::aggregate::Method::Gravity,
                    _ => return Err(bad("--aggregate-method")),
                })
            }
            "--aggregate-keep" => {
                a.aggregate_keep = Some(
                    value("--aggregate-keep")?
                        .split(',')
                        .map(|id| id.trim().to_string())
                        .filter(|id| !id.is_empty())
                        .collect(),
                )
            }
            "--version" | "-V" => {
                println!("milkflow {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "--schematic" => a.schematic = true,
            "--html" => a.html = true,
            "--geojson" => a.geojson = true,
            "--pdf" => {
                if !cfg!(feature = "pdf") {
                    return Err(Error(
                        "--pdf needs a build with the pdf feature: cargo install milkflow-cli --features pdf (or cargo build --release -p milkflow-cli --features pdf)".into(),
                    ));
                }
                a.pdf = true;
            }
            "--k" => a.k = value("--k")?.parse().map_err(|_| bad("--k"))?,
            "--mu" => a.mu = value("--mu")?.parse().map_err(|_| bad("--mu"))?,
            "--max-stretch" => {
                a.max_stretch = Some(
                    value("--max-stretch")?
                        .parse()
                        .map_err(|_| bad("--max-stretch"))?,
                )
            }
            "--skeleton" => {
                a.user_skeleton = match value("--skeleton")?.as_str() {
                    "delaunay" => false,
                    "input" => true,
                    _ => return Err(bad("--skeleton")),
                }
            }
            "--represent" => {
                a.represent_all = match value("--represent")?.as_str() {
                    "all" => true,
                    "design" => false,
                    _ => return Err(bad("--represent")),
                }
            }
            "--frame" => {
                a.frame_on_boundary = match value("--frame")?.as_str() {
                    "all" => false,
                    "boundary" => true,
                    _ => return Err(bad("--frame")),
                }
            }
            "--theme" => {
                a.theme = match value("--theme")?.as_str() {
                    "light" => svg::Theme::Light,
                    "dark" => svg::Theme::Dark,
                    "print" => svg::Theme::Print,
                    "basemap" => svg::Theme::Basemap,
                    _ => return Err(bad("--theme")),
                }
            }
            "--directions" => {
                a.directions = match value("--directions")?.as_str() {
                    "sum" => svg::Directions::Sum,
                    "split" => svg::Directions::Split,
                    _ => return Err(bad("--directions")),
                }
            }
            "--stroke" => {
                a.stroke = match value("--stroke")?.as_str() {
                    "solid" => svg::Stroke::Solid,
                    "rails" => svg::Stroke::Rails,
                    _ => return Err(bad("--stroke")),
                }
            }
            "--tikz" => {
                let takes = it.peek().is_some_and(|v| {
                    !v.starts_with("--") && !v.to_ascii_lowercase().ends_with(".json")
                });
                a.tikz = Some(match if takes { it.next() } else { None }.as_deref() {
                    None | Some("picture") => false,
                    Some("standalone") => true,
                    Some(_) => return Err(bad("--tikz (picture or standalone)")),
                });
            }
            "--tikz-font" => {
                a.tikz_font = Some(
                    value("--tikz-font")?
                        .parse()
                        .map_err(|_| bad("--tikz-font"))?,
                )
            }
            "--tikz-width" => {
                a.tikz_width = value("--tikz-width")?
                    .parse()
                    .map_err(|_| bad("--tikz-width"))?
            }
            "--palette" => {
                a.palette = Some(match value("--palette")?.as_str() {
                    "red" => svg::Palette::Red,
                    "blue" => svg::Palette::Blue,
                    "green" => svg::Palette::Green,
                    "amber" => svg::Palette::Amber,
                    "purple" => svg::Palette::Purple,
                    "graphite" => svg::Palette::Graphite,
                    _ => return Err(bad("--palette")),
                })
            }
            "--direction-colours" => a.direction_colours = true,
            "--corners" => {
                a.corners = match value("--corners")?.as_str() {
                    "round" => svg::Corners::Round,
                    "mitre" => svg::Corners::Mitre,
                    "smooth" => svg::Corners::Smooth,
                    "bevel" => svg::Corners::Bevel,
                    _ => return Err(bad("--corners")),
                }
            }
            "--fade" => a.fade = Some(value("--fade")?.parse().map_err(|_| bad("--fade"))?),
            "--corner-radius" => {
                a.corner_radius = Some(
                    value("--corner-radius")?
                        .parse()
                        .map_err(|_| bad("--corner-radius"))?,
                )
            }
            "--exits" => {
                a.exits = match value("--exits")?.as_str() {
                    "arrow" => svg::Exits::Arrow,
                    "dashed" => svg::Exits::Dashed,
                    "fade" => svg::Exits::Fade,
                    _ => return Err(bad("--exits")),
                };
            }
            "--place-shape" => {
                a.place_shape = match value("--place-shape")?.as_str() {
                    "circle" => svg::PlaceShape::Circle,
                    "square" => svg::PlaceShape::Square,
                    _ => return Err(bad("--place-shape")),
                }
            }
            "--rail-width" => {
                a.rail_width = Some(
                    value("--rail-width")?
                        .parse()
                        .map_err(|_| bad("--rail-width"))?,
                )
            }
            "--rail-gap" => {
                a.rail_gap = Some(
                    value("--rail-gap")?
                        .parse()
                        .map_err(|_| bad("--rail-gap"))?,
                )
            }
            "--max-rails" => {
                a.max_rails = Some(
                    value("--max-rails")?
                        .parse()
                        .map_err(|_| bad("--max-rails"))?,
                )
            }
            "--lines" => {
                a.lines = match value("--lines")?.as_str() {
                    "auto" => pipeline::Lines::Auto,
                    "off" => pipeline::Lines::Off,
                    _ => return Err(bad("--lines")),
                }
            }
            "--line-width" => {
                a.line_width = Some(match value("--line-width")?.as_str() {
                    "fixed" => svg::LineWidth::Fixed,
                    "flow" => svg::LineWidth::Flow,
                    _ => return Err(bad("--line-width")),
                })
            }
            "--line-colours" => {
                let list: Vec<String> = value("--line-colours")?
                    .split(',')
                    .map(|c| c.trim().to_string())
                    .collect();
                if let Some(c) = list.iter().find(|c| !svg::is_hex_colour(c)) {
                    return Err(Error(format!(
                        "--line-colours: {c:?} is not a colour #RGB or #RRGGBB"
                    )));
                }
                a.line_colours = Some(list);
            }
            "--lang" => {
                a.lang = match value("--lang")?.as_str() {
                    "pt" => svg::Lang::Pt,
                    "en" => svg::Lang::En,
                    "es" => svg::Lang::Es,
                    "fr" => svg::Lang::Fr,
                    _ => return Err(bad("--lang")),
                }
            }
            "--max-categories" => {
                a.max_categories = value("--max-categories")?
                    .parse()
                    .map_err(|_| bad("--max-categories"))?
            }
            "--filter" => a.filter = Some(value("--filter")?),
            "--alpha" => a.alpha = Some(value("--alpha")?.parse().map_err(|_| bad("--alpha"))?),
            "--n" => a.n = Some(value("--n")?.parse().map_err(|_| bad("--n"))?),
            "--share" => a.share = Some(value("--share")?.parse().map_err(|_| bad("--share"))?),
            "--min" => a.min = Some(value("--min")?.parse().map_err(|_| bad("--min"))?),
            "--sector-slack" | "--fallback-slack" | "--spacing" | "--bridge-cap" => {
                let v = value(&arg)?;
                let s = a.schematic_options.get_or_insert_with(Default::default);
                match arg.as_str() {
                    "--sector-slack" => s.sector_slack = v.parse().map_err(|_| bad(&arg))?,
                    "--fallback-slack" => {
                        s.fallback_slack = Some(v.parse().map_err(|_| bad(&arg))?)
                    }
                    "--spacing" => s.spacing = v.parse().map_err(|_| bad(&arg))?,
                    _ => s.bridge_cap = v.parse().map_err(|_| bad(&arg))?,
                }
            }
            "--ortho" => {
                a.schematic = true;
                let s = a.schematic_options.get_or_insert_with(Default::default);
                s.pin = true;
                s.orthogonal = true;
            }
            "--pin" => {
                a.schematic = true;
                a.schematic_options.get_or_insert_with(Default::default).pin = true;
            }
            "--opacity" => {
                a.opacity = Some(value("--opacity")?.parse().map_err(|_| bad("--opacity"))?)
            }
            "--title" => a.title = Some(value("--title")?),
            "--labels" => a.labels = Some(value("--labels")?.parse().map_err(|_| bad("--labels"))?),
            other if other.starts_with("--") => {
                return Err(Error(format!("unknown option {other}")));
            }
            other => input = Some(PathBuf::from(other)),
        }
    }
    a.input = input.ok_or_else(|| Error("usage: milkflow INPUT.json [options]".into()))?;
    if !a.mu.is_finite() || a.mu < 0.0 {
        return Err(bad("--mu"));
    }
    if let Some(t) = a.max_stretch {
        if !(t.is_finite() && t > 0.0) {
            return Err(bad("--max-stretch"));
        }
    }
    if let Some(o) = a.opacity {
        if !(o.is_finite() && o > 0.0 && o <= 1.0) {
            return Err(bad("--opacity"));
        }
    }
    if !(a.tikz_width.is_finite() && (2.0..=100.0).contains(&a.tikz_width)) {
        return Err(bad("--tikz-width (2 to 100 cm)"));
    }
    if a.tikz_font
        .is_some_and(|f| !(f.is_finite() && (3.0..=30.0).contains(&f)))
    {
        return Err(bad("--tikz-font (3 to 30 pt)"));
    }
    if a.stroke == svg::Stroke::Rails && a.directions == svg::Directions::Split {
        return Err(Error(
            "--stroke rails cannot be combined with --directions split".into(),
        ));
    }
    if let Some(f) = a.fade {
        if !(f.is_finite() && (0.0..=svg::MAX_FADE).contains(&f)) {
            return Err(bad("--fade"));
        }
    }
    if let Some(r) = a.corner_radius {
        if !(r.is_finite() && r >= 0.0) {
            return Err(bad("--corner-radius"));
        }
    }
    if let Some(w) = a.rail_width {
        if !(w.is_finite() && w > 0.0) {
            return Err(bad("--rail-width"));
        }
    }
    if let Some(g) = a.rail_gap {
        if !(g.is_finite() && g >= 0.0) {
            return Err(bad("--rail-gap"));
        }
    }
    if a.max_rails == Some(0) {
        return Err(bad("--max-rails"));
    }
    if let Some(s) = &a.schematic_options {
        s.validate()?;
    }
    if a.aggregate_keep.is_some() && a.aggregate.is_none() {
        return Err(Error("--aggregate-keep needs --aggregate".into()));
    }
    if a.aggregate_method.is_some() && a.aggregate.is_none() {
        return Err(Error("--aggregate-method needs --aggregate".into()));
    }
    if a.aggregate.is_some() && a.group {
        return Err(Error("--aggregate cannot be combined with --group".into()));
    }
    if a.direction_colours && a.directions != svg::Directions::Split {
        return Err(Error("--direction-colours needs --directions split".into()));
    }
    if a.corner_radius.is_some() && !matches!(a.corners, svg::Corners::Smooth | svg::Corners::Bevel)
    {
        return Err(Error(
            "--corner-radius needs --corners smooth or bevel".into(),
        ));
    }
    if (a.rail_width.is_some() || a.rail_gap.is_some() || a.max_rails.is_some())
        && a.stroke != svg::Stroke::Rails
    {
        return Err(Error(
            "--rail-width, --rail-gap and --max-rails need --stroke rails".into(),
        ));
    }
    if a.lines == pipeline::Lines::Off && (a.line_width.is_some() || a.line_colours.is_some()) {
        return Err(Error(
            "--line-width and --line-colours need lines (not --lines off)".into(),
        ));
    }
    Ok(a)
}

fn run() -> Result<(), Error> {
    let a = parse()?;
    let io = |e: std::io::Error| Error(format!("{}: {e}", a.input.display()));
    let text = std::fs::read_to_string(&a.input).map_err(io)?;
    let input: Input =
        serde_json::from_str(&text).map_err(|e| Error(format!("{}: {e}", a.input.display())))?;
    // The lines mode, decided by the input as the core does (C1): some
    // positive flow has a category that is not empty.
    let lines = a.lines == pipeline::Lines::Auto
        && input
            .flows
            .iter()
            .any(|f| f.value > 0.0 && f.category.as_deref().is_some_and(|c| !c.is_empty()));
    if lines && (a.directions == svg::Directions::Split || a.stroke == svg::Stroke::Rails) {
        return Err(Error(
            "the flows have categories, drawn as lines: --directions split and --stroke rails need --lines off".into(),
        ));
    }
    if !lines && (a.line_width.is_some() || a.line_colours.is_some()) {
        return Err(Error(
            "--line-width and --line-colours need flows with a category".into(),
        ));
    }
    let name = a.name.clone().unwrap_or_else(|| {
        a.input
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "milk".into())
    });

    let t0 = Instant::now();
    let mut style = svg::Style {
        title: a.title.clone().unwrap_or_else(|| name.clone()),
        frame_on_boundary: a.frame_on_boundary,
        theme: a.theme,
        directions: a.directions,
        stroke: a.stroke,
        corridor_opacity: a.opacity,
        palette: a.palette,
        direction_colours: a.direction_colours,
        corners: a.corners,
        place_shape: a.place_shape,
        exits: a.exits,
        line_width: a.line_width.unwrap_or_default(),
        line_colours: a.line_colours.clone().unwrap_or_default(),
        lang: a.lang,
        ..Default::default()
    };
    if let Some(r) = a.corner_radius {
        style.corner_radius = r;
    }
    if let Some(f) = a.fade {
        style.fade = f;
    }
    if let Some(w) = a.rail_width {
        style.rail_width = w;
    }
    if let Some(g) = a.rail_gap {
        style.rail_gap = g;
    }
    if let Some(n) = a.max_rails {
        style.max_rails = n;
    }
    if let Some(n) = a.labels {
        style.max_labels = n;
    }
    let filter = match a.filter.as_deref() {
        None => None,
        Some(kind) => {
            let missing = |what: &str| Error(format!("--filter {kind} needs {what}"));
            Some(match kind {
                "top_k" => filter::Filter::TopK { k: None },
                "dominant" => filter::Filter::Dominant {},
                "disparity" => filter::Filter::Disparity {
                    alpha: a.alpha.unwrap_or(filter::DEFAULT_ALPHA),
                },
                "largest" => filter::Filter::Largest {
                    n: a.n.ok_or_else(|| missing("--n"))?,
                },
                "share" => filter::Filter::Share {
                    share: a.share.ok_or_else(|| missing("--share"))?,
                },
                "threshold" => filter::Filter::Threshold {
                    min: a.min.ok_or_else(|| missing("--min"))?,
                },
                _ => return Err(Error(format!("unknown filter {kind}"))),
            })
        }
    };
    let opts = Options {
        group: a.group,
        group_level: a.group_level.clone(),
        aggregate: a.aggregate.map(|to| milkflow::aggregate::Aggregate {
            to,
            keep: a.aggregate_keep.clone().unwrap_or_default(),
            method: a.aggregate_method.unwrap_or_default(),
        }),
        k: a.k,
        filter,
        schematic_options: a.schematic_options.clone(),
        html: false,
        mu: a.mu,
        max_stretch: a.max_stretch,
        skeleton: if a.user_skeleton {
            SkeletonSource::Input
        } else {
            SkeletonSource::Delaunay
        },
        represent: if a.represent_all {
            Represent::All
        } else {
            Represent::Design
        },
        schematic: a.schematic,
        tikz: a.tikz.is_some(),
        geojson: a.geojson,
        lines: a.lines,
        max_categories: a.max_categories,
        style,
    };
    let mut run = pipeline::run(&input, &opts)?;
    // The figures for the PDF: laid out again with the widths of the font
    // the PDF is drawn with; the run keeps its own style for the rest.
    let pdf_svgs = a.pdf.then(|| {
        let font = run.style.font;
        run.style.font = svg::FontProfile::Go;
        let figures = (run.svg(), run.schematic_svg());
        run.style.font = font;
        figures
    });
    let run = run;
    let (problem, flowspec, design) = (&run.problem, &run.spec, &run.design);

    let every = filter::all(problem);
    let same_ink = filter::largest(problem, flowspec.segments.len());
    let mut outputs = vec![
        ("corredores.svg", run.svg()),
        ("todas.svg", run.pairs_svg(&every)),
        ("filtradas.svg", run.pairs_svg(&same_ink)),
        (
            "spec.json",
            serde_json::to_string(flowspec).map_err(|e| Error(e.to_string()))?,
        ),
    ];
    // The schematic layout: a valid drawing or none.
    let schematic_line = run.schematic.as_ref().map(|result| match result {
        Ok(drawn) => {
            let r = schematize::check(flowspec, drawn, &run.turns, &opts.schematic_options.clone().unwrap_or_default());
            format!(
                "{} violações; dobra média {:.2} (0 = troncos retos); {} dobras internas; comprimento ×{:.2}",
                r.hard(), r.bend_cost_mean, r.bends, r.length_ratio
            )
        }
        Err(e) => format!("sem desenho válido: {e}"),
    });
    if let Some(Ok(drawn)) = &run.schematic {
        outputs.push(("esquematico.svg", run.schematic_svg().unwrap_or_default()));
        outputs.push((
            "esquematico-spec.json",
            serde_json::to_string(drawn).map_err(|e| Error(e.to_string()))?,
        ));
    }
    if let Some(standalone) = a.tikz {
        let topts = tikz::TikzOptions {
            standalone,
            width_cm: a.tikz_width,
            label_pt: a.tikz_font,
            ..Default::default()
        };
        if let Some(t) = run.schematic_tikz(&topts) {
            warn_tikz_notes(&t);
            outputs.push(("esquematico.tex", t));
        }
    }
    std::fs::create_dir_all(&a.out).map_err(|e| Error(format!("{}: {e}", a.out.display())))?;
    let mut files: Vec<(String, String)> = outputs
        .into_iter()
        .map(|(suffix, c)| (format!("{name}-{suffix}"), c))
        .collect();
    if let Some(standalone) = a.tikz {
        let topts = tikz::TikzOptions {
            standalone,
            width_cm: a.tikz_width,
            label_pt: a.tikz_font,
            ..Default::default()
        };
        let t = run.tikz(&topts);
        warn_tikz_notes(&t);
        files.push((format!("{name}.tex"), t));
    }
    if a.geojson {
        files.push((format!("{name}.geojson"), run.geojson()));
        if let Some(g) = run.schematic_geojson() {
            files.push((format!("{name}-esquematico.geojson"), g));
        }
    }
    if a.html {
        let opts = html::PageOptions {
            title: String::new(),
            members: run.page_members(&input, &opts)?,
        };
        files.push((format!("{name}.html"), html::page(&run, &opts)));
    }
    let mut files: Vec<(String, Vec<u8>)> = files
        .into_iter()
        .map(|(f, c)| (f, c.into_bytes()))
        .collect();
    if let Some((corridors, schematic)) = &pdf_svgs {
        files.push((format!("{name}.pdf"), to_pdf(corridors)?));
        if let Some(s) = schematic {
            files.push((format!("{name}-esquematico.pdf"), to_pdf(s)?));
        }
    }
    for (file, content) in &files {
        let path = a.out.join(file);
        std::fs::write(&path, content).map_err(|e| Error(format!("{}: {e}", path.display())))?;
    }

    // The summary: the accounting first, then the reductions.
    let (acc, m) = (flowspec.meta.accounting, &flowspec.meta.metrics);
    let pct = |v: f64| {
        if acc.total > 0.0 {
            100.0 * v / acc.total
        } else {
            0.0
        }
    };
    println!("{name}");
    println!(
        "  entrada      {} nós, {} fluxos, volume {:.0}",
        input.nodes.len(),
        input.flows.len(),
        acc.total
    );
    println!(
        "  problema     {} lugares, {} pares ({} de projeto)",
        m.places,
        acc.pairs,
        design.iter().filter(|d| **d).count()
    );
    if let Some(agg) = &flowspec.meta.aggregation {
        println!(
            "  agregação    {} lugares por proximidade; {} reúnem mais de um nó",
            m.places,
            agg.members.len()
        );
    }
    println!(
        "  volume       {:.1}% em corredores · {:.1}% interno · {:.1}% filtrado · {:.1}% sem caminho",
        pct(acc.routed),
        pct(acc.internal),
        pct(acc.filtered),
        pct(acc.unroutable)
    );
    println!(
        "  desenho      {} trechos para {} pares roteados; {} classes de largura",
        m.segments, acc.pairs_routed, m.classes_used
    );
    if m.junctions > 0 {
        println!(
            "  junções      {} nós da rede sem origem nem destino",
            m.junctions
        );
    }
    println!(
        "  desvio       médio {:.3}, máximo {:.3}",
        m.stretch_mean, m.stretch_max
    );
    println!(
        "  cobertura    por lugar: mínima {:.1}%, mediana {:.1}%",
        100.0 * m.place_coverage_min,
        100.0 * m.place_coverage_median
    );
    if let Some(x) = m.line_crossings {
        let lines: usize = flowspec.segments.iter().map(|s| s.lines.len()).sum();
        println!(
            "  linhas       {} categorias, {lines} linhas nos trechos, {x} cruzamentos nos nós",
            flowspec.legend.categories.len()
        );
    }
    println!(
        "  comparador   as {} maiores linhas retas somam {:.1}% do volume",
        m.segments,
        pct(filter::volume(problem, &same_ink))
    );
    println!("  tempo        {:.2} s", t0.elapsed().as_secs_f64());
    if let Some(line) = &schematic_line {
        println!("  esquemático  {line}");
    }
    if opts.filter == Some(filter::Filter::Dominant {}) {
        let ends = filter::terminals(problem);
        let mut names: Vec<(f64, &str)> = problem
            .places
            .iter()
            .zip(filter::arrivals(problem))
            .zip(&ends)
            .filter(|(_, t)| **t)
            .map(|((p, s), _)| (s, p.label.as_str()))
            .collect();
        names.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(y.1)));
        let shown: Vec<&str> = names.iter().take(12).map(|n| n.1).collect();
        println!(
            "  terminais    {} lugares sem fluxo dominante: {}{}",
            names.len(),
            shown.join(", "),
            if names.len() > 12 { ", …" } else { "" }
        );
    }
    for w in &flowspec.meta.warnings {
        println!("  aviso        {w}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("milkflow: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The SVG as a vector PDF (`rpic-render`: svg2pdf with the Go font).
#[cfg(feature = "pdf")]
fn to_pdf(svg: &str) -> Result<Vec<u8>, Error> {
    rpic_render::to_pdf(svg).map_err(|e| Error(format!("pdf: {e}")))
}

/// Never called: `--pdf` is refused when the feature is off.
#[cfg(not(feature = "pdf"))]
fn to_pdf(_svg: &str) -> Result<Vec<u8>, Error> {
    Err(Error("--pdf needs a build with the pdf feature".into()))
}

/// What the TikZ figure could not draw as asked (its `% Note:` lines,
/// chapter 12) goes to stderr: never dropped in silence.
fn warn_tikz_notes(tex: &str) {
    for n in tex.lines().filter_map(|l| l.strip_prefix("% Note: ")) {
        eprintln!("aviso (tikz): {n}");
    }
}
