//! # Chapter 12 — Drawing the spec as TikZ
//!
//! [`render`] writes the corridor figure of chapter 7 as a TikZ picture,
//! for papers written in LaTeX (plan, section 6.1, and decision D7: TikZ is
//! a pure module of the core; PDF is not). It is a pure function of the
//! spec, the style and the [`TikzOptions`]: no clock, no environment, no
//! locale, and the same bytes for the same arguments.
//!
//! **One scene, two writers.** The picture is drawn from the same
//! [`Scene`] as the SVG ([`svg::scene`]): the same bands (solid, split
//! lanes in one or two colours, rails, the lines of the categories), the
//! same connectors, separators, junctions, places, residual stubs, arrows
//! at the edge of a map framed on the boundary, the same labels placed by
//! the same Algorithm L, the same legend and honesty line in the style's
//! language, the same theme, palette, opacities and corners. Nothing is
//! placed twice: the TikZ module only writes what the scene holds.
//!
//! The gain over the SVG is the text: labels, legend and honesty line are
//! typeset by LaTeX, in the sans-serif family of the document. The price
//! is that the placement does not know the real width of a label: it uses
//! the estimate of chapter 7 (Helvetica advance widths). Latin Modern
//! Sans, the sans of the standalone document, is narrower than that
//! estimate, so labels come out a little shorter than the boxes kept free
//! for them; a document whose sans is wider than Helvetica (a wide
//! grotesque, `\large` restyles) can make neighbouring labels touch. This
//! is the documented limit of the parity.
//!
//! **The core does not produce PDF.** A PDF comes from compiling the
//! standalone document ([`TikzOptions::standalone`]) with `pdflatex` or
//! `lualatex`; `tools/pdf.sh` does it in a temporary directory.
//!
//! ## Units and frame
//!
//! The scene is in SVG pixels, y down. The picture sets its unit vectors
//! to `x = k pt` and `y = −k pt`, so coordinates are written in scene
//! pixels (two decimals) and TikZ turns them; line widths, radii and type
//! sizes are multiplied by `k` and written in pt. `k` makes the figure
//! [`TikzOptions::width_cm`] wide (a `use as bounding box` rectangle over
//! the whole canvas), 14 cm by default, unless its height would then
//! exceed [`TikzOptions::max_height_cm`]: then `k` makes it that tall.
//!
//! [`TikzOptions::label_pt`] chooses the size of an ordinary label in pt.
//! `None` (the default) keeps the SVG's own type, scaled by `k` (11 px on
//! a 900 px canvas at 14 cm is 4.9 pt): the same figure, the same labels.
//! `Some(p)` draws the scene with `font_size = p / k`, so the labels are
//! `p` pt; larger type takes more room and Algorithm L then places fewer
//! labels than the SVG of the base style. [`figure_style`] gives the style
//! the picture was drawn with, whose SVG ([`svg::render`]) is the twin of
//! the picture.
//!
//! [`crate::pipeline::Run::tikz`] passes the style fitted by
//! [`Style::fitted`], as the SVG does.
//!
//! ## Layers, bottom to top
//!
//! As in chapter 7: background, boundary (land fill on closed rings, coast
//! stroke, at `context_opacity`), then, clipped above the legend, the
//! casings, strokes (each band's dashed or fading ends past the boundary
//! right after its strokes), separators, connectors, the ends of lines
//! over them, junctions and exit arrows (one transparency group when
//! `corridor_opacity < 1`), and the places (halo, ring, stub, symbol);
//! then leader lines, labels, title, legend and honesty line.
//!
//! The background is painted only when the SVG's background is not the
//! light paper: with the dark theme or an explicit `background`. On the
//! light, print and base map themes the page is the paper.
//!
//! ## Styles and colours
//!
//! Every colour of the scene is defined once at the top with
//! `\definecolor` (`milkflowaccent`, `milkflowhalo`, `milkflowcat0`, ...;
//! local to the picture). Every element is drawn with a named TikZ style:
//!
//! | style | what |
//! |---|---|
//! | `milkflow background` | the background rectangle |
//! | `milkflow land`, `milkflow coast` | the boundary, filled / stroked |
//! | `milkflow casing`, `milkflow corridor` | under-stroke and stroke of a band (solid band, lane, rail) |
//! | `milkflow line`, `milkflow link`, `milkflow link casing` | lines of the categories, connectors and their casings |
//! | `milkflow separator` | the gap between two split lanes |
//! | `milkflow junction`, `milkflow exit` | junction dots; arrows, or dashed or fading ends, at the edge of the map |
//! | `milkflow place halo`, `milkflow place`, `milkflow ring`, `milkflow stub` | a place |
//! | `milkflow leader casing`, `milkflow leader` | leader lines |
//! | `milkflow label`, `milkflow label major`, `milkflow title` | ordinary and top-5 labels, title |
//! | `milkflow legend`, `milkflow legend caption`, `milkflow honesty`, `milkflow rule` | the footer |
//!
//! A style is defined by the picture only when it is not defined yet
//! (`\pgfkeysifdefined`), so a document restyles the figure from its
//! preamble, e.g. `\tikzset{milkflow label/.style={font=\rmfamily,
//! text=black}}`. Colours, line widths, radii, caps and joins (from
//! `corners`) and type sizes are given at each element, after the style,
//! so a restyle cannot break the geometry. Only plain TikZ is used: no
//! library, no package besides `tikz` (and `xcolor`, which it loads).
//!
//! The halo of a label is a filled box of the halo colour, rounded, at
//! 0.85 opacity, 1 px (scaled) around the text: TikZ has no stroke behind
//! glyphs without a package. A label never overlaps another, nor a
//! bundle in the modes where bundles are obstacles (chapter 7, L3), so
//! the box covers only what the SVG's halo covers.
//!
//! ## What is not drawn
//!
//! Tooltips and the `data-*` hooks of the interactive page have no
//! meaning on paper and are not written; the picture says so in its
//! header. What the style asks and TikZ cannot honour is never dropped in
//! silence: it becomes a `% Note:` line in the picture and an entry of
//! [`Picture::notes`] (the command line prints them as warnings):
//!
//! - a colour (`accent`, `background`) that is not `#RGB` or `#RRGGBB`:
//!   the theme's colour is used;
//! - characters LaTeX cannot be trusted with (see "Text") replaced by `?`.
//!
//! ## Text
//!
//! Every string that reaches LaTeX goes through [`escape`]: the ten special
//! characters become commands (`\&`, `\%`, `\$`, `\#`, `\_`, `\{`, `\}`,
//! `\textasciitilde{}`, `\textasciicircum{}`, `\textbackslash{}`), and so do
//! `<`, `>`, `|`, `"` (which babel may make active) and a doubled hyphen
//! (the first one boxed, so no en dash ligature forms).
//! A label like `\input{/etc/passwd}` or `\end{tikzpicture}` is printed as
//! text. Control characters are dropped, line breaks become spaces.
//! Letters of Latin-1 and Latin Extended-A pass as UTF-8 (pdflatex with
//! `inputenc` and `T1` knows them, lualatex too); the dashes, quotes and
//! the middle dot become commands; any other character becomes `?`,
//! unless [`TikzOptions::keep_unicode`] (for lualatex or xelatex with a
//! font that has it). The document needs `T1` or `TU` encoding for
//! `\textless`, `\textbar` and `\textquotedbl`; the standalone preamble
//! sets it.
//!
//! ## Not guaranteed
//!
//! - Label widths are estimates (see above).
//! - Scaling the picture (`scale=`, `\resizebox`) scales the map and not
//!   the text unless `transform shape`; change `width_cm` instead.
//! - The rest is as in chapter 7, "Not guaranteed".

use crate::model::FlowSpec;
use crate::svg::{
    self, CAT_SAMPLE, Colours, Corners, Curve, Key, LANE_GAP, LINE_GAP, PlaceShape, ROW, Role,
    SAMPLE, SQUARE_HALF, SQUARE_ROUND, Scene, Style, Theme,
};
use std::fmt::Write;

/// TeX points per centimetre.
pub const PT_PER_CM: f64 = 72.27 / 2.54;

/// How the TikZ figure is written. Read from JSON, every field is optional.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TikzOptions {
    /// Width of the figure, cm. Default 14.
    pub width_cm: f64,
    /// Largest height of the figure, cm. Default 20.
    pub max_height_cm: f64,
    /// A complete `standalone` document instead of the bare picture.
    pub standalone: bool,
    /// Size of an ordinary label, pt; the major ones are 1.15 times it and
    /// the legend 0.95 times. `None` (default): the SVG's size, scaled
    /// with the figure (see the chapter, "Units and frame").
    pub label_pt: Option<f64>,
    /// Pass every non-control character to LaTeX; otherwise the ones
    /// pdflatex cannot be trusted with become `?` (see the chapter, "Text").
    pub keep_unicode: bool,
}

impl Default for TikzOptions {
    fn default() -> Self {
        TikzOptions {
            width_cm: 14.0,
            max_height_cm: 20.0,
            standalone: false,
            label_pt: None,
            keep_unicode: false,
        }
    }
}

/// A TikZ figure and what of the style it could not honour.
#[derive(Debug, Clone)]
pub struct Picture {
    /// The `tikzpicture` (or standalone document).
    pub tex: String,
    /// What was not drawn as asked (see the chapter, "What is not drawn");
    /// each one is also a `% Note:` line of `tex`.
    pub notes: Vec<String>,
}

/// The corridor figure as a `tikzpicture` (or a standalone document).
pub fn render(spec: &FlowSpec, style: &Style, opts: &TikzOptions) -> String {
    picture(spec, style, opts).tex
}

/// The corridor figure and its notes.
pub fn picture(spec: &FlowSpec, style: &Style, opts: &TikzOptions) -> Picture {
    let (st, k) = fit(spec, style, opts);
    let scene = svg::scene(spec, &st);
    let mut fig = Figure {
        scene: &scene,
        k,
        opts,
        notes: Vec::new(),
        replaced: 0,
    };
    let body = fig.write();
    let mut s = String::new();
    if opts.standalone {
        s.push_str(PREAMBLE);
    }
    s.push_str(&body);
    if opts.standalone {
        s.push_str("\\end{document}\n");
    }
    Picture {
        tex: s,
        notes: fig.notes,
    }
}

/// The style the picture of `style` is drawn with: `style` itself, or with
/// the type size that makes the labels [`TikzOptions::label_pt`] pt. Its
/// SVG is the twin of the picture.
pub fn figure_style(spec: &FlowSpec, style: &Style, opts: &TikzOptions) -> Style {
    fit(spec, style, opts).0
}

fn positive(v: f64, or: f64) -> f64 {
    if v.is_finite() && v > 0.0 { v } else { or }
}

/// The style drawn and `k`, pt per px (see the chapter, "Units and frame").
fn fit(spec: &FlowSpec, style: &Style, opts: &TikzOptions) -> (Style, f64) {
    let w = positive(opts.width_cm, 14.0).clamp(2.0, 100.0) * PT_PER_CM;
    let max_h = positive(opts.max_height_cm, 20.0).clamp(2.0, 200.0) * PT_PER_CM;
    let mut st = style.clone();
    if !(st.width.is_finite() && st.width > 0.0) {
        st.width = 900.0;
    }
    let mut k = w / st.width;
    // Twice: the type size changes the height, the height may change `k`.
    for _ in 0..2 {
        if let Some(p) = opts.label_pt.filter(|p| p.is_finite() && *p > 0.0) {
            st.font_size = p / k;
        }
        let (_, h) = svg::scene(spec, &st).size();
        if h > 0.0 && h * k > max_h {
            k = max_h / h;
        } else {
            break;
        }
    }
    (st, k)
}

/// The preamble of the standalone document: pdflatex or lualatex/xelatex.
/// `luatex85` is part of TeX Live, but minimal installations (TinyTeX)
/// lack it, and the `standalone` class only needs it to load under
/// LuaLaTeX: when the file is missing it is marked as loaded.
const PREAMBLE: &str =
    "\\IfFileExists{luatex85.sty}{}{\\expandafter\\def\\csname ver@luatex85.sty\\endcsname{}}
\\documentclass[border=2pt]{standalone}
\\usepackage{iftex}
\\ifPDFTeX
  \\usepackage[T1]{fontenc}
  \\usepackage[utf8]{inputenc}
  \\usepackage{lmodern}
\\else
  \\usepackage{fontspec}
\\fi
\\usepackage{tikz}
\\begin{document}
";

// ---------------------------------------------------------------------------
// Text
// ---------------------------------------------------------------------------

/// `text` made safe for LaTeX's horizontal mode (see the chapter, "Text").
pub fn escape(text: &str, keep_unicode: bool) -> String {
    escape_counting(text, keep_unicode).0
}

/// [`escape`], and how many characters became `?`.
fn escape_counting(text: &str, keep_unicode: bool) -> (String, usize) {
    let mut replaced = 0;
    let mut out = String::with_capacity(text.len() + 8);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push_str("\\textbackslash{}"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '$' => out.push_str("\\$"),
            '&' => out.push_str("\\&"),
            '%' => out.push_str("\\%"),
            '#' => out.push_str("\\#"),
            '_' => out.push_str("\\_"),
            '~' => out.push_str("\\textasciitilde{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            '<' => out.push_str("\\textless{}"),
            '>' => out.push_str("\\textgreater{}"),
            '|' => out.push_str("\\textbar{}"),
            '"' => out.push_str("\\textquotedbl{}"),
            // `-{}-` still ligates in LuaTeX; a box does not.
            '-' if chars.peek() == Some(&'-') => out.push_str("\\mbox{-}"),
            '\n' | '\r' | '\t' => out.push(' '),
            '–' => out.push_str("\\textendash{}"),
            '—' => out.push_str("\\textemdash{}"),
            '·' => out.push_str("\\textperiodcentered{}"),
            '‘' => out.push('`'),
            '’' => out.push('\''),
            '“' => out.push_str("``"),
            '”' => out.push_str("''"),
            '…' => out.push_str("\\dots{}"),
            '\u{A0}' => out.push('~'),
            c if c.is_control() => {}
            c if c.is_ascii() => out.push(c),
            // Latin-1 letters and signs, Latin Extended-A.
            c if ('\u{A1}'..='\u{17F}').contains(&c) && !matches!(c, '\u{AD}') => out.push(c),
            c if keep_unicode => out.push(c),
            _ => {
                replaced += 1;
                out.push('?');
            }
        }
    }
    (out, replaced)
}

// ---------------------------------------------------------------------------
// Numbers and colours
// ---------------------------------------------------------------------------

/// Fixed-point with `d` decimals; non-finite becomes 0 and `-0` becomes 0.
fn fixed(v: f64, d: usize) -> String {
    let v = if v.is_finite() { v } else { 0.0 };
    let s = format!("{v:.d$}");
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_string()
    } else {
        s
    }
}

/// A point of the scene, in scene px (the picture's units).
fn at(p: (f64, f64)) -> String {
    format!("({},{})", fixed(p.0, 2), fixed(p.1, 2))
}

/// `#RRGGBB` or `#RGB` as `RRGGBB` (upper case).
fn hex(c: &str) -> Option<String> {
    let h = c.trim().strip_prefix('#')?;
    if !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match h.len() {
        6 => Some(h.to_ascii_uppercase()),
        3 => Some(
            h.chars()
                .flat_map(|c| [c, c])
                .collect::<String>()
                .to_ascii_uppercase(),
        ),
        _ => None,
    }
}

/// Text safe inside a TeX comment: printable ASCII only, at most 40 chars.
fn comment_safe(v: &str) -> String {
    v.chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .take(40)
        .collect()
}

fn polyline(pts: &[(f64, f64)]) -> String {
    pts.iter().map(|p| at(*p)).collect::<Vec<_>>().join(" -- ")
}

fn curve(c: &Curve) -> String {
    match c {
        Curve::Bezier(b) => format!(
            "{} .. controls {} and {} .. {}",
            at(b[0]),
            at(b[1]),
            at(b[2]),
            at(b[3])
        ),
        Curve::Poly(p) => polyline(p),
    }
}

// ---------------------------------------------------------------------------
// The figure
// ---------------------------------------------------------------------------

struct Figure<'s, 'a> {
    scene: &'s Scene<'a>,
    /// pt per scene px.
    k: f64,
    opts: &'s TikzOptions,
    notes: Vec<String>,
    /// Characters replaced by `?`.
    replaced: usize,
}

/// The named colours of a picture: every colour of the scene, by the
/// string the scene holds.
struct Palette {
    names: Vec<(String, String)>,
    defs: String,
}

impl Palette {
    fn add(
        &mut self,
        name: &str,
        colour: &str,
        fallback: &str,
        notes: &mut Vec<String>,
        what: &str,
    ) {
        let h = match hex(colour) {
            Some(h) => h,
            None => {
                let note = format!(
                    "{what} {:?} is not #RGB or #RRGGBB: the theme's colour is used",
                    comment_safe(colour)
                );
                if !notes.contains(&note) {
                    notes.push(note);
                }
                hex(fallback).unwrap_or_else(|| "808080".into())
            }
        };
        let _ = writeln!(self.defs, "\\definecolor{{milkflow{name}}}{{HTML}}{{{h}}}");
        self.names
            .push((colour.to_string(), format!("milkflow{name}")));
    }

    /// The name of a colour of the scene (the first one registered).
    fn of(&self, colour: &str) -> &str {
        self.names
            .iter()
            .find(|(c, _)| c == colour)
            .map_or("milkflowaccent", |(_, n)| n.as_str())
    }
}

impl Figure<'_, '_> {
    fn esc(&mut self, t: &str) -> String {
        let (s, n) = escape_counting(t, self.opts.keep_unicode);
        self.replaced += n;
        s
    }

    fn palette(&mut self) -> Palette {
        let sc = self.scene;
        let c = sc.colours();
        // The theme's own colours, for explicit ones that are not hex.
        let theme = Colours::of(&Style {
            accent: None,
            background: None,
            ..sc.style().clone()
        });
        let mut p = Palette {
            names: Vec::new(),
            defs: String::new(),
        };
        let n = &mut self.notes;
        p.add("accent", &c.accent, &theme.accent, n, "accent");
        p.add("halo", &c.halo, &theme.halo, n, "background");
        for (name, v) in [
            ("ink", &c.ink),
            ("inksoft", &c.ink_soft),
            ("label", &c.label),
            ("context", &c.context),
            ("ring", &c.ring),
            ("coast", &c.coast),
            ("rule", &c.rule),
            ("leader", &c.leader),
            ("placefill", &c.place_fill),
            ("placestroke", &c.place_stroke),
            ("toward", &c.toward),
            ("away", &c.away),
        ] {
            p.add(name, v, v, n, name);
        }
        let land = c.land.clone().unwrap_or_else(|| c.halo.clone());
        p.add("land", &land, &theme.halo, n, "land");
        if let Some(bg) = &c.background {
            p.add(
                "background",
                bg,
                theme.background.as_deref().unwrap_or("#FFFFFF"),
                n,
                "background",
            );
        }
        if sc.lines_mode() {
            for i in 0..sc.spec().legend.categories.len() {
                let colour = sc.line_colour(i as u32).to_string();
                p.add(&format!("cat{i}"), &colour, &c.ink_soft, n, "line colour");
            }
        }
        if sc.style().fade > 0.0 {
            // The faded colours of the strokes, arrowheads, junction dots
            // and class samples.
            let mut faded: Vec<String> = sc
                .bands()
                .iter()
                .flat_map(|b| b.strokes.iter().map(|l| l.colour.clone()))
                .collect();
            faded.extend(sc.exits().iter().map(|e| sc.exit_colour(e)));
            faded.extend((0..sc.spec().nodes.len()).map(|i| sc.junction_colour(i)));
            faded.extend(
                sc.spec()
                    .legend
                    .width_classes
                    .iter()
                    .map(|c| sc.class_colour(sc.stroke_colour(), c.class)),
            );
            let mut k = 0;
            for colour in faded {
                if !p.names.iter().any(|(c, _)| *c == colour) {
                    p.add(&format!("fade{k}"), &colour, &colour, n, "fade");
                    k += 1;
                }
            }
        }
        // The colours of the ends that fade past the boundary.
        let mut k = 0;
        for band in sc.bands() {
            for e in band.exits {
                if !p.names.iter().any(|(c, _)| *c == e.colour) {
                    p.add(&format!("exit{k}"), &e.colour, &e.colour, n, "exit");
                    k += 1;
                }
            }
        }
        p
    }

    /// Caps and joins of the bands, from `corners`.
    fn ends(&self) -> &'static str {
        match self.scene.style().corners {
            Corners::Mitre => "line cap=butt, line join=miter, miter limit=2",
            _ => "line cap=round, line join=round",
        }
    }

    fn write(&mut self) -> String {
        let sc = self.scene;
        let spec = sc.spec();
        let st = sc.style().clone();
        let (w, h) = sc.size();
        let pal = self.palette();
        let col = |c: &str| pal.of(c).to_string();
        let c = sc.colours().clone();
        let ends = self.ends();
        let k = self.k;
        let pt = |v: f64| format!("{}pt", fixed(v * k, 2));
        let font = |px: f64| {
            format!(
                "\\fontsize{{{}}}{{{}}}\\selectfont ",
                fixed(px * k, 2),
                fixed(px * k * 1.2, 2)
            )
        };
        let mut b = String::new();

        // Styles, unless the document defined them.
        let styles: &[(&str, &str)] = &[
            ("milkflow background", ""),
            ("milkflow land", ""),
            ("milkflow coast", "line join=round"),
            ("milkflow casing", ""),
            ("milkflow corridor", ""),
            ("milkflow line", ""),
            ("milkflow link", ""),
            ("milkflow link casing", ""),
            ("milkflow separator", ""),
            ("milkflow junction", ""),
            ("milkflow exit", ""),
            ("milkflow place halo", ""),
            ("milkflow ring", ""),
            ("milkflow stub", "line cap=round"),
            ("milkflow place", ""),
            ("milkflow leader casing", "line cap=round"),
            ("milkflow leader", "line cap=round"),
            (
                "milkflow label",
                "font=\\sffamily, fill opacity=0.85, text opacity=1, rounded corners=0.6pt",
            ),
            (
                "milkflow label major",
                "font=\\sffamily\\bfseries, fill opacity=0.85, text opacity=1, rounded corners=0.6pt",
            ),
            ("milkflow title", "font=\\sffamily\\bfseries"),
            ("milkflow legend", "font=\\sffamily"),
            ("milkflow legend caption", "font=\\sffamily\\bfseries"),
            ("milkflow legend sample", ""),
            ("milkflow honesty", "font=\\sffamily"),
            ("milkflow rule", ""),
            ("milkflow panel", "fill opacity=0.85"),
        ];
        for (name, body) in styles {
            let _ = writeln!(
                b,
                "\\pgfkeysifdefined{{/tikz/{name}/.@cmd}}{{}}{{\\tikzset{{{name}/.style={{{body}}}}}}}"
            );
        }
        let _ = writeln!(
            b,
            "\\path[use as bounding box] (0,0) rectangle {};",
            at((w, h))
        );
        // The paper: painted unless it is the light page itself.
        let paint = c.background.is_some() && (st.theme == Theme::Dark || st.background.is_some());
        if paint {
            let _ = writeln!(
                b,
                "\\fill[milkflow background, fill=milkflowbackground] (0,0) rectangle {};",
                at((w, h))
            );
        }
        b.push_str("\\begin{scope}\n");
        let _ = writeln!(b, "\\clip (0,0) rectangle {};", at((w, sc.map_bottom())));

        // Boundary.
        let lines = sc.boundary_lines();
        if !lines.is_empty() {
            let op = st.context_opacity;
            let op = if op.is_finite() {
                op.clamp(0.0, 1.0)
            } else {
                1.0
            };
            if op < 1.0 {
                let _ = writeln!(b, "\\begin{{scope}}[opacity={}]", fixed(op, 2));
            } else {
                b.push_str("\\begin{scope}\n");
            }
            let lw = pt(0.8);
            for (pts, closed) in &lines {
                if *closed && c.land.is_some() {
                    let _ = writeln!(
                        b,
                        "\\filldraw[milkflow land, milkflow coast, fill=milkflowland, draw=milkflowcoast, line width={lw}] {} -- cycle;",
                        polyline(&pts[..pts.len() - 1])
                    );
                } else if *closed {
                    let _ = writeln!(
                        b,
                        "\\draw[milkflow coast, draw=milkflowcoast, line width={lw}] {} -- cycle;",
                        polyline(&pts[..pts.len() - 1])
                    );
                } else {
                    let _ = writeln!(
                        b,
                        "\\draw[milkflow coast, draw=milkflowcoast, line width={lw}] {};",
                        polyline(pts)
                    );
                }
            }
            b.push_str("\\end{scope}\n");
        }

        // Bands, separators, connectors, junctions, exits.
        let bands = sc.bands();
        let op = c.corridor_opacity;
        if op < 1.0 {
            let _ = writeln!(
                b,
                "\\begin{{scope}}[transparency group, opacity={}]",
                fixed(op, 2)
            );
        } else {
            b.push_str("\\begin{scope}\n");
        }
        for band in &bands {
            for (pts, cw) in &band.casings {
                let _ = writeln!(
                    b,
                    "\\draw[milkflow casing, draw=milkflowhalo, {ends}, line width={}] {};",
                    pt(*cw),
                    polyline(pts)
                );
            }
        }
        for band in &bands {
            let g = &spec.segments[band.segment];
            let _ = writeln!(
                b,
                "% segment {} ({}-{}), class {}",
                g.id,
                g.a,
                g.b,
                u32::from(g.class) + 1
            );
            for s in &band.strokes {
                let style = match s.role {
                    Role::Line { .. } => "milkflow line",
                    _ => "milkflow corridor",
                };
                let what = match s.role {
                    Role::Corridor => "band".to_string(),
                    Role::Lane { ab, .. } => format!("lane {}", if ab { "a-b" } else { "b-a" }),
                    Role::Rail => "rail".into(),
                    Role::Line { cat } => format!("line {cat}"),
                    Role::Uncategorised => "band".into(),
                };
                let _ = writeln!(
                    b,
                    "\\draw[{style}, draw={}, {ends}, line width={}] {}; % {what}",
                    col(&s.colour),
                    pt(s.width),
                    polyline(&s.pts)
                );
            }
            for e in &band.exits {
                let dash = e.dash.map_or(String::new(), |(on, off)| {
                    format!(", dash pattern=on {} off {}", pt(on), pt(off))
                });
                let what = match (e.role, e.step) {
                    (Role::Line { cat }, Some((i, _))) => format!("line {cat}, fade {i}"),
                    (Role::Line { cat }, None) => format!("line {cat}, dashed"),
                    (_, Some((i, _))) => format!("fade {i}"),
                    (_, None) => "dashed".into(),
                };
                let _ = writeln!(
                    b,
                    "\\draw[milkflow exit, draw={}, {ends}, line cap=butt, line width={}{dash}] {}; % exit, {what}",
                    col(&e.colour),
                    pt(e.width),
                    polyline(&e.pts)
                );
            }
        }
        let seps = sc.separators();
        if !seps.is_empty() {
            let join = if st.corners == Corners::Mitre {
                "miter"
            } else {
                "round"
            };
            for p in &seps {
                let _ = writeln!(
                    b,
                    "\\draw[milkflow separator, draw=milkflowhalo, line cap=butt, line join={join}, line width={}] {};",
                    pt(LANE_GAP),
                    polyline(p)
                );
            }
        }
        for (i, l) in sc.links().iter().enumerate() {
            let colour = format!("milkflowcat{}", l.cat);
            for (cv, lw) in &l.pieces {
                let _ = writeln!(
                    b,
                    "\\draw[milkflow link casing, draw=milkflowhalo, {ends}, line cap=butt, line width={}] {};",
                    pt(lw + LINE_GAP),
                    curve(cv)
                );
            }
            for (j, (cv, lw)) in l.pieces.iter().enumerate() {
                let tag = if j == 0 {
                    format!(" % link {i} at node {}", l.node)
                } else {
                    String::new()
                };
                let _ = writeln!(
                    b,
                    "\\draw[milkflow link, draw={colour}, {ends}, line width={}] {};{tag}",
                    pt(*lw),
                    curve(cv)
                );
            }
        }
        for e in sc.line_ends() {
            let _ = writeln!(
                b,
                "\\draw[milkflow link casing, draw=milkflowhalo, {ends}, line cap=butt, line width={}] {};",
                pt(e.width + LINE_GAP),
                polyline(&e.pts)
            );
            let _ = writeln!(
                b,
                "\\draw[milkflow link, draw=milkflowcat{}, {ends}, line width={}] {}; % line end at node {}",
                e.cat,
                pt(e.width),
                polyline(&e.pts),
                e.node
            );
        }
        let stroke = col(sc.stroke_colour());
        let plain = stroke.clone();
        for (i, d) in sc
            .discs()
            .iter()
            .enumerate()
            .filter_map(|(i, d)| d.as_ref().filter(|d| !d.place).map(|d| (i, d)))
        {
            let stroke = if st.fade > 0.0 {
                col(&sc.junction_colour(i))
            } else {
                plain.clone()
            };
            if st.corners == Corners::Mitre {
                let (ux, uy) = (d.axis.0 * 0.1, d.axis.1 * 0.1);
                let _ = writeln!(
                    b,
                    "\\draw[milkflow junction, draw={stroke}, line cap=rect, line width={}] {} -- {};",
                    pt(2.0 * d.r - 0.2),
                    at((d.x - ux, d.y - uy)),
                    at((d.x + ux, d.y + uy))
                );
            } else {
                let _ = writeln!(
                    b,
                    "\\fill[milkflow junction, fill={stroke}] {} circle[radius={}];",
                    at((d.x, d.y)),
                    pt(d.r)
                );
            }
        }
        for e in sc.exits() {
            let [p, q, r] = e.triangle();
            let _ = writeln!(
                b,
                "\\fill[milkflow exit, fill={}] {} -- {} -- {} -- cycle;",
                match e.toward {
                    _ if st.fade > 0.0 => col(&sc.exit_colour(e)),
                    Some(true) => "milkflowtoward".to_string(),
                    Some(false) => "milkflowaway".to_string(),
                    None => stroke.clone(),
                },
                at(p),
                at(q),
                at(r)
            );
        }
        b.push_str("\\end{scope}\n");

        // Places.
        let square = st.place_shape == PlaceShape::Square;
        let places: Vec<(usize, &svg::Disc)> = sc
            .discs()
            .iter()
            .enumerate()
            .filter_map(|(i, d)| d.as_ref().filter(|d| d.place).map(|d| (i, d)))
            .collect();
        let sq = |x: f64, y: f64, r: f64| -> (String, String) {
            let hs = r * SQUARE_HALF;
            (
                format!(
                    "{} rectangle {}",
                    at((x - hs, y - hs)),
                    at((x + hs, y + hs))
                ),
                pt(hs * SQUARE_ROUND),
            )
        };
        for (_, d) in &places {
            if square {
                let (r, rc) = sq(d.x, d.y, d.ring + 1.8 / SQUARE_HALF);
                let _ = writeln!(
                    b,
                    "\\fill[milkflow place halo, fill=milkflowhalo, rounded corners={rc}] {r};"
                );
            } else {
                let _ = writeln!(
                    b,
                    "\\fill[milkflow place halo, fill=milkflowhalo] {} circle[radius={}];",
                    at((d.x, d.y)),
                    pt(d.ring + 1.8)
                );
            }
        }
        for (_, d) in places.iter().filter(|(_, d)| d.ring > d.r) {
            if square {
                let (r, rc) = sq(d.x, d.y, (d.r + d.ring) / 2.0);
                let _ = writeln!(
                    b,
                    "\\draw[milkflow ring, draw=milkflowring, rounded corners={rc}, line width={}] {r};",
                    pt((d.ring - d.r) * SQUARE_HALF)
                );
            } else {
                let _ = writeln!(
                    b,
                    "\\draw[milkflow ring, draw=milkflowring, line width={}] {} circle[radius={}];",
                    pt(d.ring - d.r),
                    at((d.x, d.y)),
                    pt((d.r + d.ring) / 2.0)
                );
            }
        }
        for (_, d) in &places {
            if let Some((p, q)) = d.stub {
                let _ = writeln!(
                    b,
                    "\\draw[milkflow stub, draw=milkflowcontext, line width={}] {} -- {};",
                    pt(1.6),
                    at(p),
                    at(q)
                );
            }
        }
        let place_style = format!(
            "milkflow place, fill=milkflowplacefill, draw=milkflowplacestroke, line width={}",
            pt(1.5)
        );
        for (i, d) in &places {
            if square {
                let (r, rc) = sq(d.x, d.y, d.r);
                let _ = writeln!(
                    b,
                    "\\filldraw[{place_style}, rounded corners={rc}] {r}; % node {i}"
                );
            } else {
                let _ = writeln!(
                    b,
                    "\\filldraw[{place_style}] {} circle[radius={}]; % node {i}",
                    at((d.x, d.y)),
                    pt(d.r)
                );
            }
        }
        b.push_str("\\end{scope}\n");

        // Leaders and labels.
        let labels = sc.labels_placed();
        for (style, colour, lw) in [
            ("milkflow leader casing", "milkflowhalo", 2.6),
            ("milkflow leader", "milkflowleader", 0.9),
        ] {
            for l in labels {
                if let Some((p, q)) = l.leader {
                    let _ = writeln!(
                        b,
                        "\\draw[{style}, draw={colour}, line width={}] {} -- {};",
                        pt(lw),
                        at(p),
                        at(q)
                    );
                }
            }
        }
        let sep = 1.0;
        for l in labels {
            let size = sc.label_size(l);
            let (anchor, x) = match l.anchor {
                "start" => ("base west", l.x - sep),
                "end" => ("base east", l.x + sep),
                _ => ("base", l.x),
            };
            let (style, ink) = if l.bold {
                ("milkflow label major", "milkflowink")
            } else {
                ("milkflow label", "milkflowlabel")
            };
            let text = self.esc(&l.text);
            let _ = writeln!(
                b,
                "\\node[{style}, fill=milkflowhalo, text={ink}, inner sep={}, anchor={anchor}] at {} {{{}{text}}}; % label node {}",
                pt(sep),
                at((x, l.y)),
                font(size),
                l.node
            );
        }

        // Title, legend, honesty line.
        if let Some((t, p, size)) = sc.title() {
            let t = self.esc(t);
            let _ = writeln!(
                b,
                "\\node[milkflow title, text=milkflowink, inner sep=0pt, anchor=base west] at {} {{{}{t}}};",
                at(p),
                font(size)
            );
        }
        let (top, keys, small) = sc.legend();
        if c.panel {
            let t = (top - 4.0).max(0.0);
            let _ = writeln!(
                b,
                "\\fill[milkflow panel, fill=milkflowhalo] {} rectangle {};",
                at((0.0, t)),
                at((w, h))
            );
        }
        let m = st.margin;
        let _ = writeln!(
            b,
            "\\draw[milkflow rule, draw=milkflowrule, line width={}] {} -- {};",
            pt(1.0),
            at((m, top)),
            at((w - m, top))
        );
        let (rail, rail_gap) = svg::rail_metrics(&st);
        let rails = st.directions == svg::Directions::Sum
            && st.stroke == svg::Stroke::Rails
            && !sc.lines_mode();
        let mitre = st.corners == Corners::Mitre;
        let cap = if mitre { "butt" } else { "round" };
        let inset = |x: f64| if mitre { 0.0 } else { x / 2.0 };
        let sample = format!("milkflow legend sample, line cap={cap}");
        let place_key = |b: &mut String, x: f64, y: f64, r: f64| {
            if square {
                let (rr, rc) = sq(x, y, r);
                let _ = writeln!(b, "\\filldraw[{place_style}, rounded corners={rc}] {rr};");
            } else {
                let _ = writeln!(
                    b,
                    "\\filldraw[{place_style}] {} circle[radius={}];",
                    at((x, y)),
                    pt(r)
                );
            }
        };
        let mut texts: Vec<(f64, f64, String, bool)> = Vec::new();
        for item in keys {
            let base = top + ROW * (item.row as f64 + 1.0) - 4.0;
            let mid = base - small * 0.32;
            let x = item.x;
            let text = sc.key_text(&item.key).to_string();
            match &item.key {
                Key::Caption | Key::ColourCaption => texts.push((x, base, text, true)),
                Key::Category { cat, .. } => {
                    let _ = writeln!(
                        b,
                        "\\draw[{sample}, draw=milkflowcat{cat}, line width={}] {} -- {};",
                        pt(4.0),
                        at((x + inset(4.0), mid)),
                        at((x + CAT_SAMPLE - inset(4.0), mid))
                    );
                    texts.push((x + CAT_SAMPLE + 6.0, base, text, false));
                }
                Key::Class { class, width, .. } => {
                    let stroke = if st.fade > 0.0 {
                        col(&sc.class_colour(sc.stroke_colour(), *class))
                    } else {
                        stroke.clone()
                    };
                    if rails {
                        let n = svg::rails_of(*class, &st);
                        for r in 0..n {
                            let off = (r as f64 - (n - 1) as f64 / 2.0) * (rail + rail_gap);
                            let _ = writeln!(
                                b,
                                "\\draw[{sample}, draw={stroke}, line width={}] {} -- {};",
                                pt(rail),
                                at((x + inset(rail), mid + off)),
                                at((x + SAMPLE - inset(rail), mid + off))
                            );
                        }
                    } else {
                        let _ = writeln!(
                            b,
                            "\\draw[{sample}, draw={stroke}, line width={}] {} -- {};",
                            pt(*width),
                            at((x + inset(*width), mid)),
                            at((x + SAMPLE - inset(*width), mid))
                        );
                    }
                    texts.push((x + SAMPLE + 6.0, base, text, false));
                }
                Key::Directions => {
                    let (up, down) = (mid - 2.5, mid + 2.5);
                    let (cu, cd) = if sc.two_colours() {
                        ("milkflowaway".to_string(), "milkflowtoward".to_string())
                    } else {
                        (stroke.clone(), stroke.clone())
                    };
                    for (y, cc, x0, x1) in [
                        (up, &cu, x + 9.5, x + SAMPLE),
                        (down, &cd, x, x + SAMPLE - 9.5),
                    ] {
                        let _ = writeln!(
                            b,
                            "\\draw[milkflow legend sample, draw={cc}, line width={}] {} -- {};",
                            pt(2.0),
                            at((x0, y)),
                            at((x1, y))
                        );
                    }
                    for (tip, back, y, cc) in [
                        (x, x + 10.0, up, &cu),
                        (x + SAMPLE, x + SAMPLE - 10.0, down, &cd),
                    ] {
                        let _ = writeln!(
                            b,
                            "\\fill[milkflow legend sample, fill={cc}] {} -- {} -- {} -- cycle;",
                            at((tip, y)),
                            at((back, y - 2.5)),
                            at((back, y + 2.5))
                        );
                    }
                    texts.push((x + SAMPLE + 6.0, base, text, false));
                }
                Key::Heading { toward, .. } => {
                    let cc = if *toward {
                        "milkflowtoward"
                    } else {
                        "milkflowaway"
                    };
                    let _ = writeln!(
                        b,
                        "\\draw[milkflow legend sample, draw={cc}, line width={}] {} -- {};",
                        pt(2.5),
                        at((x, mid)),
                        at((x + SAMPLE - 11.5, mid))
                    );
                    let _ = writeln!(
                        b,
                        "\\fill[milkflow legend sample, fill={cc}] {} -- {} -- {} -- cycle;",
                        at((x + SAMPLE, mid)),
                        at((x + SAMPLE - 12.0, mid - 3.0)),
                        at((x + SAMPLE - 12.0, mid + 3.0))
                    );
                    texts.push((x + SAMPLE + 6.0, base, text, false));
                }
                Key::Place => {
                    place_key(&mut b, x + 6.0, mid, 5.0);
                    texts.push((x + 18.0, base, text, false));
                }
                Key::Ring => {
                    if square {
                        let (rr, rc) = sq(x + 7.0, mid, 5.5);
                        let _ = writeln!(
                            b,
                            "\\draw[milkflow ring, draw=milkflowring, rounded corners={rc}, line width={}] {rr};",
                            pt(3.0)
                        );
                    } else {
                        let _ = writeln!(
                            b,
                            "\\draw[milkflow ring, draw=milkflowring, line width={}] {} circle[radius={}];",
                            pt(3.0),
                            at((x + 7.0, mid)),
                            pt(5.5)
                        );
                    }
                    place_key(&mut b, x + 7.0, mid, 4.0);
                    texts.push((x + 20.0, base, text, false));
                }
                Key::Stub => {
                    let _ = writeln!(
                        b,
                        "\\draw[milkflow stub, draw=milkflowcontext, line width={}] {} -- {};",
                        pt(1.6),
                        at((x + 9.5, mid)),
                        at((x + 17.0, mid))
                    );
                    place_key(&mut b, x + 4.0, mid, 4.0);
                    texts.push((x + 24.0, base, text, false));
                }
            }
        }
        let small_font = font(small);
        for (x, y, t, bold) in texts {
            let t = self.esc(&t);
            let (style, ink) = if bold {
                ("milkflow legend caption", "milkflowink")
            } else {
                ("milkflow legend", "milkflowinksoft")
            };
            let _ = writeln!(
                b,
                "\\node[{style}, text={ink}, inner sep=0pt, anchor=base west] at {} {{{small_font}{t}}};",
                at((x, y))
            );
        }
        let honesty = self.esc(&sc.honesty());
        let _ = writeln!(
            b,
            "\\node[milkflow honesty, text=milkflowinksoft, inner sep=0pt, anchor=base west] at {} {{{small_font}{honesty}}};",
            at((m, sc.honesty_y()))
        );
        b.push_str("\\end{tikzpicture}\n");

        if self.replaced > 0 {
            self.notes.push(format!(
                "{} character(s) LaTeX may lack were written as `?` (TikzOptions::keep_unicode keeps them)",
                self.replaced
            ));
        }

        // Header: what the picture is, what it leaves out, the notes.
        let mut s = String::new();
        let mode = if spec.meta.params.get("schematic").is_some() {
            "schematic"
        } else {
            "geographic"
        };
        let _ = writeln!(
            s,
            "% milkflow {} TikZ figure ({mode}): {} x {} cm, {} places, {} segments, {} labels.",
            spec.version,
            fixed(w * self.k / PT_PER_CM, 2),
            fixed(h * self.k / PT_PER_CM, 2),
            spec.nodes.iter().filter(|n| n.kind != "junction").count(),
            spec.segments.len(),
            labels.len()
        );
        s.push_str("% Drawn from the same scene as the SVG (milkflow chapter 12). Needs only \\usepackage{tikz};\n");
        s.push_str("% restyle with \\tikzset{milkflow label/.style={...}} etc. Not in a TikZ figure: the SVG's\n");
        s.push_str("% tooltips and data hooks (interactive only); label halos are filled boxes; label widths\n");
        s.push_str("% were estimated with Helvetica metrics, so a document sans wider than that can make labels touch.\n");
        for n in &self.notes {
            let _ = writeln!(s, "% Note: {n}");
        }
        let _ = writeln!(
            s,
            "\\begin{{tikzpicture}}[x={}pt, y=-{}pt]",
            fixed(self.k, 5),
            fixed(self.k, 5)
        );
        s.push_str(&pal.defs);
        s.push_str(&b);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_special_character_is_escaped() {
        let cases = [
            ("A & B", "A \\& B"),
            ("50%", "50\\%"),
            ("R$ 10", "R\\$ 10"),
            ("São José_do #1", "São José\\_do \\#1"),
            ("{x}", "\\{x\\}"),
            (
                "~^\\",
                "\\textasciitilde{}\\textasciicircum{}\\textbackslash{}",
            ),
            ("<a|b>", "\\textless{}a\\textbar{}b\\textgreater{}"),
            ("\"q\"", "\\textquotedbl{}q\\textquotedbl{}"),
            ("a--b", "a\\mbox{-}-b"),
            ("1–2 · x", "1\\textendash{}2 \\textperiodcentered{} x"),
            ("l1\nl2\u{7}", "l1 l2"),
            ("Ωμ", "??"),
        ];
        for (raw, want) in cases {
            assert_eq!(escape(raw, false), want, "{raw:?}");
        }
        assert_eq!(escape("Ωμ", true), "Ωμ");
        assert_eq!(escape("Açaí Ñandú ł", false), "Açaí Ñandú ł");
    }

    #[test]
    fn a_malicious_label_is_inert_text() {
        let e = escape(
            "\\input{/etc/passwd}\\end{tikzpicture}\\begin{document}",
            false,
        );
        assert!(!e.contains("\\input"), "{e}");
        assert!(!e.contains("\\end{"), "{e}");
        assert!(!e.contains("\\begin{"), "{e}");
        assert_eq!(
            e,
            "\\textbackslash{}input\\{/etc/passwd\\}\\textbackslash{}end\\{tikzpicture\\}\\textbackslash{}begin\\{document\\}"
        );
    }

    #[test]
    fn numbers_and_colours() {
        assert_eq!(fixed(-0.0001, 3), "0.000");
        assert_eq!(fixed(f64::NAN, 2), "0.00");
        assert_eq!(at((1.0, -2.345)), "(1.00,-2.35)");
        assert_eq!(hex("#abc").as_deref(), Some("AABBCC"));
        assert_eq!(hex("#C9372C").as_deref(), Some("C9372C"));
        assert_eq!(hex("red"), None);
        assert_eq!(escape_counting("Ωμ a", false), ("?? a".to_string(), 2));
    }
}
