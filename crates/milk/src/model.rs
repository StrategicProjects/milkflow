//! # Chapter 1 — The data model
//!
//! Three layers, each produced from the previous one and never mutated after:
//!
//! 1. [`Input`]: what the user hands in (JSON). Ids are strings, nothing is
//!    assumed about order or cleanliness.
//! 2. [`Problem`]: the validated, aggregated, canonical instance every
//!    algorithm works on. Places are indexed `0..n`, pairs are unique and
//!    sorted. Built by `problem::build`.
//! 3. [`Skeleton`] and [`Routing`]: the corridors and the path of each pair.
//!
//! ## Notation
//!
//! - `n` places, indexed by `u32`; place `i` sits at `(x_i, y_i)` in planar
//!   coordinates, **y up**, in the units the input declares.
//! - A pair `p = (o, d, f)` with `o ≠ d` and `f > 0`: `f` units go from `o`
//!   to `d`. Pairs are directed; `(o, d)` and `(d, o)` are different pairs.
//! - A skeleton edge is an unordered pair `(a, b)` stored with `a < b`.
//! - The load of an edge is `[f_ab, f_ba]`: what crosses it from `a` to `b`
//!   and from `b` to `a`.
//!
//! ## Invariants
//!
//! - (M1) `Problem::pairs` is sorted by `(o, d)`, has no duplicates, no
//!   self-pairs and no non-positive or non-finite value.
//! - (M2) `Problem::total = Problem::internal + Σ pairs.value`.
//! - (M3) `Skeleton::edges` is sorted, unique, with `a < b < n`.
//! - (M4) `Routing::paths[p]`, when present, starts at `pairs[p].o`, ends at
//!   `pairs[p].d` and every consecutive couple is a skeleton edge.
//! - (M5) `Routing::load[e]` is the sum, over the routed pairs whose path
//!   uses edge `e`, of the pair's value, split by direction of travel.
//! - (M6) When the flows have categories ([`Categories`], built next to the
//!   problem by `problem::build_categorized`): `values[p]` lists the
//!   categories of pair `p` in increasing index, each with a positive value,
//!   and `pairs[p].value` is, bit for bit, the left fold of those values in
//!   that order.
//! - (M7) In a spec with lines, the lines of a segment add up to its
//!   `flow_ab` and `flow_ba` (bit for bit, folded in increasing category);
//!   the legend totals add up to `accounting.routed` (relative `1e-9`).

use serde::{Deserialize, Serialize};

fn yes() -> bool {
    true
}

/// The user's input, as read from JSON.
#[derive(Debug, Clone, Deserialize)]
pub struct Input {
    #[serde(default)]
    pub crs: Option<String>,
    #[serde(default)]
    pub units: Option<String>,
    /// Whether `value` can be summed along a corridor (counts, volumes).
    /// Percentages and indices are not additive; the caller must convert
    /// them before, and say so here.
    #[serde(default = "yes")]
    pub additive: bool,
    pub nodes: Vec<InNode>,
    pub flows: Vec<InFlow>,
    /// Optional corridors given by the user, as pairs of node ids. After
    /// aggregation they connect the groups of their endpoints.
    #[serde(default)]
    pub skeleton: Option<Vec<[String; 2]>>,
    /// Background outline: a list of polylines, same coordinates as nodes.
    #[serde(default)]
    pub boundary: Vec<Vec<[f64; 2]>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InNode {
    pub id: String,
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub weight: Option<f64>,
    #[serde(default)]
    pub group: Option<String>,
    /// Groups at several levels, by level name (`{"municipio": "Recife",
    /// "regiao": "RMR"}`): `Options.group` set to a level name aggregates
    /// by that level (chapter 2, "Levels"). Empty when absent.
    #[serde(default)]
    pub groups: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InFlow {
    pub origin: String,
    pub destination: String,
    pub value: f64,
    #[serde(default)]
    pub category: Option<String>,
}

/// A drawn place: one input node, or a group of them.
#[derive(Debug, Clone)]
pub struct Place {
    pub id: String,
    pub label: String,
    pub x: f64,
    pub y: f64,
    /// Flow whose origin and destination both fall in this place.
    pub internal: f64,
    /// How many input nodes it stands for.
    pub members: u32,
}

/// A directed origin-destination pair between two different places.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pair {
    pub o: u32,
    pub d: u32,
    pub value: f64,
}

/// The canonical instance (invariants M1, M2).
#[derive(Debug, Clone)]
pub struct Problem {
    pub places: Vec<Place>,
    pub pairs: Vec<Pair>,
    pub total: f64,
    pub internal: f64,
    /// The user's skeleton mapped to place indices (`a < b`, sorted, unique).
    pub user_edges: Option<Vec<(u32, u32)>>,
    pub boundary: Vec<Vec<[f64; 2]>>,
    pub crs: Option<String>,
    pub units: Option<String>,
    pub warnings: Vec<String>,
}

impl Problem {
    /// Euclidean distance between two places.
    pub fn dist(&self, a: u32, b: u32) -> f64 {
        let (p, q) = (&self.places[a as usize], &self.places[b as usize]);
        ((p.x - q.x) * (p.x - q.x) + (p.y - q.y) * (p.y - q.y)).sqrt()
    }
}

/// The category of the flows that have none, and of the categories merged
/// because there were too many: its id is the empty string.
pub const OTHER: &str = "";

/// The label of [`OTHER`] in the legend.
pub const OTHER_LABEL: &str = "other";

/// The categories of the flows, next to a [`Problem`] (invariant M6).
///
/// Category `c` is an index into `ids`: the named categories kept, in
/// increasing byte order of their id, then [`OTHER`] when present. Pairs
/// keep the indices of `Problem::pairs`.
#[derive(Debug, Clone, PartialEq)]
pub struct Categories {
    pub ids: Vec<String>,
    pub labels: Vec<String>,
    /// Input volume of each category, internal and zero flows included
    /// (summed in the canonical order of the flows).
    pub volume: Vec<f64>,
    /// For each pair, `(category, value)` by increasing category.
    pub values: Vec<Vec<(u32, f64)>>,
    /// The ids of the input categories merged into [`OTHER`], sorted.
    pub merged: Vec<String>,
}

impl Categories {
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
}

/// The corridors: a graph over the places (invariant M3).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Skeleton {
    pub edges: Vec<(u32, u32)>,
}

/// The path of each pair and the load of each skeleton edge (M4, M5).
#[derive(Debug, Clone, Default)]
pub struct Routing {
    /// One entry per pair of the problem: the sequence of places from origin
    /// to destination, or `None` when the pair is not represented (filtered
    /// out) or cannot be routed (no path in the skeleton).
    pub paths: Vec<Option<Vec<u32>>>,
    /// One entry per skeleton edge `(a, b)`: `[a→b, b→a]`.
    pub load: Vec<[f64; 2]>,
}

/// What happened to the volume of the input. Every unit of input falls in
/// exactly one bucket: `total = routed + internal + filtered + unroutable`.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct Accounting {
    pub total: f64,
    pub routed: f64,
    pub internal: f64,
    pub filtered: f64,
    pub unroutable: f64,
    pub pairs: usize,
    pub pairs_routed: usize,
}

/// Numbers that describe the drawing (plan, section 8).
#[derive(Debug, Clone, Default, Serialize)]
pub struct Metrics {
    pub input_nodes: usize,
    pub places: usize,
    pub segments: usize,
    /// Total length of the segments, in input units.
    pub drawn_length: f64,
    /// Path length over straight distance, weighted by flow / the largest.
    pub stretch_mean: f64,
    pub stretch_max: f64,
    /// Share of each place's own volume (out + in) that is routed: the
    /// smallest and the median over the places with any volume.
    pub place_coverage_min: f64,
    pub place_coverage_median: f64,
    /// Width classes actually used.
    pub classes_used: usize,
    /// Crossings between lines at the nodes (chapter 11), only when the
    /// spec has lines; absent from the JSON otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_crossings: Option<u64>,
    /// Nodes of kind `"junction"` (chapter 6, Algorithm J); absent from the
    /// JSON when there is none.
    #[serde(skip_serializing_if = "is_zero")]
    pub junctions: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// A node of the drawing.
#[derive(Debug, Clone, Serialize)]
pub struct SpecNode {
    pub id: String,
    /// `"place"` (flows start or end here) or `"junction"` (corridors only
    /// meet here: a node of the user's skeleton that no flow starts or ends
    /// at, chapter 6, Algorithm J). Its `size`, `internal` and residuals
    /// are 0, and it is drawn as a dot, never as a place.
    pub kind: &'static str,
    /// True position and drawn position (equal in the geographic mode).
    pub geo: [f64; 2],
    pub pos: [f64; 2],
    /// Routed volume that starts or ends here. Never what passes through.
    pub size: f64,
    pub internal: f64,
    /// Volume that starts / ends here and is not drawn.
    pub residual_out: f64,
    pub residual_in: f64,
    pub label: String,
    pub members: u32,
}

/// A drawn corridor segment between two nodes.
#[derive(Debug, Clone, Serialize)]
pub struct SpecSegment {
    pub id: u32,
    /// Indices into `FlowSpec::nodes`.
    pub a: u32,
    pub b: u32,
    /// Centre line from `a` to `b`, at least two points.
    pub path: Vec<[f64; 2]>,
    pub flow_ab: f64,
    pub flow_ba: f64,
    /// Width class, `0` the thinnest. Index into `Legend::width_classes`.
    pub class: u8,
    /// The categories present on the segment, as parallel lines, **from
    /// left to right for a traveller going from `a` to `b`** (chapter 11).
    /// Empty, and absent from the JSON, when the flows have no category.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<SpecLine>,
}

/// One category on one segment.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SpecLine {
    /// Index into `Legend::categories`.
    pub category: u32,
    pub flow_ab: f64,
    pub flow_ba: f64,
    /// The segments (indices into `FlowSpec::segments`, increasing) into
    /// which this line continues at node `a` / at node `b`: some routed
    /// pair of the category runs through both (chapter 11). Empty where the
    /// line ends, and then absent from the JSON.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub next_a: Vec<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub next_b: Vec<u32>,
    /// The volume of this line on this segment (both directions) whose
    /// pairs start or end at node `a` / at node `b`: the line stops there
    /// for that much, whether or not it also continues (chapter 11). Zero,
    /// and then absent from the JSON, where everything goes through.
    #[serde(skip_serializing_if = "no_volume")]
    pub ends_a: f64,
    #[serde(skip_serializing_if = "no_volume")]
    pub ends_b: f64,
}

fn no_volume(x: &f64) -> bool {
    *x == 0.0
}

/// A category of the legend.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LegendCategory {
    /// The category of the input; `""` for the flows without one and the
    /// categories merged because there were too many.
    pub id: String,
    pub label: String,
    /// Routed volume of the category (each pair counted once).
    pub total: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct WidthClass {
    pub class: u8,
    /// Total flow (both directions) in `[min, max)`; the last class is closed.
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Legend {
    pub width_classes: Vec<WidthClass>,
    /// The categories of the lines, in the order of their index. Empty, and
    /// absent from the JSON, when the flows have no category.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<LegendCategory>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Meta {
    pub params: serde_json::Value,
    pub accounting: Accounting,
    pub metrics: Metrics,
    pub warnings: Vec<String>,
    /// With the option `aggregate`, when it merged places (chapter 2b):
    /// the provenance of the places. Absent from the JSON otherwise, so a
    /// run that merged nothing gives the bytes of a run without the option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation: Option<Aggregation>,
}

/// The provenance of an automatic aggregation (chapter 2b).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Aggregation {
    /// For every place that stands for more than one input node, by place
    /// id: the ids of those nodes, in increasing byte order. The place id
    /// is that of its representative, one of them.
    pub members: std::collections::BTreeMap<String, Vec<String>>,
}

/// The drawing contract: everything a renderer needs, nothing it must compute.
#[derive(Debug, Clone, Serialize)]
pub struct FlowSpec {
    pub version: &'static str,
    pub crs: Option<String>,
    pub units: Option<String>,
    pub meta: Meta,
    pub nodes: Vec<SpecNode>,
    pub segments: Vec<SpecSegment>,
    pub legend: Legend,
    pub boundary: Vec<Vec<[f64; 2]>>,
}

/// An input the library refuses, with the reason.
#[derive(Debug, Clone, PartialEq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}
