//! Figures of the documentation site ("Como funciona" / "How it works").
//!
//! One synthetic city, invented here, goes through the pipeline of the
//! `milkflow` crate step by step. Every geometry drawn below (pairs,
//! groups, triangulation, pruned skeletons, paths, loads, classes,
//! schematic layout) comes from the crate's public functions; this program
//! only chooses colours and puts the pieces on a canvas. The figures that
//! the crate itself can draw (corridor map, pair lines, schematic map,
//! styles) are the crate's own SVG, untouched.
//!
//! ```text
//! milkflow-site-figuras OUT_DIR
//! ```
//!
//! Writes `OUT_DIR/cidade.json` (the input), `OUT_DIR/fig/*.svg` and
//! `OUT_DIR/fig/dados.json` (the numbers quoted in the captions). The
//! crate's own figures are also written with English, Spanish and French
//! texts (`Style::lang`), as `OUT_DIR/fig/NAME.{en,es,fr}.svg`, for the
//! pages in those languages (`NAME.svg` is the Portuguese one).
//! The same run gives the same bytes: no clock, no randomness, no hash
//! order.

use milkflow::model::{FlowSpec, InFlow, InNode, Input, Problem, Skeleton};
use milkflow::pipeline::{self, Options, Represent, Run, SkeletonSource};
use milkflow::svg::{self, Directions, Lang, Stroke, Style, Theme};
use milkflow::{filter, schematize, skeleton};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const BG: &str = "#FBFAF7";
const INK: &str = "#1D1E20";
const SOFT: &str = "#5E636A";
const GREY: &str = "#9AA0A6";
const LIGHT: &str = "#CDCAC1";
const LAND: &str = "#F0EFE9";
const ACC: &str = "#C9372C";
const FONT: &str = "'Helvetica Neue', Helvetica, Arial, sans-serif";

/// The invented city: id, label, x and y in km, population in thousands,
/// group, attraction of jobs and services (destination weight).
const CITY: &[(&str, &str, f64, f64, f64, Option<&str>, f64)] = &[
    ("centro", "Centro", 12.0, 9.0, 60.0, Some("Centro"), 3.2),
    ("matriz", "Matriz", 12.8, 9.7, 25.0, Some("Centro"), 2.4),
    ("mercado", "Mercado", 11.3, 8.4, 30.0, Some("Centro"), 2.6),
    ("estacao", "Estação", 10.4, 10.3, 40.0, Some("Centro"), 2.0),
    ("cais", "Cais", 15.0, 7.0, 20.0, Some("Porto"), 2.2),
    ("porto", "Porto", 15.9, 7.9, 25.0, Some("Porto"), 2.0),
    ("canal", "Canal", 14.2, 6.0, 22.0, Some("Porto"), 1.2),
    ("alto", "Alto da Serra", 6.0, 14.2, 35.0, Some("Serra"), 1.0),
    ("floresta", "Floresta", 4.4, 15.6, 15.0, Some("Serra"), 0.8),
    ("vilanova", "Vila Nova", 8.0, 6.0, 50.0, None, 1.1),
    ("campina", "Campina", 4.0, 9.0, 45.0, None, 1.2),
    ("lagoa", "Lagoa Azul", 14.2, 13.0, 30.0, None, 1.3),
    ("ponteseca", "Ponte Seca", 17.2, 11.0, 28.0, None, 1.0),
    ("cajueiro", "Cajueiro", 19.2, 14.1, 22.0, None, 0.9),
    ("mangue", "Mangue", 18.3, 5.0, 30.0, None, 1.0),
    ("pedreira", "Pedreira", 3.0, 4.0, 25.0, None, 1.4),
    ("santaluzia", "Santa Luzia", 6.2, 2.0, 40.0, None, 1.0),
    ("belavista", "Bela Vista", 9.1, 16.0, 25.0, None, 0.9),
    ("olaria", "Olaria", 11.8, 4.1, 35.0, None, 1.5),
    ("farol", "Farol", 21.2, 8.1, 18.0, None, 1.1),
    ("coqueiral", "Coqueiral", 22.1, 11.2, 15.0, None, 0.8),
    ("riodoce", "Rio Doce", 16.1, 16.2, 20.0, None, 0.9),
    ("sitionovo", "Sítio Novo", 1.0, 12.1, 18.0, None, 0.8),
    ("barrobranco", "Barro Branco", 7.1, 11.0, 30.0, None, 1.0),
    ("trespontes", "Três Pontes", 14.6, 2.2, 25.0, None, 1.3),
    ("ladeira", "Ladeira", 10.2, 13.1, 30.0, None, 1.0),
    ("brejo", "Brejo", 12.9, 17.1, 12.0, None, 0.7),
    ("retiro", "Retiro", 20.1, 2.0, 16.0, None, 1.6),
    ("capim", "Capim Santo", 1.9, 7.1, 20.0, None, 0.8),
    ("montealegre", "Monte Alegre", 16.3, 10.1, 24.0, None, 1.4),
    ("quinta", "Quinta", 8.2, 8.6, 26.0, None, 1.0),
    ("cerro", "Cerro", 23.0, 14.3, 10.0, None, 0.7),
    ("pinheiral", "Pinheiral", 3.6, 12.0, 20.0, None, 0.8),
    ("areal", "Areal", 18.2, 17.4, 12.0, None, 0.7),
    ("mirante", "Mirante", 23.8, 5.9, 10.0, None, 0.8),
    ("pauferro", "Pau-Ferro", 1.1, 1.2, 10.0, None, 0.9),
];

/// The region of each place: a second level of groups (`groups.regiao`),
/// coarser than `group` (`groups.bairro`) and nested in it: every group of
/// the first level lies inside one region.
fn region(id: &str) -> &'static str {
    match id {
        "centro" | "matriz" | "mercado" | "estacao" | "quinta" => "Centro",
        "cais" | "porto" | "canal" | "mangue" | "farol" | "mirante" | "montealegre" | "ponteseca" | "coqueiral"
        | "retiro" => "Leste",
        "lagoa" | "cajueiro" | "riodoce" | "brejo" | "cerro" | "areal" | "ladeira" | "belavista" => "Norte",
        "alto" | "floresta" | "campina" | "sitionovo" | "barrobranco" | "pinheiral" | "capim" => "Oeste",
        "vilanova" | "pedreira" | "santaluzia" | "olaria" | "trespontes" | "pauferro" => "Sul",
        other => panic!("no region for {other}"),
    }
}

/// Outline of the invented municipality, km.
const OUTLINE: &[(f64, f64)] = &[
    (-0.6, -0.4),
    (6.0, -0.9),
    (13.0, -0.6),
    (21.5, 0.2),
    (24.6, 3.6),
    (25.2, 8.8),
    (24.6, 15.6),
    (20.4, 19.0),
    (12.5, 19.3),
    (4.6, 18.3),
    (-0.4, 14.6),
    (-1.1, 6.2),
    (-0.6, -0.4),
];

fn city() -> Input {
    let nodes = CITY
        .iter()
        .map(|&(id, label, x, y, _, group, _)| InNode {
            id: id.into(),
            x: (x * 1000.0).round(),
            y: (y * 1000.0).round(),
            label: Some(label.into()),
            weight: None,
            group: group.map(Into::into),
            // Two levels: `bairro` (the same as `group`; the places without
            // one stay alone at that level) and `regiao`.
            groups: group
                .map(|g| ("bairro".to_string(), g.to_string()))
                .into_iter()
                .chain([("regiao".to_string(), region(id).to_string())])
                .collect(),
        })
        .collect();
    // A gravity model: trips per working day. Only + − × ÷ and √, so the
    // values are the same everywhere.
    let mut flows = Vec::new();
    for o in CITY {
        for d in CITY {
            let value = if o.0 == d.0 {
                (o.4 * 2.5).round()
            } else {
                let (dx, dy) = (o.2 - d.2, o.3 - d.3);
                let km = (dx * dx + dy * dy).sqrt();
                (o.4 * d.4 * d.6 * 2.0 / ((km + 1.5) * (km + 1.5))).round()
            };
            if value >= 8.0 {
                flows.push(InFlow { origin: o.0.into(), destination: d.0.into(), value, category: None });
            }
        }
    }
    let outline = OUTLINE.iter().map(|&(x, y)| [(x * 1000.0).round(), (y * 1000.0).round()]).collect();
    Input {
        crs: Some("synthetic".into()),
        units: Some("m".into()),
        additive: true,
        nodes,
        flows,
        skeleton: None,
        boundary: vec![outline],
    }
}

fn input_json(input: &Input) -> Value {
    json!({
        "crs": input.crs, "units": input.units, "additive": input.additive,
        "nodes": input.nodes.iter().map(|n| json!({
            "id": n.id, "x": n.x, "y": n.y, "label": n.label, "group": n.group, "groups": n.groups,
        })).collect::<Vec<_>>(),
        "flows": input.flows.iter().map(|f| json!({
            "origin": f.origin, "destination": f.destination, "value": f.value,
        })).collect::<Vec<_>>(),
        "boundary": input.boundary,
    })
}

// ---------------------------------------------------------------- canvas

/// From planar coordinates (y up) to the canvas (y down).
struct Frame {
    minx: f64,
    maxy: f64,
    scale: f64,
    pad: f64,
    w: f64,
    h: f64,
}

impl Frame {
    fn new(points: &[[f64; 2]], w: f64, pad: f64) -> Frame {
        let (mut minx, mut maxx, mut miny, mut maxy) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for p in points {
            minx = minx.min(p[0]);
            maxx = maxx.max(p[0]);
            miny = miny.min(p[1]);
            maxy = maxy.max(p[1]);
        }
        let scale = (w - 2.0 * pad) / (maxx - minx);
        let h = ((maxy - miny) * scale + 2.0 * pad).round();
        Frame { minx, maxy, scale, pad, w, h }
    }
    fn at(&self, p: [f64; 2]) -> (f64, f64) {
        (self.pad + (p[0] - self.minx) * self.scale, self.pad + (self.maxy - p[1]) * self.scale)
    }
}

fn open(f: &Frame, title: &str) -> String {
    let mut s = String::new();
    let _ = write!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" font-family=\"{FONT}\" role=\"img\">\n<title>{title}</title>\n<rect width=\"{w}\" height=\"{h}\" fill=\"{BG}\"/>\n",
        w = f.w,
        h = f.h
    );
    s
}

fn outline(s: &mut String, f: &Frame, boundary: &[Vec<[f64; 2]>]) {
    for line in boundary {
        let d: Vec<String> = line
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let (x, y) = f.at(*p);
                format!("{}{x:.1} {y:.1}", if i == 0 { "M" } else { "L" })
            })
            .collect();
        let _ = writeln!(s, "<path d=\"{}\" fill=\"{LAND}\" stroke=\"{LIGHT}\" stroke-width=\"0.8\"/>", d.join(" "));
    }
}

fn line(s: &mut String, f: &Frame, a: [f64; 2], b: [f64; 2], attrs: &str) {
    let ((x1, y1), (x2, y2)) = (f.at(a), f.at(b));
    let _ = writeln!(s, "<line x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\" {attrs}/>");
}

fn polyline(s: &mut String, f: &Frame, pts: &[[f64; 2]], attrs: &str) {
    let d: Vec<String> = pts
        .iter()
        .map(|p| {
            let (x, y) = f.at(*p);
            format!("{x:.1},{y:.1}")
        })
        .collect();
    let _ = writeln!(s, "<polyline points=\"{}\" fill=\"none\" {attrs}/>", d.join(" "));
}

/// A place: the station symbol of the figures (white disc, dark outline,
/// on a disc of paper colour).
fn station(s: &mut String, f: &Frame, p: [f64; 2], r: f64) {
    let (x, y) = f.at(p);
    let _ = writeln!(
        s,
        "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{:.1}\" fill=\"{BG}\"/><circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r:.1}\" fill=\"#FFFFFF\" stroke=\"{INK}\" stroke-width=\"1.3\"/>",
        r + 1.8
    );
}

fn label(s: &mut String, f: &Frame, p: [f64; 2], dx: f64, text: &str, size: f64, bold: bool) {
    let (x, y) = f.at(p);
    let anchor = if dx < 0.0 { "end" } else { "start" };
    let weight = if bold { " font-weight=\"bold\"" } else { "" };
    let _ = writeln!(
        s,
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"{size}\"{weight} text-anchor=\"{anchor}\" fill=\"{INK}\" stroke=\"{BG}\" stroke-width=\"3\" stroke-linejoin=\"round\" paint-order=\"stroke\">{}</text>",
        x + dx,
        y + size * 0.35,
        esc(text)
    );
}

fn esc(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Thousands with a thin space: the same in both languages.
fn num(v: f64) -> String {
    let n = v.round() as i64;
    let digits = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('\u{2009}');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

fn xy(p: &Problem, i: u32) -> [f64; 2] {
    let q = &p.places[i as usize];
    [q.x, q.y]
}

fn write(path: &Path, text: &str) {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("create dir");
    }
    std::fs::write(path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

/// The places to name in the custom figures: the largest own volumes.
fn top_places(spec: &FlowSpec, n: usize) -> Vec<u32> {
    let mut v: Vec<(f64, u32)> = spec
        .nodes
        .iter()
        .enumerate()
        .map(|(i, x)| (x.size + x.internal + x.residual_in + x.residual_out, i as u32))
        .collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    v.into_iter().take(n).map(|x| x.1).collect()
}

fn places_layer(s: &mut String, f: &Frame, p: &Problem, named: &[u32], r: f64) {
    for i in 0..p.places.len() as u32 {
        station(s, f, xy(p, i), r);
    }
    for &i in named {
        label(s, f, xy(p, i), r + 4.0, &p.places[i as usize].label, 11.0, false);
    }
}

/// The languages of the site other than Portuguese (the default), with
/// the suffix of their files.
const OTHER_LANGS: [(&str, Lang); 3] = [(".en", Lang::En), (".es", Lang::Es), (".fr", Lang::Fr)];

/// The same run, drawn with the texts of `lang`.
fn in_lang(r: &Run, lang: Lang) -> Run {
    Run { style: Style { lang, ..r.style.clone() }, ..r.clone() }
}

fn run(input: &Input, opts: Options) -> Run {
    pipeline::run(input, &opts).unwrap_or_else(|e| panic!("run: {e}"))
}

fn accounting(spec: &FlowSpec) -> Value {
    serde_json::to_value(spec.meta.accounting).unwrap()
}

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("usage: milkflow-site-figuras OUT_DIR"));
    let fig = out.join("fig");
    let input = city();
    write(&out.join("cidade.json"), &serde_json::to_string_pretty(&input_json(&input)).unwrap());

    let quiet = Style { title: String::new(), ..Style::default() };
    let base = Options { group: true, schematic: true, style: quiet.clone(), ..Options::default() };
    let ungrouped = run(&input, Options { group: false, style: quiet.clone(), ..Options::default() });
    let g = run(&input, base.clone());
    let (p, spec) = (&g.problem, &g.spec);
    let named = top_places(spec, 9);

    // The frame of the custom figures: the outline holds every node.
    let frame = Frame::new(&input.boundary[0], 640.0, 22.0);
    let mut data = serde_json::Map::new();
    data.insert(
        "city".into(),
        json!({
            "nodes": input.nodes.len(), "flows": input.flows.len(),
            "total": spec.meta.accounting.total,
            "pairs_ungrouped": ungrouped.problem.pairs.len(),
            "internal_ungrouped": ungrouped.problem.internal,
        }),
    );

    // ---- Home and (a): the crate's own figures.
    let others: Vec<(&str, Run, Run)> =
        OTHER_LANGS.iter().map(|&(sfx, lang)| (sfx, in_lang(&ungrouped, lang), in_lang(&g, lang))).collect();
    let same_ink = filter::largest(p, spec.segments.len());
    let runs = std::iter::once(("", &ungrouped, &g)).chain(others.iter().map(|(sfx, u, r)| (*sfx, u, r)));
    for (sfx, u, r) in runs {
        write(&fig.join(format!("a-entrada{sfx}.svg")), &u.pairs_svg(&filter::all(&u.problem)));
        write(&fig.join(format!("todas{sfx}.svg")), &r.pairs_svg(&filter::all(p)));
        write(&fig.join(format!("filtradas{sfx}.svg")), &r.pairs_svg(&same_ink));
        write(&fig.join(format!("corredores{sfx}.svg")), &r.svg());
    }
    data.insert(
        "comparator".into(),
        json!({ "lines": spec.segments.len(), "volume": filter::volume(p, &same_ink) }),
    );

    // ---- (b) Aggregation by group.
    {
        let mut s = open(&frame, "milkflow (b)");
        outline(&mut s, &frame, &input.boundary);
        let place_of = |n: &InNode| -> u32 {
            let key = n.group.clone().unwrap_or_else(|| n.id.clone());
            p.places.iter().position(|q| q.id == key).expect("place") as u32
        };
        for n in &input.nodes {
            let i = place_of(n);
            if p.places[i as usize].members > 1 {
                line(&mut s, &frame, [n.x, n.y], xy(p, i), &format!("stroke=\"{GREY}\" stroke-width=\"1\""));
            }
        }
        for n in &input.nodes {
            let (x, y) = frame.at([n.x, n.y]);
            let _ = writeln!(s, "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"2.6\" fill=\"{GREY}\"/>");
        }
        let mut groups = Vec::new();
        for (i, q) in p.places.iter().enumerate() {
            if q.members > 1 {
                let c = xy(p, i as u32);
                let (x, y) = frame.at(c);
                let _ = writeln!(
                    s,
                    "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"11\" fill=\"none\" stroke=\"{LIGHT}\" stroke-width=\"4\"/>"
                );
                station(&mut s, &frame, c, 6.0);
                label(&mut s, &frame, c, 16.0, &q.label, 12.0, true);
                let members: Vec<&str> = input
                    .nodes
                    .iter()
                    .filter(|n| place_of(n) == i as u32)
                    .map(|n| n.label.as_deref().unwrap_or(&n.id))
                    .collect();
                groups.push(json!({ "name": q.label, "members": members, "internal": q.internal }));
            }
        }
        s.push_str("</svg>\n");
        write(&fig.join("b-agregacao.svg"), &s);
        data.insert(
            "grouped".into(),
            json!({ "places": p.places.len(), "pairs": p.pairs.len(), "internal": p.internal, "groups": groups }),
        );
    }

    // ---- (c) Top-k: the design pairs.
    let k = base.k;
    {
        let mut s = open(&frame, "milkflow (c)");
        outline(&mut s, &frame, &input.boundary);
        for (i, q) in p.pairs.iter().enumerate() {
            if !g.design[i] {
                line(&mut s, &frame, xy(p, q.o), xy(p, q.d), &format!("stroke=\"{GREY}\" stroke-width=\"0.6\" stroke-opacity=\"0.45\""));
            }
        }
        for (i, q) in p.pairs.iter().enumerate() {
            if g.design[i] {
                line(&mut s, &frame, xy(p, q.o), xy(p, q.d), &format!("stroke=\"{ACC}\" stroke-width=\"1.3\" stroke-opacity=\"0.9\""));
            }
        }
        places_layer(&mut s, &frame, p, &named, 3.6);
        s.push_str("</svg>\n");
        write(&fig.join("c-topk.svg"), &s);

        // One place seen from inside the filter.
        let who = p.places.iter().position(|q| q.id == "lagoa").expect("lagoa") as u32;
        let rank = |list: &mut Vec<(usize, f64, u32, u32)>| {
            list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3)));
        };
        let mut outs: Vec<(usize, f64, u32, u32)> =
            p.pairs.iter().enumerate().filter(|(_, q)| q.o == who).map(|(i, q)| (i, q.value, q.o, q.d)).collect();
        let mut ins: Vec<(usize, f64, u32, u32)> =
            p.pairs.iter().enumerate().filter(|(_, q)| q.d == who).map(|(i, q)| (i, q.value, q.o, q.d)).collect();
        rank(&mut outs);
        rank(&mut ins);
        // Why a pair is kept: its rank at the origin (K1) or at the destination (K2).
        let rank_at = |pair: usize, at_origin: bool| -> usize {
            let q = p.pairs[pair];
            let mut list: Vec<(usize, f64, u32, u32)> = p
                .pairs
                .iter()
                .enumerate()
                .filter(|(_, r)| if at_origin { r.o == q.o } else { r.d == q.d })
                .map(|(i, r)| (i, r.value, r.o, r.d))
                .collect();
            rank(&mut list);
            list.iter().position(|x| x.0 == pair).unwrap() + 1
        };
        let rows = |list: &[(usize, f64, u32, u32)], other_is_d: bool| -> Vec<Value> {
            list.iter()
                .take(8)
                .map(|&(i, v, o, d)| {
                    let other = if other_is_d { d } else { o };
                    json!({
                        "other": p.places[other as usize].label, "value": v,
                        "rank_origin": rank_at(i, true), "rank_destination": rank_at(i, false),
                        "design": g.design[i],
                    })
                })
                .collect()
        };
        let design_volume = filter::volume(p, &g.design);
        data.insert(
            "topk".into(),
            json!({
                "k": k, "design": g.design.iter().filter(|x| **x).count(), "pairs": p.pairs.len(),
                "design_volume": design_volume, "pair_volume": filter::volume(p, &filter::all(p)),
                "example": { "place": p.places[who as usize].label, "out_total": outs.len(), "in_total": ins.len(),
                             "out": rows(&outs, true), "in": rows(&ins, false) },
            }),
        );
    }

    // ---- (d) Delaunay.
    let start = skeleton::delaunay(p);
    {
        let mut s = open(&frame, "milkflow (d)");
        outline(&mut s, &frame, &input.boundary);
        for &(a, b) in &start.edges {
            line(&mut s, &frame, xy(p, a), xy(p, b), &format!("stroke=\"{INK}\" stroke-width=\"1\""));
        }
        places_layer(&mut s, &frame, p, &named, 3.6);
        s.push_str("</svg>\n");
        write(&fig.join("d-delaunay.svg"), &s);
        data.insert("delaunay".into(), json!({ "edges": start.edges.len() }));
    }

    // ---- (e) Pruning with three values of mu.
    {
        let small = Frame::new(&input.boundary[0], 420.0, 14.0);
        let mut rows = Vec::new();
        for (tag, mu) in [("1", 1.0), ("4", 4.0), ("16", 16.0)] {
            let r = run(&input, Options { mu, schematic: false, ..base.clone() });
            let kept: &Skeleton = &r.skeleton;
            let mut s = open(&small, &format!("milkflow (e) mu = {tag}"));
            outline(&mut s, &small, &input.boundary);
            for &(a, b) in &start.edges {
                if kept.edges.binary_search(&(a, b)).is_err() {
                    line(&mut s, &small, xy(p, a), xy(p, b), &format!("stroke=\"{GREY}\" stroke-width=\"0.8\" stroke-dasharray=\"3 3\""));
                }
            }
            for &(a, b) in &kept.edges {
                line(&mut s, &small, xy(p, a), xy(p, b), &format!("stroke=\"{INK}\" stroke-width=\"2\" stroke-linecap=\"round\""));
            }
            for i in 0..p.places.len() as u32 {
                station(&mut s, &small, xy(p, i), 3.0);
            }
            s.push_str("</svg>\n");
            write(&fig.join(format!("e-poda-mu{tag}.svg")), &s);
            let m = &r.spec.meta.metrics;
            rows.push(json!({
                "mu": mu, "edges": kept.edges.len(), "removed": start.edges.len() - kept.edges.len(),
                "length": m.drawn_length, "stretch_mean": m.stretch_mean, "stretch_max": m.stretch_max,
            }));
        }
        data.insert("prune".into(), Value::Array(rows));
    }

    // ---- (f) Routing: one design pair and the loads.
    {
        // The design pair of largest value whose path makes a visible detour.
        let mut best: Option<(f64, usize)> = None;
        for (i, q) in p.pairs.iter().enumerate() {
            let Some(path) = &g.routing.paths[i] else { continue };
            if !g.design[i] || path.len() < 4 {
                continue;
            }
            let len: f64 = path.windows(2).map(|w| p.dist(w[0], w[1])).sum();
            let stretch = len / p.dist(q.o, q.d);
            if stretch > 1.12 && best.is_none_or(|b| q.value > b.0) {
                best = Some((q.value, i));
            }
        }
        let (_, pi) = best.expect("a pair with a detour");
        let q = p.pairs[pi];
        let path = g.routing.paths[pi].clone().unwrap();
        let len: f64 = path.windows(2).map(|w| p.dist(w[0], w[1])).sum();
        let mut s = open(&frame, "milkflow (f)");
        outline(&mut s, &frame, &input.boundary);
        for &(a, b) in &g.skeleton.edges {
            line(&mut s, &frame, xy(p, a), xy(p, b), &format!("stroke=\"{GREY}\" stroke-width=\"1.4\""));
        }
        line(&mut s, &frame, xy(p, q.o), xy(p, q.d), &format!("stroke=\"{INK}\" stroke-width=\"1.2\" stroke-dasharray=\"5 4\""));
        let pts: Vec<[f64; 2]> = path.iter().map(|&v| xy(p, v)).collect();
        polyline(&mut s, &frame, &pts, &format!("stroke=\"{ACC}\" stroke-width=\"5\" stroke-linejoin=\"round\" stroke-linecap=\"round\""));
        for i in 0..p.places.len() as u32 {
            let r = if i == q.o || i == q.d { 6.0 } else { 3.6 };
            station(&mut s, &frame, xy(p, i), r);
        }
        label(&mut s, &frame, xy(p, q.o), 10.0, &format!("o: {}", p.places[q.o as usize].label), 12.0, true);
        label(&mut s, &frame, xy(p, q.d), 10.0, &format!("d: {}", p.places[q.d as usize].label), 12.0, true);
        s.push_str("</svg>\n");
        write(&fig.join("f-caminho.svg"), &s);

        // The loads of every segment, both directions summed; the largest named.
        let mut s = open(&frame, "milkflow (f) loads");
        outline(&mut s, &frame, &input.boundary);
        let mut loads: Vec<(f64, usize)> =
            spec.segments.iter().enumerate().map(|(i, x)| (x.flow_ab + x.flow_ba, i)).collect();
        loads.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        for x in &spec.segments {
            polyline(&mut s, &frame, &x.path, &format!("stroke=\"{INK}\" stroke-width=\"1.4\""));
        }
        for i in 0..p.places.len() as u32 {
            station(&mut s, &frame, xy(p, i), 3.2);
        }
        for &(v, i) in loads.iter().take(14) {
            let x = &spec.segments[i];
            let (a, b) = (x.path[0], x.path[x.path.len() - 1]);
            let (mx, my) = frame.at([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
            let _ = writeln!(
                s,
                "<text x=\"{mx:.1}\" y=\"{:.1}\" font-size=\"10.5\" font-weight=\"bold\" text-anchor=\"middle\" fill=\"{ACC}\" stroke=\"{BG}\" stroke-width=\"3.2\" stroke-linejoin=\"round\" paint-order=\"stroke\">{}</text>",
                my + 3.6,
                num(v)
            );
        }
        s.push_str("</svg>\n");
        write(&fig.join("f-cargas.svg"), &s);
        let seg_of = |a: u32, b: u32| {
            spec.segments.iter().find(|x| (x.a, x.b) == (a.min(b), a.max(b)) || (x.a, x.b) == (a, b) || (x.a, x.b) == (b, a))
        };
        let hops: Vec<Value> = path
            .windows(2)
            .map(|w| {
                let sgm = seg_of(w[0], w[1]).expect("segment of path");
                json!({ "from": p.places[w[0] as usize].label, "to": p.places[w[1] as usize].label,
                        "flow_ab": sgm.flow_ab, "flow_ba": sgm.flow_ba })
            })
            .collect();
        data.insert(
            "path".into(),
            json!({
                "o": p.places[q.o as usize].label, "d": p.places[q.d as usize].label, "value": q.value,
                "places": path.iter().map(|&v| p.places[v as usize].label.clone()).collect::<Vec<_>>(),
                "length": len, "straight": p.dist(q.o, q.d), "stretch": len / p.dist(q.o, q.d), "hops": hops,
                "routed_pairs": spec.meta.accounting.pairs_routed, "segments": spec.segments.len(),
                "largest_load": loads[0].0,
            }),
        );
    }

    // ---- (g) Width classes: where each segment falls.
    {
        let fitted = Style::fitted(spec, &quiet);
        let classes = &spec.legend.width_classes;
        let totals: Vec<f64> = spec.segments.iter().map(|x| x.flow_ab + x.flow_ba).collect();
        let (w, h, l, r) = (640.0, 150.0, 30.0, 30.0);
        // Every class gets the same width; inside it, a segment sits at the
        // logarithm of its load between the ends of the class. A drawing,
        // not a decision: the classes come from the spec.
        let band = (w - l - r) / classes.len().max(1) as f64;
        let breaks_v = breaks(classes);
        let x_of = |v: f64| {
            let ci = milkflow::spec::class_of(v, &breaks_v) as usize;
            let c = &classes[ci.min(classes.len() - 1)];
            let (a, b) = (c.min.max(1e-9).ln(), c.max.max(1e-9).ln());
            let t = if b > a { ((v.max(1e-9).ln() - a) / (b - a)).clamp(0.0, 1.0) } else { 0.5 };
            l + band * (ci as f64 + 0.06 + 0.88 * t)
        };
        let mut s = String::new();
        let _ = write!(
            s,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" font-family=\"{FONT}\" role=\"img\">\n<title>milkflow (g)</title>\n<rect width=\"{w}\" height=\"{h}\" fill=\"{BG}\"/>\n"
        );
        let mut rows = Vec::new();
        for (ci, c) in classes.iter().enumerate() {
            let (x0, x1) = (l + band * ci as f64, l + band * (ci as f64 + 1.0));
            let fill = if ci % 2 == 0 { "#F3F1EC" } else { "#E9E6DF" };
            let _ = writeln!(s, "<rect x=\"{x0:.1}\" y=\"14\" width=\"{:.1}\" height=\"66\" fill=\"{fill}\"/>", x1 - x0);
            let wd = fitted.class_widths.get(ci).copied().unwrap_or(1.0);
            let _ = writeln!(
                s,
                "<line x1=\"{:.1}\" y1=\"104\" x2=\"{:.1}\" y2=\"104\" stroke=\"{ACC}\" stroke-width=\"{wd:.2}\" stroke-linecap=\"round\"/>",
                x0 + 10.0,
                x1 - 10.0
            );
            let count = totals.iter().filter(|t| milkflow::spec::class_of(**t, &breaks_v) as usize == ci).count();
            rows.push(json!({ "class": c.class, "min": c.min, "max": c.max, "segments": count, "width": wd }));
            let _ = writeln!(
                s,
                "<text x=\"{x0:.1}\" y=\"96\" font-size=\"10\" fill=\"{SOFT}\" text-anchor=\"middle\">{}</text>",
                num(c.min)
            );
        }
        if let Some(c) = classes.last() {
            let _ = writeln!(
                s,
                "<text x=\"{:.1}\" y=\"96\" font-size=\"10\" fill=\"{SOFT}\" text-anchor=\"middle\">{}</text>",
                w - r,
                num(c.max)
            );
        }
        for t in &totals {
            let x = x_of(*t);
            let _ = writeln!(s, "<line x1=\"{x:.1}\" y1=\"22\" x2=\"{x:.1}\" y2=\"72\" stroke=\"{INK}\" stroke-width=\"1\" stroke-opacity=\"0.7\"/>");
        }
        let _ = writeln!(s, "<line x1=\"{l}\" y1=\"80\" x2=\"{}\" y2=\"80\" stroke=\"{SOFT}\" stroke-width=\"1\"/>", w - r);
        s.push_str("</svg>\n");
        write(&fig.join("g-classes.svg"), &s);
        data.insert("classes".into(), json!({ "classes": rows, "used": spec.meta.metrics.classes_used }));
    }

    // ---- (h) Accounting: three runs of the same city.
    {
        let design_only = run(&input, Options { represent: Represent::Design, schematic: false, ..base.clone() });
        // A user skeleton that reaches every place but two: the pruned
        // corridors, given back as node ids, without the edges of Cerro and Mirante.
        let member = |place: u32| -> String {
            let id = &p.places[place as usize].id;
            input.nodes.iter().find(|n| n.group.as_deref() == Some(id.as_str()) || &n.id == id).unwrap().id.clone()
        };
        let cut = ["cerro", "mirante"];
        let edges: Vec<[String; 2]> = g
            .skeleton
            .edges
            .iter()
            .filter(|&&(a, b)| !cut.contains(&p.places[a as usize].id.as_str()) && !cut.contains(&p.places[b as usize].id.as_str()))
            .map(|&(a, b)| [member(a), member(b)])
            .collect();
        let with_user = Input { skeleton: Some(edges), ..input.clone() };
        let user = run(&with_user, Options { skeleton: SkeletonSource::Input, schematic: false, ..base.clone() });
        data.insert(
            "accounting".into(),
            json!([
                { "variant": "default", "acc": accounting(spec) },
                { "variant": "design", "acc": accounting(&design_only.spec) },
                { "variant": "user_skeleton", "acc": accounting(&user.spec) },
            ]),
        );
    }

    // ---- (i) Schematic.
    match &g.schematic {
        Some(Ok(drawn)) => {
            write(&fig.join("esquematico.svg"), &g.schematic_svg().unwrap());
            for (sfx, _, r) in &others {
                write(&fig.join(format!("esquematico{sfx}.svg")), &r.schematic_svg().unwrap());
            }
            let r = schematize::check(spec, drawn, &g.turns, &schematize::SchematicOptions::default());
            data.insert(
                "schematic".into(),
                json!({
                    "ok": true, "hard": r.hard(), "bends": r.bends, "bend_cost_mean": r.bend_cost_mean,
                    "length_ratio": r.length_ratio, "displacement_mean": r.displacement_mean,
                    "sector_deviations": r.sector_deviations, "segments": drawn.segments.len(),
                    "max_degree": max_degree(spec),
                }),
            );
        }
        Some(Err(e)) => {
            data.insert("schematic".into(), json!({ "ok": false, "error": e.0 }));
        }
        None => unreachable!(),
    }

    // ---- (i) Chains of degree-2 nodes (chapter 9, C1–C4): the same
    // layouts with and without contraction, on the city and on REGIC
    // (`--k 1`), measured by `schematize::check`.
    {
        let regic: Input = serde_json::from_str(
            &std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/regic_pe.json"))
                .expect("site/data/regic_pe.json"),
        )
        .expect("regic_pe.json");
        let regic_opts = Options { k: 1, schematic: true, style: quiet.clone(), ..Options::default() };
        let mut rows = Vec::new();
        for (name, inp, opts) in [("cidade", &input, base.clone()), ("regic", &regic, regic_opts)] {
            for contract in [false, true] {
                let so = schematize::SchematicOptions { contract_chains: contract, ..Default::default() };
                let r = run(inp, Options { schematic_options: Some(so.clone()), ..opts.clone() });
                let Some(Ok(drawn)) = &r.schematic else { panic!("{name}: no schematic layout") };
                let rep = schematize::check(&r.spec, drawn, &r.turns, &so);
                rows.push(json!({
                    "data": name, "contract": contract, "hard": rep.hard(), "bends": rep.bends,
                    "bend_cost_mean": rep.bend_cost_mean, "length_ratio": rep.length_ratio,
                    "chains": drawn.meta.params["schematic"]["chains"].clone(),
                    "segments": drawn.segments.len(), "places": drawn.nodes.len(),
                }));
            }
        }
        data.insert("chains".into(), Value::Array(rows));
    }

    // ---- (j) Styles: the same spec, other styles.
    {
        let variants: [(&str, Style); 6] = [
            ("light", quiet.clone()),
            ("dark", Style { theme: Theme::Dark, ..quiet.clone() }),
            ("print", Style { theme: Theme::Print, ..quiet.clone() }),
            ("basemap", Style { theme: Theme::Basemap, ..quiet.clone() }),
            ("rails", Style { stroke: Stroke::Rails, ..quiet.clone() }),
            ("split", Style { directions: Directions::Split, ..quiet.clone() }),
        ];
        for (name, style) in variants {
            write(&fig.join(format!("j-{name}.svg")), &svg::render(spec, &Style::fitted(spec, &style)));
            for (sfx, lang) in OTHER_LANGS {
                let other = Style { lang, ..style.clone() };
                write(&fig.join(format!("j-{name}{sfx}.svg")), &svg::render(spec, &Style::fitted(spec, &other)));
            }
        }
    }

    let mut top: Vec<(f64, usize)> = spec.segments.iter().enumerate().map(|(i, x)| (x.flow_ab + x.flow_ba, i)).collect();
    top.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let top: Vec<Value> = top
        .iter()
        .take(4)
        .map(|&(v, i)| {
            let x = &spec.segments[i];
            json!({ "a": spec.nodes[x.a as usize].label, "b": spec.nodes[x.b as usize].label, "flow": v })
        })
        .collect();
    data.insert("top_segments".into(), Value::Array(top));
    data.insert("metrics".into(), serde_json::to_value(&spec.meta.metrics).unwrap());
    data.insert("accounting_default".into(), accounting(spec));
    write(&fig.join("dados.json"), &serde_json::to_string_pretty(&Value::Object(data)).unwrap());
}

fn breaks(classes: &[milkflow::model::WidthClass]) -> Vec<f64> {
    classes.iter().skip(1).map(|c| c.min).collect()
}

fn max_degree(spec: &FlowSpec) -> usize {
    let mut deg = vec![0usize; spec.nodes.len()];
    for s in &spec.segments {
        deg[s.a as usize] += 1;
        deg[s.b as usize] += 1;
    }
    deg.into_iter().max().unwrap_or(0)
}
