//! # Chapter 10 — The pipeline, in one call
//!
//! The chapters before this one are pure functions that a caller may
//! combine freely. This one fixes the usual combination, so that the
//! command line and the bindings (JavaScript, Python, R) are the same
//! program: an input and a set of options in, the drawings out.
//!
//! ## Algorithm R (run)
//!
//! - R0. Validate the options ([`Options::validate`]): every refusal is an
//!   `Err`. No option that reaches the library through this door can make
//!   it panic (tested by a fuzz over [`run_json`]).
//! - R1. `problem::build` (chapter 2), with or without grouping; with a
//!   group level (`"group": "municipio"`), on the input of
//!   `problem::at_level` (chapter 2, "Levels"), and `params.group` records
//!   the level name instead of `true`.
//!   With `aggregate` (chapter 2b), R1 is three steps: the problem without
//!   grouping, Algorithm A on its places, and the problem of the groups
//!   (`problem::build_gathered` with `Gather::Merge`). When A merges
//!   nothing (`to` at least the number of places, the isolated ones not
//!   counted) the run is exactly the run without the option, bytes
//!   included (with a warning only when `to` was not reached); otherwise `params.aggregate`
//!   records the option and `meta.aggregation` the members of each place,
//!   and the warnings say how many places stayed isolated and whether the
//!   merges stopped above `to`. `aggregate` and `group` together are refused.
//! - R2. Design pairs: the mask of `filter` (chapter 3); without it, top-`k`
//!   per place, or all when `k = 0`. Represented pairs: all (default) or the
//!   design pairs.
//! - R3. Skeleton: the user's, or the Delaunay triangulation pruned with
//!   `mu` in units of `skeleton::reference_scale` and kept connected
//!   (chapter 4). The pruning options are checked
//!   (`PruneOptions::validate`) before the pruning: `mu` times the scale can
//!   overflow even when `mu` is valid, and that is an `Err`, not a panic.
//! - R4. Routes (chapter 5), the spec (chapter 6) — with the user's
//!   skeleton, its flowless nodes marked as junctions (Algorithm J) — and
//!   the turns (chapter 7). With a filter other than `top_k` and
//!   `represent: all`, a warning when `metrics.stretch_max` is above
//!   `filter::SPARSE_STRETCH_WARNING` (4): it suggests `represent:
//!   "design"` (chapter 3, "Not guaranteed"). The default filter never gets
//!   it, so its outputs are those of before.
//! - R5. With `schematic`, the octilinear layout (chapter 9), with
//!   `schematic_options` (validated in R0) or the defaults. Its failure
//!   is not a failure of the run: the geographic spec stands and the reason
//!   is kept in [`Run::schematic`].
//!
//! ## The lines mode
//!
//! With `lines: "auto"` (the default) and flows that have a `category`,
//! R1 is `problem::build_categorized` (at most `max_categories`
//! categories, chapter 2), and after R4: the loads by category
//! (`route::loads_by_category`, which also refolds the loads), the lines
//! of the segments and the categories of the legend (`spec::add_lines`),
//! the turns by category (chapter 8), the continuations of the lines
//! (`lanes::connect`) and their order (`lanes::apply`, chapter 11). The schematic spec of R5 is a copy of the
//! geographic one with other positions and paths: it inherits the lines in
//! the same order, which is still the right one because the layout keeps
//! the cyclic order around every node (chapter 9, H2; chapter 11); its
//! `line_crossings` is counted again on its own geometry. `params` then also
//! records `lines` and `max_categories`.
//!
//! Without categories, or with `lines: "off"`, nothing of this happens and
//! the outputs are byte for byte those of a version without lines.
//!
//! Nothing here reads a clock or the environment: the same input and
//! options give the same bytes, on the platforms where the chapters do.
//!
//! ## The filter and `k`
//!
//! `filter` absent is `{"kind": "top_k"}` with the `k` of the options, and
//! the spec's `params` are those of before (`k` and no `filter`): old
//! options give the same bytes. With `filter`, `params` records the filter
//! (with its resolved `k` for `top_k`) instead of `k`. `k` only applies to
//! `top_k`: a `k` other than the default next to another filter, or next to
//! a `top_k` with a different `k`, is refused rather than ignored.
//!
//! ## The JSON door
//!
//! [`run_json`] takes the input and the options as JSON text and returns
//! one JSON object (see [`Outputs`]); it is all a binding needs. With
//! `"tikz": true` the object also carries `tikz` (and `schematic_tikz`
//! when there is a layout): the bare `tikzpicture` of chapter 12 with its
//! default [`TikzOptions`]. Without it those keys are absent, not `null`.
//! In the same way `"html": true` adds `html`, the interactive page of
//! `html::page` (the interactive page) with the default [`PageOptions`] and the
//! member names of the groups. And `"geojson": true` adds `geojson` (and
//! `schematic_geojson` when there is a layout): the drawn figure as GeoJSON
//! in the coordinates of the input (chapter 13), with the same fitted
//! style as the SVG.

use crate::aggregate::{self, Aggregate};
use crate::filter::Filter;
use crate::flowmodel::{self, CategoryTurn, Turn};
use crate::geojson;
use crate::html::{self, PageOptions};
use crate::model::{Aggregation, Categories, Error, FlowSpec, Input, Problem, Routing, Skeleton};
use crate::problem::Gather;
use crate::schematize::{self, SchematicOptions};
use crate::svg::{self, Style};
use crate::tikz::{self, TikzOptions};
use crate::{filter, lanes, problem, route, skeleton, spec};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Where the skeleton comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SkeletonSource {
    /// Delaunay triangulation of the places, pruned.
    #[default]
    Delaunay,
    /// The edges given in the input.
    Input,
}

/// Which pairs are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Represent {
    #[default]
    All,
    /// Only the pairs that designed the skeleton.
    Design,
}

/// The lines mode (chapter 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lines {
    /// One line per category when the flows have categories.
    #[default]
    Auto,
    /// Ignore the categories.
    Off,
}

/// The options of a run. From JSON, every field is optional.
///
/// `group` is `true`/`false` or, in JSON, the name of a level of the nodes'
/// `groups` ("Levels" of chapter 2): `"group": "municipio"` reads as
/// `group: true` with `group_level: Some("municipio")`.
#[derive(Debug, Clone, Deserialize)]
#[serde(remote = "Self", default, deny_unknown_fields)]
pub struct Options {
    /// Aggregate the nodes by their `group` (or by their group at
    /// `group_level`).
    pub group: bool,
    /// Aggregate by this level of the nodes' `groups` instead of `group`
    /// (with `group` true). From JSON: a string in `group`.
    #[serde(skip)]
    pub group_level: Option<String>,
    /// Automatic spatial aggregation to `to` places besides the isolated
    /// ones (chapter 2b);
    /// not with `group`.
    pub aggregate: Option<Aggregate>,
    /// Pairs per place that design the skeleton (0: all), when `filter` is
    /// absent or `top_k` without its own `k`.
    pub k: usize,
    /// The filter of the design pairs (chapter 3); absent: top-`k`.
    pub filter: Option<Filter>,
    /// Weight of the detours against the ink, in units of the reference
    /// scale: larger keeps more segments.
    pub mu: f64,
    /// Largest stretch allowed to a design pair.
    pub max_stretch: Option<f64>,
    pub skeleton: SkeletonSource,
    pub represent: Represent,
    /// Also compute the schematic (octilinear) layout.
    pub schematic: bool,
    /// The options of the schematic layout (the subset that JSON reads, see
    /// [`SchematicOptions`]); absent: the defaults.
    pub schematic_options: Option<SchematicOptions>,
    /// Also write the figures as TikZ pictures (chapter 12), in
    /// [`Outputs::tikz`] and [`Outputs::schematic_tikz`].
    pub tikz: bool,
    /// Also write the figures as GeoJSON (chapter 13), in
    /// [`Outputs::geojson`] and [`Outputs::schematic_geojson`].
    pub geojson: bool,
    /// Also write the interactive page, in [`Outputs::html`] (JSON door
    /// only; [`Run`] has everything `html::page` needs).
    pub html: bool,
    /// One line per category (when the flows have categories) or none.
    pub lines: Lines,
    /// Largest number of categories, `other` included: the smallest
    /// categories beyond it are merged into `other`. From 1 to 64.
    pub max_categories: usize,
    /// How the figures look. The canvas and the symbols are fitted to each
    /// drawing ([`Style::fitted`]) starting from this.
    pub style: Style,
}

impl<'de> Deserialize<'de> for Options {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error as _;
        let mut v = serde_json::Value::deserialize(d)?;
        let mut level = None;
        if let Some(map) = v.as_object_mut() {
            if let Some(serde_json::Value::String(name)) = map.get("group") {
                level = Some(name.clone());
                map.insert("group".into(), serde_json::Value::Bool(true));
            }
        }
        let mut o = Options::deserialize(v).map_err(D::Error::custom)?;
        o.group_level = level;
        Ok(o)
    }
}

impl Default for Options {
    fn default() -> Self {
        Options {
            group: false,
            group_level: None,
            aggregate: None,
            k: filter::DEFAULT_K,
            filter: None,
            mu: 4.0,
            max_stretch: None,
            skeleton: SkeletonSource::Delaunay,
            represent: Represent::All,
            schematic: false,
            schematic_options: None,
            tikz: false,
            geojson: false,
            html: false,
            lines: Lines::Auto,
            max_categories: problem::MAX_CATEGORIES,
            style: Style::default(),
        }
    }
}

impl Options {
    /// The reason the options are refused, if any.
    pub fn validate(&self) -> Result<(), Error> {
        if !self.mu.is_finite() || self.mu < 0.0 {
            return Err(Error("option `mu` must be finite and not negative".into()));
        }
        if let Some(t) = self.max_stretch {
            if !(t.is_finite() && t > 0.0) {
                return Err(Error(
                    "option `max_stretch` must be finite and positive".into(),
                ));
            }
        }
        if !(1..=64).contains(&self.max_categories) {
            return Err(Error(
                "option `max_categories` must be between 1 and 64".into(),
            ));
        }
        self.design_filter()?.validate()?;
        if let Some(s) = &self.schematic_options {
            s.validate()?;
        }
        if let Some(a) = &self.aggregate {
            if self.group {
                return Err(Error(
                    "options `aggregate` and `group` cannot be combined: choose the automatic aggregation or the groups of the input".into(),
                ));
            }
            a.validate()?;
        }
        if self.group_level.as_deref() == Some("") {
            return Err(Error(
                "option `group`: the level name must not be empty".into(),
            ));
        }
        Ok(())
    }

    /// The input the run aggregates: with `group_level`, every node's
    /// `group` replaced by its group at that level (`problem::at_level`);
    /// otherwise the input itself.
    pub fn grouped_input<'a>(
        &self,
        input: &'a Input,
    ) -> Result<std::borrow::Cow<'a, Input>, Error> {
        match (&self.group_level, self.group) {
            (Some(level), true) => Ok(std::borrow::Cow::Owned(problem::at_level(input, level)?)),
            _ => Ok(std::borrow::Cow::Borrowed(input)),
        }
    }

    /// The filter of the design pairs, with `k` resolved (see "The filter
    /// and `k`" above).
    pub fn design_filter(&self) -> Result<Filter, Error> {
        let k_given = self.k != filter::DEFAULT_K;
        match self.filter {
            None | Some(Filter::TopK { k: None }) => Ok(Filter::TopK { k: Some(self.k) }),
            Some(Filter::TopK { k: Some(k) }) => {
                if k_given && k != self.k {
                    Err(Error(format!(
                        "option `k` ({}) contradicts the `k` of the filter ({k})",
                        self.k
                    )))
                } else {
                    Ok(Filter::TopK { k: Some(k) })
                }
            }
            Some(f) => {
                if k_given {
                    Err(Error(
                        "option `k` only applies to the filter `top_k`".into(),
                    ))
                } else {
                    Ok(f)
                }
            }
        }
    }
}

/// Everything a run computes.
#[derive(Debug, Clone)]
pub struct Run {
    pub problem: Problem,
    /// Masks over `problem.pairs`.
    pub design: Vec<bool>,
    pub represent: Vec<bool>,
    pub skeleton: Skeleton,
    pub routing: Routing,
    pub turns: Vec<Turn>,
    /// The categories of the flows, in the lines mode.
    pub categories: Option<Categories>,
    /// The turns by category (empty without categories).
    pub category_turns: Vec<CategoryTurn>,
    /// The geographic drawing.
    pub spec: FlowSpec,
    /// The schematic drawing, when asked for: a valid one or the reason
    /// there is none.
    pub schematic: Option<Result<FlowSpec, Error>>,
    /// The style the options asked for, before fitting.
    pub style: Style,
}

/// R1: the problem, its categories and, when `aggregate` merged places,
/// their provenance and the ids of the isolated places (A5).
#[allow(clippy::type_complexity)]
fn build_problem(
    input: &Input,
    opts: &Options,
) -> Result<
    (
        Problem,
        Option<Categories>,
        Option<(Aggregation, Vec<String>)>,
    ),
    Error,
> {
    let max = match opts.lines {
        Lines::Auto => Some(opts.max_categories),
        Lines::Off => None,
    };
    let plain = |gather| problem::build_gathered(input, gather, max).map(|(p, c, _)| (p, c, None));
    let Some(agg) = &opts.aggregate else {
        return plain(Gather::Group(opts.group));
    };
    // Chapter 2b, on the places without grouping nor categories.
    let (base, _, base_of) = problem::build_gathered(input, Gather::Group(false), None)?;
    let index: BTreeMap<&str, usize> = input
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.as_str(), i))
        .collect();
    let mut keep = Vec::with_capacity(agg.keep.len());
    for id in &agg.keep {
        let i = index
            .get(id.as_str())
            .ok_or_else(|| Error(format!("option `aggregate`: unknown node `{id}` in `keep`")))?;
        keep.push(base_of[*i]);
    }
    if base.places.len() <= agg.to {
        return plain(Gather::Group(false));
    }
    let part = aggregate::partition(&base, agg.to, &keep, agg.method);
    let counted = part.groups - part.isolated;
    let mut notes = Vec::new();
    if counted > agg.to {
        notes.push(format!(
            "aggregate: {counted} places remain besides the isolated ones, more than {}: no other merge is possible along the near neighbours",
            agg.to
        ));
    }
    if part.isolated > 0 {
        notes.push(format!(
            "aggregate: {} place(s) without a near neighbour (every edge of the triangulation to them longer than {} times the median, or with a place in between) stay alone and do not count in `to`",
            part.isolated,
            aggregate::SHORT
        ));
    }
    let merge: BTreeMap<String, String> = part
        .rep
        .iter()
        .enumerate()
        .filter(|&(p, &r)| p as u32 != r)
        .map(|(p, &r)| {
            (
                base.places[p].id.clone(),
                base.places[r as usize].id.clone(),
            )
        })
        .collect();
    if merge.is_empty() {
        // Nothing merged: the run without the option, and why when `to`
        // was not reached.
        let (mut problem, categories, _) =
            problem::build_gathered(input, Gather::Group(false), max)?;
        if counted > agg.to {
            problem.warnings.extend(notes);
        }
        return Ok((problem, categories, None));
    }
    let (mut problem, categories, place_of) =
        problem::build_gathered(input, Gather::Merge(&merge), max)?;
    problem.warnings.extend(notes);
    let mut nodes: Vec<(&str, u32)> = input
        .nodes
        .iter()
        .zip(&place_of)
        .map(|(n, &p)| (n.id.as_str(), p))
        .collect();
    nodes.sort_unstable();
    let mut members: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (id, p) in nodes {
        members
            .entry(problem.places[p as usize].id.clone())
            .or_default()
            .push(id.to_string());
    }
    members.retain(|_, ids| ids.len() > 1);
    let alone = part
        .alone
        .iter()
        .map(|&p| base.places[p as usize].id.clone())
        .collect();
    Ok((problem, categories, Some((Aggregation { members }, alone))))
}

/// Algorithm R.
pub fn run(input: &Input, opts: &Options) -> Result<Run, Error> {
    opts.validate()?;
    let input = &*opts.grouped_input(input)?;
    let (problem, categories, aggregation) = build_problem(input, opts)?;
    let chosen = opts.design_filter()?;
    let design = chosen.mask(&problem);
    let represent = match opts.represent {
        Represent::All => filter::all(&problem),
        Represent::Design => design.clone(),
    };
    let skeleton = match opts.skeleton {
        SkeletonSource::Input => Skeleton {
            edges: problem
                .user_edges
                .clone()
                .ok_or_else(|| Error("skeleton `input`: the input has no skeleton".into()))?,
        },
        SkeletonSource::Delaunay => {
            let start = skeleton::delaunay(&problem);
            let scale = skeleton::reference_scale(&problem, &design, &start);
            let prune = skeleton::PruneOptions {
                mu: opts.mu * scale,
                max_stretch: opts.max_stretch,
                keep_connected: true,
            };
            prune.validate()?;
            skeleton::prune(&problem, &design, &start, &prune)
        }
    };
    let mut routing = route::route(&problem, &skeleton, &represent);
    let by_category = categories
        .as_ref()
        .map(|c| route::loads_by_category(c, &skeleton, &mut routing));
    let group = match (&opts.group_level, opts.group) {
        (Some(level), true) => serde_json::json!(level),
        _ => serde_json::json!(opts.group),
    };
    let mut params = serde_json::json!({
        "group": group, "k": opts.k, "mu": opts.mu, "max_stretch": opts.max_stretch,
        "skeleton": opts.skeleton, "represent": opts.represent,
    });
    if opts.filter.is_some() {
        if let serde_json::Value::Object(map) = &mut params {
            map.remove("k");
            map.insert("filter".into(), serde_json::json!(chosen));
        }
    }
    if categories.is_some() {
        params["lines"] = serde_json::json!(opts.lines);
        params["max_categories"] = serde_json::json!(opts.max_categories);
    }
    if let (Some(a), Some(_)) = (&opts.aggregate, &aggregation) {
        let keep: std::collections::BTreeSet<&String> = a.keep.iter().collect();
        params["aggregate"] = serde_json::json!(Aggregate {
            to: a.to,
            keep: keep.into_iter().cloned().collect(),
            method: a.method,
        });
    }
    let mut spec = spec::build(
        &problem,
        &skeleton,
        &routing,
        &represent,
        input.nodes.len(),
        params,
    );
    if let Some((_, alone)) = &aggregation {
        let alone: BTreeSet<&str> = alone.iter().map(String::as_str).collect();
        let core: Vec<bool> = spec
            .nodes
            .iter()
            .map(|n| !alone.contains(n.id.as_str()))
            .collect();
        spec::fit_classes(&mut spec, &core);
    }
    spec.meta.aggregation = aggregation.map(|(a, _)| a);
    if opts.skeleton == SkeletonSource::Input {
        spec::mark_junctions(&mut spec, &problem);
    }
    // A sparse design, every pair drawn: say when the detours are long.
    let sparse = !matches!(chosen, Filter::TopK { .. });
    let stretch = spec.meta.metrics.stretch_max;
    if sparse && opts.represent == Represent::All && stretch > filter::SPARSE_STRETCH_WARNING {
        spec.meta.warnings.push(format!(
            "filter `{}` with represent `all`: the largest stretch is {stretch:.1} (mean {:.2}), above {}; the \
             pairs outside the design take long detours on a skeleton they did not shape; represent `design` \
             draws only the design pairs",
            chosen.kind(),
            spec.meta.metrics.stretch_mean,
            filter::SPARSE_STRETCH_WARNING
        ));
    }
    let turns = flowmodel::turns(&problem, &routing);
    let mut category_turns = Vec::new();
    if let (Some(c), Some(by)) = (&categories, &by_category) {
        spec::add_lines(&mut spec, c, &skeleton, by, &represent, &routing);
        category_turns = flowmodel::category_turns(&problem, c, &routing);
        lanes::connect(&mut spec, &category_turns);
        lanes::stops(&mut spec, &flowmodel::category_ends(&problem, c, &routing));
        lanes::apply(&mut spec);
    }
    let schematic_options = opts.schematic_options.clone().unwrap_or_default();
    let schematic = opts.schematic.then(|| {
        let drawn = if schematic_options.pin {
            schematize::pinned(&spec, schematic_options.orthogonal)
        } else {
            schematize::schematize(&spec, &turns, &schematic_options)
        };
        drawn.map(|mut s| {
            if categories.is_some() {
                s.meta.metrics.line_crossings = Some(lanes::count_crossings(&s));
            }
            s
        })
    });
    Ok(Run {
        problem,
        design,
        represent,
        skeleton,
        routing,
        turns,
        categories,
        category_turns,
        spec,
        schematic,
        style: opts.style.clone(),
    })
}

impl Run {
    /// The corridor figure.
    pub fn svg(&self) -> String {
        svg::render(&self.spec, &Style::fitted(&self.spec, &self.style))
    }

    /// The schematic figure, when there is a valid layout. It is framed on
    /// its own nodes: the boundary is not deformed.
    pub fn schematic_svg(&self) -> Option<String> {
        let drawn = self.schematic.as_ref()?.as_ref().ok()?;
        // A pinned drawing keeps the boundary, and may be framed on it.
        let base = Style {
            frame_on_boundary: self.style.frame_on_boundary && !drawn.boundary.is_empty(),
            ..self.style.clone()
        };
        Some(svg::render(drawn, &Style::fitted(drawn, &base)))
    }

    /// The corridor figure as TikZ (chapter 12), with the same fitted
    /// style as [`Run::svg`].
    pub fn tikz(&self, opts: &TikzOptions) -> String {
        tikz::render(&self.spec, &Style::fitted(&self.spec, &self.style), opts)
    }

    /// The schematic figure as TikZ, when there is a valid layout.
    pub fn schematic_tikz(&self, opts: &TikzOptions) -> Option<String> {
        let drawn = self.schematic.as_ref()?.as_ref().ok()?;
        let base = Style {
            frame_on_boundary: self.style.frame_on_boundary && !drawn.boundary.is_empty(),
            ..self.style.clone()
        };
        Some(tikz::render(drawn, &Style::fitted(drawn, &base), opts))
    }

    /// The corridor figure as GeoJSON (chapter 13), with the same fitted
    /// style as [`Run::svg`].
    pub fn geojson(&self) -> String {
        let uses = geojson::place_uses(self);
        geojson::render_with_uses(
            &self.spec,
            &Style::fitted(&self.spec, &self.style),
            Some(&uses),
        )
    }

    /// The schematic figure as GeoJSON, when there is a valid layout; the
    /// same style as [`Run::schematic_svg`].
    pub fn schematic_geojson(&self) -> Option<String> {
        let drawn = self.schematic.as_ref()?.as_ref().ok()?;
        let base = Style {
            frame_on_boundary: self.style.frame_on_boundary && !drawn.boundary.is_empty(),
            ..self.style.clone()
        };
        let uses = geojson::place_uses(self);
        Some(geojson::render_with_uses(
            drawn,
            &Style::fitted(drawn, &base),
            Some(&uses),
        ))
    }

    /// The names (label, or id) of the input nodes that each place stands
    /// for, in the order of the places, for the tooltips of the page
    /// (`PageOptions::members`): with `aggregate`, from the provenance of
    /// the spec (`meta.aggregation`); otherwise from the groups of the
    /// input, as `html::group_members`. `input` and `opts` are those of
    /// the run.
    pub fn page_members(&self, input: &Input, opts: &Options) -> Result<Vec<Vec<String>>, Error> {
        let Some(agg) = &self.spec.meta.aggregation else {
            let grouped = opts.grouped_input(input)?;
            return Ok(html::group_members(&grouped, &self.problem, opts.group));
        };
        let name: BTreeMap<&str, &str> = input
            .nodes
            .iter()
            .map(|n| (n.id.as_str(), n.label.as_deref().unwrap_or(n.id.as_str())))
            .collect();
        Ok(self
            .problem
            .places
            .iter()
            .map(|p| match agg.members.get(&p.id) {
                Some(ids) => ids
                    .iter()
                    .map(|id| name.get(id.as_str()).copied().unwrap_or(id).to_string())
                    .collect(),
                None => vec![
                    name.get(p.id.as_str())
                        .copied()
                        .unwrap_or(&p.id)
                        .to_string(),
                ],
            })
            .collect())
    }

    /// The pairs of `show` as straight lines, on the canvas of the corridor
    /// figure (the comparison figures).
    pub fn pairs_svg(&self, show: &[bool]) -> String {
        svg::render_pairs(
            &self.problem,
            show,
            &self.spec,
            &Style::fitted(&self.spec, &self.style),
        )
    }
}

/// What [`run_json`] returns, as one JSON object.
#[derive(Debug, Serialize)]
pub struct Outputs<'a> {
    pub spec: &'a FlowSpec,
    pub svg: String,
    /// `null` when not asked for or when no valid layout was found.
    pub schematic_spec: Option<&'a FlowSpec>,
    pub schematic_svg: Option<String>,
    /// Why there is no schematic layout, when it was asked for.
    pub schematic_error: Option<String>,
    /// The TikZ pictures (not standalone), only with `options.tikz`: the
    /// keys are absent otherwise, so the output without the option is the
    /// one of before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tikz: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schematic_tikz: Option<String>,
    /// The interactive page, only with `options.html` (absent otherwise).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// The figures as GeoJSON (chapter 13), only with `options.geojson`:
    /// absent otherwise, so the output without the option is the one of
    /// before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geojson: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schematic_geojson: Option<String>,
}

/// The pipeline from JSON to JSON. `options` may be empty (`""` or `"{}"`).
pub fn run_json(input: &str, options: &str) -> Result<String, Error> {
    let input: Input = serde_json::from_str(input).map_err(|e| Error(format!("input: {e}")))?;
    let opts: Options = if options.trim().is_empty() {
        Options::default()
    } else {
        serde_json::from_str(options).map_err(|e| Error(format!("options: {e}")))?
    };
    let run = run(&input, &opts)?;
    let (schematic_spec, schematic_error) = match &run.schematic {
        None => (None, None),
        Some(Ok(s)) => (Some(s), None),
        Some(Err(e)) => (None, Some(e.0.clone())),
    };
    let tk = TikzOptions::default();
    let (tikz, schematic_tikz) = if opts.tikz {
        (Some(run.tikz(&tk)), run.schematic_tikz(&tk))
    } else {
        (None, None)
    };
    let (geojson, schematic_geojson) = if opts.geojson {
        (Some(run.geojson()), run.schematic_geojson())
    } else {
        (None, None)
    };
    let page = opts.html.then(|| {
        let members = run
            .page_members(&input, &opts)
            .expect("validated by the run");
        html::page(
            &run,
            &PageOptions {
                title: String::new(),
                members,
            },
        )
    });
    let out = Outputs {
        spec: &run.spec,
        svg: run.svg(),
        schematic_spec,
        schematic_svg: run.schematic_svg(),
        schematic_error,
        tikz,
        schematic_tikz,
        html: page,
        geojson,
        schematic_geojson,
    };
    serde_json::to_string(&out).map_err(|e| Error(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":10,"y":0},{"id":"c","x":5,"y":8},{"id":"d","x":15,"y":9}],
        "flows":[{"origin":"a","destination":"b","value":5},{"origin":"b","destination":"c","value":3},
                 {"origin":"c","destination":"d","value":2},{"origin":"a","destination":"d","value":1}]}"#;

    #[test]
    fn json_in_json_out() {
        let out: serde_json::Value = serde_json::from_str(&run_json(INPUT, "").unwrap()).unwrap();
        assert!(
            out["svg"].as_str().unwrap().starts_with("<svg")
                || out["svg"].as_str().unwrap().starts_with("<?xml")
        );
        assert_eq!(out["spec"]["meta"]["accounting"]["total"], 11.0);
        assert!(out["schematic_spec"].is_null() && out["schematic_error"].is_null());
        let out: serde_json::Value = serde_json::from_str(
            &run_json(
                INPUT,
                r##"{"schematic":true,"k":0,"style":{"title":"t","accent":"#000"}}"##,
            )
            .unwrap(),
        )
        .unwrap();
        assert!(out["schematic_svg"].is_string() != out["schematic_error"].is_string());
        // Deterministic.
        assert_eq!(run_json(INPUT, "{}").unwrap(), run_json(INPUT, "").unwrap());
    }

    #[test]
    fn the_flowless_nodes_of_a_user_skeleton_are_junctions() {
        // A road network: a crossroads x and a fork y carry the flows of
        // a, b, c, d and are nobody's origin or destination.
        let input = r#"{"nodes":[{"id":"a","x":0,"y":10},{"id":"b","x":10,"y":20},{"id":"c","x":20,"y":10},
            {"id":"d","x":10,"y":0},{"id":"x","x":10,"y":10},{"id":"y","x":15,"y":15},{"id":"e","x":40,"y":40}],
          "flows":[{"origin":"a","destination":"c","value":5},{"origin":"b","destination":"d","value":3},
                   {"origin":"a","destination":"b","value":1},{"origin":"e","destination":"e","value":2}],
          "skeleton":[["a","x"],["x","y"],["y","b"],["y","c"],["x","d"]]}"#;
        let out: serde_json::Value = serde_json::from_str(
            &run_json(input, r#"{"skeleton":"input","schematic":true}"#).unwrap(),
        )
        .unwrap();
        let kinds: Vec<(&str, &str)> = out["spec"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| (n["id"].as_str().unwrap(), n["kind"].as_str().unwrap()))
            .collect();
        assert_eq!(
            kinds,
            [
                ("a", "place"),
                ("b", "place"),
                ("c", "place"),
                ("d", "place"),
                ("e", "place"),
                ("x", "junction"),
                ("y", "junction")
            ]
        );
        assert_eq!(out["spec"]["meta"]["metrics"]["junctions"], 2);
        assert!(
            out["svg"]
                .as_str()
                .unwrap()
                .contains("Junção de corredores")
        );
        assert_eq!(out["schematic_spec"]["nodes"][5]["kind"], "junction");
        // The same input with the Delaunay skeleton: places only.
        let out: serde_json::Value = serde_json::from_str(&run_json(input, "").unwrap()).unwrap();
        assert!(
            out["spec"]["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .all(|n| n["kind"] == "place")
        );
        assert!(out["spec"]["meta"]["metrics"].get("junctions").is_none());
    }

    #[test]
    fn group_takes_a_level_name() {
        let input = r#"{"nodes":[{"id":"a","x":0,"y":0,"group":"old","groups":{"m":"west","r":"all"}},
            {"id":"b","x":10,"y":0,"group":"old","groups":{"m":"west","r":"all"}},
            {"id":"c","x":5,"y":8,"groups":{"m":"east","r":"all"}},{"id":"d","x":15,"y":9}],
          "flows":[{"origin":"a","destination":"b","value":5},{"origin":"b","destination":"c","value":3},
                   {"origin":"c","destination":"d","value":2},{"origin":"a","destination":"d","value":1}]}"#;
        let get = |o: &str| -> serde_json::Value {
            serde_json::from_str(&run_json(input, o).unwrap()).unwrap()
        };
        let ids = |v: &serde_json::Value| -> Vec<String> {
            v["spec"]["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n["id"].as_str().unwrap().to_string())
                .collect()
        };
        // `true` keeps reading `group`; a name reads that level of `groups`.
        assert_eq!(ids(&get(r#"{"group":true}"#)), ["c", "d", "old"]);
        let m = get(r#"{"group":"m"}"#);
        assert_eq!(ids(&m), ["d", "east", "west"]);
        assert_eq!(m["spec"]["meta"]["params"]["group"], "m");
        assert_eq!(m["spec"]["meta"]["accounting"]["internal"], 5.0);
        assert_eq!(ids(&get(r#"{"group":"r"}"#)), ["all", "d"]);
        assert_eq!(
            get(r#"{"group":"r"}"#)["spec"]["meta"]["accounting"]["internal"],
            8.0
        );
        assert_eq!(
            get(r#"{"group":false}"#)["spec"]["meta"]["params"]["group"],
            false
        );
        // Refused: an unknown or empty level, another type.
        assert!(
            run_json(input, r#"{"group":"x"}"#)
                .unwrap_err()
                .0
                .contains("level `x`")
        );
        assert!(run_json(input, r#"{"group":""}"#).is_err());
        assert!(run_json(input, r#"{"group":3}"#).is_err());
        // With the page, the members are those of the level.
        let page = get(r#"{"group":"m","html":true}"#);
        assert!(page["html"].as_str().is_some());
    }

    #[test]
    fn bad_json_and_bad_options_are_errors() {
        assert!(run_json("{", "").is_err());
        assert!(run_json(INPUT, r#"{"mu":-1}"#).is_err());
        assert!(run_json(INPUT, r#"{"max_stretch":0}"#).is_err());
        assert!(run_json(INPUT, r#"{"unknown":1}"#).is_err());
        assert!(run_json(INPUT, r#"{"skeleton":"input"}"#).is_err());
    }
}
