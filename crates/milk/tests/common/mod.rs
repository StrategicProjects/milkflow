//! Shared support for the integration tests: a seeded generator, input
//! builders, the pipeline as the command line assembles it, and the checks
//! every run must pass (plan, sections 5.5 and 9, phase 1: "no adversarial
//! case ends in a panic or in a silently invalid drawing").
//!
//! Only the public API of `milk` is used.

#![allow(dead_code)] // each test file uses a different part of this module

use milkflow::model::{Error, FlowSpec, InFlow, InNode, Input, Problem, Routing, Skeleton};
use milkflow::{filter, problem, route, skeleton, spec, svg};

// ---------------------------------------------------------------------------
// Generator
// ---------------------------------------------------------------------------

/// SplitMix64: small, seeded, the same on every platform.
#[derive(Debug, Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in `0..k` (`k > 0`).
    pub fn below(&mut self, k: u64) -> u64 {
        self.next_u64() % k
    }
    /// Uniform in `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Fisher–Yates.
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i as u64 + 1) as usize;
            v.swap(i, j);
        }
    }
}

// ---------------------------------------------------------------------------
// Input builders
// ---------------------------------------------------------------------------

pub fn node(id: &str, x: f64, y: f64) -> InNode {
    InNode {
        id: id.into(),
        x,
        y,
        label: None,
        weight: None,
        group: None,
        groups: Default::default(),
    }
}

pub fn grouped(id: &str, x: f64, y: f64, group: &str) -> InNode {
    InNode {
        group: Some(group.into()),
        ..node(id, x, y)
    }
}

pub fn labelled(id: &str, x: f64, y: f64, label: &str) -> InNode {
    InNode {
        label: Some(label.into()),
        ..node(id, x, y)
    }
}

pub fn flow(o: &str, d: &str, value: f64) -> InFlow {
    InFlow {
        origin: o.into(),
        destination: d.into(),
        value,
        category: None,
    }
}

pub fn input(nodes: Vec<InNode>, flows: Vec<InFlow>) -> Input {
    Input {
        crs: None,
        units: None,
        additive: true,
        nodes,
        flows,
        skeleton: None,
        boundary: vec![],
    }
}

/// `n` places with distinct integer coordinates in `0..side`, each ordered
/// pair present with probability `density`, integer values in `1..=1000`.
pub fn random_input(rng: &mut Rng, n: usize, side: u64, density: f64) -> Input {
    let mut xy: Vec<(u64, u64)> = Vec::with_capacity(n);
    while xy.len() < n {
        let q = (rng.below(side), rng.below(side));
        if !xy.contains(&q) {
            xy.push(q);
        }
    }
    let nodes: Vec<InNode> = xy
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| node(&format!("n{i:02}"), x as f64, y as f64))
        .collect();
    let mut flows = Vec::new();
    for o in 0..n {
        for d in 0..n {
            if o != d && rng.unit() < density {
                flows.push(flow(
                    &nodes[o].id,
                    &nodes[d].id,
                    1.0 + rng.below(1000) as f64,
                ));
            }
        }
    }
    input(nodes, flows)
}

/// A skeleton the user could give: the chain of the node ids in sorted
/// order (connected, and crossing itself freely).
pub fn chain_skeleton(input: &Input) -> Vec<[String; 2]> {
    let mut ids: Vec<&str> = input.nodes.iter().map(|n| n.id.as_str()).collect();
    ids.sort_unstable();
    ids.windows(2)
        .map(|w| [w[0].to_string(), w[1].to_string()])
        .collect()
}

// ---------------------------------------------------------------------------
// The pipeline, as `milk-cli` assembles it
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct Opts {
    pub group: bool,
    /// `0` designs with every pair.
    pub k: usize,
    /// In units of `skeleton::reference_scale`, as `--mu`.
    pub mu: f64,
    pub max_stretch: Option<f64>,
    pub user_skeleton: bool,
    pub represent_all: bool,
    pub keep_connected: bool,
}

impl Default for Opts {
    /// The command line's defaults.
    fn default() -> Self {
        Opts {
            group: false,
            k: 3,
            mu: 4.0,
            max_stretch: None,
            user_skeleton: false,
            represent_all: true,
            keep_connected: true,
        }
    }
}

pub struct Outcome {
    pub problem: Problem,
    pub design: Vec<bool>,
    pub represent: Vec<bool>,
    /// The Delaunay start, when the skeleton was pruned.
    pub start: Option<Skeleton>,
    pub skeleton: Skeleton,
    pub routing: Routing,
    pub spec: FlowSpec,
    pub json: String,
    pub svg: String,
    pub svg_all: String,
    pub svg_same_ink: String,
    /// False when the SVGs were skipped ([`run_light`]).
    pub rendered: bool,
}

pub fn run(input: &Input, o: &Opts) -> Result<Outcome, Error> {
    run_with(input, o, true)
}

/// [`run`] without the SVGs (the label placement is the slow part in debug).
pub fn run_light(input: &Input, o: &Opts) -> Result<Outcome, Error> {
    run_with(input, o, false)
}

fn run_with(input: &Input, o: &Opts, render: bool) -> Result<Outcome, Error> {
    let problem = problem::build(input, o.group)?;
    let design = if o.k == 0 {
        filter::all(&problem)
    } else {
        filter::top_k(&problem, o.k)
    };
    let represent = if o.represent_all {
        filter::all(&problem)
    } else {
        design.clone()
    };
    let (start, skel) = if o.user_skeleton {
        let edges = problem
            .user_edges
            .clone()
            .ok_or_else(|| Error("the input has no skeleton".into()))?;
        (None, Skeleton { edges })
    } else {
        let start = skeleton::delaunay(&problem);
        let scale = skeleton::reference_scale(&problem, &design, &start);
        let opts = skeleton::PruneOptions {
            mu: o.mu * scale,
            max_stretch: o.max_stretch,
            keep_connected: o.keep_connected,
        };
        let pruned = skeleton::prune(&problem, &design, &start, &opts);
        (Some(start), pruned)
    };
    let routing = route::route(&problem, &skel, &represent);
    let params = serde_json::json!({
        "group": o.group, "k": o.k, "mu": o.mu, "max_stretch": o.max_stretch,
        "skeleton": if o.user_skeleton { "input" } else { "delaunay" },
        "represent": if o.represent_all { "all" } else { "design" },
    });
    let spec = spec::build(
        &problem,
        &skel,
        &routing,
        &represent,
        input.nodes.len(),
        params,
    );
    let json = serde_json::to_string(&spec).map_err(|e| Error(e.to_string()))?;
    let (mut svg, mut svg_all, mut svg_same_ink) = (String::new(), String::new(), String::new());
    if render {
        let style = svg::Style {
            title: "Teste".into(),
            ..Default::default()
        };
        svg = svg::render(&spec, &style);
        svg_all = svg::render_pairs(&problem, &filter::all(&problem), &spec, &style);
        let same_ink = filter::largest(&problem, spec.segments.len());
        svg_same_ink = svg::render_pairs(&problem, &same_ink, &spec, &style);
    }
    Ok(Outcome {
        problem,
        design,
        represent,
        start,
        skeleton: skel,
        routing,
        spec,
        json,
        svg,
        svg_all,
        svg_same_ink,
        rendered: render,
    })
}

/// `run` and every check of [`check_outcome`]; panics with `name` on failure.
pub fn run_checked(name: &str, input: &Input, o: &Opts) -> Outcome {
    checked(name, o, run(input, o))
}

/// [`run_light`] and every check but the SVG ones.
pub fn run_light_checked(name: &str, input: &Input, o: &Opts) -> Outcome {
    checked(name, o, run_light(input, o))
}

fn checked(name: &str, o: &Opts, out: Result<Outcome, Error>) -> Outcome {
    let out = out.unwrap_or_else(|e| panic!("{name} {o:?}: unexpected error: {e}"));
    if let Err(e) = check_outcome(&out) {
        panic!("{name} {o:?}: {e}");
    }
    out
}

/// The option sets an adversarial case goes through.
pub fn variants(with_group: bool, with_user_skeleton: bool) -> Vec<Opts> {
    let mut v = vec![
        Opts::default(),
        Opts {
            k: 0,
            mu: 1.0,
            ..Opts::default()
        },
        Opts {
            k: 1,
            represent_all: false,
            keep_connected: false,
            ..Opts::default()
        },
        Opts {
            mu: 50.0,
            max_stretch: Some(1.5),
            ..Opts::default()
        },
        Opts {
            mu: 0.0,
            ..Opts::default()
        },
    ];
    if with_group {
        let more: Vec<Opts> = v.iter().map(|o| Opts { group: true, ..*o }).collect();
        v.extend(more);
    }
    if with_user_skeleton {
        v.push(Opts {
            user_skeleton: true,
            ..Opts::default()
        });
        v.push(Opts {
            user_skeleton: true,
            group: with_group,
            represent_all: false,
            k: 1,
            ..Opts::default()
        });
    }
    v
}

// ---------------------------------------------------------------------------
// Checks
// ---------------------------------------------------------------------------

fn close(a: f64, b: f64, scale: f64) -> bool {
    (a - b).abs() <= 1e-9 * scale.abs().max(1.0)
}

/// Everything a run must satisfy (plan, sections 4.1, 5.5 and 8).
pub fn check_outcome(out: &Outcome) -> Result<(), String> {
    let (p, s, r, f) = (&out.problem, &out.skeleton, &out.routing, &out.spec);
    if !problem::check(p) {
        return Err("M1/M2 (problem::check) fails".into());
    }
    if let Some(start) = &out.start {
        if !skeleton::check(p, start) {
            return Err("M3 fails on the Delaunay start".into());
        }
        if !s.edges.iter().all(|e| start.edges.binary_search(e).is_ok()) {
            return Err("the pruned skeleton is not a subset of the start".into());
        }
    }
    if !skeleton::check(p, s) {
        return Err("M3 (skeleton::check) fails".into());
    }
    if !route::check(p, s, &out.represent, r) {
        return Err("M4/M5 (route::check) fails".into());
    }
    // Accounting closes, with the buckets recomputed independently.
    let a = f.meta.accounting;
    let sum = a.routed + a.internal + a.filtered + a.unroutable;
    if !close(a.total, sum, a.total) {
        return Err(format!(
            "accounting does not close: total {} vs {sum} ({a:?})",
            a.total
        ));
    }
    let (mut routed, mut filtered, mut unroutable, mut pairs_routed) = (0.0, 0.0, 0.0, 0usize);
    for (k, q) in p.pairs.iter().enumerate() {
        match (out.represent[k], r.paths[k].is_some()) {
            (true, true) => {
                routed += q.value;
                pairs_routed += 1;
            }
            (true, false) => unroutable += q.value,
            (false, _) => filtered += q.value,
        }
    }
    if !(close(a.routed, routed, a.total)
        && close(a.filtered, filtered, a.total)
        && close(a.unroutable, unroutable, a.total)
        && close(a.internal, p.internal, a.total)
        && a.pairs == p.pairs.len()
        && a.pairs_routed == pairs_routed)
    {
        return Err(format!("accounting buckets are wrong: {a:?}"));
    }
    check_spec_numbers(f)?;
    check_spec_structure(out)?;
    check_json(&out.json)?;
    if !out.rendered {
        return Ok(());
    }
    for (which, svg) in [
        ("corridors", &out.svg),
        ("all pairs", &out.svg_all),
        ("same ink", &out.svg_same_ink),
    ] {
        check_svg(svg).map_err(|e| format!("SVG ({which}): {e}"))?;
    }
    Ok(())
}

/// Every number of the spec is finite.
pub fn check_spec_numbers(f: &FlowSpec) -> Result<(), String> {
    let a = f.meta.accounting;
    let m = &f.meta.metrics;
    let mut all = vec![a.total, a.routed, a.internal, a.filtered, a.unroutable];
    all.extend([
        m.drawn_length,
        m.stretch_mean,
        m.stretch_max,
        m.place_coverage_min,
        m.place_coverage_median,
    ]);
    for n in &f.nodes {
        all.extend(n.geo);
        all.extend(n.pos);
        all.extend([n.size, n.internal, n.residual_in, n.residual_out]);
    }
    for g in &f.segments {
        all.extend(g.path.iter().flatten());
        all.extend([g.flow_ab, g.flow_ba]);
    }
    for c in &f.legend.width_classes {
        all.extend([c.min, c.max]);
    }
    match all.iter().find(|v| !v.is_finite()) {
        Some(v) => Err(format!("non-finite number in the spec: {v}")),
        None => Ok(()),
    }
}

/// Segments, nodes and legend agree with the routing.
fn check_spec_structure(out: &Outcome) -> Result<(), String> {
    let f = &out.spec;
    let n = f.nodes.len();
    if n != out.problem.places.len() {
        return Err("one spec node per place".into());
    }
    let classes = &f.legend.width_classes;
    for (k, g) in f.segments.iter().enumerate() {
        let total = g.flow_ab + g.flow_ba;
        if g.id as usize != k || g.a as usize >= n || g.b as usize >= n || g.path.len() < 2 {
            return Err(format!("segment {k} is malformed: {g:?}"));
        }
        if !(total > 0.0 && g.flow_ab >= 0.0 && g.flow_ba >= 0.0) {
            return Err(format!("segment {k} carries no flow: {g:?}"));
        }
        let Some(c) = classes.iter().find(|c| c.class == g.class) else {
            return Err(format!(
                "segment {k}: class {} is not in the legend",
                g.class
            ));
        };
        let last = classes.last().map(|l| l.class) == Some(g.class);
        let inside = total >= c.min && (total < c.max || (last && total <= c.max));
        if !inside {
            return Err(format!("segment {k}: flow {total} outside its class {c:?}"));
        }
    }
    if f.segments.is_empty() != classes.is_empty() {
        return Err("a legend without segments, or segments without a legend".into());
    }
    if classes
        .windows(2)
        .any(|w| !(w[0].class + 1 == w[1].class && w[0].max == w[1].min && w[0].min < w[0].max))
    {
        return Err(format!("legend classes are not contiguous: {classes:?}"));
    }
    if classes.len() > spec::MAX_CLASSES {
        return Err("too many classes".into());
    }
    if f.meta.metrics.segments != f.segments.len() || f.meta.metrics.places != n {
        return Err("metrics disagree with the spec".into());
    }
    Ok(())
}

/// The spec JSON parses, and has `null` only where an absent value is meant
/// (`serde_json` writes NaN and infinities as `null`).
pub fn check_json(json: &str) -> Result<(), String> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("spec JSON does not parse: {e}"))?;
    fn walk(v: &serde_json::Value, key: &str, path: &mut Vec<String>) -> Result<(), String> {
        match v {
            serde_json::Value::Null if !["crs", "units", "max_stretch"].contains(&key) => {
                Err(format!("null (NaN or infinity?) at {}", path.join(".")))
            }
            serde_json::Value::Array(a) => {
                for (i, x) in a.iter().enumerate() {
                    path.push(i.to_string());
                    walk(x, key, path)?;
                    path.pop();
                }
                Ok(())
            }
            serde_json::Value::Object(o) => {
                for (k, x) in o {
                    path.push(k.clone());
                    walk(x, k, path)?;
                    path.pop();
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
    walk(&v, "", &mut Vec::new())
}

// ---------------------------------------------------------------------------
// A small XML 1.0 checker, enough for the SVG the library writes
// ---------------------------------------------------------------------------

fn xml_char(c: char) -> bool {
    matches!(c as u32, 0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF)
}

fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '-' | '.')
}

/// Character data: valid characters, `&` only in a known entity reference.
fn check_text(t: &str) -> Result<(), String> {
    if let Some(c) = t.chars().find(|&c| !xml_char(c)) {
        return Err(format!(
            "character U+{:04X} is not allowed in XML 1.0",
            c as u32
        ));
    }
    let mut rest = t;
    while let Some(i) = rest.find('&') {
        let tail = &rest[i + 1..];
        let Some(j) = tail.find(';') else {
            return Err(format!("bare `&` in {t:?}"));
        };
        let ent = &tail[..j];
        let ok = matches!(ent, "amp" | "lt" | "gt" | "quot" | "apos")
            || ent
                .strip_prefix("#x")
                .is_some_and(|h| !h.is_empty() && h.chars().all(|c| c.is_ascii_hexdigit()))
            || ent
                .strip_prefix('#')
                .is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()));
        if !ok {
            return Err(format!("unknown entity `&{ent};`"));
        }
        rest = &tail[j + 1..];
    }
    Ok(())
}

/// Numeric attributes must hold finite numbers.
fn check_attr_number(name: &str, value: &str) -> Result<(), String> {
    let numeric = [
        "x",
        "y",
        "x1",
        "y1",
        "x2",
        "y2",
        "cx",
        "cy",
        "r",
        "width",
        "height",
        "stroke-width",
        "font-size",
        "stroke-opacity",
    ];
    let nums: Vec<&str> = if numeric.contains(&name) {
        vec![value]
    } else if name == "viewBox" {
        value.split_whitespace().collect()
    } else if name == "d" {
        value
            .split(|c: char| c.is_whitespace() || c == 'M' || c == 'L' || c == 'C')
            .filter(|t| !t.is_empty())
            .collect()
    } else {
        return Ok(());
    };
    for t in nums {
        match t.parse::<f64>() {
            Ok(v) if v.is_finite() && !t.contains("inf") && !t.contains("NaN") => {}
            _ => {
                return Err(format!(
                    "attribute {name}=\"{value}\": `{t}` is not a finite number"
                ));
            }
        }
    }
    Ok(())
}

/// Well-formed XML with one root `svg` element, valid characters, known
/// entities, quoted attributes, balanced tags and finite numbers.
pub fn check_svg(s: &str) -> Result<(), String> {
    let mut stack: Vec<&str> = Vec::new();
    let mut roots = 0;
    let mut rest = s;
    loop {
        let Some(i) = rest.find('<') else {
            if !rest.trim().is_empty() && stack.is_empty() {
                return Err("text after the root element".into());
            }
            check_text(rest)?;
            break;
        };
        let text = &rest[..i];
        if stack.is_empty() && !text.trim().is_empty() {
            return Err("text outside the root element".into());
        }
        check_text(text)?;
        rest = &rest[i + 1..];
        if let Some(r) = rest.strip_prefix('/') {
            let j = r.find('>').ok_or("unterminated end tag")?;
            let name = r[..j].trim();
            match stack.pop() {
                Some(open) if open == name => {}
                other => return Err(format!("end tag </{name}> closes {other:?}")),
            }
            rest = &r[j + 1..];
            continue;
        }
        // Start tag.
        let end = rest
            .find(|c: char| !name_char(c))
            .ok_or("unterminated tag")?;
        let name = &rest[..end];
        if name.is_empty() {
            return Err(format!(
                "bad tag start near {:?}",
                &rest[..rest.len().min(30)]
            ));
        }
        if stack.is_empty() {
            roots += 1;
            if name != "svg" || roots > 1 {
                return Err(format!("root element must be a single <svg>, got <{name}>"));
            }
        }
        rest = &rest[end..];
        let mut seen: Vec<&str> = Vec::new();
        loop {
            let t = rest.trim_start();
            if let Some(r) = t.strip_prefix("/>") {
                rest = r;
                break;
            }
            if let Some(r) = t.strip_prefix('>') {
                stack.push(name);
                rest = r;
                break;
            }
            if t.len() == rest.len() {
                return Err(format!("no space before attribute in <{name}>"));
            }
            let e = t
                .find(|c: char| !name_char(c))
                .ok_or("unterminated attribute")?;
            let an = &t[..e];
            if an.is_empty() || seen.contains(&an) {
                return Err(format!("bad or repeated attribute `{an}` in <{name}>"));
            }
            seen.push(an);
            let t = t[e..]
                .strip_prefix('=')
                .ok_or_else(|| format!("attribute `{an}` without value"))?;
            let q = t
                .chars()
                .next()
                .filter(|c| *c == '"' || *c == '\'')
                .ok_or("unquoted attribute")?;
            let close = t[1..].find(q).ok_or("unterminated attribute value")?;
            let value = &t[1..1 + close];
            if value.contains('<') {
                return Err(format!("`<` inside attribute {an}"));
            }
            check_text(value)?;
            check_attr_number(an, value)?;
            rest = &t[close + 2..];
        }
    }
    if !stack.is_empty() {
        return Err(format!("unclosed elements: {stack:?}"));
    }
    if roots != 1 {
        return Err("no root element".into());
    }
    Ok(())
}

/// Every text node and attribute value of an SVG, unescaped (for asserting
/// that a label made it through).
pub fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Number of pairs of skeleton edges that cross at an interior point of
/// both. Exact when the coordinates are integers below 2^25 (the products
/// of the orientation test are then exact).
pub fn crossings(p: &Problem, s: &Skeleton) -> usize {
    let xy = |i: u32| (p.places[i as usize].x, p.places[i as usize].y);
    let orient = |o: (f64, f64), u: (f64, f64), v: (f64, f64)| {
        ((u.0 - o.0) * (v.1 - o.1) - (u.1 - o.1) * (v.0 - o.0)).signum()
    };
    let mut count = 0;
    for (k, &(a, b)) in s.edges.iter().enumerate() {
        for &(c, d) in &s.edges[k + 1..] {
            if a == c || a == d || b == c || b == d {
                continue;
            }
            let (pa, pb, pc, pd) = (xy(a), xy(b), xy(c), xy(d));
            let proper = orient(pa, pb, pc) * orient(pa, pb, pd) < 0.0
                && orient(pc, pd, pa) * orient(pc, pd, pb) < 0.0;
            count += usize::from(proper);
        }
    }
    count
}
