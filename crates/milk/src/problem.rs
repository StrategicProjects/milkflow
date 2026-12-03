//! # Chapter 2 — From input to canonical problem
//!
//! Validation and aggregation (plan, sections 4.1 and 5.1, option A-a).
//!
//! ## Algorithm B (build)
//!
//! - B1. Reject: empty or duplicate node id, non-finite coordinate or one
//!   beyond [`MAX_COORD`], flow with an unknown id, non-finite or negative
//!   value, a total that overflows, non-additive input, a group named like
//!   a node that stays on its own (two places would share an id).
//! - B2. Quantize coordinates to [`QUANTUM`] so that later decisions do not
//!   depend on noise in the last bits. Nodes closer than that collapse:
//!   coordinates must be planar, in units much larger than the quantum.
//! - B3. Choose the place of each node: its `group` when grouping is on and
//!   the node has one, otherwise the node itself. Nodes that fall on the
//!   same point are merged into the one with the smallest id (warning).
//! - B4. A place sits at the weighted centroid of its members. The weight is
//!   the node's `weight` when every member has one, otherwise the volume
//!   that starts or ends at the node, otherwise 1.
//! - B3′, B4′ (automatic aggregation, chapter 2b, [`Gather::Merge`]): after
//!   B3 without grouping, the place of each node is replaced by the place
//!   of its group's representative, and the place takes the id, the label
//!   and the position of that representative (not a centroid, and not the
//!   group's name as with `group`). Everything after B4 is unchanged.
//! - B5. Sum the flows by (place of origin, place of destination). Zero
//!   flows are dropped; flows inside a place become its `internal` volume.
//!   **Repeated flows** — two or more flows with a positive value and the
//!   same origin node, destination node and category (absent and `""` are
//!   the same category) — are summed too, with one warning that counts the
//!   repetitions (a flow beyond the first of its key). Flows of different
//!   nodes summed by grouping or merging, and flows of different
//!   categories, are not repetitions: summing them is the purpose.
//! - B6. Places are ordered by id, pairs by `(o, d)`: the canonical order.
//!
//! **Canonical input.** Nodes are visited in order of id and flows in order
//! of (origin id, destination id, value, category), whatever their order in
//! the input: every sum is made in the same order, so permuting the input
//! changes no bit of the result (tested).
//!
//! Invariants (M1) and (M2) of chapter 1 hold on return.
//!
//! ## Levels (hierarchical aggregation, plan 5.1)
//!
//! A node may carry its groups at several levels, `groups: {"zona": "Z12",
//! "municipio": "Recife", "regiao": "RMR"}`, and the same input then serves
//! the figure at every level. [`at_level`] turns such an input into the
//! one-level input of Algorithm B: every node's `group` becomes its group
//! at the chosen level (none when it has no group there: it stays a place
//! of its own), and B runs with grouping on. So every property of B holds
//! at every level — in particular the accounting closes at each level
//! (tested).
//!
//! When the levels nest (every group of a lower level lies inside one
//! group of the higher level), each place of the higher level is a union of
//! places of the lower one, so a pair internal at the lower level is
//! internal at the higher one too: the internal volume can only grow from
//! level to level (tested on nested levels). Nesting is the caller's
//! promise; it is not checked, and without it the internal volumes of two
//! levels are not comparable.
//!
//! [`at_level`] refuses an empty level name and a level that no node has
//! (a misspelt level would otherwise silently draw every node alone).
//!
//! ## Algorithm C (categories), in [`build_categorized`]
//!
//! Only when at least one flow with a positive value has a non-empty
//! `category`; otherwise the result is exactly that of [`build`] and there
//! are no categories.
//!
//! - C1. A flow without category, or with the empty one, belongs to
//!   [`OTHER`] (id `""`, label [`OTHER_LABEL`]).
//! - C2. The volume of each input category is summed over the flows in the
//!   canonical order (internal flows included). Categories with no volume
//!   are dropped.
//! - C3. With more categories than `max` (counting [`OTHER`] when present),
//!   the `max − 1` named ones with the largest volume are kept (ties by
//!   smaller id) and the others are merged into [`OTHER`], with a warning.
//!   So at most `max` categories remain.
//! - C4. Canonical list: the kept named categories in increasing byte order
//!   of id, then [`OTHER`] if it has volume.
//! - C5. B5 by category: the value of each (place of origin, place of
//!   destination, category) is summed over the flows in canonical order,
//!   and **the value of the pair is the left fold of its category values in
//!   increasing category** (invariant M6, exact). It can differ from the sum
//!   of [`build`] in the last bits; the categories are then the reference.
//!
//! ## Not guaranteed
//!
//! - A merged category loses its identity: [`Categories::merged`] and the
//!   warning keep the names, not the volumes.
//! - The order of the categories is the byte order of their ids, not a
//!   locale's collation.

use crate::model::{Categories, Error, Input, OTHER, OTHER_LABEL, Pair, Place, Problem};
use std::collections::{BTreeMap, BTreeSet};

/// Default largest number of categories, [`OTHER`] included (plan, 5.7:
/// "até ~8 categorias").
pub const MAX_CATEGORIES: usize = 8;

/// Coordinates are rounded to multiples of this (input units).
pub const QUANTUM: f64 = 1.0 / 1024.0;

/// Largest coordinate accepted, in absolute value: beyond it the quantum
/// is no longer representable. About 4.4e12 input units.
pub const MAX_COORD: f64 = 4_503_599_627_370_496.0 * QUANTUM;

fn quantize(v: f64) -> f64 {
    (v / QUANTUM).round() * QUANTUM
}

/// The input with every node's `group` set to its group at `level` (see
/// "Levels"): build it with grouping on. Fails on an empty level name and
/// on a level that no node has.
pub fn at_level(input: &Input, level: &str) -> Result<Input, Error> {
    if level.is_empty() {
        return Err(Error("the group level must not be empty".into()));
    }
    if !input.nodes.iter().any(|n| n.groups.contains_key(level)) {
        return Err(Error(format!("no node has a group at the level `{level}`")));
    }
    let mut out = input.clone();
    for n in &mut out.nodes {
        n.group = n.groups.get(level).cloned();
    }
    Ok(out)
}

/// Build the canonical problem. `group` turns on aggregation by the nodes'
/// `group` attribute. The categories of the flows are ignored.
pub fn build(input: &Input, group: bool) -> Result<Problem, Error> {
    build_inner(input, Gather::Group(group), None).map(|(p, _, _)| p)
}

/// How B3 and B4 gather the nodes into places.
#[derive(Debug, Clone, Copy)]
pub enum Gather<'a> {
    /// By the nodes' `group` when `true`, otherwise each node alone
    /// (coincident nodes merged): [`build`].
    Group(bool),
    /// Automatic aggregation (chapter 2b): the map from the id of each
    /// place of the build without grouping to the id of the place that
    /// represents its group (absent: itself). A group is the place of its
    /// representative: its id, its label and its position, not a centroid.
    Merge(&'a BTreeMap<String, String>),
}

/// B with any [`Gather`], with the categories when `max_categories` is
/// given (as [`build_categorized`], which checks it is at least 1), and the
/// place of each input node (index into `places`, in the order of
/// `input.nodes`).
pub fn build_gathered(
    input: &Input,
    gather: Gather<'_>,
    max_categories: Option<usize>,
) -> Result<(Problem, Option<Categories>, Vec<u32>), Error> {
    if max_categories == Some(0) {
        return Err(Error(
            "the largest number of categories must be at least 1".into(),
        ));
    }
    build_inner(input, gather, max_categories)
}

/// [`build`], and Algorithm C: the categories of the flows, at most
/// `max_categories` of them (at least 1). `None` when no flow has a
/// category; then the problem is exactly that of [`build`].
pub fn build_categorized(
    input: &Input,
    group: bool,
    max_categories: usize,
) -> Result<(Problem, Option<Categories>), Error> {
    if max_categories == 0 {
        return Err(Error(
            "the largest number of categories must be at least 1".into(),
        ));
    }
    build_inner(input, Gather::Group(group), Some(max_categories)).map(|(p, c, _)| (p, c))
}

fn build_inner(
    input: &Input,
    gather: Gather<'_>,
    max_categories: Option<usize>,
) -> Result<(Problem, Option<Categories>, Vec<u32>), Error> {
    let group = matches!(gather, Gather::Group(true));
    let mut warnings = Vec::new();
    if !input.additive {
        return Err(Error(
            "the input declares non-additive values (percentages, indices); convert them to an \
             additive quantity before"
                .into(),
        ));
    }

    // B1, B2: nodes.
    let mut index: BTreeMap<&str, usize> = BTreeMap::new();
    let mut xy = Vec::with_capacity(input.nodes.len());
    for (i, n) in input.nodes.iter().enumerate() {
        if n.id.is_empty() {
            return Err(Error(format!("node #{i} has an empty id")));
        }
        if !n.x.is_finite() || !n.y.is_finite() {
            return Err(Error(format!(
                "node `{}` has a non-finite coordinate",
                n.id
            )));
        }
        if n.x.abs() > MAX_COORD || n.y.abs() > MAX_COORD {
            return Err(Error(format!(
                "node `{}` has a coordinate beyond {MAX_COORD:e}",
                n.id
            )));
        }
        if let Some(w) = n.weight {
            if !w.is_finite() || w < 0.0 {
                return Err(Error(format!("node `{}` has an invalid weight", n.id)));
            }
        }
        if index.insert(&n.id, i).is_some() {
            return Err(Error(format!("duplicate node id `{}`", n.id)));
        }
        xy.push((quantize(n.x), quantize(n.y)));
    }
    // Nodes in order of id, and the rank of each node in that order.
    let by_id: Vec<usize> = index.values().copied().collect();
    let mut rank = vec![0usize; input.nodes.len()];
    for (r, &i) in by_id.iter().enumerate() {
        rank[i] = r;
    }

    // C1: the categories of the input, by id; index into `raw`.
    let categorized = max_categories.is_some()
        && input
            .flows
            .iter()
            .any(|f| f.value > 0.0 && f.category.as_deref().is_some_and(|c| !c.is_empty()));
    let raw: Vec<&str> = if categorized {
        let set: BTreeSet<&str> = input
            .flows
            .iter()
            .map(|f| f.category.as_deref().unwrap_or(OTHER))
            .collect();
        set.into_iter().collect()
    } else {
        Vec::new()
    };
    let raw_of = |f: &crate::model::InFlow| -> usize {
        if !categorized {
            return 0;
        }
        let c = f.category.as_deref().unwrap_or(OTHER);
        raw.binary_search(&c).unwrap_or(0)
    };

    // B1: flows, then in canonical order; volume per node for B4.
    let mut ends = Vec::with_capacity(input.flows.len());
    for (k, f) in input.flows.iter().enumerate() {
        let o = *index
            .get(f.origin.as_str())
            .ok_or_else(|| Error(format!("flow #{k}: unknown origin `{}`", f.origin)))?;
        let d = *index.get(f.destination.as_str()).ok_or_else(|| {
            Error(format!(
                "flow #{k}: unknown destination `{}`",
                f.destination
            ))
        })?;
        if !f.value.is_finite() || f.value < 0.0 {
            return Err(Error(format!(
                "flow #{k} ({} → {}): value must be finite and not negative",
                f.origin, f.destination
            )));
        }
        ends.push((o, d, f.value, raw_of(f)));
    }
    // B5: repeated flows (same origin, destination and category).
    let mut keys: Vec<(usize, usize, &str)> = input
        .flows
        .iter()
        .zip(&ends)
        .filter(|(f, _)| f.value > 0.0)
        .map(|(f, e)| (e.0, e.1, f.category.as_deref().unwrap_or(OTHER)))
        .collect();
    keys.sort_unstable();
    let repeated = keys.windows(2).filter(|w| w[0] == w[1]).count();
    if repeated > 0 {
        warnings.push(format!(
            "{repeated} repeated flow(s) (same origin, destination and category as another) were summed"
        ));
    }
    ends.sort_by(|a, b| {
        (rank[a.0], rank[a.1])
            .cmp(&(rank[b.0], rank[b.1]))
            .then(a.2.total_cmp(&b.2))
            .then(a.3.cmp(&b.3))
    });
    let mut volume = vec![0.0f64; input.nodes.len()];
    let mut sum = 0.0f64;
    for &(o, d, v, _) in &ends {
        volume[o] += v;
        volume[d] += v;
        sum += v;
    }
    if !sum.is_finite() {
        return Err(Error("the total of the flow values is not finite".into()));
    }

    // B3: the key of the place of each node, nodes in order of id.
    let mut key: Vec<String> = vec![String::new(); input.nodes.len()];
    let mut at_point: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    let mut merged = 0usize;
    for &i in &by_id {
        if group {
            if let Some(g) = &input.nodes[i].group {
                key[i] = format!("g:{g}");
                continue;
            }
        }
        let cell = ((xy[i].0 / QUANTUM) as i64, (xy[i].1 / QUANTUM) as i64);
        let first = *at_point.entry(cell).or_insert(i);
        if first != i {
            merged += 1;
        }
        key[i] = format!("n:{}", input.nodes[first].id);
        if let Gather::Merge(to) = gather {
            if let Some(r) = to.get(&input.nodes[first].id) {
                if !index.contains_key(r.as_str()) {
                    return Err(Error(format!("aggregation: unknown representative `{r}`")));
                }
                key[i] = format!("n:{r}");
            }
        }
    }
    if merged > 0 {
        warnings.push(format!(
            "{merged} node(s) coincide with another and were merged"
        ));
    }

    // B6: places in order of id (the key without its prefix); members in
    // order of node id.
    let mut members: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
    for &i in &by_id {
        members
            .entry((&key[i][2..], &key[i][..2]))
            .or_default()
            .push(i);
    }
    let ids: Vec<&str> = members.keys().map(|k| k.0).collect();
    if let Some(w) = ids.windows(2).find(|w| w[0] == w[1]) {
        return Err(Error(format!(
            "group `{}` has the same name as the id of a node outside any group",
            w[0]
        )));
    }
    let mut place_of = vec![0u32; input.nodes.len()];
    let mut places = Vec::with_capacity(members.len());
    for (p, ((id, prefix), nodes)) in members.iter().enumerate() {
        // B4: weighted centroid.
        let declared = nodes.iter().all(|&i| input.nodes[i].weight.is_some());
        let weight = |i: usize| {
            if declared {
                input.nodes[i].weight.unwrap_or(0.0)
            } else {
                volume[i]
            }
        };
        let sum: f64 = nodes.iter().map(|&i| weight(i)).sum();
        let (mut x, mut y) = (0.0, 0.0);
        for &i in nodes {
            let w = if sum > 0.0 && sum.is_finite() {
                weight(i) / sum
            } else {
                1.0 / nodes.len() as f64
            };
            x += w * xy[i].0;
            y += w * xy[i].1;
            place_of[i] = p as u32;
        }
        let label = if *prefix == "g:" {
            (*id).to_string()
        } else {
            let n = &input.nodes[nodes[0]];
            n.label.clone().unwrap_or_else(|| n.id.clone())
        };
        let (label, x, y) = match gather {
            // Chapter 2b: the representative's label and position.
            Gather::Merge(_) => {
                let r = index[id];
                let n = &input.nodes[r];
                (
                    n.label.clone().unwrap_or_else(|| n.id.clone()),
                    xy[r].0,
                    xy[r].1,
                )
            }
            Gather::Group(_) => (label, quantize(x), quantize(y)),
        };
        places.push(Place {
            id: (*id).to_string(),
            label,
            x,
            y,
            internal: 0.0,
            members: nodes.len() as u32,
        });
    }

    // C2–C4: the canonical categories; `cat_of[r]` is the final index of
    // the input category `r`.
    let mut cat_of = vec![0u32; raw.len()];
    let mut categories = None;
    if let (true, Some(max)) = (categorized, max_categories) {
        let mut raw_volume = vec![0.0f64; raw.len()];
        for &(_, _, v, r) in &ends {
            raw_volume[r] += v;
        }
        let named: Vec<usize> = (0..raw.len())
            .filter(|&r| raw[r] != OTHER && raw_volume[r] > 0.0)
            .collect();
        let other_alone = raw.first() == Some(&OTHER) && raw_volume[0] > 0.0;
        let count = named.len() + usize::from(other_alone);
        let mut kept = named.clone();
        let mut merged = Vec::new();
        if count > max {
            // C3: the `max - 1` largest named categories, ties by id.
            let mut by_volume = named.clone();
            by_volume.sort_by(|&x, &y| {
                raw_volume[y]
                    .total_cmp(&raw_volume[x])
                    .then(raw[x].cmp(raw[y]))
            });
            kept = by_volume[..max - 1].to_vec();
            kept.sort_unstable();
            merged = by_volume[max - 1..]
                .iter()
                .map(|&r| raw[r].to_string())
                .collect::<Vec<_>>();
            merged.sort();
            let shown: Vec<&str> = merged.iter().take(10).map(String::as_str).collect();
            warnings.push(format!(
                "{} {} beyond the {} largest merged into `{OTHER_LABEL}`: {}{}",
                merged.len(),
                if merged.len() == 1 {
                    "category"
                } else {
                    "categories"
                },
                max - 1,
                shown.join(", "),
                if merged.len() > shown.len() {
                    ", …"
                } else {
                    ""
                }
            ));
        }
        let has_other = other_alone || !merged.is_empty();
        let other_index = kept.len() as u32;
        cat_of = vec![other_index; raw.len()];
        for (c, &r) in kept.iter().enumerate() {
            cat_of[r] = c as u32;
        }
        let mut ids: Vec<String> = kept.iter().map(|&r| raw[r].to_string()).collect();
        let mut labels = ids.clone();
        if has_other {
            ids.push(OTHER.to_string());
            labels.push(OTHER_LABEL.to_string());
        }
        let mut cat_volume = vec![0.0f64; ids.len()];
        for &(_, _, v, r) in &ends {
            if v != 0.0 {
                cat_volume[cat_of[r] as usize] += v;
            }
        }
        if !ids.is_empty() {
            categories = Some(Categories {
                ids,
                labels,
                volume: cat_volume,
                values: Vec::new(),
                merged,
            });
        }
    }

    // B5: flows by pair of places (and category, C5), in the canonical
    // order of `ends`.
    let mut by_pair: BTreeMap<(u32, u32, u32), f64> = BTreeMap::new();
    let (mut total, mut internal) = (0.0, 0.0);
    for &(o, d, v, r) in &ends {
        if v == 0.0 {
            continue;
        }
        total += v;
        let (po, pd) = (place_of[o], place_of[d]);
        if po == pd {
            places[po as usize].internal += v;
            internal += v;
        } else {
            let c = if categories.is_some() { cat_of[r] } else { 0 };
            *by_pair.entry((po, pd, c)).or_insert(0.0) += v;
        }
    }
    // C5: the value of a pair is the fold of its category values, in
    // increasing category (without categories, the single sum).
    let mut pairs: Vec<Pair> = Vec::new();
    let mut values: Vec<Vec<(u32, f64)>> = Vec::new();
    for ((o, d, c), v) in by_pair {
        match pairs.last_mut() {
            Some(last) if (last.o, last.d) == (o, d) => {
                last.value += v;
                values.last_mut().expect("one list per pair").push((c, v));
            }
            _ => {
                pairs.push(Pair { o, d, value: v });
                values.push(vec![(c, v)]);
            }
        }
    }
    if let Some(cats) = &mut categories {
        cats.values = values;
    }

    // The user's skeleton, between places.
    let user_edges = match &input.skeleton {
        None => None,
        Some(list) => {
            let mut edges = Vec::with_capacity(list.len());
            for [a, b] in list {
                let ia = *index
                    .get(a.as_str())
                    .ok_or_else(|| Error(format!("skeleton: unknown node `{a}`")))?;
                let ib = *index
                    .get(b.as_str())
                    .ok_or_else(|| Error(format!("skeleton: unknown node `{b}`")))?;
                let (pa, pb) = (place_of[ia], place_of[ib]);
                if pa != pb {
                    edges.push((pa.min(pb), pa.max(pb)));
                }
            }
            edges.sort_unstable();
            edges.dedup();
            Some(edges)
        }
    };

    let problem = Problem {
        places,
        pairs,
        total,
        internal,
        user_edges,
        boundary: input.boundary.clone(),
        crs: input.crs.clone(),
        units: input.units.clone(),
        warnings,
    };
    debug_assert!(check(&problem));
    debug_assert!(
        categories
            .as_ref()
            .is_none_or(|c| check_categories(&problem, c))
    );
    Ok((problem, categories, place_of))
}

/// Invariants (M1) and (M2).
pub fn check(p: &Problem) -> bool {
    let n = p.places.len() as u32;
    let sorted = p
        .pairs
        .windows(2)
        .all(|w| (w[0].o, w[0].d) < (w[1].o, w[1].d));
    let valid = p
        .pairs
        .iter()
        .all(|q| q.o != q.d && q.o < n && q.d < n && q.value.is_finite() && q.value > 0.0);
    let sum: f64 = p.pairs.iter().map(|q| q.value).sum();
    let balance = (p.total - p.internal - sum).abs() <= 1e-9 * p.total.max(1.0);
    sorted && valid && balance
}

/// Invariant (M6): one list per pair, categories increasing and in range,
/// values positive, and each pair's value the exact fold of its list; the
/// ids are unique, named ones increasing, [`OTHER`] only last.
pub fn check_categories(p: &Problem, c: &Categories) -> bool {
    let k = c.ids.len() as u32;
    let lists = c.values.len() == p.pairs.len()
        && c.values.iter().zip(&p.pairs).all(|(list, q)| {
            !list.is_empty()
                && list.windows(2).all(|w| w[0].0 < w[1].0)
                && list
                    .iter()
                    .all(|&(cat, v)| cat < k && v.is_finite() && v > 0.0)
                && list.iter().skip(1).fold(list[0].1, |acc, &(_, v)| acc + v) == q.value
        });
    let named = match c.ids.iter().position(|id| id == OTHER) {
        Some(i) => i + 1 == c.ids.len(),
        None => true,
    };
    let named_sorted = c
        .ids
        .iter()
        .filter(|id| id.as_str() != OTHER)
        .collect::<Vec<_>>()
        .windows(2)
        .all(|w| w[0] < w[1]);
    lists && named && named_sorted && c.labels.len() == c.ids.len() && c.volume.len() == c.ids.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{InFlow, InNode};

    fn node(id: &str, x: f64, y: f64, group: Option<&str>) -> InNode {
        InNode {
            id: id.into(),
            x,
            y,
            label: None,
            weight: None,
            group: group.map(Into::into),
            groups: Default::default(),
        }
    }
    fn flow(o: &str, d: &str, v: f64) -> InFlow {
        InFlow {
            origin: o.into(),
            destination: d.into(),
            value: v,
            category: None,
        }
    }
    fn input(nodes: Vec<InNode>, flows: Vec<InFlow>) -> Input {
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

    #[test]
    fn duplicates_are_summed_and_self_flows_are_internal() {
        let i = input(
            vec![node("a", 0.0, 0.0, None), node("b", 1.0, 0.0, None)],
            vec![
                flow("a", "b", 2.0),
                flow("a", "b", 3.0),
                flow("a", "a", 4.0),
                flow("b", "a", 0.0),
            ],
        );
        let p = build(&i, false).unwrap();
        assert_eq!(
            p.pairs,
            vec![Pair {
                o: 0,
                d: 1,
                value: 5.0
            }]
        );
        assert_eq!((p.total, p.internal, p.places[0].internal), (9.0, 4.0, 4.0));
        assert_eq!(
            p.warnings,
            vec![
                "1 repeated flow(s) (same origin, destination and category as another) were summed"
            ]
        );
    }

    #[test]
    fn repeated_flows_are_counted_once_per_repetition() {
        let nodes = vec![
            node("a", 0.0, 0.0, Some("g")),
            node("b", 1.0, 0.0, Some("g")),
            node("c", 5.0, 0.0, None),
        ];
        let cat = |o: &str, d: &str, v: f64, c: Option<&str>| InFlow {
            category: c.map(Into::into),
            ..flow(o, d, v)
        };
        let flows = vec![
            cat("a", "c", 1.0, None),
            cat("a", "c", 2.0, Some("")), // same as no category
            cat("a", "c", 3.0, None),
            cat("a", "c", 4.0, Some("bus")), // another category
            cat("b", "c", 5.0, None),        // another node, same group
            cat("c", "a", 0.0, None),
            cat("c", "a", 6.0, None), // the zero does not count
            cat("c", "c", 1.0, None),
            cat("c", "c", 1.0, None), // self-flows too
        ];
        let p = build(&input(nodes.clone(), flows.clone()), true).unwrap();
        assert_eq!(
            p.warnings,
            vec![
                "3 repeated flow(s) (same origin, destination and category as another) were summed"
            ]
        );
        // The count does not depend on the order of the input.
        let mut rev = flows.clone();
        rev.reverse();
        assert_eq!(
            build(&input(nodes.clone(), rev), true).unwrap().warnings,
            p.warnings
        );
        // No repetition, no warning.
        assert!(
            build(
                &input(nodes, vec![flow("a", "c", 1.0), flow("c", "a", 1.0)]),
                false
            )
            .unwrap()
            .warnings
            .is_empty()
        );
    }

    #[test]
    fn groups_merge_nodes_and_keep_the_volume() {
        let i = input(
            vec![
                node("a", 0.0, 0.0, Some("west")),
                node("b", 2.0, 0.0, Some("west")),
                node("c", 10.0, 0.0, Some("east")),
            ],
            vec![
                flow("a", "b", 1.0),
                flow("a", "c", 3.0),
                flow("c", "b", 1.0),
            ],
        );
        let p = build(&i, true).unwrap();
        assert_eq!(p.places.len(), 2);
        let (east, west) = (0u32, 1u32); // ordered by id
        assert_eq!(p.places[east as usize].id, "east");
        assert_eq!(
            p.pairs,
            vec![
                Pair {
                    o: east,
                    d: west,
                    value: 1.0
                },
                Pair {
                    o: west,
                    d: east,
                    value: 3.0
                }
            ]
        );
        assert_eq!((p.total, p.internal), (5.0, 1.0));
        // a carries 4 of the west's 6 units of volume, b carries 2.
        assert!((p.places[west as usize].x - 2.0 * 2.0 / 6.0).abs() < 2.0 * QUANTUM);
    }

    #[test]
    fn bad_input_is_an_error() {
        let nodes = || vec![node("a", 0.0, 0.0, None), node("b", 1.0, 0.0, None)];
        assert!(build(&input(nodes(), vec![flow("a", "z", 1.0)]), false).is_err());
        assert!(build(&input(nodes(), vec![flow("a", "b", f64::NAN)]), false).is_err());
        assert!(build(&input(nodes(), vec![flow("a", "b", -1.0)]), false).is_err());
        assert!(
            build(
                &input(
                    vec![node("a", 0.0, 0.0, None), node("a", 1.0, 0.0, None)],
                    vec![]
                ),
                false
            )
            .is_err()
        );
        let mut pct = input(nodes(), vec![flow("a", "b", 1.0)]);
        pct.additive = false;
        assert!(build(&pct, false).is_err());
    }

    #[test]
    fn levels_close_the_accounting_and_nest() {
        // Six zones in three municipalities in two regions; every pair of
        // zones has a flow.
        let zones = [
            ("z1", 0.0, "m1", "r1"),
            ("z2", 1.0, "m1", "r1"),
            ("z3", 4.0, "m2", "r1"),
            ("z4", 5.0, "m2", "r1"),
            ("z5", 20.0, "m3", "r2"),
            ("z6", 21.0, "m3", "r2"),
        ];
        let nodes: Vec<InNode> = zones
            .iter()
            .map(|&(id, x, m, r)| {
                let mut n = node(id, x, x * 0.5, None);
                n.groups = [
                    ("municipio".to_string(), m.to_string()),
                    ("regiao".to_string(), r.to_string()),
                ]
                .into();
                n
            })
            .collect();
        let mut flows = Vec::new();
        for (i, a) in zones.iter().enumerate() {
            for (j, b) in zones.iter().enumerate() {
                flows.push(flow(a.0, b.0, (1 + i * 6 + j) as f64));
            }
        }
        let i = input(nodes, flows);
        let zone = build(&i, false).unwrap();
        let muni = build(&at_level(&i, "municipio").unwrap(), true).unwrap();
        let reg = build(&at_level(&i, "regiao").unwrap(), true).unwrap();
        assert_eq!(
            (zone.places.len(), muni.places.len(), reg.places.len()),
            (6, 3, 2)
        );
        for p in [&zone, &muni, &reg] {
            assert!(check(p));
            assert_eq!(p.total, zone.total);
        }
        assert!(zone.internal <= muni.internal && muni.internal <= reg.internal);
        assert!(zone.internal < muni.internal && muni.internal < reg.internal);
        // The ids of the places are the groups of the level.
        assert_eq!(
            reg.places.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
            ["r1", "r2"]
        );
        // A node without the level stays alone; a missing or empty level is an error.
        let mut j = i.clone();
        j.nodes[5].groups.clear();
        assert_eq!(
            build(&at_level(&j, "regiao").unwrap(), true)
                .unwrap()
                .places
                .len(),
            3
        );
        assert!(at_level(&i, "estado").is_err() && at_level(&i, "").is_err());
    }

    #[test]
    fn coincident_nodes_are_merged_with_a_warning() {
        let i = input(
            vec![
                node("a", 0.0, 0.0, None),
                node("b", 0.0, 0.0, None),
                node("c", 1.0, 0.0, None),
            ],
            vec![
                flow("a", "c", 1.0),
                flow("b", "c", 2.0),
                flow("a", "b", 5.0),
            ],
        );
        let p = build(&i, false).unwrap();
        assert_eq!(p.places.len(), 2);
        assert_eq!(
            p.pairs,
            vec![Pair {
                o: 0,
                d: 1,
                value: 3.0
            }]
        );
        assert_eq!(p.internal, 5.0);
        assert_eq!(p.warnings.len(), 1);
    }
}
