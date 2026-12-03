//! # Chapter 11 — The interactive page
//!
//! One self-contained HTML file: the corridor figure (and the schematic
//! one, when there is a layout), a thin layer of plain JavaScript and the
//! data that layer needs, embedded as JSON. No network, no library, no
//! build step: the file opens from disk (plan, section 6.2).
//!
//! The principle is "overview first, details on demand": the page shows
//! the same figure as the SVG, and the relations the drawing cannot hold
//! (who goes where, through which corridors) come from the pairs and their
//! paths, kept in the data block (the analytic model of chapter 8).
//!
//! ## The data block
//!
//! A `<script type="application/json" id="milk-data">` holding one object
//! of parallel arrays (no repeated keys, so 13 000 pairs stay small):
//!
//! ```text
//! { "v": 1, "title": str, "accent": colour, "halo": colour,
//!   "acc":   { total, routed, internal, filtered, unroutable, pairs, pairs_routed },
//!   "nodes": { "label": [str], "junction": [0|1], "size": [num], "internal": [num],
//!              "res_out": [num], "res_in": [num], "members": [int],
//!              "names": [[str]] | null },
//!   "segs":  { "a": [int], "b": [int], "ab": [num], "ba": [num], "class": [int],
//!              "pairs": [int] },
//!   "pairs": { "o": [int], "d": [int], "v": [num], "len": [int], "seg": [int] },
//!   "breaks": [num],
//!   "views": [{ "key": "geo"|"esq", "name": str, "widths": [px] }],
//!   "lang": "en",                  (absent in Portuguese)
//!   "cats": { "label": [str], "colour": [colour], "total": [num] } }
//! ```
//!
//! In the lines mode (chapter 7, when the figure draws the lines of the
//! categories) `cats` lists the categories of the legend and every segment
//! gets `segs.lines[s]`, its lines as `[category, a→b, b→a]` from left to
//! right; without lines both keys are absent.
//!
//! - Node `i` is `FlowSpec::nodes[i]`, segment `s` is the segment with
//!   `id == s` (ids are positions, chapter 6); the schematic spec keeps
//!   both (chapter 9), so one block serves the two views.
//! - `pairs` lists the routed pairs, in the order of `Problem::pairs`.
//!   Pair `k` runs through the segments `seg[off_k .. off_k + len[k]]`,
//!   `off_k` the sum of the lengths before it, from origin to destination.
//! - `segs.pairs[s]` counts the routed pairs that run through `s`.
//! - `breaks` are the lower ends of the width classes after the first: the
//!   class of a flow is the number of breaks not above it (Algorithm W), so
//!   the page draws a focus with the same classes as the figure.
//! - Numbers are written with at most 7 significant digits.
//!
//! The JSON is escaped for a `<script>` element: `<`, `>`, `&` and the two
//! JavaScript line separators become `\uXXXX` escapes, so a label like
//! `</script>` or `<!--` cannot end the element.
//!
//! ## The contract with the figure
//!
//! The script finds what it needs only through the hooks of chapter 7's
//! figure: `g.seg[data-seg][data-a][data-b]` around the strokes of each
//! segment, `g.place[data-node]` around the symbols of each place,
//! `text.label[data-node]` and `.leader[data-node]`. Several groups may
//! share a segment or a place; their order and ids are not used.
//!
//! In the lines mode, also `path.line[data-cat]` inside the segment groups,
//! `.link[data-cat][data-node]` and `.link-casing` for the connectors (and
//! for the ends of lines drawn over them, which also carry `line-end`), and
//! `g.cat[data-cat]` around each category of the legend: clicking one
//! shows that line alone (the page's *line focus*).
//!
//! ## Language
//!
//! `Style::lang` sets the language of the page as of the figures: the
//! texts written here come from [`page_words`], those of the script from
//! its own dictionary, chosen by `lang` in the data block.
//!
//! The two figures are inlined in the page, so their `id`s (the clip path)
//! are suffixed with the view's key to stay unique in the document.
//!
//! `page` is pure: the same run and options give the same bytes.

use crate::model::{FlowSpec, Input, Problem};
use crate::pipeline::Run;
use crate::svg::{self, Lang, Style};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write;

const CSS: &str = include_str!("html/page.css");
const JS: &str = include_str!("html/page.js");

/// How the page is made.
#[derive(Debug, Clone, Default)]
pub struct PageOptions {
    /// The page title; empty takes the figure's title.
    pub title: String,
    /// The member names of each place (`FlowSpec::nodes` order), shown in
    /// the tooltip of a group; empty when not known. See [`group_members`].
    pub members: Vec<Vec<String>>,
}

/// The names (label, or id) of the input nodes that each place of the
/// problem stands for, for a run made with or without grouping. A node
/// merged into another for sharing its position is not listed.
pub fn group_members(input: &Input, problem: &Problem, group: bool) -> Vec<Vec<String>> {
    let index: BTreeMap<&str, usize> = problem
        .places
        .iter()
        .enumerate()
        .map(|(i, p)| (p.id.as_str(), i))
        .collect();
    let mut out = vec![Vec::new(); problem.places.len()];
    let mut nodes: Vec<&crate::model::InNode> = input.nodes.iter().collect();
    nodes.sort_by(|a, b| a.id.cmp(&b.id));
    for n in nodes {
        let key = match (&n.group, group) {
            (Some(g), true) => g.as_str(),
            _ => n.id.as_str(),
        };
        if let Some(&i) = index.get(key) {
            out[i].push(n.label.clone().unwrap_or_else(|| n.id.clone()));
        }
    }
    out
}

/// A number with at most 7 significant digits, shortest form, as JSON.
#[derive(Debug, Clone, Copy)]
struct Num(f64);

impl Serialize for Num {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let v = self.0;
        if !v.is_finite() {
            return s.serialize_u8(0);
        }
        if v == v.trunc() && v.abs() < 1e15 {
            return s.serialize_i64(v as i64);
        }
        // Digits before the point, without logarithms (same on every
        // platform).
        let mut a = v.abs();
        let mut digits = 0i32;
        while a >= 1.0 {
            a /= 10.0;
            digits += 1;
        }
        let mut zeros = 0i32;
        let mut b = v.abs();
        while digits == 0 && b < 0.1 && zeros < 300 {
            b *= 10.0;
            zeros += 1;
        }
        let decimals = (7 - digits + zeros).clamp(0, 320) as usize;
        let text = format!("{v:.decimals$}");
        let rounded: f64 = text.parse().unwrap_or(v);
        s.serialize_f64(rounded)
    }
}

fn nums(v: impl Iterator<Item = f64>) -> Vec<Num> {
    v.map(Num).collect()
}

#[derive(Serialize)]
struct Accounting {
    total: Num,
    routed: Num,
    internal: Num,
    filtered: Num,
    unroutable: Num,
    pairs: usize,
    pairs_routed: usize,
}

#[derive(Serialize)]
struct Nodes {
    label: Vec<String>,
    junction: Vec<u8>,
    size: Vec<Num>,
    internal: Vec<Num>,
    res_out: Vec<Num>,
    res_in: Vec<Num>,
    members: Vec<u32>,
    names: Option<Vec<Vec<String>>>,
}

#[derive(Serialize)]
struct Segs {
    a: Vec<u32>,
    b: Vec<u32>,
    ab: Vec<Num>,
    ba: Vec<Num>,
    class: Vec<u8>,
    pairs: Vec<u32>,
    /// In the lines mode: `[category, a→b, b→a]` of each line.
    #[serde(skip_serializing_if = "Option::is_none")]
    lines: Option<Vec<Vec<(u32, Num, Num)>>>,
}

#[derive(Serialize)]
struct Cats {
    label: Vec<String>,
    colour: Vec<String>,
    total: Vec<Num>,
}

#[derive(Serialize, Default)]
struct Pairs {
    o: Vec<u32>,
    d: Vec<u32>,
    v: Vec<Num>,
    len: Vec<u32>,
    seg: Vec<u32>,
}

#[derive(Serialize)]
struct View {
    key: &'static str,
    name: &'static str,
    widths: Vec<Num>,
}

#[derive(Serialize)]
struct Data<'a> {
    v: u32,
    title: &'a str,
    accent: &'a str,
    halo: &'a str,
    acc: Accounting,
    nodes: Nodes,
    segs: Segs,
    pairs: Pairs,
    breaks: Vec<Num>,
    views: Vec<View>,
    /// Absent in Portuguese, the default (the page of before the key).
    #[serde(skip_serializing_if = "Option::is_none")]
    lang: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cats: Option<Cats>,
}

/// The texts of the page outside the script, in one language.
pub struct PageWords {
    pub html_lang: &'static str,
    pub default_title: &'static str,
    pub geo: &'static str,
    pub esq: &'static str,
    pub layout: &'static str,
    pub search: &'static str,
    pub search_placeholder: &'static str,
    pub found: &'static str,
    pub zoom: &'static str,
    pub zoom_in: &'static str,
    pub zoom_out: &'static str,
    pub zoom_reset: &'static str,
    pub hint: &'static str,
}

/// The texts of the page in `lang`.
pub fn page_words(lang: Lang) -> &'static PageWords {
    const PT: PageWords = PageWords {
        html_lang: "pt-BR",
        default_title: "Mapa de fluxos",
        geo: "geográfico",
        esq: "esquemático",
        layout: "Traçado",
        search: "Buscar lugar",
        search_placeholder: "nome do lugar",
        found: "Lugares encontrados",
        zoom: "Zoom",
        zoom_in: "Aproximar",
        zoom_out: "Afastar",
        zoom_reset: "voltar",
        hint: "Passe o mouse (ou toque) num trecho ou num lugar para ver os números. \
               Clique num lugar para ver só os fluxos dele; clique num trecho para ver os pares que passam por ele. \
               Esc ou um clique fora desfaz.",
    };
    const EN: PageWords = PageWords {
        html_lang: "en",
        default_title: "Flow map",
        geo: "geographic",
        esq: "schematic",
        layout: "Layout",
        search: "Find a place",
        search_placeholder: "place name",
        found: "Places found",
        zoom: "Zoom",
        zoom_in: "Zoom in",
        zoom_out: "Zoom out",
        zoom_reset: "reset",
        hint: "Hover (or tap) a segment or a place to see the numbers. \
               Click a place to see its flows alone; click a segment to see the pairs that run through it. \
               Esc or a click outside undoes it.",
    };
    const ES: PageWords = PageWords {
        html_lang: "es",
        default_title: "Mapa de flujos",
        geo: "geográfico",
        esq: "esquemático",
        layout: "Trazado",
        search: "Buscar lugar",
        search_placeholder: "nombre del lugar",
        found: "Lugares encontrados",
        zoom: "Zoom",
        zoom_in: "Acercar",
        zoom_out: "Alejar",
        zoom_reset: "volver",
        hint: "Pase el ratón (o toque) sobre un tramo o un lugar para ver los números. \
               Haga clic en un lugar para ver solo sus flujos; haga clic en un tramo para ver los pares que pasan por él. \
               Esc o un clic fuera lo deshace.",
    };
    const FR: PageWords = PageWords {
        html_lang: "fr",
        default_title: "Carte de flux",
        geo: "géographique",
        esq: "schématique",
        layout: "Tracé",
        search: "Chercher un lieu",
        search_placeholder: "nom du lieu",
        found: "Lieux trouvés",
        zoom: "Zoom",
        zoom_in: "Zoom avant",
        zoom_out: "Zoom arrière",
        zoom_reset: "réinitialiser",
        hint: "Survolez (ou touchez) un tronçon ou un lieu pour voir les chiffres. \
               Cliquez sur un lieu pour ne voir que ses flux ; cliquez sur un tronçon pour voir les paires qui y passent. \
               Échap ou un clic à l'extérieur annule.",
    };
    match lang {
        Lang::Pt => &PT,
        Lang::En => &EN,
        Lang::Es => &ES,
        Lang::Fr => &FR,
    }
}

/// The routed pairs that are drawn, in the order of `Problem::pairs`: the
/// index of each in `Problem::pairs` and its path as segment ids, from
/// origin to destination. The one source of the paths of the page and of
/// `places` in the GeoJSON (chapter 13).
pub(crate) fn routed_paths(run: &Run) -> Vec<(usize, Vec<u32>)> {
    let spec = &run.spec;
    let by_ends: BTreeMap<(u32, u32), u32> = spec
        .segments
        .iter()
        .map(|g| ((g.a.min(g.b), g.a.max(g.b)), g.id))
        .collect();
    let mut out = Vec::new();
    let n = run.problem.pairs.len();
    for (p, path) in run.routing.paths.iter().take(n).enumerate() {
        let Some(path) = path else { continue };
        if !run.represent.get(p).copied().unwrap_or(false) {
            continue;
        }
        let segs: Option<Vec<u32>> = path
            .windows(2)
            .map(|w| by_ends.get(&(w[0].min(w[1]), w[0].max(w[1]))).copied())
            .collect();
        // Every edge of a routed path carries load, so it is drawn (M4, M5).
        let Some(segs) = segs else { continue };
        out.push((p, segs));
    }
    out
}

/// The routed pairs and their paths as segment ids.
fn routed_pairs(run: &Run) -> Pairs {
    let mut out = Pairs::default();
    for (p, segs) in routed_paths(run) {
        let q = &run.problem.pairs[p];
        out.o.push(q.o);
        out.d.push(q.d);
        out.v.push(Num(q.value));
        out.len.push(segs.len() as u32);
        out.seg.extend(segs);
    }
    out
}

/// The data block (see the chapter), as JSON safe inside `<script>`.
fn data_json(run: &Run, title: &str, opts: &PageOptions, views: Vec<View>) -> String {
    let spec = &run.spec;
    let a = &spec.meta.accounting;
    let pairs = routed_pairs(run);
    let mut through = vec![0u32; spec.segments.len()];
    for &s in &pairs.seg {
        if let Some(c) = through.get_mut(s as usize) {
            *c += 1;
        }
    }
    let n = &spec.nodes;
    let names = (opts.members.len() == n.len() && opts.members.iter().any(|m| !m.is_empty()))
        .then(|| opts.members.clone());
    let colours = run.style.colours();
    let lines = svg::lines_on(spec, &run.style);
    let data = Data {
        v: 1,
        title,
        accent: &colours.0,
        halo: &colours.1,
        acc: Accounting {
            total: Num(a.total),
            routed: Num(a.routed),
            internal: Num(a.internal),
            filtered: Num(a.filtered),
            unroutable: Num(a.unroutable),
            pairs: a.pairs,
            pairs_routed: a.pairs_routed,
        },
        nodes: Nodes {
            label: n
                .iter()
                .map(|x| {
                    if x.label.trim().is_empty() {
                        x.id.clone()
                    } else {
                        x.label.clone()
                    }
                })
                .collect(),
            junction: n.iter().map(|x| u8::from(x.kind == "junction")).collect(),
            size: nums(n.iter().map(|x| x.size)),
            internal: nums(n.iter().map(|x| x.internal)),
            res_out: nums(n.iter().map(|x| x.residual_out)),
            res_in: nums(n.iter().map(|x| x.residual_in)),
            members: n.iter().map(|x| x.members).collect(),
            names,
        },
        segs: Segs {
            a: spec.segments.iter().map(|g| g.a).collect(),
            b: spec.segments.iter().map(|g| g.b).collect(),
            ab: nums(spec.segments.iter().map(|g| g.flow_ab)),
            ba: nums(spec.segments.iter().map(|g| g.flow_ba)),
            class: spec.segments.iter().map(|g| g.class).collect(),
            pairs: through,
            lines: lines.then(|| {
                spec.segments
                    .iter()
                    .map(|g| {
                        g.lines
                            .iter()
                            .map(|l| (l.category, Num(l.flow_ab), Num(l.flow_ba)))
                            .collect()
                    })
                    .collect()
            }),
        },
        pairs,
        breaks: nums(spec.legend.width_classes.iter().skip(1).map(|c| c.min)),
        views,
        lang: match run.style.lang {
            Lang::Pt => None,
            other => Some(other.code()),
        },
        cats: lines.then(|| Cats {
            label: spec
                .legend
                .categories
                .iter()
                .map(|c| svg::category_label(c, run.style.lang))
                .collect(),
            colour: svg::line_colours(spec, &run.style),
            total: nums(spec.legend.categories.iter().map(|c| c.total)),
        }),
    };
    script_safe(&serde_json::to_string(&data).unwrap_or_else(|_| "{}".into()))
}

/// JSON text that cannot end a `<script>` element nor open a comment in it.
pub fn script_safe(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for c in json.chars() {
        match c {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c => out.push(c),
        }
    }
    out
}

/// Text for HTML content and attribute values.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c if (c as u32) < 0x20 && c != '\n' && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

/// The figure, ready to inline: no XML prologue, every `id` (and every
/// reference to it) suffixed with `-key`.
fn inline_svg(svg: &str, key: &str) -> String {
    let body = match svg.find("<svg") {
        Some(k) => &svg[k..],
        None => svg,
    };
    // Collect the ids, then rename the definitions and the references.
    let mut ids = Vec::new();
    let mut rest = body;
    while let Some(k) = rest.find(" id=\"") {
        let after = &rest[k + 5..];
        let Some(end) = after.find('"') else { break };
        ids.push(after[..end].to_string());
        rest = &after[end..];
    }
    ids.sort();
    ids.dedup();
    let mut out = body.to_string();
    for id in &ids {
        for (from, to) in [
            (format!(" id=\"{id}\""), format!(" id=\"{id}-{key}\"")),
            (format!("url(#{id})"), format!("url(#{id}-{key})")),
            (format!("href=\"#{id}\""), format!("href=\"#{id}-{key}\"")),
        ] {
            out = out.replace(&from, &to);
        }
    }
    out
}

/// Algorithm P: the interactive page of a run.
pub fn page(run: &Run, opts: &PageOptions) -> String {
    let pw = page_words(run.style.lang);
    let geo_style = Style::fitted(&run.spec, &run.style);
    let mut views = vec![View {
        key: "geo",
        name: pw.geo,
        widths: nums(geo_style.class_widths.iter().copied()),
    }];
    let mut figures = vec![("geo", inline_svg(&run.svg(), "geo"))];
    if let (Some(Ok(drawn)), Some(svg)) = (&run.schematic, run.schematic_svg()) {
        let base = Style {
            frame_on_boundary: false,
            ..run.style.clone()
        };
        let st = Style::fitted(drawn as &FlowSpec, &base);
        views.push(View {
            key: "esq",
            name: pw.esq,
            widths: nums(st.class_widths.iter().copied()),
        });
        figures.push(("esq", inline_svg(&svg, "esq")));
    }
    let title = if !opts.title.trim().is_empty() {
        opts.title.trim()
    } else if !run.style.title.trim().is_empty() {
        run.style.title.trim()
    } else {
        pw.default_title
    };
    let data = data_json(run, title, opts, views);

    let mut s = String::new();
    let _ = write!(
        s,
        "<!DOCTYPE html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\">\n",
        pw.html_lang
    );
    s.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    s.push_str("<meta name=\"generator\" content=\"milk\">\n");
    let _ = writeln!(s, "<title>{}</title>", esc(title));
    let _ = writeln!(s, "<style>\n{CSS}</style>\n</head>\n<body>");
    let _ = writeln!(s, "<header class=\"bar\">\n<h1>{}</h1>", esc(title));
    s.push_str("<div class=\"tools\">\n");
    if figures.len() > 1 {
        let _ = writeln!(
            s,
            "<div class=\"views\" role=\"group\" aria-label=\"{}\">",
            pw.layout
        );
        for (k, (key, _)) in figures.iter().enumerate() {
            let name = if *key == "geo" { pw.geo } else { pw.esq };
            let _ = writeln!(
                s,
                "<button type=\"button\" data-view=\"{key}\" aria-pressed=\"{}\">{name}</button>",
                if k == 0 { "true" } else { "false" }
            );
        }
        s.push_str("</div>\n");
    }
    let _ = write!(
        s,
        "<div class=\"search\">\n<label for=\"milk-q\">{}</label>\n\
         <input id=\"milk-q\" type=\"search\" autocomplete=\"off\" spellcheck=\"false\" role=\"combobox\" \
         aria-autocomplete=\"list\" aria-expanded=\"false\" aria-controls=\"milk-list\" placeholder=\"{}\">\n\
         <ul id=\"milk-list\" role=\"listbox\" aria-label=\"{}\" hidden></ul>\n</div>\n\
         <div class=\"zoom\" role=\"group\" aria-label=\"{}\">\n\
         <button type=\"button\" data-zoom=\"in\" aria-label=\"{}\">+</button>\n\
         <button type=\"button\" data-zoom=\"out\" aria-label=\"{}\">−</button>\n\
         <button type=\"button\" data-zoom=\"reset\">{}</button>\n</div>\n</div>\n</header>\n",
        pw.search, pw.search_placeholder, pw.found, pw.zoom, pw.zoom_in, pw.zoom_out, pw.zoom_reset
    );
    s.push_str("<main>\n<div class=\"stage\">\n");
    for (k, (key, svg)) in figures.iter().enumerate() {
        let _ = writeln!(
            s,
            "<div class=\"figure\" data-view=\"{key}\"{}>",
            if k == 0 { "" } else { " hidden" }
        );
        s.push_str(svg);
        if !svg.ends_with('\n') {
            s.push('\n');
        }
        s.push_str("</div>\n");
    }
    s.push_str("</div>\n");
    let _ = write!(
        s,
        "<aside class=\"panel\" aria-live=\"polite\">\n<div id=\"milk-panel\">\n<p class=\"hint\">{}</p>\n</div>\n</aside>\n</main>\n",
        pw.hint
    );
    s.push_str("<div id=\"milk-tip\" class=\"tip\" role=\"tooltip\" hidden></div>\n");
    let _ = writeln!(
        s,
        "<script type=\"application/json\" id=\"milk-data\">{data}</script>"
    );
    let _ = writeln!(s, "<script>\n{JS}</script>\n</body>\n</html>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_keep_seven_digits() {
        let j = |v: f64| serde_json::to_string(&Num(v)).unwrap();
        assert_eq!(j(3.0), "3");
        assert_eq!(j(0.1 + 0.2), "0.3");
        assert_eq!(j(0.000123456789), "0.0001234568");
        assert_eq!(j(123456.789), "123456.8");
        assert_eq!(j(f64::NAN), "0");
        assert_eq!(j(-2.5), "-2.5");
    }

    #[test]
    fn script_safe_escapes_the_end_of_the_element() {
        let s = script_safe(r#"{"a":"</script><!-- & x"}"#);
        assert!(!s.contains('<') && !s.contains('>') && !s.contains('&'));
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert_eq!(v["a"], "</script><!-- & x");
    }

    #[test]
    fn inlined_ids_are_suffixed() {
        let s = inline_svg(
            "<?xml version=\"1.0\"?>\n<svg><clipPath id=\"mapa\"/><g clip-path=\"url(#mapa)\"/></svg>",
            "geo",
        );
        assert_eq!(
            s,
            "<svg><clipPath id=\"mapa-geo\"/><g clip-path=\"url(#mapa-geo)\"/></svg>"
        );
    }
}
