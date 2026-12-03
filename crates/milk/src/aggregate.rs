//! # Chapter 2b — Automatic spatial aggregation
//!
//! The plan's option A-b (section 5.1): reduce the places of a problem to
//! at most `K` groups without asking the user for `groups`. Each group is
//! drawn at, and named after, its heaviest member, so the map keeps real
//! names at real positions. This chapter only decides the partition; the
//! problem of the groups is then built by chapter 2 ([`problem`]), so the
//! accounting of chapter 2 holds unchanged: the flow inside a group becomes
//! its `internal` volume, the categories stay those of the flows.
//!
//! ## Algorithm A (agglomerate)
//!
//! The units are the places of the problem built **without** grouping and
//! without categories (coincident nodes already merged, B3), in their
//! canonical order (by id): the result does not depend on the order of the
//! input nor on the lines mode.
//!
//! - A1. **Mass.** The mass of a place is the volume that starts or ends at
//!   it: `Σ out + Σ in` over its pairs, plus twice its internal volume —
//!   the sum, over its input nodes, of origin + destination, exactly the
//!   node volume of B4 (a self-flow counts at both ends). Sums in the
//!   canonical order of the pairs. The mass of a group is the sum of the
//!   masses of its members, added when two groups merge.
//! - A2. **Neighbours** ([`neighbourhood`]): the edges of the Delaunay
//!   triangulation of the places (`skeleton::delaunay`, with its treatment
//!   of collinear places, D1, and of places the triangulation skips, D3)
//!   that are **near**: Gabriel edges (no place strictly inside the circle
//!   on the edge as diameter: the edge does not jump over a place in
//!   between) no longer than [`SHORT`] (4) times the median length of the
//!   Gabriel edges (they do not cross empty space: the sea, the states
//!   between a far capital and the region). After each merge the graph is
//!   **contracted**: the neighbours of the absorbed group become neighbours
//!   of the absorbing one. It is not recomputed, so it is in general not
//!   the Gabriel graph of the representatives; every group is connected in
//!   the graph of near edges.
//! - A3. **Representative.** A group is drawn at its representative: the
//!   member of largest original mass (A1, not the accumulated one), ties by
//!   smaller id; but a group that holds a protected place (`keep`) is
//!   represented by it, whatever its mass (it holds only one, A4).
//! - A4. **Step**, by the method ([`Method`]). A protected group is never
//!   absorbed but may absorb, and two protected groups never merge, so no
//!   two protected places ever share a group.
//!   - `ward` (the default): among the pairs of neighbouring groups, not
//!     both protected, merge the one of least cost
//!     `m_a·m_b / (m_a + m_b) · d²`, `m` the masses of the groups and `d`
//!     the distance between their **centroids** (the mean of the members'
//!     positions weighted by their masses; the plain mean when the group's
//!     mass is zero). The centroids serve only the cost: the group is drawn
//!     at its representative. Ties: the pair whose representatives have the
//!     smaller ids (the smaller one first, then the larger). In the pair,
//!     the protected group absorbs the other; else the heavier absorbs the
//!     lighter (equal masses: the one of smaller representative absorbs);
//!     which one absorbs changes nothing but the name of the group inside
//!     the algorithm, since A3 decides the representative.
//!   - `gravity`: among the groups that hold no protected place and have a
//!     neighbour, the one of smallest mass, ties by the id of its
//!     representative, merges into the neighbour of largest attraction
//!     `mass / dist²`, `dist` the distance between the two
//!     representatives. Ties: larger mass, then smaller id of the
//!     representative.
//! - A5. **Degenerate cases.** `gravity`: `dist = 0` gives an infinite
//!   attraction (cannot happen between distinct places of B3, which never
//!   share a point; kept defined); a zero mass gives a zero attraction (the
//!   ties then decide); a non-finite attraction (`∞ / ∞`, only with masses
//!   that overflow) counts as zero. `ward`: two zero masses give a zero
//!   weight, so a zero cost (such pairs merge first, by the ties); a cost
//!   that is not a number (masses that overflow) counts as zero. A place
//!   without any near edge (**isolated**: a far capital, an island) is
//!   never merged, and nothing is merged into it.
//! - A6. **Stop** when `K` groups remain **besides the isolated places**,
//!   which do not count in `K` (they are drawn on their own, usually off
//!   the frame of a map framed on its boundary). When no step is possible
//!   before (only protected groups, or groups without neighbour, are
//!   left), stop there; the pipeline then says so in a warning, as it
//!   always does when there are isolated places.
//!
//! Everything is a function of the canonical problem: plain vectors, sorted
//! sets, ties by index, `total_cmp` on costs and attractions, sums of the
//! centroids in the order of the merges. `O(n·e)` for `n` places and `e`
//! near edges (a scan per step).
//!
//! ## Not guaranteed
//!
//! - Both methods are **spatial**: they ignore who exchanges flow with
//!   whom. Two neighbouring places with no flow between them may merge.
//! - `ward` merges first what is close and light, and also two heavy places
//!   very close to each other (Recife and Olinda): the groups come out
//!   compact and of similar weight. At an intermediate `K` the interior
//!   splits into compact pieces whose representative may be a minor centre
//!   (the heaviest member of the piece, not the centre the region looks
//!   to).
//! - `gravity` draws a small place into the heaviest place near it even
//!   when its flows go elsewhere (a centre of another state may represent
//!   places of the region); heavy neighbouring places are the last to
//!   merge, while the light interior becomes a few large groups.
//! - The groups are connected along near edges: a chain of merges can carry
//!   a place far from the representative of its group (more so with
//!   `gravity`).
//! - "Near" is relative to the median of the instance, with a fixed
//!   factor: a region of very uneven density may isolate legitimate places
//!   or keep long edges.
//! - No levels: the sequence stops at `K`; another `K` is another run.

use crate::model::{Error, Problem};
use crate::skeleton;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeSet;

/// The option `aggregate` of a run: at most `to` places, the nodes of
/// `keep` never absorbed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Aggregate {
    pub to: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keep: Vec<String>,
    /// The step of A4. Default `ward`.
    #[serde(default)]
    pub method: Method,
}

/// The step of Algorithm A (A4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    /// The neighbouring pair of least `m_a·m_b / (m_a + m_b) · d²`
    /// between centroids (weighted Ward).
    #[default]
    Ward,
    /// The lightest group joins the neighbour of largest `mass / dist²`.
    Gravity,
}

impl Method {
    /// Its name in the options.
    pub fn name(self) -> &'static str {
        match self {
            Method::Ward => "ward",
            Method::Gravity => "gravity",
        }
    }
}

impl Aggregate {
    /// The reason the option is refused, if any (independent of the input):
    /// `to` at least 1 and at least the number of distinct ids in `keep`.
    pub fn validate(&self) -> Result<(), Error> {
        if self.to < 1 {
            return Err(Error("option `aggregate`: `to` must be at least 1".into()));
        }
        if let Some(id) = self.keep.iter().find(|id| id.is_empty()) {
            return Err(Error(format!(
                "option `aggregate`: empty id {id:?} in `keep`"
            )));
        }
        let kept: BTreeSet<&str> = self.keep.iter().map(String::as_str).collect();
        if self.to < kept.len() {
            return Err(Error(format!(
                "option `aggregate`: `to` ({}) is smaller than the number of nodes in `keep` ({})",
                self.to,
                kept.len()
            )));
        }
        Ok(())
    }
}

/// The mass of each place (A1).
pub fn masses(problem: &Problem) -> Vec<f64> {
    let mut mass = vec![0.0f64; problem.places.len()];
    for q in &problem.pairs {
        mass[q.o as usize] += q.value;
        mass[q.d as usize] += q.value;
    }
    for (m, p) in mass.iter_mut().zip(&problem.places) {
        *m += p.internal;
        *m += p.internal;
    }
    mass
}

/// An edge of the neighbourhood is short when its length is at most this
/// many times the median length of the Gabriel edges (A2).
pub const SHORT: f64 = 4.0;

/// The neighbourhood graph of A2: the edges of the Delaunay triangulation
/// (`skeleton::delaunay`) that are Gabriel edges and short. Sorted, `a < b`.
///
/// - **Gabriel**: no common Delaunay neighbour `c` of `a` and `b` sees the
///   edge under an obtuse angle, `(a − c)·(b − c) < 0` (it would lie
///   strictly inside the circle on the diameter `ab`). For a Delaunay edge
///   that test over the common neighbours is the Gabriel test over all the
///   places. It removes the edge that jumps over a place in between.
/// - **Short**: length at most [`SHORT`] times the median length of the
///   Gabriel edges (the lower middle one of the sorted lengths). It removes
///   the edges across empty space: the sea, a far capital.
pub fn neighbourhood(problem: &Problem) -> Vec<(u32, u32)> {
    let n = problem.places.len();
    let delaunay = skeleton::delaunay(problem).edges;
    let mut adj: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
    for &(a, b) in &delaunay {
        adj[a as usize].insert(b);
        adj[b as usize].insert(a);
    }
    let pt = |i: u32| (problem.places[i as usize].x, problem.places[i as usize].y);
    let gabriel: Vec<(u32, u32, f64)> = delaunay
        .iter()
        .filter(|&&(a, b)| {
            let ((ax, ay), (bx, by)) = (pt(a), pt(b));
            adj[a as usize].intersection(&adj[b as usize]).all(|&c| {
                let (cx, cy) = pt(c);
                (ax - cx) * (bx - cx) + (ay - cy) * (by - cy) >= 0.0
            })
        })
        .map(|&(a, b)| (a, b, problem.dist(a, b)))
        .collect();
    if gabriel.is_empty() {
        return Vec::new();
    }
    let mut lengths: Vec<f64> = gabriel.iter().map(|e| e.2).collect();
    lengths.sort_by(f64::total_cmp);
    let limit = SHORT * lengths[(lengths.len() - 1) / 2];
    gabriel
        .into_iter()
        .filter(|e| e.2 <= limit)
        .map(|e| (e.0, e.1))
        .collect()
}

/// What Algorithm A decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partition {
    /// For each place, the place that represents its group.
    pub rep: Vec<u32>,
    /// The number of groups, the isolated places included.
    pub groups: usize,
    /// The number of places without any edge in the neighbourhood: each
    /// stays a group of its own, and they do not count in `to` (A6).
    pub isolated: usize,
    /// Those places, increasing.
    pub alone: Vec<u32>,
}

/// Algorithm A: the groups, `to` of them besides the isolated places when
/// the neighbourhood allows it (A6). `keep` lists protected places
/// (indices; repeated ones are ignored). With `to` at least the number of
/// places every place represents itself.
///
/// # Panics
///
/// When `to` is smaller than the number of distinct protected places, or
/// zero with places, or a protected index is out of range: the caller
/// checks them ([`Aggregate::validate`]).
pub fn partition(problem: &Problem, to: usize, keep: &[u32], method: Method) -> Partition {
    let edges = neighbourhood(problem);
    partition_on(problem, &edges, to, keep, method)
}

/// [`partition`] on a given neighbourhood graph (edges `(a, b)`, `a < b`).
pub(crate) fn partition_on(
    problem: &Problem,
    edges: &[(u32, u32)],
    to: usize,
    keep: &[u32],
    method: Method,
) -> Partition {
    let n = problem.places.len();
    let protected_places: BTreeSet<u32> = keep.iter().copied().collect();
    assert!(
        protected_places.iter().all(|&p| (p as usize) < n),
        "protected place out of range"
    );
    assert!(
        n == 0 || (to >= 1 && to >= protected_places.len()),
        "`to` below the protected places"
    );
    let mass = masses(problem);
    let mut adj: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
    for &(a, b) in edges {
        if a != b {
            adj[a as usize].insert(b);
            adj[b as usize].insert(a);
        }
    }
    let alone: Vec<u32> = (0..n as u32)
        .filter(|&i| adj[i as usize].is_empty())
        .collect();
    let isolated = alone.len();
    // Groups are named by the index of their first place; `rep[g]` is the
    // place that represents group `g`.
    let mut groups = Groups {
        alive: vec![true; n],
        gmass: mass.clone(),
        rep: (0..n as u32).collect(),
        protected: (0..n as u32)
            .map(|i| protected_places.contains(&i))
            .collect(),
        // Ward: Σ m·x, Σ m·y, Σ x, Σ y and the number of members.
        sums: problem
            .places
            .iter()
            .zip(&mass)
            .map(|(p, &m)| [m * p.x, m * p.y, p.x, p.y, 1.0])
            .collect(),
        adj,
    };
    let mut group_of: Vec<u32> = (0..n as u32).collect();
    let mut members: Vec<Vec<u32>> = (0..n as u32).map(|i| vec![i]).collect();
    let mut count = n;
    while count - isolated > to {
        let step = match method {
            Method::Ward => groups.ward_step(),
            Method::Gravity => groups.gravity_step(problem),
        };
        let Some((g, h)) = step else {
            break;
        };
        groups.merge(g, h, &mass);
        count -= 1;
        let moved = std::mem::take(&mut members[g]);
        for &p in &moved {
            group_of[p as usize] = h as u32;
        }
        members[h].extend(moved);
    }
    Partition {
        rep: group_of.iter().map(|&g| groups.rep[g as usize]).collect(),
        groups: count,
        isolated,
        alone,
    }
}

/// The state of Algorithm A, by group.
struct Groups {
    alive: Vec<bool>,
    gmass: Vec<f64>,
    rep: Vec<u32>,
    protected: Vec<bool>,
    sums: Vec<[f64; 5]>,
    adj: Vec<BTreeSet<u32>>,
}

impl Groups {
    /// A4, `ward`: `(absorbed, absorbing)`, or `None` when no pair may
    /// merge.
    fn ward_step(&self) -> Option<(usize, usize)> {
        let centroid = |g: usize| {
            let s = &self.sums[g];
            if self.gmass[g] > 0.0 {
                (s[0] / self.gmass[g], s[1] / self.gmass[g])
            } else {
                (s[2] / s[4], s[3] / s[4])
            }
        };
        let cost = |a: usize, b: usize| {
            let ((ax, ay), (bx, by)) = (centroid(a), centroid(b));
            let d2 = (ax - bx) * (ax - bx) + (ay - by) * (ay - by);
            let m = self.gmass[a] + self.gmass[b];
            let w = if m > 0.0 {
                self.gmass[a] * self.gmass[b] / m
            } else {
                0.0
            };
            let c = w * d2;
            if c.is_nan() { 0.0 } else { c }
        };
        let key = |a: usize, b: usize| {
            let (ra, rb) = (self.rep[a], self.rep[b]);
            (ra.min(rb), ra.max(rb))
        };
        let (_, a, b) = (0..self.alive.len())
            .filter(|&g| self.alive[g])
            .flat_map(|g| self.adj[g].iter().map(move |&h| (g, h as usize)))
            .filter(|&(g, h)| g < h && !(self.protected[g] && self.protected[h]))
            .map(|(a, b)| (cost(a, b), a, b))
            .min_by(|x, y| x.0.total_cmp(&y.0).then(key(x.1, x.2).cmp(&key(y.1, y.2))))?;
        // The protected one absorbs; else the heavier; equal masses, the
        // one of smaller representative.
        let a_absorbs = if self.protected[a] != self.protected[b] {
            self.protected[a]
        } else {
            self.gmass[b]
                .total_cmp(&self.gmass[a])
                .then(self.rep[a].cmp(&self.rep[b]))
                == Ordering::Less
        };
        Some(if a_absorbs { (b, a) } else { (a, b) })
    }

    /// A4, `gravity`: `(absorbed, absorbing)`, or `None` when every group
    /// without protection has no neighbour.
    fn gravity_step(&self, problem: &Problem) -> Option<(usize, usize)> {
        let g = (0..self.alive.len())
            .filter(|&g| self.alive[g] && !self.protected[g] && !self.adj[g].is_empty())
            .min_by(|&a, &b| {
                self.gmass[a]
                    .total_cmp(&self.gmass[b])
                    .then(self.rep[a].cmp(&self.rep[b]))
            })?;
        let attraction = |h: usize| {
            let (p, q) = (
                &problem.places[self.rep[g] as usize],
                &problem.places[self.rep[h] as usize],
            );
            let (dx, dy) = (p.x - q.x, p.y - q.y);
            let dd = dx * dx + dy * dy;
            let a = if dd > 0.0 {
                self.gmass[h] / dd
            } else {
                f64::INFINITY
            };
            if a.is_nan() { 0.0 } else { a }
        };
        let h = self.adj[g]
            .iter()
            .map(|&h| h as usize)
            .min_by(|&a, &b| {
                attraction(b)
                    .total_cmp(&attraction(a))
                    .then(self.gmass[b].total_cmp(&self.gmass[a]))
                    .then(self.rep[a].cmp(&self.rep[b]))
            })
            .expect("a group with a neighbour");
        Some((g, h))
    }

    /// Merge group `g` into group `h`: mass, representative (A3),
    /// protection, centroid sums, contracted neighbours.
    fn merge(&mut self, g: usize, h: usize, mass: &[f64]) {
        debug_assert!(!self.protected[g] || !self.protected[h]);
        self.alive[g] = false;
        self.gmass[h] += self.gmass[g];
        let (a, b) = (self.rep[g], self.rep[h]);
        self.rep[h] = if self.protected[g] {
            a
        } else if self.protected[h] {
            b
        } else {
            match mass[a as usize].total_cmp(&mass[b as usize]) {
                Ordering::Greater => a,
                Ordering::Less => b,
                Ordering::Equal => a.min(b),
            }
        };
        self.protected[h] |= self.protected[g];
        let sg = self.sums[g];
        for (x, y) in self.sums[h].iter_mut().zip(sg) {
            *x += y;
        }
        let near = std::mem::take(&mut self.adj[g]);
        for k in near {
            let k = k as usize;
            self.adj[k].remove(&(g as u32));
            if k != h {
                self.adj[k].insert(h as u32);
                self.adj[h].insert(k as u32);
            }
        }
        self.adj[h].remove(&(g as u32));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Pair, Place};

    fn reps(p: &Problem, to: usize, keep: &[u32]) -> Vec<u32> {
        partition(p, to, keep, Method::Gravity).rep
    }

    fn problem(points: &[(f64, f64)], pairs: &[(u32, u32, f64)], internal: &[f64]) -> Problem {
        Problem {
            places: points
                .iter()
                .enumerate()
                .map(|(i, &(x, y))| Place {
                    id: format!("p{i:02}"),
                    label: format!("p{i:02}"),
                    x,
                    y,
                    internal: internal.get(i).copied().unwrap_or(0.0),
                    members: 1,
                })
                .collect(),
            pairs: pairs
                .iter()
                .map(|&(o, d, value)| Pair { o, d, value })
                .collect(),
            total: 0.0,
            internal: 0.0,
            user_edges: None,
            boundary: vec![],
            crs: None,
            units: None,
            warnings: vec![],
        }
    }

    #[test]
    fn the_lightest_joins_its_strongest_neighbour() {
        // a heavy place at 0, a light one at 1, a medium one at 3, far.
        let p = problem(
            &[(0.0, 0.0), (1.0, 0.0), (3.0, 0.0), (1.0, 5.0)],
            &[(0, 2, 10.0), (2, 3, 4.0), (1, 3, 1.0)],
            &[],
        );
        // masses: 10, 1, 14, 5. p01 is the lightest; attractions from p01:
        // p00 10/1, p02 14/4, p03 5/25 → p00.
        let r = reps(&p, 3, &[]);
        assert_eq!(r, vec![0, 0, 2, 3]);
        // Down to one group, the heaviest (p02) represents everything.
        assert_eq!(reps(&p, 1, &[]), vec![2, 2, 2, 2]);
        // Nothing to do.
        assert_eq!(reps(&p, 4, &[]), vec![0, 1, 2, 3]);
        assert_eq!(reps(&p, 9, &[]), vec![0, 1, 2, 3]);
    }

    #[test]
    fn a_protected_place_absorbs_but_is_never_absorbed() {
        let p = problem(
            &[(0.0, 0.0), (1.0, 0.0), (3.0, 0.0), (1.0, 5.0)],
            &[(0, 2, 10.0), (2, 3, 4.0), (1, 3, 1.0)],
            &[],
        );
        // p01 kept: it represents its group even if lighter than members.
        let r = reps(&p, 2, &[1]);
        assert!(r.contains(&1));
        let r = reps(&p, 1, &[1]);
        assert_eq!(r, vec![1, 1, 1, 1]);
        // Two protected places never share a group.
        let r = reps(&p, 2, &[1, 3]);
        assert_ne!(r[1], r[3]);
        assert_eq!((r[1], r[3]), (1, 3));
    }

    #[test]
    fn zero_masses_and_ties_are_decided() {
        // No flow at all: every attraction is zero; ties by mass then id.
        let p = problem(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)], &[], &[]);
        let a = reps(&p, 2, &[]);
        assert_eq!(a, reps(&p, 2, &[]));
        assert_eq!(
            a.iter().collect::<BTreeSet<_>>().len(),
            2,
            "two groups: {a:?}"
        );
        // p00 (smallest id) merges first into p01 (smallest id among the
        // neighbours with the same attraction).
        assert_eq!(reps(&p, 3, &[]), vec![0, 0, 2, 3]);
    }

    #[test]
    fn collinear_places_and_an_isolated_place() {
        // Collinear: the triangulation is the path (D1); d is 8 away, more
        // than 4 times the median edge (1): isolated, never merged, and not
        // counted in `to`.
        let p = problem(
            &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (10.0, 0.0)],
            &[(0, 1, 5.0), (2, 3, 1.0)],
            &[],
        );
        assert_eq!(neighbourhood(&p), vec![(0, 1), (1, 2)]);
        assert_eq!(reps(&p, 3, &[]), vec![0, 1, 2, 3]);
        assert_eq!(reps(&p, 2, &[]), vec![0, 1, 1, 3]);
        let r = partition(&p, 1, &[], Method::Gravity);
        assert_eq!(r.rep, vec![0, 0, 0, 3]);
        assert_eq!((r.groups, r.isolated), (2, 1));
        // Without edges nothing can merge: the partition stops (A6).
        let r = partition_on(&p, &[], 1, &[], Method::Gravity);
        assert_eq!(r.rep, vec![0, 1, 2, 3]);
        assert_eq!((r.groups, r.isolated), (4, 4));
    }

    #[test]
    fn an_edge_over_a_place_in_between_is_not_a_neighbour() {
        // b sits near the middle of a–c, a little off the line: a–c is a
        // Delaunay edge but not a Gabriel one.
        let p = problem(&[(0.0, 0.0), (5.0, 0.5), (10.0, 0.0)], &[(0, 2, 1.0)], &[]);
        assert_eq!(neighbourhood(&p), vec![(0, 1), (1, 2)]);
        // Two clusters far apart: each becomes one group, then nothing can
        // merge, above `to` (A6).
        let p = problem(
            &[(0.0, 0.0), (1.0, 0.0), (100.0, 0.0), (101.0, 0.0)],
            &[(0, 3, 1.0)],
            &[],
        );
        let r = partition(&p, 1, &[], Method::Gravity);
        assert_eq!((r.groups, r.isolated), (2, 0));
        assert_eq!(r.rep[0], r.rep[1]);
        assert_eq!(r.rep[2], r.rep[3]);
    }

    fn ward(p: &Problem, to: usize, keep: &[u32]) -> Partition {
        partition(p, to, keep, Method::Ward)
    }

    #[test]
    fn ward_merges_the_cheapest_pair_first() {
        // Masses 1, 1, 50, 60 on a line, 1, 2 and 1 apart. Costs: p00–p01
        // 1·1/2·1 = 0.5, p01–p02 1·50/51·4 ≈ 3.9, p02–p03 50·60/110 ≈ 27.3.
        let p = problem(
            &[(0.0, 0.0), (1.0, 0.0), (3.0, 0.0), (4.0, 0.0)],
            &[(0, 1, 1.0), (2, 3, 50.0)],
            &[0.0, 0.0, 0.0, 5.0],
        );
        assert_eq!(ward(&p, 3, &[]).rep, vec![0, 0, 2, 3]);
        // Then {p00, p01} (mass 2, centroid 0.5) and p02: 2·50/52·2.5² ≈
        // 12.0 < 27.3; p02, the heaviest, represents.
        assert_eq!(ward(&p, 2, &[]).rep, vec![2, 2, 2, 3]);
        // Down to one: the heaviest place represents everything.
        let r = ward(&p, 1, &[]);
        assert_eq!(r.rep, vec![3, 3, 3, 3]);
        assert_eq!((r.groups, r.isolated), (1, 0));
        // A protected place absorbs and represents; two never merge.
        assert_eq!(ward(&p, 1, &[1]).rep, vec![1, 1, 1, 1]);
        let r = ward(&p, 2, &[0, 1]);
        assert_eq!(r.rep, vec![0, 1, 1, 1]);
        assert_eq!(r.groups, 2);
    }

    #[test]
    fn ward_zero_masses_and_ties_are_decided() {
        let p = problem(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)], &[], &[]);
        // Every cost is zero: the pair of smallest representatives first.
        assert_eq!(ward(&p, 3, &[]).rep, vec![0, 0, 2, 3]);
        assert_eq!(ward(&p, 1, &[]).rep, vec![0, 0, 0, 0]);
    }

    #[test]
    fn internal_volume_counts_twice() {
        let p = problem(&[(0.0, 0.0), (1.0, 0.0)], &[(0, 1, 1.0)], &[0.0, 3.0]);
        assert_eq!(masses(&p), vec![1.0, 7.0]);
    }

    #[test]
    fn validation() {
        let a = |to, keep: &[&str]| Aggregate {
            to,
            keep: keep.iter().map(|s| s.to_string()).collect(),
            method: Method::Ward,
        };
        assert!(a(0, &[]).validate().is_err());
        assert!(a(1, &["x", "y"]).validate().is_err());
        assert!(a(1, &["x", "x"]).validate().is_ok());
        assert!(a(2, &["x", "y"]).validate().is_ok());
        assert!(a(2, &[""]).validate().is_err());
    }
}
