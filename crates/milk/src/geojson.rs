//! # Chapter 13 — The drawn figure as GeoJSON
//!
//! [`render`] writes the corridor figure of chapter 7 as one GeoJSON
//! `FeatureCollection`, so that a web map (MapLibre, Leaflet, OpenLayers)
//! or a GIS can display the figure the core draws without computing any of
//! it again: the parallel lines of the categories, the connectors through
//! the nodes, the stations, the arrowheads at the edge of a framed map. It
//! is a third writer of the renderer-neutral [`Scene`] ([`svg::scene`]),
//! after the SVG and the TikZ picture (chapter 12), and a pure function of
//! the spec and the style: no clock, no environment, the same bytes for
//! the same arguments.
//!
//! ## Coordinates: the input's, not longitude and latitude
//!
//! Every coordinate is in the coordinates of the input (`spec.crs`, e.g.
//! UTM metres), y up, as the spec's `nodes[].pos`: the canvas px of the
//! scene are mapped back with [`Scene::unmap`]. The core has no
//! projections, so **this is not RFC 7946 GeoJSON** (which wants WGS 84
//! longitude and latitude) until the caller reprojects it from `crs_name`;
//! a reader that assumes degrees will put the figure in the wrong place.
//! It is a projected scene interchange format, versioned by the foreign
//! member `milkflow_scene` (1).
//!
//! Every length (`width`, `radius`, `stroke_width`) is in the same input
//! units: a canvas length times [`Scene::per_px`]. A map that zooms the
//! figure zooms its strokes with it (an exponential interpolation of the
//! width on the zoom level, in MapLibre).
//!
//! A schematic drawing that is not pinned has moved its nodes: its
//! coordinates are those of the layout, not of the places, and the
//! collection says `"layout": "schematic"` and `"georeferenced": false`. A
//! geographic or pinned drawing is georeferenced (`"georeferenced": true`).
//!
//! ## Paint operations, in paint order
//!
//! Each feature is one primitive the SVG and the TikZ picture paint, in the
//! order they paint it (that of the TikZ writer, chapter 12):
//! `properties.order` is its index in the sequence (0, 1, 2, ...), equal
//! to the feature's own `id`. A consumer draws the features in that order;
//! one layer per `kind` does not reproduce the figure, because the casings
//! of the connectors are interleaved with the connectors.
//!
//! | `kind` | geometry | what |
//! |---|---|---|
//! | `boundary` | Polygon (closed ring with land fill) or LineString | the context: `fill` (land) and `stroke` (coast), or `colour` |
//! | `casing` | LineString | the halo under a band (a lane, or the whole bundle of rails or lines) |
//! | `stroke` | LineString | a stroke of a band: `role` is `corridor`, `lane`, `rail`, `line` or `uncategorised` |
//! | `separator` | LineString | the gap between two split lanes, in the halo colour |
//! | `link_casing`, `link` | LineString | a connector of a line through a node, on its casing (one piece each, or several of a taper) |
//! | `line_end_casing`, `line_end` | LineString | the last stretch of a line that ends where connectors pass or other lines converge, or the branch into a place of a line that also goes on there; at a place it ends at the place's centre |
//! | `junction` | Point (round) or Polygon (square, along its widest segment) | a junction dot |
//! | `exit` | Polygon or LineString | where a segment leaves a map framed on the boundary: an arrowhead (Polygon, `exits: arrow`), or the dashed or fading continuation of a stroke past the boundary (LineString, `exits: dashed` or `fade`, right after the strokes of its band) |
//! | `halo` | Point or Polygon | the disc (or rounded square) of halo colour under a place |
//! | `ring` | Point or Polygon, stroked only | the internal-flow ring |
//! | `stub` | LineString | the residual stub |
//! | `place` | Point or Polygon | the place symbol, filled and outlined |
//!
//! The features from `casing` to `exit` belong to the corridors: they carry
//! `"group": "corridors"`, and the SVG and TikZ paint them as one group at
//! the foreign member `corridor_opacity` (a joint drawn twice is not
//! darker). A consumer with opacity per feature only approximates it where
//! they overlap. A `boundary` feature carries `opacity` when the style's
//! `context_opacity` is below 1 (applied to each one, as the TikZ picture
//! does).
//!
//! Styling properties:
//!
//! - LineString: `width`, `colour`, `cap` (`butt`, `round`), `join`
//!   (`round`, `miter`) and `miter_limit` with a mitre join;
//! - Polygon: `fill` when filled, `stroke` and `stroke_width` when
//!   outlined (a `ring` has no `fill`); the exterior ring is
//!   counter-clockwise (y up) and closed; rounded corners are sampled;
//! - Point (a circle): `radius`, `fill` when filled, `stroke` and
//!   `stroke_width` when outlined.
//!
//! Colours are the scene's (`#RRGGBB` as a rule; whatever CSS colour the
//! style gave otherwise), faded as the SVG fades them.
//!
//! An `exit` LineString (style `exits` `dashed` or `fade`) is stroked like
//! a `stroke`, always with `cap` `butt`, and has no casing. With `dashed`
//! it carries `dash`: `[on, off]`, the lengths of a dash and of a gap in
//! input units, the pattern starting with a dash at the first point (a
//! MapLibre `line-dasharray` is in line widths: `[on / width, off /
//! width]`). With `fade` an end is `steps` consecutive pieces (one per
//! 3 px or so, from 6 to 16), each with `step` (0 at the boundary) and
//! `steps`, in colours mixed further towards the paper (`paper`, or
//! `halo` over a base map) at each step, piece `i` by `(i + ½) / steps`;
//! each piece but the last runs half a px under the next, so they are
//! opaque and drawn in order. A consumer that knew only the arrowheads must draw `exit`
//! features by geometry type: fill a Polygon, stroke a LineString.
//!
//! Semantic properties, on the features they belong to:
//!
//! - bands (`casing`, `stroke`) and `exit`: `segment` (index in
//!   `spec.segments`), `segment_id`, `a`, `b` (node ids), `a_label`,
//!   `b_label`, `class`; a `stroke` also `flow_ab`, `flow_ba` (the
//!   segment's, or for `role: line` **the line's own** flows), a lane `ab`
//!   (it carries a → b), `toward` and `flow` (its direction's), a line
//!   `category` (index in the legend), `category_id`, `category_label`;
//!   an `exit` LineString that continues a line also its `category`,
//!   `category_id`, `category_label`;
//! - `link_casing`, `link`, `line_end_casing`, `line_end`: `node`, `id`
//!   (of the node), `category`, `category_id`, `category_label`; a
//!   connector also `segments` (the two it joins) and `piece` (from 0 along
//!   a taper);
//! - `junction`, `halo`, `ring`, `stub`, `place`: `node` (index in
//!   `spec.nodes`), `id`; a `place` also `label`, `size`, `internal`,
//!   `residual_out`, `residual_in`, `members`, `shape`; a `ring` also
//!   `internal`.
//!
//! Labels, leader lines, the title and the legend are not exported: a map
//! has its own. What the legend needs is in the foreign members.
//!
//! ## Foreign members of the collection
//!
//! `milkflow_scene` (format version, 1), `crs_name` (`spec.crs`, may be
//! `null`), `units` (`spec.units`, may be `null`), `per_px` (input units
//! per canvas px), `decimals` (of the coordinates and lengths), `layout`
//! (`geographic`, `pinned` or `schematic`), `georeferenced`, `view` (the
//! rectangle the SVG and TikZ clip the map layers to, `[[x0, y0], [x1,
//! y1]]` in input coordinates: the features are **not** clipped, a
//! consumer that wants the figure clips them there), `corridor_opacity`,
//! `context_opacity`, `paper` (the background colour the SVG paints;
//! `null` over a base map), `halo` (the colour of casings and halos),
//! `categories` (`[{index, id, label, colour, total}]`, `colour` `null`
//! when the lines are not drawn), `width_classes` (`[{class, min, max,
//! width}]`, `width` the drawn width of the class's band in input units)
//! and `honesty` (the honesty line, as text).
//!
//! ### `places`: the drawn pieces the flows of each place use
//!
//! Written by [`render_with_uses`] (what [`crate::pipeline::Run::geojson`]
//! and `schematic_geojson` call); [`render`] alone, which has the spec and
//! not the routes, leaves it out. One entry per place (node of kind
//! `place`, junctions left out), in node order:
//! `{node, id, label, uses: [[segment, category], ...]}`. `uses` lists,
//! sorted and without repetitions, every segment on the route of every
//! drawn pair that starts or ends at the place (the pairs and paths of the
//! interactive page, chapter 11: routed, represented, every segment
//! drawn), paired with each category the pair carries; `category` is `-1`
//! when the figure draws no lines. A map highlights the flows of a place
//! by matching:
//!
//! - a `stroke` (and its `casing`) by `segment` and, in the lines mode,
//!   `category`;
//! - a `link`/`link_casing` when both its `segments` are used with its
//!   `category`;
//! - a `line_end`/`line_end_casing` when its `category` is used on a
//!   segment that ends at its `node`;
//! - an `exit` by `segment` (and, continuing a line, `category`).
//!
//! ## Numbers
//!
//! - Coordinates and lengths are written with `decimals` fixed decimals,
//!   the fewest for which the rounding error (half a unit of the last
//!   decimal) is at most 1/100 of a canvas px; trailing zeros are dropped
//!   and `-0` is written `0`. The count is found by comparisons, not by a
//!   logarithm, so every platform finds the same one.
//! - A point that is not finite is left out of its geometry, never written
//!   as 0; a line left with fewer than two points, a polygon with fewer
//!   than three corners, a circle without a finite centre or a feature
//!   whose length is not finite is not written (its `order` is not used:
//!   the sequence stays 0..n).
//! - A Bézier connector is sampled at [`BEZIER_STEPS`] (24) equal steps of
//!   its parameter (a separate sampling from [`Curve::sample`], which is
//!   for obstacle tests); a rounded corner at [`CORNER_STEPS`] (6) steps of
//!   15°, from a table of constants (no trigonometry). At the usual sizes
//!   the chord error is well under a px; zoomed far in, the curves show
//!   their facets.
//! - Data values (flows, sizes, totals) are written as JSON numbers in
//!   their shortest exact form; a value that is not finite is `null`.
//!
//! ## Not guaranteed
//!
//! - Group opacity, clipping and the exact look of stroke joins are the
//!   consumer's (see above).
//! - As for the other outputs, the geometry is the scene's: what chapter 7
//!   does not guarantee, this does not either.

use crate::html;
use crate::model::FlowSpec;
use crate::pipeline::Run;
use crate::svg::{
    self, Corners, Curve, Key, LANE_GAP, LINE_GAP, PlaceShape, Role, SQUARE_HALF, SQUARE_ROUND,
    Scene, Style, Xy,
};
use std::f64::consts::FRAC_1_SQRT_2;
use std::fmt::Write;

/// The version of this format, the foreign member `milkflow_scene`.
pub const FORMAT: u32 = 1;

/// Equal steps of the parameter at which a Bézier connector is sampled.
pub const BEZIER_STEPS: usize = 24;

/// Steps of 15° of a rounded corner (a quarter turn).
pub const CORNER_STEPS: usize = 6;

/// `(cos, sin)` of 0°, 15°, ..., 90°.
const QUARTER: [(f64, f64); CORNER_STEPS + 1] = [
    (1.0, 0.0),
    (0.965_925_826_289_068_3, 0.258_819_045_102_520_7),
    (0.866_025_403_784_438_6, 0.5),
    (FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    (0.5, 0.866_025_403_784_438_6),
    (0.258_819_045_102_520_7, 0.965_925_826_289_068_3),
    (0.0, 1.0),
];

/// What the flows of each place use: by index in `spec.nodes`, the
/// `(segment, category)` of every segment on the route of every drawn
/// pair that starts or ends at the node, sorted, without repetitions;
/// `category` is `None` without categories. See [`place_uses`].
pub type Uses = Vec<Vec<(u32, Option<u32>)>>;

/// The corridor figure as a GeoJSON `FeatureCollection` (see the
/// chapter), without the foreign member `places` (the spec alone does not
/// hold the routes: see [`render_with_uses`]).
pub fn render(spec: &FlowSpec, style: &Style) -> String {
    render_with_uses(spec, style, None)
}

/// [`render`], with the foreign member `places` written from `uses`
/// ([`place_uses`] of the run that made `spec`; its schematic spec keeps
/// the indices of the nodes and segments, so the same `uses` serve it).
pub fn render_with_uses(spec: &FlowSpec, style: &Style, uses: Option<&Uses>) -> String {
    let scene = svg::scene(spec, style);
    let mut w = Writer::new(&scene);
    w.uses = uses;
    w.write()
}

/// The segments and categories the flows of each place use (see
/// [`Uses`]), from the routes of the run: the pairs the interactive page
/// lists (routed and represented, every segment of the path drawn), each
/// with the categories it carries (those of positive value).
pub fn place_uses(run: &Run) -> Uses {
    let n = run.spec.nodes.len();
    let mut out: Uses = vec![Vec::new(); n];
    for (p, segs) in html::routed_paths(run) {
        let q = &run.problem.pairs[p];
        let cats: Vec<Option<u32>> = match &run.categories {
            Some(c) => c
                .values
                .get(p)
                .map(|v| {
                    v.iter()
                        .filter(|(_, x)| *x > 0.0)
                        .map(|(c, _)| Some(*c))
                        .collect()
                })
                .unwrap_or_default(),
            None => vec![None],
        };
        for node in [q.o, q.d] {
            let Some(list) = out.get_mut(node as usize) else {
                continue;
            };
            for &s in &segs {
                for &c in &cats {
                    list.push((s, c));
                }
            }
        }
    }
    for list in &mut out {
        list.sort_unstable();
        list.dedup();
    }
    out
}

/// The decimals of the coordinates and lengths for `per_px` input units
/// per px: the fewest (at most 12) whose half unit is at most 1/100 px.
pub fn decimals(per_px: f64) -> usize {
    let target = per_px / 50.0;
    let mut step = 1.0;
    let mut d = 0;
    while d < 12 && (target.is_nan() || step > target) {
        step /= 10.0;
        d += 1;
    }
    d
}

/// `v` with `d` fixed decimals, trailing zeros dropped, `-0` as `0`.
fn fixed(v: f64, d: usize) -> String {
    let mut s = format!("{v:.d$}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" { "0".to_string() } else { s }
}

/// A JSON string.
fn text(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

/// A data value: shortest exact form, `null` when not finite.
fn data(v: f64) -> String {
    if v.is_finite() {
        serde_json::to_string(&v).unwrap_or_else(|_| "null".into())
    } else {
        "null".into()
    }
}

/// A geometry, in input coordinates (not rounded yet).
enum Geom {
    Line(Vec<[f64; 2]>),
    Polygon(Vec<[f64; 2]>),
    Point([f64; 2]),
}

/// Properties: key and JSON text, in writing order.
type Props = Vec<(&'static str, String)>;

struct Writer<'s, 'a> {
    sc: &'s Scene<'a>,
    per_px: f64,
    d: usize,
    features: Vec<String>,
    uses: Option<&'s Uses>,
}

impl<'s, 'a> Writer<'s, 'a> {
    fn new(sc: &'s Scene<'a>) -> Self {
        let per_px = sc.per_px();
        Writer {
            sc,
            per_px,
            d: decimals(per_px),
            features: Vec::new(),
            uses: None,
        }
    }

    /// A canvas length in input units, as JSON; `None` when not finite.
    fn len(&self, px: f64) -> Option<String> {
        let v = px * self.per_px;
        v.is_finite().then(|| fixed(v, self.d))
    }

    fn coord(&self, p: [f64; 2]) -> String {
        format!("[{},{}]", fixed(p[0], self.d), fixed(p[1], self.d))
    }

    fn unmap(&self, pts: &[Xy]) -> Vec<[f64; 2]> {
        pts.iter().map(|p| self.sc.unmap(*p)).collect()
    }

    /// The geometry as JSON; `None` when nothing drawable is left.
    fn geometry(&self, g: &Geom) -> Option<String> {
        let ok = |p: &[f64; 2]| p[0].is_finite() && p[1].is_finite();
        match g {
            Geom::Point(p) => {
                ok(p).then(|| format!("{{\"type\":\"Point\",\"coordinates\":{}}}", self.coord(*p)))
            }
            Geom::Line(pts) => {
                let pts: Vec<_> = pts.iter().filter(|p| ok(p)).collect();
                (pts.len() >= 2).then(|| {
                    let c: Vec<String> = pts.iter().map(|p| self.coord(**p)).collect();
                    format!(
                        "{{\"type\":\"LineString\",\"coordinates\":[{}]}}",
                        c.join(",")
                    )
                })
            }
            Geom::Polygon(pts) => {
                let mut ring: Vec<[f64; 2]> = pts.iter().copied().filter(ok).collect();
                if ring.len() >= 2 && ring[0] == ring[ring.len() - 1] {
                    ring.pop();
                }
                if ring.len() < 3 {
                    return None;
                }
                // Counter-clockwise, y up (twice the signed area > 0).
                let mut area = 0.0;
                for i in 0..ring.len() {
                    let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
                    area += p[0] * q[1] - q[0] * p[1];
                }
                if area < 0.0 {
                    ring.reverse();
                }
                ring.push(ring[0]);
                let c: Vec<String> = ring.iter().map(|p| self.coord(*p)).collect();
                Some(format!(
                    "{{\"type\":\"Polygon\",\"coordinates\":[[{}]]}}",
                    c.join(",")
                ))
            }
        }
    }

    /// One paint operation. `lengths` are canvas px, written in input
    /// units right after `order` and `kind`; a non-finite one drops the
    /// feature.
    fn push(&mut self, kind: &str, g: Geom, props: Props, lengths: &[(&'static str, f64)]) {
        let Some(geometry) = self.geometry(&g) else {
            return;
        };
        let mut lens = Vec::with_capacity(lengths.len());
        for (k, px) in lengths {
            match self.len(*px) {
                Some(v) => lens.push((*k, v)),
                None => return,
            }
        }
        let order = self.features.len();
        let mut p = format!("\"order\":{order},\"kind\":{}", text(kind));
        for (k, v) in lens.iter().chain(props.iter()) {
            let _ = write!(p, ",{}:{v}", text(k));
        }
        self.features.push(format!(
            "{{\"type\":\"Feature\",\"id\":{order},\"geometry\":{geometry},\"properties\":{{{p}}}}}"
        ));
    }

    /// Caps and joins of the bands, from `corners`.
    fn ends(&self) -> Props {
        match self.sc.style().corners {
            Corners::Mitre => vec![
                ("cap", text("butt")),
                ("join", text("miter")),
                ("miter_limit", "2".into()),
            ],
            _ => vec![("cap", text("round")), ("join", text("round"))],
        }
    }

    /// The `join` of the bands with another cap.
    fn ends_with_cap(&self, cap: &str) -> Props {
        let mut e = self.ends();
        e[0] = ("cap", text(cap));
        e
    }

    fn node_props(&self, i: usize) -> Props {
        let n = &self.sc.spec().nodes[i];
        vec![("node", i.to_string()), ("id", text(&n.id))]
    }

    fn category_props(&self, cat: u32) -> Props {
        let spec = self.sc.spec();
        let mut p = vec![("category", cat.to_string())];
        if let Some(c) = spec.legend.categories.get(cat as usize) {
            p.push(("category_id", text(&c.id)));
            p.push((
                "category_label",
                text(&svg::category_label(c, self.sc.style().lang)),
            ));
        }
        p
    }

    fn segment_props(&self, k: usize) -> Props {
        let spec = self.sc.spec();
        let g = &spec.segments[k];
        let node = |i: u32| spec.nodes.get(i as usize);
        let id = |i: u32| node(i).map_or("null".to_string(), |n| text(&n.id));
        let label = |i: u32| node(i).map_or("null".to_string(), |n| text(&n.label));
        vec![
            ("segment", k.to_string()),
            ("segment_id", g.id.to_string()),
            ("a", id(g.a)),
            ("b", id(g.b)),
            ("a_label", label(g.a)),
            ("b_label", label(g.b)),
            ("class", g.class.to_string()),
        ]
    }

    fn corridors(mut p: Props) -> Props {
        p.push(("group", text("corridors")));
        p
    }

    /// The rounded square of the symbol of radius `r` at `(x, y)` (the
    /// SVG's `rounded_square`), its corners sampled; canvas px.
    fn rounded_square(x: f64, y: f64, r: f64) -> Vec<Xy> {
        let h = r * SQUARE_HALF;
        let rc = h * SQUARE_ROUND;
        let k = h - rc;
        // Corner centres and the quarter each one turns through (canvas,
        // y down): from the right side, clockwise on the screen.
        let corners = [
            ((k, k), (1.0, 1.0)),
            ((-k, k), (-1.0, 1.0)),
            ((-k, -k), (-1.0, -1.0)),
            ((k, -k), (1.0, -1.0)),
        ];
        let mut pts = Vec::with_capacity(4 * (CORNER_STEPS + 1));
        for (i, ((cx, cy), (sx, sy))) in corners.iter().enumerate() {
            for j in 0..=CORNER_STEPS {
                // Even corners start on the vertical side, odd ones on the
                // horizontal, so that the outline runs around once.
                let (c, s) = if i % 2 == 0 {
                    QUARTER[j]
                } else {
                    QUARTER[CORNER_STEPS - j]
                };
                pts.push((x + cx + sx * rc * c, y + cy + sy * rc * s));
            }
        }
        pts
    }

    fn write(mut self) -> String {
        let sc = self.sc;
        let spec = sc.spec();
        let st = sc.style().clone();
        let c = sc.colours().clone();
        let halo = text(&c.halo);
        let ends = self.ends();
        let unit = |v: f64| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                1.0
            }
        };

        // Boundary.
        let context = unit(st.context_opacity);
        for line in &spec.boundary {
            let pts: Vec<[f64; 2]> = line
                .iter()
                .copied()
                .filter(|p| p[0].is_finite() && p[1].is_finite())
                .collect();
            if pts.len() < 2 {
                continue;
            }
            let closed = pts.len() > 3 && pts[0] == pts[pts.len() - 1];
            let mut p: Props = Vec::new();
            let g = if closed && c.land.is_some() {
                p.push(("fill", text(c.land.as_deref().unwrap_or_default())));
                p.push(("stroke", text(&c.coast)));
                Geom::Polygon(pts)
            } else {
                p.push(("colour", text(&c.coast)));
                p.push(("cap", text("butt")));
                p.push(("join", text("round")));
                Geom::Line(pts)
            };
            if context < 1.0 {
                p.push(("opacity", data(context)));
            }
            let w = if matches!(g, Geom::Polygon(_)) {
                "stroke_width"
            } else {
                "width"
            };
            self.push("boundary", g, p, &[(w, 0.8)]);
        }

        // The corridors: casings, strokes, separators, connectors, line
        // ends, junctions, exits.
        let bands = sc.bands();
        for band in &bands {
            for (pts, cw) in &band.casings {
                let mut p = vec![("colour", halo.clone())];
                p.extend(ends.clone());
                p.extend(self.segment_props(band.segment));
                let g = Geom::Line(self.unmap(pts));
                self.push("casing", g, Self::corridors(p), &[("width", *cw)]);
            }
        }
        for band in &bands {
            let k = band.segment;
            let seg = &spec.segments[k];
            for s in &band.strokes {
                let mut p = vec![("colour", text(&s.colour))];
                p.extend(ends.clone());
                let role = match s.role {
                    Role::Corridor => "corridor",
                    Role::Lane { .. } => "lane",
                    Role::Rail => "rail",
                    Role::Line { .. } => "line",
                    Role::Uncategorised => "uncategorised",
                };
                p.push(("role", text(role)));
                p.extend(self.segment_props(k));
                match s.role {
                    Role::Line { cat } => {
                        p.extend(self.category_props(cat));
                        let (ab, ba) = seg
                            .lines
                            .iter()
                            .find(|l| l.category == cat)
                            .map_or((f64::NAN, f64::NAN), |l| (l.flow_ab, l.flow_ba));
                        p.push(("flow_ab", data(ab)));
                        p.push(("flow_ba", data(ba)));
                    }
                    Role::Lane { ab, toward } => {
                        p.push(("flow_ab", data(seg.flow_ab)));
                        p.push(("flow_ba", data(seg.flow_ba)));
                        p.push(("ab", ab.to_string()));
                        p.push(("toward", toward.to_string()));
                        p.push(("flow", data(if ab { seg.flow_ab } else { seg.flow_ba })));
                    }
                    _ => {
                        p.push(("flow_ab", data(seg.flow_ab)));
                        p.push(("flow_ba", data(seg.flow_ba)));
                    }
                }
                let g = Geom::Line(self.unmap(&s.pts));
                self.push("stroke", g, Self::corridors(p), &[("width", s.width)]);
            }
            // Past the place where the segment leaves the boundary: the
            // dashed or fading continuation of each stroke.
            for e in &band.exits {
                let mut p = vec![("colour", text(&e.colour))];
                p.extend(self.ends_with_cap("butt"));
                if let Some((on, off)) = e.dash {
                    match (self.len(on), self.len(off)) {
                        (Some(on), Some(off)) => p.push(("dash", format!("[{on},{off}]"))),
                        _ => continue,
                    }
                }
                if let Some((i, n)) = e.step {
                    p.push(("step", i.to_string()));
                    p.push(("steps", n.to_string()));
                }
                p.extend(self.segment_props(k));
                if let Role::Line { cat } = e.role {
                    p.extend(self.category_props(cat));
                }
                let g = Geom::Line(self.unmap(&e.pts));
                self.push("exit", g, Self::corridors(p), &[("width", e.width)]);
            }
        }
        let join = if st.corners == Corners::Mitre {
            "miter"
        } else {
            "round"
        };
        for line in sc.separators() {
            let p = vec![
                ("colour", halo.clone()),
                ("cap", text("butt")),
                ("join", text(join)),
            ];
            let g = Geom::Line(self.unmap(&line));
            self.push("separator", g, Self::corridors(p), &[("width", LANE_GAP)]);
        }
        for l in sc.links() {
            let colour = text(sc.line_colour(l.cat));
            let mut base = self.node_props(l.node as usize);
            base.extend(self.category_props(l.cat));
            base.push(("segments", format!("[{},{}]", l.s, l.t)));
            for (kind, extra, col, cap) in [
                ("link_casing", LINE_GAP, &halo, Some("butt")),
                ("link", 0.0, &colour, None),
            ] {
                for (j, (cv, lw)) in l.pieces.iter().enumerate() {
                    let mut p = vec![("colour", col.clone())];
                    p.extend(match cap {
                        Some(cap) => self.ends_with_cap(cap),
                        None => ends.clone(),
                    });
                    p.extend(base.clone());
                    p.push(("piece", j.to_string()));
                    let g = Geom::Line(self.unmap(&sampled(cv)));
                    self.push(kind, g, Self::corridors(p), &[("width", lw + extra)]);
                }
            }
        }
        for e in sc.line_ends() {
            let colour = text(sc.line_colour(e.cat));
            let mut base = self.node_props(e.node as usize);
            base.extend(self.category_props(e.cat));
            for (kind, extra, col, cap) in [
                ("line_end_casing", LINE_GAP, &halo, Some("butt")),
                ("line_end", 0.0, &colour, None),
            ] {
                let mut p = vec![("colour", col.clone())];
                p.extend(match cap {
                    Some(cap) => self.ends_with_cap(cap),
                    None => ends.clone(),
                });
                p.extend(base.clone());
                let g = Geom::Line(self.unmap(&e.pts));
                self.push(kind, g, Self::corridors(p), &[("width", e.width + extra)]);
            }
        }
        let plain = sc.stroke_colour().to_string();
        for (i, d) in sc.discs().iter().enumerate() {
            let Some(d) = d.as_ref().filter(|d| !d.place) else {
                continue;
            };
            let colour = if st.fade > 0.0 {
                sc.junction_colour(i)
            } else {
                plain.clone()
            };
            let mut p = vec![("fill", text(&colour))];
            p.extend(self.node_props(i));
            if st.corners == Corners::Mitre {
                // The SVG's stroke of width 2r − 0.2 with square caps over
                // 0.2 px along the axis: r along it, r − 0.1 across.
                let (mut ux, mut uy) = d.axis;
                let n = (ux * ux + uy * uy).sqrt();
                if n.is_finite() && n > 0.0 {
                    (ux, uy) = (ux / n, uy / n);
                } else {
                    (ux, uy) = (1.0, 0.0);
                }
                let (a, b) = (d.r, d.r - 0.1);
                let (vx, vy) = (-uy, ux);
                let q = [
                    (d.x + ux * a + vx * b, d.y + uy * a + vy * b),
                    (d.x - ux * a + vx * b, d.y - uy * a + vy * b),
                    (d.x - ux * a - vx * b, d.y - uy * a - vy * b),
                    (d.x + ux * a - vx * b, d.y + uy * a - vy * b),
                ];
                let g = Geom::Polygon(self.unmap(&q));
                self.push("junction", g, Self::corridors(p), &[]);
            } else {
                let g = Geom::Point(sc.unmap((d.x, d.y)));
                self.push("junction", g, Self::corridors(p), &[("radius", d.r)]);
            }
        }
        for e in sc.exits() {
            let colour = match e.toward {
                _ if st.fade > 0.0 => sc.exit_colour(e),
                Some(true) => c.toward.clone(),
                Some(false) => c.away.clone(),
                None => plain.clone(),
            };
            let mut p = vec![("fill", text(&colour))];
            p.extend(self.segment_props(e.segment));
            if let Some(t) = e.toward {
                p.push(("toward", t.to_string()));
            }
            let g = Geom::Polygon(self.unmap(&e.triangle()));
            self.push("exit", g, Self::corridors(p), &[]);
        }

        // Places: halo, ring, stub, symbol.
        let square = st.place_shape == PlaceShape::Square;
        let places: Vec<(usize, svg::Disc)> = sc
            .discs()
            .iter()
            .enumerate()
            .filter_map(|(i, d)| d.as_ref().filter(|d| d.place).map(|d| (i, d.clone())))
            .collect();
        for (i, d) in &places {
            let mut p = vec![("fill", halo.clone())];
            p.extend(self.node_props(*i));
            if square {
                let q = Self::rounded_square(d.x, d.y, d.ring + 1.8 / SQUARE_HALF);
                let g = Geom::Polygon(self.unmap(&q));
                self.push("halo", g, p, &[]);
            } else {
                let g = Geom::Point(sc.unmap((d.x, d.y)));
                self.push("halo", g, p, &[("radius", d.ring + 1.8)]);
            }
        }
        for (i, d) in places.iter().filter(|(_, d)| d.ring > d.r) {
            let mut p = vec![("stroke", text(&c.ring))];
            p.extend(self.node_props(*i));
            p.push(("internal", data(spec.nodes[*i].internal)));
            if square {
                let q = Self::rounded_square(d.x, d.y, (d.r + d.ring) / 2.0);
                let g = Geom::Polygon(self.unmap(&q));
                self.push(
                    "ring",
                    g,
                    p,
                    &[("stroke_width", (d.ring - d.r) * SQUARE_HALF)],
                );
            } else {
                let g = Geom::Point(sc.unmap((d.x, d.y)));
                self.push(
                    "ring",
                    g,
                    p,
                    &[
                        ("radius", (d.r + d.ring) / 2.0),
                        ("stroke_width", d.ring - d.r),
                    ],
                );
            }
        }
        for (i, d) in &places {
            if let Some((a, b)) = d.stub {
                let mut p = vec![
                    ("colour", text(&c.context)),
                    ("cap", text("round")),
                    ("join", text("round")),
                ];
                p.extend(self.node_props(*i));
                let g = Geom::Line(self.unmap(&[a, b]));
                self.push("stub", g, p, &[("width", 1.6)]);
            }
        }
        for (i, d) in &places {
            let n = &spec.nodes[*i];
            let mut p = vec![
                ("fill", text(&c.place_fill)),
                ("stroke", text(&c.place_stroke)),
            ];
            p.extend(self.node_props(*i));
            p.extend([
                ("label", text(&n.label)),
                ("size", data(n.size)),
                ("internal", data(n.internal)),
                ("residual_out", data(n.residual_out)),
                ("residual_in", data(n.residual_in)),
                ("members", n.members.to_string()),
                ("shape", text(if square { "square" } else { "circle" })),
            ]);
            if square {
                let q = Self::rounded_square(d.x, d.y, d.r);
                let g = Geom::Polygon(self.unmap(&q));
                self.push("place", g, p, &[("stroke_width", 1.5)]);
            } else {
                let g = Geom::Point(sc.unmap((d.x, d.y)));
                self.push("place", g, p, &[("radius", d.r), ("stroke_width", 1.5)]);
            }
        }

        self.collection()
    }

    /// The collection: foreign members, then the features, one per line.
    fn collection(self) -> String {
        let sc = self.sc;
        let spec = sc.spec();
        let st = sc.style();
        let c = sc.colours();
        let opt = |v: &Option<String>| v.as_deref().map_or("null".to_string(), text);
        let schematic = spec.meta.params.get("schematic");
        let layout = match schematic {
            None => "geographic",
            Some(s) if s.get("pin").and_then(serde_json::Value::as_bool) == Some(true) => "pinned",
            Some(_) => "schematic",
        };
        let (w, _) = sc.size();
        let lo = sc.unmap((0.0, sc.map_bottom()));
        let hi = sc.unmap((w, 0.0));
        let view = if [lo[0], lo[1], hi[0], hi[1]].iter().all(|v| v.is_finite()) {
            format!("[{},{}]", self.coord(lo), self.coord(hi))
        } else {
            "null".into()
        };
        let lines = sc.lines_mode();
        let categories: Vec<String> = spec
            .legend
            .categories
            .iter()
            .enumerate()
            .map(|(i, cat)| {
                format!(
                    "{{\"index\":{i},\"id\":{},\"label\":{},\"colour\":{},\"total\":{}}}",
                    text(&cat.id),
                    text(&svg::category_label(cat, st.lang)),
                    if lines {
                        text(sc.line_colour(i as u32))
                    } else {
                        "null".into()
                    },
                    data(cat.total)
                )
            })
            .collect();
        let (_, keys, _) = sc.legend();
        let classes: Vec<String> = spec
            .legend
            .width_classes
            .iter()
            .map(|wc| {
                let px = keys
                    .iter()
                    .find_map(|k| match &k.key {
                        Key::Class { class, width, .. } if *class == wc.class => Some(*width),
                        _ => None,
                    })
                    .unwrap_or_else(|| svg::class_width(st, wc.class));
                format!(
                    "{{\"class\":{},\"min\":{},\"max\":{},\"width\":{}}}",
                    wc.class,
                    data(wc.min),
                    data(wc.max),
                    self.len(px).unwrap_or_else(|| "null".into())
                )
            })
            .collect();
        let unit = |v: f64| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                1.0
            }
        };
        let places = self.uses.map(|uses| {
            let rows: Vec<String> = spec
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.kind != "junction")
                .map(|(i, n)| {
                    // Without lines drawn, the category is -1.
                    let mut list: Vec<(u32, i64)> = uses
                        .get(i)
                        .map(|u| {
                            u.iter()
                                .map(|&(s, c)| (s, c.filter(|_| lines).map_or(-1, i64::from)))
                                .collect()
                        })
                        .unwrap_or_default();
                    list.sort_unstable();
                    list.dedup();
                    let list: Vec<String> =
                        list.iter().map(|(s, c)| format!("[{s},{c}]")).collect();
                    format!(
                        "{{\"node\":{i},\"id\":{},\"label\":{},\"uses\":[{}]}}",
                        text(&n.id),
                        text(&n.label),
                        list.join(",")
                    )
                })
                .collect();
            format!(",\"places\":[{}]", rows.join(","))
        });
        let mut s = String::new();
        let _ = write!(
            s,
            "{{\"type\":\"FeatureCollection\",\"milkflow_scene\":{FORMAT},\"crs_name\":{},\"units\":{},\
             \"per_px\":{},\"decimals\":{},\"layout\":{},\"georeferenced\":{},\"view\":{view},\
             \"corridor_opacity\":{},\"context_opacity\":{},\"paper\":{},\"halo\":{},\
             \"categories\":[{}],\"width_classes\":[{}],\"honesty\":{}{},\"features\":[",
            opt(&spec.crs),
            opt(&spec.units),
            data(self.per_px),
            self.d,
            text(layout),
            layout != "schematic",
            data(c.corridor_opacity),
            data(unit(st.context_opacity)),
            opt(&c.background),
            text(&c.halo),
            categories.join(","),
            classes.join(","),
            text(&sc.honesty()),
            places.unwrap_or_default(),
        );
        for (i, f) in self.features.iter().enumerate() {
            s.push_str(if i == 0 { "\n" } else { ",\n" });
            s.push_str(f);
        }
        s.push_str("\n]}\n");
        s
    }
}

/// A connector as a polyline: the polyline itself, or the Bézier at
/// [`BEZIER_STEPS`] equal steps of its parameter.
fn sampled(c: &Curve) -> Vec<Xy> {
    match c {
        Curve::Poly(p) => p.clone(),
        Curve::Bezier(b) => (0..=BEZIER_STEPS)
            .map(|i| {
                let t = i as f64 / BEZIER_STEPS as f64;
                let u = 1.0 - t;
                let (a, c, e, f) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                (
                    a * b[0].0 + c * b[1].0 + e * b[2].0 + f * b[3].0,
                    a * b[0].1 + c * b[1].1 + e * b[2].1 + f * b[3].1,
                )
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals_keep_a_hundredth_of_a_px() {
        assert_eq!(decimals(220.0), 0);
        assert_eq!(decimals(50.0), 0);
        assert_eq!(decimals(49.0), 1);
        assert_eq!(decimals(1.0), 2);
        assert_eq!(decimals(0.001), 5);
        assert_eq!(decimals(f64::NAN), 12);
        for p in [0.0007, 0.013, 1.0, 3.7, 220.0, 12345.0] {
            let d = decimals(p);
            let half = 0.5 / 10f64.powi(d as i32);
            assert!(half <= p / 100.0 * 1.000_001, "{p}: {d}");
        }
    }

    #[test]
    fn numbers_are_trimmed_and_never_minus_zero() {
        assert_eq!(fixed(-0.0001, 2), "0");
        assert_eq!(fixed(-0.0, 0), "0");
        assert_eq!(fixed(1.50, 3), "1.5");
        assert_eq!(fixed(2.0, 3), "2");
        assert_eq!(fixed(9_123_456.789, 0), "9123457");
        assert_eq!(fixed(-3.25, 1), "-3.2");
        assert_eq!(data(f64::NAN), "null");
        assert_eq!(data(1.5), "1.5");
    }

    #[test]
    fn a_rounded_square_runs_around_once() {
        let q = Writer::rounded_square(0.0, 0.0, 10.0);
        assert_eq!(q.len(), 4 * (CORNER_STEPS + 1));
        let h = 10.0 * SQUARE_HALF;
        for p in &q {
            assert!(p.0.abs() <= h + 1e-9 && p.1.abs() <= h + 1e-9);
        }
        // Signed area (y down) of the outline: the square's minus the
        // corners cut, one sign throughout.
        let mut a = 0.0;
        for i in 0..q.len() {
            let (p, r) = (q[i], q[(i + 1) % q.len()]);
            a += p.0 * r.1 - r.0 * p.1;
        }
        let a = (a / 2.0).abs();
        let full = 4.0 * h * h;
        assert!(a < full && a > 0.95 * full, "{a} {full}");
        for (c, s) in QUARTER {
            assert!((c * c + s * s - 1.0).abs() < 1e-15);
        }
    }
}
