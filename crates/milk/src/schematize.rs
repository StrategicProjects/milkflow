//! # Chapter 9 — The schematic layout
//!
//! Redraws a geographic spec as a "metro map": every centre line made of
//! horizontal, vertical and 45° pieces, the dense centre opened up, the
//! trunks straight (plan, section 5.6, option S-b). Only `nodes[].pos` and
//! `segments[].path` change; ids, geography, flows, classes and the order of
//! nodes and segments stay as they are.
//!
//! ## Notation
//!
//! - Directions are numbered counter-clockwise from east, **y up**:
//!   `0 E, 1 NE, 2 N, 3 NW, 4 W, 5 SW, 6 S, 7 SE`. The cyclic distance of two
//!   directions is `δ(p, q) = min(|p − q|, 8 − |p − q|) ∈ 0..=4`.
//! - The **sector** of a vector is its nearest direction (boundaries at
//!   22.5° + k·45°, decided with `tan 22.5° = √2 − 1`, no trigonometry).
//! - A segment `e = {u, v}` leaves `u` through a **port**: the direction of
//!   its first piece seen from `u`. Its geographic sector at `u` is the
//!   sector of `geo(v) − geo(u)`.
//! - The **bend cost** of two segments meeting at a node with ports `p`,
//!   `q` is `β(p, q) = 4 − δ(p, q)`: 0, 1, 2, 3 for 180°, 135°, 90°, 45°.
//! - `D` is the diagonal of the bounding box of the geographic positions.
//!
//! ## The rules
//!
//! Hard (the result is `Ok` only if all hold, verified by [`check`]):
//!
//! - (H1) every piece of every path is octilinear, within `tolerance`
//!   (relative to the piece length), and a path has at most 3 pieces;
//! - (H2) around every node the segments keep their geographic cyclic order,
//!   and no two leave in the same direction;
//! - (H3) centre lines of different segments meet only at their common
//!   node, and no line passes over a node that is not its end;
//! - (H4) nodes are at least `min_node_gap · D` apart and every path is at
//!   least `min_segment · D` long;
//! - (H5) a node of degree above 8 makes the problem infeasible (`Err`);
//! - (H6) every port is at most `sector_slack` sectors (default 1, i.e. 45°)
//!   away from the geographic sector of the segment at that node.
//!
//! Soft, summed with the weights of [`SchematicOptions`]:
//!
//! - length of the paths (`w_length` per grid step, √2 for a diagonal one);
//! - bends inside a path (`w_bend · k · (1 + w_bend_flow · f̂_e)` for a turn
//!   of k·45°, `f̂_e` the flow of the segment over the largest), with
//!   `w_kink` added to `w_bend` when the bend is one step from a node;
//! - bends at nodes: for every pair of segments at a node,
//!   `β(p, q) · (w_turn · t̂ + [deg = 2] · w_straight)`, where `t̂` is the
//!   flow of the [`Turn`] between them over the largest turn, plus
//!   `w_angle` when they are only 45° apart;
//! - `w_sector` per sector of deviation from the geographic one (H6 bounds it);
//! - displacement: `w_displacement` times the distance (in grid steps)
//!   between a node and its **target**, its position after step G2;
//! - spacing: `w_crowding` per pair of nodes in neighbouring cells,
//!   `w_clearance` per path cell next to a node that is not an end of the
//!   path, `w_parallel` per pair of path cells of different segments side by
//!   side (away from the ends). These, with the opening of G2, open the centre.
//!
//! ## Algorithm S (schematize)
//!
//! The method is routing on an octilinear grid, after Bast, Brosi and
//! Storandt (2020), with Nöllenburg and Wolff's (2006) constraints on ports
//! and the flow-weighted bends of the plan.
//!
//! - S0. Validate: no self-loop, no zero-length geographic segment, degree
//!   at most 8 (H5). An empty spec is returned as is.
//! - G1. The geographic cyclic order of the segments around each node
//!   (by angle of `geo(v) − geo(u)`, ties by segment index), the sectors,
//!   and the normalized flows of segments and turns.
//! - G2. Targets, in three passes over the geographic positions.
//!   (a) Long bridges: a segment whose removal disconnects the network and
//!   that is longer than `T = bridge_cap · q₉₀` (`q₉₀` the 90th percentile
//!   of the segment lengths) is shortened to `T · (L / T)^¼` by translating
//!   its smaller side along it. Far destinations (another state) stop
//!   dictating the frame; directions do not change.
//!   (b) Opening, after the proximity stress of Gansner and Hu (PRISM):
//!   two nodes want to be at least `ℓ · (ρ_u + ρ_v) / 2` apart, with
//!   `ℓ = spacing · √(area / n)` of the frame of (a) and `ρ_u` the square
//!   root of the room `1 + hub_room · degree` over its mean. Each round
//!   stretches the near pairs (the `6` nearest neighbours and the segments)
//!   by at most 1.5 towards that distance and minimizes the stress
//!   `Σ w (|x_u − x_v| − d)²`, `w = d⁻²`, segments pulled along their
//!   geographic direction with weight 4. Dense areas swell, sparse ones keep
//!   their scale, the frame keeps its proportions (a wide state stays wide)
//!   and every segment keeps its direction, so the H6 sectors stay reachable.
//!   (c) Optionally (`spread > 0`), each axis is then blended with the
//!   weighted rank: `(1 − spread) · x̂ + spread · r̂`, where along the axis,
//!   in coordinate order, every node takes room `1 + hub_room · degree`.
//!   The ranks treat the axes apart, so a dense centre stretches the whole
//!   width of the drawing; the default is 0.
//! - G3. The grid: `L` steps along the larger axis, with
//!   `L² · aspect ≈ cells_per_node · n`, or more so that `ℓ` spans at least
//!   `steps_per_spacing` steps, capped by `max_side` and by H4
//!   (`step ≥ max(min_node_gap, min_segment) · D`), plus a border of free
//!   cells. A grid node is called a cell.
//! - C1. Chains (after Nöllenburg and Wolff's contraction of degree-2
//!   paths). A node of degree 2 is *inner*; a maximal run of segments whose
//!   inner nodes are all inner is a **chain**, routed in R1–L1 as one
//!   segment between its two ends, like a metro line between two
//!   interchanges with stations along it. A node becomes an *anchor* (not
//!   inner) when its chain would close on itself (the middle inner node of
//!   a loop; the smallest node of a cycle of degree-2 nodes), or where the
//!   geographic direction of the chain has turned more than 90° from its
//!   first segment (three octilinear pieces with H6 cannot follow it).
//!   With `contract_chains` off every node is an anchor. Plain segments keep
//!   their ends and the chains are numbered by their first segment, so
//!   without inner nodes the routing graph is the spec itself.
//! - C2. A chain takes, at each end, the place of its end segment: its
//!   position in the cyclic order, its geographic sector (H6) and its turns;
//!   its bend weight is the largest of its segments. Inner nodes have no
//!   ring and no cell of their own during R1–L2.
//! - C3. After L1 and L2, the inner nodes of each chain are set on cells of
//!   its path, `0 < i₁ < … < i_k < L` by exact dynamic programming: a node
//!   may sit only where both its ports are within H6 of the geographic
//!   sectors of its two segments; the cost is `CHAIN_BEND` (4) per bend left
//!   inside a piece (a bend on a node's cell is the node's, not the
//!   piece's), `w_sector` per sector of deviation, `CHAIN_SPACING` (2) times
//!   the squared distance along the path from the even-and-proportional
//!   spacing (half regular, half by the lengths between the targets of
//!   G2), in mean gaps, and
//!   the displacement from the node's target, plus `CHAIN_SHORT` (6) times
//!   `1 − ℓ / (g / 2)` for a piece of length `ℓ` shorter than half the mean
//!   gap `g` (a station squeezed against a corner). The path is then cut at the
//!   nodes into the paths of the chain's segments. The same cost is added to
//!   the total in L1, so a move weighs the chains it bends or stretches;
//!   the starts of R4 are compared with the objective *without*
//!   contraction ([`State::total`] over the spec's own segments).
//! - C4. A chain whose path has too few cells or no placement within H6 is
//!   cut at its middle inner node and the grid is laid out again (at most
//!   `MAX_SPLITS` rounds); then, and whenever no layout at all was found
//!   with chains, the same grid without any contraction. So contraction
//!   never makes a feasible grid infeasible.
//! - R1. Order: a seed segment first, then the segment with the largest
//!   `(boost, touches a placed node, flow)`, ties by smaller index, until all
//!   are routed. Heavy trunks go first and the drawing grows from them.
//! - R2. Route the segment by Dijkstra over states `(cell, direction of
//!   arrival, bends so far ≤ 2)`. A placed end is its cell; an unplaced end
//!   may take any free cell within `radius` of its target (wider if all are
//!   taken), at the displacement cost. A step may not enter a cell that holds
//!   a node or another path, may not cross a diagonal already drawn, may not
//!   turn by 135° or more. Ports must be free, satisfy H6 and fit the cyclic
//!   order: between the nearest placed neighbours in the geographic order,
//!   with enough free ports on each side for the segments still unplaced
//!   in between. Costs as in "The rules"; ties by the smaller state index.
//!   The search runs in a window around both ends, then on the whole grid.
//! - R3. If a segment finds no path, raise its boost and restart (at most
//!   `attempts` times).
//! - R4. Do R1–R3 and L1–L2 for `starts` seeds (the heaviest segments, in
//!   order) and keep the cheapest layout. None at all: enlarge the grid
//!   (×1.5 cells, twice); then the same with the targets of G2 (a) alone,
//!   without the opening (`spacing` recorded as 0); then, if
//!   `fallback_slack` is set, all again with that H6 slack and a warning in
//!   `meta.warnings`. Still none: `Err`.
//! - L1. Local search, at most `improve_rounds` rounds: for every node with
//!   segments, in index order, try its cell, the free cells within
//!   `move_radius` and the cell of its target; rip up its segments, move
//!   it, reroute them (heaviest first, in a window) and keep the candidate
//!   with the smallest total cost if it is lower than the current one.
//!   Besides those, the alignment cells: where the heaviest segment of the
//!   node can be one straight piece (the cell nearest to it on each of the
//!   eight rays from the other end), and where the two segments of each of
//!   its two heaviest turns can both be straight pieces (crossings of the
//!   rays from their other ends), within `2 · move_radius`.
//! - L2. Nodes without segments (inner nodes aside) take the free cell
//!   nearest to their target.
//! - F1. Write positions and paths (pieces merged), empty `boundary` (it is
//!   not deformed), record the options in `meta.params.schematic` (with
//!   `contract_chains` and `chains`, the number of chains with inner nodes
//!   of the layout kept; `cost` is the objective without contraction), and run
//!   [`check`]: any hard violation turns into `Err` (it should never occur;
//!   it guards the honesty of the result, not the algorithm).
//!
//! ## Invariants
//!
//! During the search a cell holds at most one node or one path interior, a
//! grid square at most one drawn diagonal, and every placed port belongs to
//! one segment; together they give H2's distinct ports and H3. Cells are
//! distinct and `step ≥` the H4 thresholds, so H4 holds; ports respect H6.
//!
//! ## Determinism
//!
//! All decisions use `+ − × ÷ √`, integers and comparisons, ties broken by
//! index; no hash maps, no randomness. Same input, same bytes.
//!
//! ## Not guaranteed
//!
//! - The result is a heuristic optimum, not the minimum of the cost.
//! - Feasibility: a layout may exist and not be found (`Err`), notably with
//!   many segments in one sector at a node (H6) or a crowded grid.
//! - Labels and stroke widths are not taken into account (property (3) of
//!   section 5.6); a path may pass one step away from an unrelated node.
//! - The relative position of two non-adjacent nodes may change (only the
//!   left-right/above-below order of the targets is kept, not of the cells).
//! - Contraction trades bends inside paths for bends at the inner nodes
//!   (C3 puts a node on a bend when it can): fewer drawn kinks, and on some
//!   inputs a slightly higher flow-weighted bend at the nodes. The inner
//!   nodes keep their order along the chain and their cyclic order (degree
//!   2), not their distance to unrelated nodes.
//! - H6 with one sector is often infeasible on dense skeletons (a node with
//!   four neighbours to the east has only three ports for them); pruned
//!   skeletons rarely hit it. `fallback_slack` trades the rule for a result.
//! - The opening keeps the frame and the directions, not the left-right
//!   order of every pair; it is a fixed number of rounds, not an optimum.
//! - Shortened bridges change the scale of the far places on purpose: the
//!   length ratio of [`Report`] (paths over the diagonal) counts that as
//!   longer paths.
//!
//! ## References
//!
//! H. Bast, P. Brosi, S. Storandt, "Metro maps on octilinear grid graphs",
//! Computer Graphics Forum 39(3) (2020) 357–367.
//! E. R. Gansner, Y. Hu, "Efficient, proximity-preserving node overlap
//! removal", Journal of Graph Algorithms and Applications 14(1) (2010) 53–74.
//! M. Nöllenburg, A. Wolff, "A mixed-integer program for drawing high-quality
//! metro maps", Graph Drawing 2005, LNCS 3843 (2006) 321–333.
//! J. Stott, P. Rodgers, "Metro map layout using multicriteria optimization",
//! Information Visualisation 2004, 355–362.

use crate::flowmodel::Turn;
use crate::model::{Error, FlowSpec};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};

const NONE: u32 = u32::MAX;
/// Unit steps of the eight directions, counter-clockwise from east, y up.
const DX: [i32; 8] = [1, 1, 0, -1, -1, -1, 0, 1];
const DY: [i32; 8] = [0, 1, 1, 1, 0, -1, -1, -1];
/// Most pieces a path may have (two bends).
pub const MAX_PIECES: usize = 3;
/// Highest degree an octilinear node can have.
pub const MAX_DEGREE: usize = 8;
/// Rounds of the opening of step G2 (b).
const OPEN_ROUNDS: usize = 40;

/// Options of the schematic layout.
///
/// **From JSON** (`pipeline::Options::schematic_options`) only a stable
/// subset is read, every field optional and the others at their default;
/// unknown keys are refused. The subset and its ranges
/// ([`SchematicOptions::validate`]):
///
/// | key | range | default |
/// |---|---|---|
/// | `sector_slack` | 0 to 4 | 1 |
/// | `fallback_slack` | 0 to 4, or `null` | `null` |
/// | `spacing` | 0 to 4 | 0.5 |
/// | `bridge_cap` | 0 (never) or 1 to 100 | 1 |
/// | `spread` | 0 to 1 | 0 |
/// | `w_length`, `w_bend`, `w_bend_flow`, `w_displacement` | 0 to 1000 | 0.5, 3, 4, 1 |
/// | `pin` | `true` or `false` | `false` |
/// | `orthogonal` | `true` or `false` (needs `pin`) | `false` |
///
/// The other fields are tuning of the search, not part of the contract.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct SchematicOptions {
    /// Grid cells per node (G3): more room, more freedom, slower.
    #[serde(skip)]
    pub cells_per_node: f64,
    /// Cap on the number of steps along the larger axis.
    #[serde(skip)]
    pub max_side: usize,
    /// Rank spreading of the targets after the opening (G2 c): 0 keeps the
    /// opened geography, 1 places the nodes by rank alone (per axis).
    pub spread: f64,
    /// Extra room per segment of a node (G2 b, c): hubs get
    /// `1 + hub_room · degree` times the room of an isolated node.
    #[serde(skip)]
    pub hub_room: f64,
    /// (G2 a) Bridges longer than `bridge_cap` times the 90th percentile of
    /// the segment lengths are shortened before the opening (0: never).
    pub bridge_cap: f64,
    /// (G2 b) Least distance wanted between two nodes of average degree, as
    /// a fraction of `√(area / n)` of the frame after G2 a (0: no opening).
    pub spacing: f64,
    /// (G3) Least number of grid steps in the distance `ℓ` of the opening:
    /// the grid is at least this fine.
    #[serde(skip)]
    pub steps_per_spacing: f64,
    /// Radius (grid steps) where an unplaced node looks for a cell.
    #[serde(skip)]
    pub radius: i32,
    /// (H6) Largest deviation, in sectors of 45°, of a port from the
    /// geographic direction. 1 is the plan's rule; 4 disables it.
    pub sector_slack: u8,
    /// Restarts with boosted order before enlarging the grid (R3).
    #[serde(skip)]
    pub attempts: usize,
    /// Greedy starts (R1), seeded with each of the heaviest segments in
    /// turn; the cheapest result after L1 is kept.
    #[serde(skip)]
    pub starts: usize,
    /// When no layout satisfies H6 with `sector_slack`, try again with this
    /// slack and record a warning (`None`: H6 stays as given).
    pub fallback_slack: Option<u8>,
    /// Rounds of local search (L1).
    #[serde(skip)]
    pub improve_rounds: usize,
    /// How far (grid steps, Chebyshev) a node may move in one step of L1.
    #[serde(skip)]
    pub move_radius: i32,
    pub w_length: f64,
    pub w_bend: f64,
    pub w_bend_flow: f64,
    /// Extra weight of a bend one step away from a node (a kink at the
    /// station), on top of `w_bend`.
    #[serde(skip)]
    pub w_kink: f64,
    #[serde(skip)]
    pub w_turn: f64,
    #[serde(skip)]
    pub w_straight: f64,
    #[serde(skip)]
    pub w_angle: f64,
    #[serde(skip)]
    pub w_sector: f64,
    pub w_displacement: f64,
    /// Per path cell next to a node that is not an end of the path.
    #[serde(skip)]
    pub w_clearance: f64,
    /// Per pair of nodes in neighbouring cells.
    #[serde(skip)]
    pub w_crowding: f64,
    /// Per pair of path cells of different segments side by side
    /// (horizontally or vertically), away from the ends of the path.
    #[serde(skip)]
    pub w_parallel: f64,
    /// (H4) Least distance between two nodes, as a fraction of `D`.
    #[serde(skip)]
    pub min_node_gap: f64,
    /// (H4) Least length of a path, as a fraction of `D`.
    #[serde(skip)]
    pub min_segment: f64,
    /// (H1) Tolerance of octilinearity, relative to the piece length.
    #[serde(skip)]
    pub tolerance: f64,
    /// Route each chain of degree-2 nodes as one segment and set its nodes
    /// along it (steps C1–C4); `false`: every node is routed as itself.
    #[serde(skip)]
    pub contract_chains: bool,
    /// Keep every node at its geographic position and only bend the
    /// segments to 0°, 45° and 90° ([`pinned`]): the figure keeps the shape
    /// of the map (and its boundary) at the price of the guarantees of the
    /// grid layout. The other options (but `orthogonal`) are then not used.
    pub pin: bool,
    /// With `pin`: bend the segments to horizontal and vertical pieces
    /// alone (no diagonals).
    pub orthogonal: bool,
}

impl Default for SchematicOptions {
    fn default() -> Self {
        SchematicOptions {
            cells_per_node: 24.0,
            max_side: 220,
            spread: 0.0,
            hub_room: 3.0,
            bridge_cap: 1.0,
            spacing: 0.5,
            steps_per_spacing: 3.0,
            radius: 3,
            sector_slack: 1,
            attempts: 12,
            starts: 3,
            fallback_slack: None,
            improve_rounds: 6,
            move_radius: 2,
            w_length: 0.5,
            w_bend: 3.0,
            w_bend_flow: 4.0,
            w_kink: 3.0,
            w_turn: 20.0,
            w_straight: 1.5,
            w_angle: 0.5,
            w_sector: 1.5,
            w_displacement: 1.0,
            w_clearance: 1.0,
            w_crowding: 8.0,
            w_parallel: 1.0,
            min_node_gap: 0.002,
            min_segment: 0.002,
            tolerance: 1e-6,
            contract_chains: true,
            pin: false,
            orthogonal: false,
        }
    }
}

impl SchematicOptions {
    /// The reason the options are refused, if any: the ranges of the table
    /// above for the fields read from JSON, and the conditions of step S0
    /// for the others.
    pub fn validate(&self) -> Result<(), Error> {
        let bad = |what: &str| Err(Error(format!("schematic option `{what}` out of range")));
        let within = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        if self.sector_slack > 4 {
            return bad("sector_slack (0 to 4)");
        }
        if self.fallback_slack.is_some_and(|f| f > 4) {
            return bad("fallback_slack (0 to 4)");
        }
        if !within(self.spacing, 0.0, 4.0) {
            return bad("spacing (0 to 4)");
        }
        if !(self.bridge_cap == 0.0 || within(self.bridge_cap, 1.0, 100.0)) {
            return bad("bridge_cap (0, or 1 to 100)");
        }
        if !within(self.spread, 0.0, 1.0) {
            return bad("spread (0 to 1)");
        }
        for (name, w) in [
            ("w_length", self.w_length),
            ("w_bend", self.w_bend),
            ("w_bend_flow", self.w_bend_flow),
            ("w_displacement", self.w_displacement),
        ] {
            if !within(w, 0.0, 1000.0) {
                return bad(&format!("{name} (0 to 1000)"));
            }
        }
        if self.orthogonal && !self.pin {
            return Err(Error("schematic option `orthogonal` needs `pin`".into()));
        }
        if !(self.cells_per_node >= 1.0 && self.cells_per_node.is_finite()) || self.radius < 1 {
            return Err(Error("schematic: invalid options".into()));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Directions and angles (shared by the layout and the check).

/// Cyclic distance of two directions, `0..=4`.
fn cyc(p: u8, q: u8) -> u8 {
    let d = (p as i32 - q as i32).rem_euclid(8) as u8;
    d.min(8 - d)
}

/// Bend cost of two ports at a node: 0, 1, 2, 3 for 180°, 135°, 90°, 45°.
fn bend(p: u8, q: u8) -> u8 {
    4 - cyc(p, q)
}

/// The nearest of the eight directions to a vector; `None` for zero.
fn sector(dx: f64, dy: f64) -> Option<u8> {
    let (ax, ay) = (dx.abs(), dy.abs());
    if ax == 0.0 && ay == 0.0 || !ax.is_finite() || !ay.is_finite() {
        return None;
    }
    let t = 2f64.sqrt() - 1.0;
    Some(if ay <= t * ax {
        if dx > 0.0 { 0 } else { 4 }
    } else if ax <= t * ay {
        if dy > 0.0 { 2 } else { 6 }
    } else {
        match (dx > 0.0, dy > 0.0) {
            (true, true) => 1,
            (false, true) => 3,
            (false, false) => 5,
            (true, false) => 7,
        }
    })
}

/// The direction of a vector if it is octilinear within `tol` (relative).
fn octilinear(dx: f64, dy: f64, tol: f64) -> Option<u8> {
    let len = (dx * dx + dy * dy).sqrt();
    if len.is_nan() || len <= 0.0 || !len.is_finite() {
        return None;
    }
    let (ax, ay) = (dx.abs(), dy.abs());
    let ok = ay <= tol * len || ax <= tol * len || (ax - ay).abs() <= tol * len;
    if ok { sector(dx, dy) } else { None }
}

/// Counter-clockwise order of vectors from the east (exact for the sign of
/// the cross product as computed).
fn angle_cmp(a: [f64; 2], b: [f64; 2]) -> Ordering {
    let half = |v: [f64; 2]| {
        if v[1] > 0.0 || (v[1] == 0.0 && v[0] > 0.0) {
            0
        } else {
            1
        }
    };
    half(a).cmp(&half(b)).then_with(|| {
        let cross = a[0] * b[1] - a[1] * b[0];
        if cross > 0.0 {
            Ordering::Less
        } else if cross < 0.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    })
}

/// Whether two cyclic sequences are rotations of each other.
fn same_cycle(a: &[u32], b: &[u32]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    if a.is_empty() {
        return true;
    }
    (0..b.len()).any(|r| (0..a.len()).all(|i| a[i] == b[(i + r) % b.len()]))
}

/// Diagonal of the bounding box of some points; 0 when empty.
fn diagonal(points: impl Iterator<Item = [f64; 2]>) -> f64 {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in points {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    if lo[0] > hi[0] {
        return 0.0;
    }
    let (dx, dy) = (hi[0] - lo[0], hi[1] - lo[1]);
    (dx * dx + dy * dy).sqrt()
}

/// For every node, its incident segments in geographic counter-clockwise
/// order (ties by segment index). Segments with an end out of range are
/// left out.
fn geo_rings(spec: &FlowSpec) -> Vec<Vec<u32>> {
    let n = spec.nodes.len();
    let mut ring: Vec<Vec<u32>> = vec![Vec::new(); n];
    for (k, s) in spec.segments.iter().enumerate() {
        let (a, b) = (s.a as usize, s.b as usize);
        if a < n && b < n && a != b {
            ring[a].push(k as u32);
            ring[b].push(k as u32);
        }
    }
    for (u, list) in ring.iter_mut().enumerate() {
        let vec = |k: u32| {
            let s = &spec.segments[k as usize];
            let v = if s.a as usize == u { s.b } else { s.a } as usize;
            [
                spec.nodes[v].geo[0] - spec.nodes[u].geo[0],
                spec.nodes[v].geo[1] - spec.nodes[u].geo[1],
            ]
        };
        list.sort_by(|&x, &y| angle_cmp(vec(x), vec(y)).then(x.cmp(&y)));
    }
    ring
}

// ---------------------------------------------------------------------------
// The check, independent of the algorithm.

/// Violations of each rule, and quality figures, of a schematic spec
/// against the geographic one it came from.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    /// Contract: node or segment count, ids, order, geography, flows or
    /// classes changed; a path with fewer than 2 points, not finite, or not
    /// starting and ending at its nodes; a segment with a bad end.
    pub contract: usize,
    /// (H1) Pieces that are not octilinear or have zero length.
    pub not_octilinear: usize,
    /// (H1) Paths with more than [`MAX_PIECES`] pieces.
    pub too_many_pieces: usize,
    /// (H2) Nodes whose cyclic order of segments differs from the geography.
    pub cyclic_order: usize,
    /// (H2) Pairs of segments leaving a node in the same direction.
    pub same_direction: usize,
    /// (H3) Pairs of segments that cross, overlap or touch away from their
    /// common node.
    pub crossings: usize,
    /// (H3) Segments passing over a node other than their ends.
    pub through_node: usize,
    /// (H4) Pairs of nodes closer than `min_node_gap · D`.
    pub close_nodes: usize,
    /// (H4) Paths shorter than `min_segment · D`.
    pub short_segments: usize,
    /// (H5) Nodes of degree above 8.
    pub high_degree: usize,
    /// (H6) Segment ends whose port is more than `sector_slack` sectors away
    /// from the geographic direction.
    pub sector_violations: usize,
    // Soft figures.
    /// Segment ends whose port is not the geographic sector.
    pub sector_deviations: usize,
    /// Bends inside paths.
    pub bends: usize,
    /// `Σ turns flow · β(ports)` and its mean per unit of through flow
    /// (0 = all straight, 3 = all at 45°).
    pub bend_cost: f64,
    pub bend_cost_mean: f64,
    /// Mean and largest distance between a node's geographic and schematic
    /// positions, each layout centred on its bounding box and scaled by its
    /// diagonal.
    pub displacement_mean: f64,
    pub displacement_max: f64,
    /// Total path length over total straight geographic length, each scaled
    /// by its own diagonal.
    pub length_ratio: f64,
    /// Shortest distance between two nodes over the median length of a
    /// segment: how evenly the drawing is spaced (geographic: see `geo_*`).
    pub min_gap_ratio: f64,
    pub geo_min_gap_ratio: f64,
}

impl Report {
    /// Total of the hard violations.
    pub fn hard(&self) -> usize {
        self.contract
            + self.not_octilinear
            + self.too_many_pieces
            + self.cyclic_order
            + self.same_direction
            + self.crossings
            + self.through_node
            + self.close_nodes
            + self.short_segments
            + self.high_degree
            + self.sector_violations
    }

    pub fn is_valid(&self) -> bool {
        self.hard() == 0
    }

    /// The non-zero hard counts, for messages.
    pub fn summary(&self) -> String {
        let items = [
            ("contract", self.contract),
            ("H1 not octilinear", self.not_octilinear),
            ("H1 too many pieces", self.too_many_pieces),
            ("H2 cyclic order", self.cyclic_order),
            ("H2 same direction", self.same_direction),
            ("H3 crossings", self.crossings),
            ("H3 through node", self.through_node),
            ("H4 close nodes", self.close_nodes),
            ("H4 short segments", self.short_segments),
            ("H5 high degree", self.high_degree),
            ("H6 sector", self.sector_violations),
        ];
        let v: Vec<String> = items
            .iter()
            .filter(|(_, c)| *c > 0)
            .map(|(s, c)| format!("{s}: {c}"))
            .collect();
        if v.is_empty() {
            "no violation".into()
        } else {
            v.join(", ")
        }
    }
}

/// Orientation of `c` against the line `a → b`, snapped to 0 within `eps`.
fn orient(a: [f64; 2], b: [f64; 2], c: [f64; 2], eps: f64) -> i8 {
    let v = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if v > eps {
        1
    } else if v < -eps {
        -1
    } else {
        0
    }
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1])).sqrt()
}

/// Distance from `p` to the segment `a b`.
fn point_segment(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    if l2 == 0.0 {
        return dist(p, a);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0);
    dist(p, [a[0] + t * dx, a[1] + t * dy])
}

/// What two pieces have in common: nothing, one point, or a stretch.
enum Meet {
    None,
    Point([f64; 2]),
    Overlap,
}

fn meet(p0: [f64; 2], p1: [f64; 2], q0: [f64; 2], q1: [f64; 2], eps_len: f64) -> Meet {
    let box_apart = (0..2).any(|k| {
        p0[k].max(p1[k]) < q0[k].min(q1[k]) - eps_len
            || q0[k].max(q1[k]) < p0[k].min(p1[k]) - eps_len
    });
    if box_apart {
        return Meet::None;
    }
    let lp = dist(p0, p1).max(eps_len);
    let lq = dist(q0, q1).max(eps_len);
    let (e1, e2) = (eps_len * lp, eps_len * lq);
    let (o1, o2) = (orient(p0, p1, q0, e1), orient(p0, p1, q1, e1));
    let (o3, o4) = (orient(q0, q1, p0, e2), orient(q0, q1, p1, e2));
    if o1 == 0 && o2 == 0 {
        // Collinear: project on the longer axis of p.
        let k = if (p1[0] - p0[0]).abs() >= (p1[1] - p0[1]).abs() {
            0
        } else {
            1
        };
        let (a0, a1) = (p0[k].min(p1[k]), p0[k].max(p1[k]));
        let (b0, b1) = (q0[k].min(q1[k]), q0[k].max(q1[k]));
        let (lo, hi) = (a0.max(b0), a1.min(b1));
        if hi - lo > eps_len {
            return Meet::Overlap;
        }
        if hi - lo < -eps_len {
            return Meet::None;
        }
        // Touching at one end.
        for c in [q0, q1] {
            if point_segment(c, p0, p1) <= eps_len {
                return Meet::Point(c);
            }
        }
        for c in [p0, p1] {
            if point_segment(c, q0, q1) <= eps_len {
                return Meet::Point(c);
            }
        }
        return Meet::None;
    }
    if o1 * o2 > 0 || o3 * o4 > 0 {
        return Meet::None;
    }
    // One point: an end that touches, or the proper crossing.
    for (c, o) in [(q0, o1), (q1, o2)] {
        if o == 0 {
            return Meet::Point(c);
        }
    }
    for (c, o) in [(p0, o3), (p1, o4)] {
        if o == 0 {
            return Meet::Point(c);
        }
    }
    let (dx, dy) = (p1[0] - p0[0], p1[1] - p0[1]);
    let (ex, ey) = (q1[0] - q0[0], q1[1] - q0[1]);
    let den = dx * ey - dy * ex;
    let t = ((q0[0] - p0[0]) * ey - (q0[1] - p0[1]) * ex) / den;
    Meet::Point([p0[0] + t * dx, p0[1] + t * dy])
}

/// Count the violations of every rule (H1–H6, contract) of `schematic`
/// against `geo`, and the quality figures. `turns` may be empty (then the
/// bend cost is 0). Does not use anything of the layout algorithm.
pub fn check(
    geo: &FlowSpec,
    schematic: &FlowSpec,
    turns: &[Turn],
    opts: &SchematicOptions,
) -> Report {
    let mut r = Report::default();
    let n = schematic.nodes.len();
    let (gn, sn) = (&geo.nodes, &schematic.nodes);
    let (gs, ss) = (&geo.segments, &schematic.segments);

    // Contract.
    if gn.len() != n || gs.len() != ss.len() {
        r.contract += 1;
        return r;
    }
    for (a, b) in gn.iter().zip(sn) {
        if a.id != b.id
            || a.geo != b.geo
            || a.kind != b.kind
            || a.size != b.size
            || !b.pos.iter().all(|v| v.is_finite())
        {
            r.contract += 1;
        }
    }
    let d_geo = diagonal(gn.iter().map(|v| v.geo));
    let d_sch = diagonal(
        sn.iter()
            .map(|v| v.pos)
            .chain(ss.iter().flat_map(|s| s.path.iter().copied())),
    );
    let scale = d_geo.max(d_sch).max(f64::MIN_POSITIVE);
    let eps_len = 1e-9 * scale;
    let mut ok = vec![true; ss.len()];
    for (k, (a, b)) in gs.iter().zip(ss).enumerate() {
        let bad_end = b.a as usize >= n || b.b as usize >= n || b.a == b.b;
        let changed = a.id != b.id
            || a.a != b.a
            || a.b != b.b
            || a.flow_ab != b.flow_ab
            || a.flow_ba != b.flow_ba
            || a.class != b.class;
        let bad_path = b.path.len() < 2
            || !b.path.iter().all(|p| p[0].is_finite() && p[1].is_finite())
            || (!bad_end
                && (dist(b.path[0], sn[b.a as usize].pos) > eps_len
                    || dist(b.path[b.path.len() - 1], sn[b.b as usize].pos) > eps_len));
        if bad_end || changed || bad_path {
            r.contract += 1;
            ok[k] = false;
        }
    }

    // H1, and the ports.
    let mut port_a = vec![None; ss.len()];
    let mut port_b = vec![None; ss.len()];
    let mut length = 0.0;
    for (k, s) in ss.iter().enumerate() {
        if s.path.len() < 2 {
            continue;
        }
        let mut last: Option<u8> = None;
        let mut pieces = 0;
        for w in s.path.windows(2) {
            let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            length += (dx * dx + dy * dy).sqrt();
            if (dx * dx + dy * dy).sqrt() <= eps_len {
                r.not_octilinear += 1;
                continue;
            }
            let d = octilinear(dx, dy, opts.tolerance);
            if d.is_none() {
                r.not_octilinear += 1;
            }
            let d = d.or_else(|| sector(dx, dy));
            if d != last {
                if last.is_some() {
                    r.bends += 1;
                }
                pieces += 1;
            }
            last = d;
        }
        if pieces > MAX_PIECES {
            r.too_many_pieces += 1;
        }
        let first = s.path.windows(2).find(|w| dist(w[0], w[1]) > eps_len);
        let lastp = s.path.windows(2).rev().find(|w| dist(w[0], w[1]) > eps_len);
        port_a[k] = first.and_then(|w| sector(w[1][0] - w[0][0], w[1][1] - w[0][1]));
        port_b[k] = lastp.and_then(|w| sector(w[0][0] - w[1][0], w[0][1] - w[1][1]));
        let total: f64 = s.path.windows(2).map(|w| dist(w[0], w[1])).sum();
        if total < opts.min_segment * d_geo * (1.0 - 1e-9) || total <= eps_len {
            r.short_segments += 1;
        }
    }

    // H2, H5, H6.
    let ring = geo_rings(schematic);
    let port_at = |k: u32, u: usize| {
        let s = &ss[k as usize];
        if s.a as usize == u {
            port_a[k as usize]
        } else {
            port_b[k as usize]
        }
    };
    for (u, list) in ring.iter().enumerate() {
        if list.len() > MAX_DEGREE {
            r.high_degree += 1;
        }
        let ports: Vec<Option<u8>> = list.iter().map(|&k| port_at(k, u)).collect();
        for i in 0..ports.len() {
            for j in i + 1..ports.len() {
                if ports[i].is_some() && ports[i] == ports[j] {
                    r.same_direction += 1;
                }
            }
        }
        if ports.iter().all(|p| p.is_some()) {
            let mut by_port: Vec<u32> = list.clone();
            by_port.sort_by_key(|&k| (port_at(k, u), k));
            if !same_cycle(list, &by_port) {
                r.cyclic_order += 1;
            }
        }
        for &k in list {
            let s = &ss[k as usize];
            let v = if s.a as usize == u { s.b } else { s.a } as usize;
            let g = sector(gn[v].geo[0] - gn[u].geo[0], gn[v].geo[1] - gn[u].geo[1]);
            if let (Some(g), Some(p)) = (g, port_at(k, u)) {
                let d = cyc(g, p);
                if d > opts.sector_slack {
                    r.sector_violations += 1;
                }
                if d > 0 {
                    r.sector_deviations += 1;
                }
            }
        }
    }

    // H3: pairs of segments.
    for i in 0..ss.len() {
        if !ok[i] {
            continue;
        }
        for j in i + 1..ss.len() {
            if !ok[j] {
                continue;
            }
            let (s, t) = (&ss[i], &ss[j]);
            let shared: Vec<usize> = [s.a, s.b]
                .into_iter()
                .filter(|x| *x == t.a || *x == t.b)
                .map(|x| x as usize)
                .collect();
            let mut bad = false;
            'pieces: for p in s.path.windows(2) {
                for q in t.path.windows(2) {
                    match meet(p[0], p[1], q[0], q[1], eps_len) {
                        Meet::None => {}
                        Meet::Overlap => {
                            bad = true;
                            break 'pieces;
                        }
                        Meet::Point(c) => {
                            if !shared.iter().any(|&w| dist(c, sn[w].pos) <= eps_len * 10.0) {
                                bad = true;
                                break 'pieces;
                            }
                        }
                    }
                }
            }
            if bad {
                r.crossings += 1;
            }
        }
        // A line over another node.
        let s = &ss[i];
        for (w, node) in sn.iter().enumerate() {
            if w == s.a as usize || w == s.b as usize {
                continue;
            }
            if s.path
                .windows(2)
                .any(|p| point_segment(node.pos, p[0], p[1]) <= eps_len * 10.0)
            {
                r.through_node += 1;
            }
        }
    }

    // H4: nodes.
    let gap = opts.min_node_gap * d_geo * (1.0 - 1e-9);
    let mut min_gap = f64::INFINITY;
    let mut min_geo_gap = f64::INFINITY;
    for i in 0..n {
        for j in i + 1..n {
            let d = dist(sn[i].pos, sn[j].pos);
            if d < gap || d <= eps_len {
                r.close_nodes += 1;
            }
            min_gap = min_gap.min(d);
            min_geo_gap = min_geo_gap.min(dist(gn[i].geo, gn[j].geo));
        }
    }

    // Soft figures.
    let seg_of = |u: u32, v: u32| -> Option<u32> {
        ring.get(u as usize)?.iter().copied().find(|&k| {
            let s = &ss[k as usize];
            (s.a == u && s.b == v) || (s.b == u && s.a == v)
        })
    };
    let (mut bc, mut tf) = (0.0, 0.0);
    for t in turns {
        if let (Some(e), Some(f)) = (seg_of(t.node, t.a), seg_of(t.node, t.b)) {
            if let (Some(p), Some(q)) = (port_at(e, t.node as usize), port_at(f, t.node as usize)) {
                bc += t.flow * bend(p, q) as f64;
                tf += t.flow;
            }
        }
    }
    r.bend_cost = bc;
    r.bend_cost_mean = if tf > 0.0 { bc / tf } else { 0.0 };
    let norm = |pts: &[[f64; 2]]| -> Vec<[f64; 2]> {
        let d = diagonal(pts.iter().copied());
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for p in pts {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let d = if d > 0.0 { d } else { 1.0 };
        pts.iter()
            .map(|p| {
                [
                    (p[0] - (lo[0] + hi[0]) / 2.0) / d,
                    (p[1] - (lo[1] + hi[1]) / 2.0) / d,
                ]
            })
            .collect()
    };
    let g: Vec<[f64; 2]> = norm(&gn.iter().map(|v| v.geo).collect::<Vec<_>>());
    let s: Vec<[f64; 2]> = norm(&sn.iter().map(|v| v.pos).collect::<Vec<_>>());
    if n > 0 {
        let ds: Vec<f64> = g.iter().zip(&s).map(|(a, b)| dist(*a, *b)).collect();
        r.displacement_mean = ds.iter().sum::<f64>() / n as f64;
        r.displacement_max = ds.iter().copied().fold(0.0, f64::max);
    }
    let geo_len: f64 = gs
        .iter()
        .filter(|s| (s.a as usize) < n && (s.b as usize) < n)
        .map(|s| dist(gn[s.a as usize].geo, gn[s.b as usize].geo))
        .sum();
    let d_pos = diagonal(sn.iter().map(|v| v.pos));
    if geo_len > 0.0 && d_geo > 0.0 && d_pos > 0.0 {
        r.length_ratio = (length / d_pos) / (geo_len / d_geo);
    }
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(0.0)
    };
    let med_s = median(
        ss.iter()
            .map(|s| s.path.windows(2).map(|w| dist(w[0], w[1])).sum())
            .collect(),
    );
    let med_g = median(
        gs.iter()
            .filter(|s| (s.a as usize) < n && (s.b as usize) < n)
            .map(|s| dist(gn[s.a as usize].geo, gn[s.b as usize].geo))
            .collect(),
    );
    if med_s > 0.0 && min_gap.is_finite() {
        r.min_gap_ratio = min_gap / med_s;
    }
    if med_g > 0.0 && min_geo_gap.is_finite() {
        r.geo_min_gap_ratio = min_geo_gap / med_g;
    }
    r
}

// ---------------------------------------------------------------------------
// The layout.

/// The fixed data of one run (steps S0, G1–G3).
struct Inst {
    n: usize,
    ends: Vec<(u32, u32)>,
    /// `1 + w_bend_flow · f̂_e`: the weight of a bend inside segment `e`.
    bend_w: Vec<f64>,
    /// Incident segments in geographic ccw order.
    ring: Vec<Vec<u32>>,
    /// Geographic sector of segment `e` at its end `a` and at its end `b`.
    sec: Vec<[u8; 2]>,
    /// Per node: `(e, f, weight)` with `e < f`, the weight of `β` for the
    /// pair (turn flow and straightness of a degree-2 node).
    pair_w: Vec<Vec<(u32, u32, f64)>>,
    /// Target of each node, in grid coordinates.
    target: Vec<[f64; 2]>,
    w: i32,
    h: i32,
    slack: u8,
    o: SchematicOptions,
}

impl Inst {
    fn cells(&self) -> usize {
        (self.w * self.h) as usize
    }
    fn xy(&self, c: u32) -> (i32, i32) {
        (c as i32 % self.w, c as i32 / self.w)
    }
    fn cell(&self, x: i32, y: i32) -> Option<u32> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as u32)
    }
    fn end_of(&self, e: u32, u: usize) -> usize {
        if self.ends[e as usize].0 as usize == u {
            0
        } else {
            1
        }
    }
    fn disp(&self, u: usize, c: u32) -> f64 {
        let (x, y) = self.xy(c);
        let t = self.target[u];
        let (dx, dy) = (x as f64 - t[0], y as f64 - t[1]);
        self.o.w_displacement * (dx * dx + dy * dy).sqrt()
    }
    /// The cells around `c` (up to 8).
    fn around(&self, c: u32) -> impl Iterator<Item = u32> + '_ {
        let (x, y) = self.xy(c);
        (0..8).filter_map(move |d| self.cell(x + DX[d], y + DY[d]))
    }
    fn adjacent(&self, c: u32, d: u32) -> bool {
        let (x0, y0) = self.xy(c);
        let (x1, y1) = self.xy(d);
        c != d && (x0 - x1).abs() <= 1 && (y0 - y1).abs() <= 1
    }
    fn pair_weight(&self, u: usize, e: u32, f: u32) -> f64 {
        let (x, y) = (e.min(f), e.max(f));
        self.pair_w[u]
            .iter()
            .find(|t| t.0 == x && t.1 == y)
            .map_or(0.0, |t| t.2)
    }
    /// The cost at a node of segments `e` (port `p`) and `f` (port `q`).
    fn pair_cost(&self, u: usize, e: u32, p: u8, f: u32, q: u8) -> f64 {
        let mut c = self.pair_weight(u, e, f) * bend(p, q) as f64;
        if cyc(p, q) == 1 {
            c += self.o.w_angle;
        }
        c
    }
}

/// The mutable layout.
#[derive(Clone)]
struct State {
    node_cell: Vec<u32>,
    cell_node: Vec<u32>,
    /// Segment whose path runs through the cell (not at its ends).
    cell_seg: Vec<u32>,
    /// Number of nodes in the 8 cells around each cell.
    near: Vec<u8>,
    /// Per grid square (by lower-left cell): a diagonal is drawn.
    diag: Vec<bool>,
    port: Vec<[u32; 8]>,
    /// Cells from `a` to `b`; empty when not routed.
    path: Vec<Vec<u32>>,
}

impl State {
    fn new(inst: &Inst) -> State {
        State {
            node_cell: vec![NONE; inst.n],
            cell_node: vec![NONE; inst.cells()],
            cell_seg: vec![NONE; inst.cells()],
            near: vec![0; inst.cells()],
            diag: vec![false; inst.cells()],
            port: vec![[NONE; 8]; inst.n],
            path: vec![Vec::new(); inst.ends.len()],
        }
    }

    fn free(&self, c: u32) -> bool {
        self.cell_node[c as usize] == NONE && self.cell_seg[c as usize] == NONE
    }

    fn port_of(&self, u: usize, e: u32) -> Option<u8> {
        self.port[u].iter().position(|&x| x == e).map(|p| p as u8)
    }

    fn place(&mut self, inst: &Inst, u: usize, c: u32) {
        self.node_cell[u] = c;
        self.cell_node[c as usize] = u as u32;
        for nb in inst.around(c) {
            self.near[nb as usize] += 1;
        }
    }

    fn unplace(&mut self, inst: &Inst, u: usize) {
        let c = self.node_cell[u];
        if c != NONE {
            self.cell_node[c as usize] = NONE;
            self.node_cell[u] = NONE;
            for nb in inst.around(c) {
                self.near[nb as usize] -= 1;
            }
        }
    }

    /// Nodes next to cell `c` other than `a` and `b` (the clearance count).
    fn near_others(&self, inst: &Inst, c: u32, a: usize, b: usize) -> u32 {
        let mut k = self.near[c as usize] as u32;
        for u in [a, b] {
            let uc = self.node_cell[u];
            if uc != NONE && inst.adjacent(c, uc) {
                k -= 1;
            }
        }
        k
    }

    /// Path cells of segments other than `e` beside cell `c` (4-neighbours),
    /// when `c` is not next to an end of `e`.
    fn beside(&self, inst: &Inst, c: u32, e: u32, a: usize, b: usize) -> u32 {
        for u in [a, b] {
            let uc = self.node_cell[u];
            if uc != NONE && inst.adjacent(c, uc) {
                return 0;
            }
        }
        let (x, y) = inst.xy(c);
        [(1, 0), (0, 1), (-1, 0), (0, -1)]
            .iter()
            .filter_map(|&(dx, dy)| inst.cell(x + dx, y + dy))
            .filter(|&nb| {
                let f = self.cell_seg[nb as usize];
                f != NONE && f != e
            })
            .count() as u32
    }

    /// Path cells next to cell `c` (for a node placed there).
    fn near_paths(&self, inst: &Inst, c: u32) -> u32 {
        inst.around(c)
            .filter(|&nb| self.cell_seg[nb as usize] != NONE)
            .count() as u32
    }

    /// The square and the direction of a diagonal step from `c` along `d`.
    fn square(inst: &Inst, c: u32, d: u8) -> Option<usize> {
        if d % 2 == 0 {
            return None;
        }
        let (x, y) = inst.xy(c);
        let (nx, ny) = (x + DX[d as usize], y + DY[d as usize]);
        Some((y.min(ny) * inst.w + x.min(nx)) as usize)
    }

    fn commit(&mut self, inst: &Inst, e: u32, cells: Vec<u32>) {
        let (a, b) = inst.ends[e as usize];
        let (a, b) = (a as usize, b as usize);
        if self.node_cell[a] == NONE {
            self.place(inst, a, cells[0]);
        }
        if self.node_cell[b] == NONE {
            self.place(inst, b, cells[cells.len() - 1]);
        }
        debug_assert_eq!(self.node_cell[a], cells[0]);
        debug_assert_eq!(self.node_cell[b], cells[cells.len() - 1]);
        for &c in &cells[1..cells.len() - 1] {
            debug_assert!(self.free(c));
            self.cell_seg[c as usize] = e;
        }
        for w in cells.windows(2) {
            let d = step_dir(inst, w[0], w[1]);
            if let Some(sq) = Self::square(inst, w[0], d) {
                debug_assert!(!self.diag[sq]);
                self.diag[sq] = true;
            }
        }
        let first = step_dir(inst, cells[0], cells[1]);
        let last = step_dir(inst, cells[cells.len() - 1], cells[cells.len() - 2]);
        debug_assert_eq!(self.port[a][first as usize], NONE);
        debug_assert_eq!(self.port[b][last as usize], NONE);
        self.port[a][first as usize] = e;
        self.port[b][last as usize] = e;
        self.path[e as usize] = cells;
    }

    fn rip(&mut self, inst: &Inst, e: u32) {
        let cells = std::mem::take(&mut self.path[e as usize]);
        if cells.is_empty() {
            return;
        }
        for &c in &cells[1..cells.len() - 1] {
            self.cell_seg[c as usize] = NONE;
        }
        for w in cells.windows(2) {
            if let Some(sq) = Self::square(inst, w[0], step_dir(inst, w[0], w[1])) {
                self.diag[sq] = false;
            }
        }
        let (a, b) = inst.ends[e as usize];
        for u in [a as usize, b as usize] {
            for p in self.port[u].iter_mut() {
                if *p == e {
                    *p = NONE;
                }
            }
        }
    }

    /// Allowed ports for segment `e` at node `u` and their cost (step R2).
    fn port_options(&self, inst: &Inst, u: usize, e: u32) -> [Option<f64>; 8] {
        let mut out = [None; 8];
        let ring = &inst.ring[u];
        let k = ring.len();
        let i = ring
            .iter()
            .position(|&x| x == e)
            .expect("segment at its node");
        let sec = inst.sec[e as usize][inst.end_of(e, u)];
        let assigned: Vec<Option<u8>> = ring
            .iter()
            .map(|&f| if f == e { None } else { self.port_of(u, f) })
            .collect();
        // Nearest assigned neighbours in the cyclic order, and how many
        // unassigned segments lie between.
        let mut gap = None;
        for s in 1..k {
            let j = (i + k - s) % k;
            if let Some(pp) = assigned[j] {
                let before = s - 1;
                for t in 1..k {
                    let jj = (i + t) % k;
                    if let Some(ps) = assigned[jj] {
                        gap = Some((pp, before, ps, t - 1, j == jj));
                        break;
                    }
                }
                break;
            }
        }
        for p in 0..8u8 {
            if self.port[u][p as usize] != NONE {
                continue;
            }
            let dev = cyc(p, sec);
            if dev > inst.slack {
                continue;
            }
            if let Some((pp, m1, ps, m2, same)) = gap {
                let d = |a: u8, b: u8| (b as i32 - a as i32).rem_euclid(8) as usize;
                let total = if same { 8 } else { d(pp, ps) };
                let (d1, d2) = (d(pp, p), d(p, ps));
                if d1 == 0 || d2 == 0 || d1 + d2 != total || d1 < m1 + 1 || d2 < m2 + 1 {
                    continue;
                }
            }
            let mut c = inst.o.w_sector * dev as f64;
            for (j, &f) in ring.iter().enumerate() {
                if let Some(q) = assigned[j] {
                    c += inst.pair_cost(u, e, p, f, q);
                }
            }
            out[p as usize] = Some(c);
        }
        out
    }

    /// Total cost of the layout (the soft criteria).
    fn total(&self, inst: &Inst) -> f64 {
        let o = &inst.o;
        let mut c = 0.0;
        for (e, cells) in self.path.iter().enumerate() {
            let (a, b) = inst.ends[e];
            if cells.len() > 2 {
                for &x in &cells[1..cells.len() - 1] {
                    c += o.w_clearance * self.near_others(inst, x, a as usize, b as usize) as f64;
                    c += 0.5
                        * o.w_parallel
                        * self.beside(inst, x, e as u32, a as usize, b as usize) as f64;
                }
            }
            let mut last = None;
            for (i, w) in cells.windows(2).enumerate() {
                let d = step_dir(inst, w[0], w[1]);
                c += o.w_length
                    * if d % 2 == 0 {
                        1.0
                    } else {
                        std::f64::consts::SQRT_2
                    };
                if let Some(l) = last {
                    // The bend is at cells[i]; a kink if next to an end.
                    let kink = if i == 1 || i == cells.len() - 2 {
                        o.w_kink
                    } else {
                        0.0
                    };
                    c += (o.w_bend + kink) * cyc(l, d) as f64 * inst.bend_w[e];
                }
                last = Some(d);
            }
        }
        for u in 0..inst.n {
            if self.node_cell[u] != NONE {
                c += inst.disp(u, self.node_cell[u]);
                c += 0.5 * o.w_crowding * self.near[self.node_cell[u] as usize] as f64;
            }
            let ports: Vec<(u32, u8)> = inst.ring[u]
                .iter()
                .filter_map(|&e| self.port_of(u, e).map(|p| (e, p)))
                .collect();
            for (i, &(e, p)) in ports.iter().enumerate() {
                c += o.w_sector * cyc(p, inst.sec[e as usize][inst.end_of(e, u)]) as f64;
                for &(f, q) in &ports[i + 1..] {
                    c += inst.pair_cost(u, e, p, f, q);
                }
            }
        }
        c
    }
}

/// Direction of a unit step between neighbouring cells.
fn step_dir(inst: &Inst, a: u32, b: u32) -> u8 {
    let (x0, y0) = inst.xy(a);
    let (x1, y1) = inst.xy(b);
    let (dx, dy) = (x1 - x0, y1 - y0);
    (0..8)
        .find(|&d| DX[d] == dx && DY[d] == dy)
        .expect("neighbouring cells") as u8
}

/// A queue entry: smallest `(cost, state)` first.
#[derive(PartialEq)]
struct Item {
    cost: f64,
    s: u32,
}

impl Eq for Item {}

impl Ord for Item {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.total_cmp(&self.cost).then(other.s.cmp(&self.s))
    }
}

impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Search buffers, reused across searches (stamped, never cleared).
struct Buf {
    dist: Vec<f64>,
    prev: Vec<u32>,
    seen: Vec<u32>,
    stamp: u32,
    tseen: Vec<u32>,
    tcost: Vec<f64>,
    heap: BinaryHeap<Item>,
}

impl Buf {
    fn new(cells: usize) -> Buf {
        Buf {
            dist: vec![0.0; cells * 24],
            prev: vec![NONE; cells * 24],
            seen: vec![0; cells * 24],
            stamp: 0,
            tseen: vec![0; cells],
            tcost: vec![0.0; cells],
            heap: BinaryHeap::new(),
        }
    }
}

/// A rectangle of cells, inclusive.
#[derive(Clone, Copy)]
struct Rect {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

/// Free cells near the target of an unplaced node, with their cost.
fn candidates(inst: &Inst, st: &State, u: usize) -> Vec<(u32, f64)> {
    let t = inst.target[u];
    let (cx, cy) = ((t[0] + 0.5).floor() as i32, (t[1] + 0.5).floor() as i32);
    for r in [inst.o.radius, 2 * inst.o.radius, 4 * inst.o.radius] {
        let mut out = Vec::new();
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                if (x - cx) * (x - cx) + (y - cy) * (y - cy) > r * r {
                    continue;
                }
                if let Some(c) = inst.cell(x, y) {
                    if st.free(c) {
                        let crowd = inst.o.w_crowding * st.near[c as usize] as f64
                            + inst.o.w_clearance * st.near_paths(inst, c) as f64;
                        out.push((c, inst.disp(u, c) + crowd));
                    }
                }
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    Vec::new()
}

/// Step R2: the best path for segment `e`, as cells from `a` to `b`.
fn route(inst: &Inst, st: &State, e: u32, window: bool, buf: &mut Buf) -> Option<Vec<u32>> {
    let (a, b) = inst.ends[e as usize];
    let (a, b) = (a as usize, b as usize);
    // Search from the placed end, if one is.
    let (s, t) = if st.node_cell[a] == NONE && st.node_cell[b] != NONE {
        (b, a)
    } else {
        (a, b)
    };
    let sources: Vec<(u32, f64)> = if st.node_cell[s] != NONE {
        vec![(st.node_cell[s], 0.0)]
    } else {
        candidates(inst, st, s)
    };
    let targets: Vec<(u32, f64)> = if st.node_cell[t] != NONE {
        vec![(st.node_cell[t], 0.0)]
    } else {
        candidates(inst, st, t)
    };
    if sources.is_empty() || targets.is_empty() {
        return None;
    }
    let s_opts = st.port_options(inst, s, e);
    let t_opts = st.port_options(inst, t, e);

    let rect = if window {
        let (mut r, mut first) = (
            Rect {
                x0: 0,
                y0: 0,
                x1: 0,
                y1: 0,
            },
            true,
        );
        for &(c, _) in sources.iter().chain(&targets) {
            let (x, y) = inst.xy(c);
            if first {
                r = Rect {
                    x0: x,
                    y0: y,
                    x1: x,
                    y1: y,
                };
                first = false;
            }
            r = Rect {
                x0: r.x0.min(x),
                y0: r.y0.min(y),
                x1: r.x1.max(x),
                y1: r.y1.max(y),
            };
        }
        let m = 4 + (r.x1 - r.x0).max(r.y1 - r.y0) / 2;
        Rect {
            x0: r.x0 - m,
            y0: r.y0 - m,
            x1: r.x1 + m,
            y1: r.y1 + m,
        }
    } else {
        Rect {
            x0: 0,
            y0: 0,
            x1: inst.w - 1,
            y1: inst.h - 1,
        }
    };

    buf.stamp += 1;
    let stamp = buf.stamp;
    for &(c, cost) in &targets {
        buf.tseen[c as usize] = stamp;
        buf.tcost[c as usize] = cost;
    }
    let is_target = |buf: &Buf, c: u32| buf.tseen[c as usize] == stamp;
    buf.heap.clear();
    let o = &inst.o;
    // Best arrival: (cost, last state or NONE, source cell, last dir, target cell).
    let mut best: Option<(f64, u32, u32, u8, u32)> = None;

    // A move from `c` along `d`: the next cell if allowed.
    let step = |c: u32, d: u8| -> Option<u32> {
        let (x, y) = inst.xy(c);
        let (nx, ny) = (x + DX[d as usize], y + DY[d as usize]);
        if nx < rect.x0 || ny < rect.y0 || nx > rect.x1 || ny > rect.y1 {
            return None;
        }
        let nc = inst.cell(nx, ny)?;
        if let Some(sq) = State::square(inst, c, d) {
            if st.diag[sq] {
                return None;
            }
        }
        Some(nc)
    };
    let len = |d: u8| {
        o.w_length
            * if d % 2 == 0 {
                1.0
            } else {
                std::f64::consts::SQRT_2
            }
    };

    for &(sc, sc_cost) in &sources {
        for p in 0..8u8 {
            let Some(pc) = s_opts[p as usize] else {
                continue;
            };
            let Some(nc) = step(sc, p) else { continue };
            let cost = sc_cost + pc + len(p);
            if is_target(buf, nc) && nc != sc {
                if let Some(tc) = t_opts[((p + 4) % 8) as usize] {
                    let total = cost + tc + buf.tcost[nc as usize];
                    if best.is_none_or(|bst| total < bst.0) {
                        best = Some((total, NONE, sc, p, nc));
                    }
                }
            }
            if st.free(nc) {
                let cost = cost
                    + o.w_clearance * st.near_others(inst, nc, a, b) as f64
                    + o.w_parallel * st.beside(inst, nc, e, a, b) as f64;
                let state = (nc * 8 + p as u32) * 3;
                let fresh = buf.seen[state as usize] != stamp;
                if fresh || cost < buf.dist[state as usize] {
                    buf.seen[state as usize] = stamp;
                    buf.dist[state as usize] = cost;
                    buf.prev[state as usize] = NONE;
                    buf.heap.push(Item { cost, s: state });
                }
            }
        }
    }

    while let Some(Item { cost, s: state }) = buf.heap.pop() {
        if cost > buf.dist[state as usize] {
            continue;
        }
        if best.is_some_and(|bst| cost >= bst.0) {
            break;
        }
        let c = state / 24;
        let d = ((state / 3) % 8) as u8;
        let bends = state % 3;
        for nd in 0..8u8 {
            let turn = cyc(d, nd);
            if turn >= 3 {
                continue;
            }
            let nb = bends + (turn > 0) as u32;
            if nb > 2 {
                continue;
            }
            let Some(nc) = step(c, nd) else { continue };
            // A bend at `c` is a kink when `c` is next to the source (first
            // interior cell) or to the target (the move arrives).
            let first = buf.prev[state as usize] == NONE;
            let bend_w = o.w_bend * turn as f64 * inst.bend_w[e as usize];
            let kink_w = o.w_kink * turn as f64 * inst.bend_w[e as usize];
            let c2 = cost + len(nd) + bend_w + if first { kink_w } else { 0.0 };
            if is_target(buf, nc) {
                if let Some(tc) = t_opts[((nd + 4) % 8) as usize] {
                    let total = c2 + tc + buf.tcost[nc as usize] + if first { 0.0 } else { kink_w };
                    if best.is_none_or(|bst| total < bst.0) {
                        best = Some((total, state, NONE, nd, nc));
                    }
                }
            }
            if st.free(nc) {
                let c2 = c2
                    + o.w_clearance * st.near_others(inst, nc, a, b) as f64
                    + o.w_parallel * st.beside(inst, nc, e, a, b) as f64;
                let ns = (nc * 8 + nd as u32) * 3 + nb;
                let fresh = buf.seen[ns as usize] != stamp;
                if fresh || c2 < buf.dist[ns as usize] {
                    buf.seen[ns as usize] = stamp;
                    buf.dist[ns as usize] = c2;
                    buf.prev[ns as usize] = state;
                    buf.heap.push(Item { cost: c2, s: ns });
                }
            }
        }
    }

    let (_, last, src, _, tc) = best?;
    let mut cells = vec![tc];
    let mut cur = last;
    let mut first_state = NONE;
    while cur != NONE {
        cells.push(cur / 24);
        first_state = cur;
        cur = buf.prev[cur as usize];
    }
    let start = if first_state == NONE {
        src
    } else {
        let c = first_state / 24;
        let d = ((first_state / 3) % 8) as usize;
        let (x, y) = inst.xy(c);
        inst.cell(x - DX[d], y - DY[d])
            .expect("source inside the grid")
    };
    cells.push(start);
    cells.reverse(); // from s to t
    if s != a {
        cells.reverse();
    }
    Some(cells)
}

fn route_any(inst: &Inst, st: &State, e: u32, buf: &mut Buf) -> Option<Vec<u32>> {
    route(inst, st, e, true, buf).or_else(|| route(inst, st, e, false, buf))
}

/// Steps R1–R2 with the given boosts; `Err(e)` names the segment that failed.
fn greedy(inst: &Inst, boost: &[u32], first: u32, buf: &mut Buf) -> Result<State, u32> {
    let m = inst.ends.len();
    let mut st = State::new(inst);
    let mut done = vec![false; m];
    for step in 0..m {
        let mut pick = NONE;
        let mut key = (0u32, false, f64::NEG_INFINITY);
        for e in 0..m {
            if done[e] {
                continue;
            }
            let (a, b) = inst.ends[e];
            let touch = st.node_cell[a as usize] != NONE || st.node_cell[b as usize] != NONE;
            let k = (boost[e], touch, inst.bend_w[e]);
            let better = pick == NONE
                || k.0 > key.0
                || (k.0 == key.0 && (k.1 && !key.1 || (k.1 == key.1 && k.2 > key.2)));
            if better {
                pick = e as u32;
                key = k;
            }
        }
        // The seed goes first, unless a failed segment is boosted.
        if step == 0 && first != NONE && boost[first as usize] >= key.0 {
            pick = first;
        }
        let cells = route_any(inst, &st, pick, buf).ok_or(pick)?;
        st.commit(inst, pick, cells);
        done[pick as usize] = true;
    }
    Ok(st)
}

/// Step L1, the alignment candidates of node `u` (now at `at`): cells
/// from which the heaviest segment at `u` can be one straight piece (the
/// cell nearest to `at` on each of the eight rays from its other end), and
/// cells where the two segments of each of the two heaviest pairs at `u`
/// can both be straight pieces (crossings of the rays from their other
/// ends). Only cells within `2 · move_radius` of `at` are kept.
fn aligned(inst: &Inst, st: &State, u: usize, at: (i32, i32)) -> Vec<(i32, i32)> {
    let reach = 2 * inst.o.move_radius.max(1);
    let near = |c: (i32, i32)| (c.0 - at.0).abs().max((c.1 - at.1).abs()) <= reach;
    let other = |e: u32| {
        let (a, b) = inst.ends[e as usize];
        let v = if a as usize == u { b } else { a } as usize;
        let c = st.node_cell[v];
        (c != NONE).then(|| inst.xy(c))
    };
    let mut out = Vec::new();
    // The heaviest segment alone.
    let heavy = inst.ring[u]
        .iter()
        .copied()
        .filter(|&e| other(e).is_some())
        .max_by(|&e, &f| {
            inst.bend_w[e as usize]
                .total_cmp(&inst.bend_w[f as usize])
                .then(f.cmp(&e))
        });
    if let Some(e) = heavy {
        let v = other(e).expect("placed");
        for d in 0..8 {
            let (dx, dy) = (DX[d], DY[d]);
            let dot = (at.0 - v.0) * dx + (at.1 - v.1) * dy;
            let len2 = dx * dx + dy * dy;
            let s = ((2 * dot + len2) / (2 * len2)).max(1);
            let c = (v.0 + s * dx, v.1 + s * dy);
            if near(c) {
                out.push(c);
            }
        }
    }
    // The two heaviest pairs.
    let mut pairs: Vec<(u32, u32, f64)> = inst.pair_w[u].clone();
    pairs.sort_by(|p, q| q.2.total_cmp(&p.2).then((p.0, p.1).cmp(&(q.0, q.1))));
    for &(e, f, w) in pairs.iter().take(2) {
        let (Some(v), Some(z)) = (other(e), other(f)) else {
            continue;
        };
        if w <= 0.0 {
            continue;
        }
        let (rx, ry) = (z.0 - v.0, z.1 - v.1);
        for a in 0..8 {
            for b in 0..8 {
                // v + s·Da = z + t·Db, s, t ≥ 1.
                let det = DX[b] * DY[a] - DX[a] * DY[b];
                if det == 0 {
                    continue;
                }
                let sn = DX[b] * ry - DY[b] * rx;
                let tn = DX[a] * ry - DY[a] * rx;
                if sn % det != 0 || tn % det != 0 {
                    continue;
                }
                let (s, t) = (sn / det, tn / det);
                if s >= 1 && t >= 1 {
                    let c = (v.0 + s * DX[a], v.1 + s * DY[a]);
                    if near(c) {
                        out.push(c);
                    }
                }
            }
        }
    }
    out
}

/// Step L1. `chain_cost(st, e)` is the cost of setting the inner nodes of
/// routed segment `e` along its path (step C3; 0 without inner nodes); it
/// is added to the total, so that a move also weighs the chains it bends
/// or stretches.
fn improve(inst: &Inst, st: &mut State, buf: &mut Buf, chain_cost: &dyn Fn(&State, u32) -> f64) {
    let all = |s: &State| {
        (0..inst.ends.len() as u32)
            .map(|e| chain_cost(s, e))
            .sum::<f64>()
    };
    let mut current = st.total(inst) + all(st);
    for _ in 0..inst.o.improve_rounds {
        let mut changed = false;
        for u in 0..inst.n {
            if inst.ring[u].is_empty() || st.node_cell[u] == NONE {
                continue;
            }
            let (x, y) = inst.xy(st.node_cell[u]);
            let mut segs = inst.ring[u].clone();
            segs.sort_by(|&p, &q| {
                inst.bend_w[q as usize]
                    .total_cmp(&inst.bend_w[p as usize])
                    .then(p.cmp(&q))
            });
            // The chains of the other segments do not change.
            let rest =
                current - st.total(inst) - segs.iter().map(|&e| chain_cost(st, e)).sum::<f64>();
            let mut best: Option<(f64, State)> = None;
            // Candidates: stay, the cells within `move_radius` (by ring),
            // and the cell nearest to the target.
            let r = inst.o.move_radius.max(0);
            let mut cands: Vec<(i32, i32)> = vec![(x, y)];
            for ring in 1..=r {
                for dy in -ring..=ring {
                    for dx in -ring..=ring {
                        if dx.abs().max(dy.abs()) == ring {
                            cands.push((x + dx, y + dy));
                        }
                    }
                }
            }
            let t = inst.target[u];
            cands.push(((t[0] + 0.5).floor() as i32, (t[1] + 0.5).floor() as i32));
            cands.extend(aligned(inst, st, u, (x, y)));
            // The layout without `u` and its segments, cloned per candidate.
            let mut base = st.clone();
            for &e in &segs {
                base.rip(inst, e);
            }
            base.unplace(inst, u);
            for (k, &(nx, ny)) in cands.iter().enumerate() {
                let Some(nc) = inst.cell(nx, ny) else {
                    continue;
                };
                if k > 0 && (!base.free(nc) || cands[..k].contains(&(nx, ny))) {
                    continue;
                }
                let mut t = base.clone();
                t.place(inst, u, nc);
                let mut ok = true;
                for &e in &segs {
                    match route(inst, &t, e, true, buf) {
                        Some(cells) => t.commit(inst, e, cells),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    continue;
                }
                let c = t.total(inst) + rest + segs.iter().map(|&e| chain_cost(&t, e)).sum::<f64>();
                if best.as_ref().is_none_or(|b| c < b.0) {
                    best = Some((c, t));
                }
            }
            if let Some((c, t)) = best {
                if c < current - 1e-9 * current.abs().max(1.0) {
                    *st = t;
                    current = c;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

/// Weighted ranks of the values in `[0, 1]`: a node takes room `w[i]` on
/// the axis and sits at the middle of its room; equal values share the
/// middle of their joint room. With equal weights, the mean ranks over
/// `n − 1`.
fn ranks(v: &[f64], w: &[f64]) -> Vec<f64> {
    let n = v.len();
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&i, &j| v[i].total_cmp(&v[j]).then(i.cmp(&j)));
    let mut r = vec![0.0; n];
    let (mut i, mut start) = (0, 0.0);
    while i < n {
        let mut j = i;
        let mut room = w[idx[i]];
        while j + 1 < n && v[idx[j + 1]] == v[idx[i]] {
            j += 1;
            room += w[idx[j]];
        }
        for &k in &idx[i..=j] {
            r[k] = start + room / 2.0;
        }
        start += room;
        i = j + 1;
    }
    if n > 1 {
        let (lo, hi) = (r[idx[0]], r[idx[n - 1]]);
        for x in &mut r {
            *x = if hi > lo { (*x - lo) / (hi - lo) } else { 0.0 };
        }
    } else if n == 1 {
        r[0] = 0.0;
    }
    r
}

/// Step G2, second part: open the dense areas, after the proximity stress
/// of Gansner and Hu (PRISM, 2010). Two nodes `i`, `j` want to be at least
/// `ell · (ρ_i + ρ_j) / 2` apart. Each round takes the proximity pairs (the
/// `NEAR` nearest neighbours of every node, at the current positions) and
/// the segments, asks each to stretch towards the distance it wants by a
/// factor between 1 and `STRETCH`, and minimizes the stress
/// `Σ k w (|x_i − x_j| − d_ij)²`, `w = d_ij⁻²`, by localized majorization
/// (Gauss–Seidel in index order, `SWEEPS` sweeps). A proximity pair pulls
/// along its current direction (`k = 1`); a segment along its direction in
/// `pos` (`k = SEGMENT`), so it does not turn. Rounds stop when no
/// proximity pair is too close, or after `rounds`. Only near pairs pull, so
/// a dense cluster swells and pushes its surroundings while far areas keep
/// their shape.
fn open_up(
    pos: &[[f64; 2]],
    ends: &[(u32, u32)],
    rho: &[f64],
    ell: f64,
    rounds: usize,
) -> Vec<[f64; 2]> {
    const NEAR: usize = 6;
    const STRETCH: f64 = 1.5;
    const SWEEPS: usize = 30;
    const SEGMENT: f64 = 4.0;
    let n = pos.len();
    let mut x = pos.to_vec();
    if n < 2 || ell <= 0.0 || !ell.is_finite() {
        return x;
    }
    let want = |i: usize, j: usize| ell * (rho[i] + rho[j]) / 2.0;
    for _ in 0..rounds {
        // Proximity pairs (i < j), sorted and without repeats.
        let mut pairs: Vec<(u32, u32)> = Vec::new();
        let mut tight = false;
        for i in 0..n {
            let mut near: Vec<(f64, usize)> = (0..n)
                .filter(|&j| j != i)
                .map(|j| (dist(x[i], x[j]), j))
                .collect();
            near.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)));
            for &(d, j) in near.iter().take(NEAR) {
                pairs.push((i.min(j) as u32, i.max(j) as u32));
                tight |= d < want(i, j) * (1.0 - 1e-3);
            }
        }
        if !tight {
            break;
        }
        pairs.sort_unstable();
        pairs.dedup();
        // Per node: (other, wanted distance, weight factor, fixed direction).
        let mut adj: Vec<Vec<(usize, f64, f64, bool)>> = vec![Vec::new(); n];
        for &(i, j) in &pairs {
            let (i, j) = (i as usize, j as usize);
            let cur = dist(x[i], x[j]);
            let d = if cur > 0.0 {
                cur * (want(i, j) / cur).clamp(1.0, STRETCH)
            } else {
                want(i, j)
            };
            adj[i].push((j, d, 1.0, false));
            adj[j].push((i, d, 1.0, false));
        }
        // Segments keep their geographic direction (the sectors of H6).
        for &(a, b) in ends {
            let (i, j) = (a as usize, b as usize);
            if i == j || dist(pos[i], pos[j]) <= 0.0 {
                continue;
            }
            let cur = dist(x[i], x[j]).max(dist(pos[i], pos[j]));
            let d = cur * (want(i, j) / cur).clamp(1.0, STRETCH);
            adj[i].push((j, d, SEGMENT, true));
            adj[j].push((i, d, SEGMENT, true));
        }
        for _ in 0..SWEEPS {
            for i in 0..n {
                if adj[i].is_empty() {
                    continue;
                }
                let (mut sx, mut sy, mut sw) = (0.0, 0.0, 0.0);
                for &(j, d, k, fixed) in &adj[i] {
                    let w = k / (d * d);
                    let (a, b) = if fixed {
                        (pos[i], pos[j])
                    } else {
                        (x[i], x[j])
                    };
                    let (mut ux, mut uy) = (a[0] - b[0], a[1] - b[1]);
                    let mut l = (ux * ux + uy * uy).sqrt();
                    if l <= 1e-12 * ell {
                        // Coincident: part along the original difference, or by index.
                        (ux, uy) = (pos[i][0] - pos[j][0], pos[i][1] - pos[j][1]);
                        l = (ux * ux + uy * uy).sqrt();
                        if l <= 0.0 {
                            (ux, uy, l) = (if i < j { -1.0 } else { 1.0 }, 0.0, 1.0);
                        }
                    }
                    sx += w * (x[j][0] + d * ux / l);
                    sy += w * (x[j][1] + d * uy / l);
                    sw += w;
                }
                x[i] = [sx / sw, sy / sw];
            }
        }
    }
    x
}

/// Step G2, first part: shorten the long bridges. A segment whose removal
/// disconnects its component is a bridge; when it is longer than `cap`
/// times the 90th percentile of the segment lengths, the smaller side is
/// translated towards the other along the segment, until the length is
/// `√(L · T)` (`T` the threshold). Translations keep every direction, so
/// the sectors are those of the geography; they commute, so the order of
/// the bridges does not matter. `cap ≤ 0` (or not finite) leaves the
/// positions as they are.
fn shorten_bridges(geo: &[[f64; 2]], ends: &[(u32, u32)], cap: f64) -> Vec<[f64; 2]> {
    let n = geo.len();
    let mut out = geo.to_vec();
    if ends.is_empty() || !cap.is_finite() || cap <= 0.0 {
        return out;
    }
    let len = |e: usize| dist(geo[ends[e].0 as usize], geo[ends[e].1 as usize]);
    let mut lengths: Vec<f64> = (0..ends.len()).map(len).collect();
    lengths.sort_by(f64::total_cmp);
    let threshold = cap * lengths[(lengths.len() - 1) * 9 / 10];
    if threshold <= 0.0 {
        return out;
    }
    let mut adj: Vec<Vec<(u32, u32)>> = vec![Vec::new(); n];
    for (e, &(a, b)) in ends.iter().enumerate() {
        adj[a as usize].push((b, e as u32));
        adj[b as usize].push((a, e as u32));
    }
    // Iterative depth-first search: entry time, low link, exit time, the
    // tree edge to the parent, and the component root.
    let (mut tin, mut low, mut tout) = (vec![NONE; n], vec![0u32; n], vec![0u32; n]);
    let mut up = vec![NONE; n];
    let mut root = vec![0usize; n];
    let mut timer = 0u32;
    for r in 0..n {
        if tin[r] != NONE {
            continue;
        }
        let mut stack: Vec<(usize, usize)> = vec![(r, 0)];
        tin[r] = timer;
        low[r] = timer;
        timer += 1;
        root[r] = r;
        while let Some(&mut (u, ref mut next)) = stack.last_mut() {
            if *next < adj[u].len() {
                let (v, e) = adj[u][*next];
                *next += 1;
                let v = v as usize;
                if e == up[u] {
                    continue;
                }
                if tin[v] == NONE {
                    tin[v] = timer;
                    low[v] = timer;
                    timer += 1;
                    up[v] = e;
                    root[v] = r;
                    stack.push((v, 0));
                } else {
                    low[u] = low[u].min(tin[v]);
                }
            } else {
                stack.pop();
                tout[u] = timer;
                if let Some(&(p, _)) = stack.last() {
                    low[p] = low[p].min(low[u]);
                }
            }
        }
    }
    let size = |c: usize| (tout[c] - tin[c]) as usize;
    let comp = |r: usize| (tout[r] - tin[r]) as usize;
    let mut shift = vec![[0.0f64; 2]; n];
    for c in 0..n {
        if up[c] == NONE || low[c] < tin[c] {
            continue;
        }
        let e = up[c] as usize;
        let l = len(e);
        if l <= threshold {
            continue;
        }
        let p = if ends[e].0 as usize == c {
            ends[e].1
        } else {
            ends[e].0
        } as usize;
        let k = (l - (threshold * (l * threshold).sqrt()).sqrt()) / l;
        let toward = [(geo[p][0] - geo[c][0]) * k, (geo[p][1] - geo[c][1]) * k];
        // The subtree of `c` moves towards `p` when it is the smaller side;
        // otherwise the rest of the component moves towards `c`.
        let inside = size(c) * 2 <= comp(root[c]);
        for w in 0..n {
            if root[w] != root[c] {
                continue;
            }
            let sub = tin[c] <= tin[w] && tin[w] < tout[c];
            if sub == inside {
                let sgn = if inside { 1.0 } else { -1.0 };
                shift[w][0] += sgn * toward[0];
                shift[w][1] += sgn * toward[1];
            }
        }
    }
    for (p, s) in out.iter_mut().zip(&shift) {
        p[0] += s[0];
        p[1] += s[1];
    }
    out
}

/// The targets of step G2 (in units of `unit`, from 0), with the frame
/// they were scaled from.
struct Targets {
    norm: Vec<[f64; 2]>,
    span: [f64; 2],
    unit: f64,
    lo: [f64; 2],
    /// The least distance wanted between two nodes (0: no opening).
    ell: f64,
}

/// Steps G2 (b) and (c) on the positions `shrunk` of (a).
fn targets(
    shrunk: &[[f64; 2]],
    ends: &[(u32, u32)],
    room: &[f64],
    spacing: f64,
    spread: f64,
) -> Targets {
    let n = shrunk.len();
    let frame = |p: &[[f64; 2]]| {
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for q in p {
            for k in 0..2 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        (lo, [hi[0] - lo[0], hi[1] - lo[1]])
    };
    let (_, span) = frame(shrunk);
    let big = span[0].max(span[1]);
    let unit = if big > 0.0 { big } else { 1.0 };
    let mean_room = room.iter().sum::<f64>() / n as f64;
    let rho: Vec<f64> = room.iter().map(|r| (r / mean_room).sqrt()).collect();
    let ell = spacing * (span[0].max(unit * 1e-3) * span[1].max(unit * 1e-3) / n as f64).sqrt();
    let opened = open_up(shrunk, ends, &rho, ell, OPEN_ROUNDS);
    let (lo, span) = frame(&opened);
    let big = span[0].max(span[1]);
    let unit = if big > 0.0 { big } else { 1.0 };
    let xs: Vec<f64> = opened.iter().map(|p| p[0]).collect();
    let ys: Vec<f64> = opened.iter().map(|p| p[1]).collect();
    let (rx, ry) = (ranks(&xs, room), ranks(&ys, room));
    let norm = (0..n)
        .map(|i| {
            let g = [(xs[i] - lo[0]) / unit, (ys[i] - lo[1]) / unit];
            let r = [rx[i] * span[0] / unit, ry[i] * span[1] / unit];
            [
                (1.0 - spread) * g[0] + spread * r[0],
                (1.0 - spread) * g[1] + spread * r[1],
            ]
        })
        .collect();
    Targets {
        norm,
        span,
        unit,
        lo,
        ell,
    }
}

/// Redraw a geographic spec as an octilinear one: same nodes, segments,
/// flows and classes; only `nodes[].pos` and `segments[].path` change, and
/// `boundary` is emptied (it is not deformed). `Err` when no valid layout
/// was found (or the input is infeasible, H5): the caller keeps the
/// geographic one. `turns` index `spec.nodes`, as [`crate::flowmodel::turns`]
/// does when the nodes are the places.
pub fn schematize(
    spec: &FlowSpec,
    turns: &[Turn],
    opts: &SchematicOptions,
) -> Result<FlowSpec, Error> {
    let n = spec.nodes.len();
    // S0.
    for (k, s) in spec.segments.iter().enumerate() {
        if s.a as usize >= n || s.b as usize >= n {
            return Err(Error(format!(
                "schematic: segment {k} has an end out of range"
            )));
        }
        if s.a == s.b {
            return Err(Error(format!("schematic: segment {k} is a loop")));
        }
        let (p, q) = (spec.nodes[s.a as usize].geo, spec.nodes[s.b as usize].geo);
        if sector(q[0] - p[0], q[1] - p[1]).is_none() {
            return Err(Error(format!(
                "schematic: segment {k} joins two nodes at the same geographic position (or not finite)"
            )));
        }
    }
    let ring = geo_rings(spec);
    if let Some(u) = (0..n).find(|&u| ring[u].len() > MAX_DEGREE) {
        return Err(Error(format!(
            "schematic: node {} has degree {} > {MAX_DEGREE}; an octilinear layout is impossible",
            spec.nodes[u].id,
            ring[u].len()
        )));
    }
    if !(0.0..=1.0).contains(&opts.spread)
        || opts.cells_per_node.is_nan()
        || opts.cells_per_node < 1.0
        || opts.radius < 1
    {
        return Err(Error("schematic: invalid options".into()));
    }
    if n == 0 {
        let mut out = spec.clone();
        out.boundary.clear();
        return Ok(out);
    }

    // G1.
    let ends: Vec<(u32, u32)> = spec.segments.iter().map(|s| (s.a, s.b)).collect();
    let fmax = spec
        .segments
        .iter()
        .map(|s| s.flow_ab + s.flow_ba)
        .fold(0.0, f64::max);
    let bend_w: Vec<f64> = spec
        .segments
        .iter()
        .map(|s| {
            1.0 + opts.w_bend_flow
                * if fmax > 0.0 {
                    (s.flow_ab + s.flow_ba) / fmax
                } else {
                    0.0
                }
        })
        .collect();
    let sec: Vec<[u8; 2]> = spec
        .segments
        .iter()
        .map(|s| {
            let (p, q) = (spec.nodes[s.a as usize].geo, spec.nodes[s.b as usize].geo);
            [
                sector(q[0] - p[0], q[1] - p[1]).unwrap_or(0),
                sector(p[0] - q[0], p[1] - q[1]).unwrap_or(0),
            ]
        })
        .collect();
    let mut by_ends: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for (k, s) in spec.segments.iter().enumerate().rev() {
        by_ends.insert((s.a.min(s.b), s.a.max(s.b)), k as u32);
    }
    let tmax = turns.iter().map(|t| t.flow).fold(0.0, f64::max);
    let mut pair_w: Vec<Vec<(u32, u32, f64)>> = vec![Vec::new(); n];
    for t in turns {
        let (u, a, b) = (t.node, t.a, t.b);
        if u as usize >= n || t.flow.is_nan() || t.flow <= 0.0 || tmax <= 0.0 {
            continue;
        }
        let (Some(&e), Some(&f)) = (
            by_ends.get(&(u.min(a), u.max(a))),
            by_ends.get(&(u.min(b), u.max(b))),
        ) else {
            continue;
        };
        if e == f {
            continue;
        }
        pair_w[u as usize].push((e.min(f), e.max(f), opts.w_turn * t.flow / tmax));
    }
    for u in 0..n {
        if ring[u].len() == 2 {
            let (e, f) = (ring[u][0].min(ring[u][1]), ring[u][0].max(ring[u][1]));
            pair_w[u].push((e, f, opts.w_straight));
        }
        pair_w[u].sort_by_key(|x| (x.0, x.1));
        let mut merged: Vec<(u32, u32, f64)> = Vec::new();
        for &(e, f, w) in &pair_w[u] {
            match merged.last_mut() {
                Some(l) if l.0 == e && l.1 == f => l.2 += w,
                _ => merged.push((e, f, w)),
            }
        }
        pair_w[u] = merged;
    }

    // G2.
    if !spec
        .nodes
        .iter()
        .all(|v| v.geo[0].is_finite() && v.geo[1].is_finite())
    {
        return Err(Error(
            "schematic: geographic positions must be finite".into(),
        ));
    }
    let geo: Vec<[f64; 2]> = spec.nodes.iter().map(|v| v.geo).collect();
    let d_geo = diagonal(geo.iter().copied());
    let shrunk = shorten_bridges(&geo, &ends, opts.bridge_cap);
    let room: Vec<f64> = (0..n)
        .map(|u| 1.0 + opts.hub_room * ring[u].len() as f64)
        .collect();
    // The opened targets, and the shortened geography if those fail.
    let mut openings = vec![opts.spacing.max(0.0)];
    if openings[0] > 0.0 {
        openings.push(0.0);
    }

    let mut slacks = vec![opts.sector_slack.min(4)];
    if let Some(f) = opts.fallback_slack {
        if f.min(4) > slacks[0] {
            slacks.push(f.min(4));
        }
    }
    // C1: the pre-split anchors of the chains; without contraction, every
    // node is an anchor and every segment its own chain.
    let mut start_anchors = vec![!opts.contract_chains; n];
    chains(spec, &ring, &mut start_anchors, true);
    let mut last_err = String::new();
    for (round, &slack) in slacks.iter().enumerate() {
        for (grow, spacing) in openings
            .iter()
            .flat_map(|&s| [(1.0, s), (1.5, s), (2.25, s)])
        {
            let Targets {
                norm,
                span,
                unit,
                lo,
                ell,
            } = targets(&shrunk, &ends, &room, spacing, opts.spread);
            let big = span[0].max(span[1]);
            // G3.
            let aspect = if big > 0.0 {
                (span[0].min(span[1]) / big).max(0.05)
            } else {
                1.0
            };
            let mut side = (opts.cells_per_node * grow * n as f64 / aspect)
                .sqrt()
                .ceil();
            if ell > 0.0 && opts.steps_per_spacing > 0.0 {
                side = side.max((opts.steps_per_spacing * grow.sqrt() * unit / ell).ceil());
            }
            side = side.min(opts.max_side as f64).max(2.0);
            let need = opts.min_node_gap.max(opts.min_segment) * d_geo;
            if need > 0.0 && big > 0.0 {
                side = side.min((big / need).floor());
            }
            if side < 1.0 {
                return Err(Error(
                    "schematic: min_node_gap / min_segment leave no room for a grid".into(),
                ));
            }
            let pad = opts.radius + 3;
            let ext = |s: f64| (side * s / unit).ceil() as i32;
            let w = ext(span[0]) + 2 * pad + 1;
            let h = ext(span[1]) + 2 * pad + 1;
            if ((w * h) as usize) < n {
                last_err = "grid smaller than the number of nodes".into();
                continue;
            }
            let target: Vec<[f64; 2]> = norm
                .iter()
                .map(|p| [pad as f64 + p[0] * side, pad as f64 + p[1] * side])
                .collect();
            let mut buf = Buf::new((w * h) as usize);
            // The instance without contraction: the objective every layout
            // is measured with, contracted or not (step C3).
            let full = Inst {
                n,
                ends: ends.clone(),
                bend_w: bend_w.clone(),
                ring: ring.clone(),
                sec: sec.clone(),
                pair_w: pair_w.clone(),
                target: target.clone(),
                w,
                h,
                slack,
                o: opts.clone(),
            };
            let mut anchors = start_anchors.clone();
            let mut contraction = chains(spec, &ring, &mut anchors, true);
            let mut attempt = 0;
            loop {
                // C2: the routing graph of the chains.
                let parts = contract_parts(&contraction, &ends, &ring, &sec, &bend_w, &pair_w, n);
                let inst = Inst {
                    n,
                    ends: parts.ends,
                    bend_w: parts.bend_w,
                    ring: parts.ring,
                    sec: parts.sec,
                    pair_w: parts.pair_w,
                    target: target.clone(),
                    w,
                    h,
                    slack,
                    o: opts.clone(),
                };
                let ms = inst.ends.len();
                let mut heavy: Vec<u32> = (0..ms as u32).collect();
                heavy.sort_by(|&p, &q| {
                    inst.bend_w[q as usize]
                        .total_cmp(&inst.bend_w[p as usize])
                        .then(p.cmp(&q))
                });
                let mut boost = vec![0u32; ms];
                let mut best: Option<(f64, State, Expanded)> = None;
                let mut failed: Vec<u32> = Vec::new();
                for start in 0..opts.starts.max(1).min(ms.max(1)) {
                    let first = heavy.get(start).copied().unwrap_or(NONE);
                    for _ in 0..opts.attempts.max(1) {
                        match greedy(&inst, &boost, first, &mut buf) {
                            Ok(mut st) => {
                                let chain_cost = |s: &State, e: u32| {
                                    let chain = &contraction.chains[e as usize];
                                    if chain.inner.is_empty() || s.path[e as usize].is_empty() {
                                        0.0
                                    } else {
                                        place_chain(spec, &inst, chain, &s.path[e as usize])
                                            .map_or(CHAIN_FAIL, |p| p.1)
                                    }
                                };
                                improve(&inst, &mut st, &mut buf, &chain_cost);
                                place_isolated(&inst, &mut st, &contraction.inner)?;
                                match expand(spec, &inst, &st, &contraction) {
                                    Ok(ex) => {
                                        let cost = full_cost(&full, &ex);
                                        if best.as_ref().is_none_or(|b| cost < b.0) {
                                            best = Some((cost, st, ex));
                                        }
                                    }
                                    Err(f) => {
                                        failed.extend(f);
                                        last_err =
                                            "a chain of degree-2 nodes found no placement".into();
                                    }
                                }
                                break;
                            }
                            Err(e) => {
                                boost[e as usize] += 1;
                                let s =
                                    &spec.segments[contraction.chains[e as usize].segs[0] as usize];
                                last_err = format!(
                                    "no path for segment {} ({} – {})",
                                    s.id, spec.nodes[s.a as usize].id, spec.nodes[s.b as usize].id
                                );
                            }
                        }
                    }
                }
                if let Some((cost, _, ex)) = best {
                    let mut eff = opts.clone();
                    eff.sector_slack = slack;
                    eff.spacing = spacing;
                    let layout = Layout {
                        grow,
                        lo,
                        step: unit / side,
                        pad,
                        chains: contraction.contracted(),
                    };
                    let mut out = finish(spec, &inst, &ex, cost, &layout, &eff);
                    if round > 0 {
                        out.meta.warnings.push(format!(
                            "schematic: no layout with ports within {} sector(s) of the geographic direction; relaxed to {slack}",
                            opts.sector_slack
                        ));
                    }
                    let report = check(spec, &out, turns, &eff);
                    if !report.is_valid() {
                        return Err(Error(format!(
                            "schematic: internal check failed ({})",
                            report.summary()
                        )));
                    }
                    return Ok(out);
                }
                // C4: cut the chains that found no placement in the middle and
                // try again; at last, and when no layout at all was found
                // with chains, without any contraction at this grid.
                if contraction.contracted() == 0 {
                    break;
                }
                attempt += 1;
                failed.sort_unstable();
                failed.dedup();
                if attempt < MAX_SPLITS && !failed.is_empty() {
                    for &c in &failed {
                        let inner = &contraction.chains[c as usize].inner;
                        if !inner.is_empty() {
                            anchors[inner[inner.len() / 2] as usize] = true;
                        }
                    }
                } else {
                    anchors = vec![true; n];
                }
                contraction = chains(spec, &ring, &mut anchors, true);
            }
        }
    }
    Err(Error(format!(
        "schematic: no valid layout found; last failure: {last_err}"
    )))
}

// ---------------------------------------------------------------------------
// Degree-2 chains (steps C1–C3).

/// A run of segments whose inner nodes have degree 2, laid out as one
/// segment of the routing (a "super segment") from `a` to `b`.
#[derive(Debug, Clone)]
struct Chain {
    a: u32,
    b: u32,
    /// The inner nodes, in order from `a` (empty: a plain segment).
    inner: Vec<u32>,
    /// The segments of the spec, in order from `a` (one more than `inner`).
    segs: Vec<u32>,
}

/// The routing graph after step C1.
struct Contraction {
    chains: Vec<Chain>,
    /// For each segment of the spec, its chain.
    chain_of: Vec<u32>,
    /// Nodes laid out by step C3, not by the routing.
    inner: Vec<bool>,
}

impl Contraction {
    fn contracted(&self) -> usize {
        self.chains.iter().filter(|c| !c.inner.is_empty()).count()
    }
}

/// Step C1: the maximal chains of nodes of degree 2 that are not anchors.
/// A chain that would close on itself (a loop at one node, or a cycle of
/// degree-2 nodes) gets anchors until it does not: the inner node in the
/// middle (and, for a cycle, its smallest node first). With `presplit`, a
/// chain is also cut at an inner node where its geographic direction has
/// turned more than 90° from the direction at the start of the run (a path
/// of at most three pieces cannot follow it within H6).
fn chains(spec: &FlowSpec, ring: &[Vec<u32>], anchors: &mut [bool], presplit: bool) -> Contraction {
    let n = spec.nodes.len();
    let m = spec.segments.len();
    let other = |k: u32, u: u32| {
        let s = &spec.segments[k as usize];
        if s.a == u { s.b } else { s.a }
    };
    let forward = |k: u32, u: u32| {
        let v = other(k, u);
        let (p, q) = (spec.nodes[u as usize].geo, spec.nodes[v as usize].geo);
        sector(q[0] - p[0], q[1] - p[1]).unwrap_or(0)
    };
    loop {
        let free = |anchors: &[bool], u: u32| ring[u as usize].len() == 2 && !anchors[u as usize];
        let mut chain_of = vec![NONE; m];
        let mut out: Vec<Chain> = Vec::new();
        let mut restart = false;
        for start in 0..n as u32 {
            if free(anchors, start) {
                continue;
            }
            for &k0 in &ring[start as usize] {
                if chain_of[k0 as usize] != NONE {
                    continue;
                }
                let (mut segs, mut inner) = (vec![k0], Vec::new());
                let head = forward(k0, start);
                let (mut cur, mut k) = (other(k0, start), k0);
                while free(anchors, cur) {
                    let next = ring[cur as usize]
                        .iter()
                        .copied()
                        .find(|&x| x != k)
                        .expect("degree 2");
                    if presplit && cyc(head, forward(next, cur)) > 2 {
                        anchors[cur as usize] = true;
                        restart = true;
                        break;
                    }
                    inner.push(cur);
                    segs.push(next);
                    k = next;
                    cur = other(next, cur);
                }
                if restart {
                    break;
                }
                if cur == start && !inner.is_empty() {
                    anchors[inner[inner.len() / 2] as usize] = true;
                    restart = true;
                    break;
                }
                let id = out.len() as u32;
                for &s in &segs {
                    chain_of[s as usize] = id;
                }
                out.push(Chain {
                    a: start,
                    b: cur,
                    inner,
                    segs,
                });
            }
            if restart {
                break;
            }
        }
        if restart {
            continue;
        }
        // Cycles of degree-2 nodes only: anchor their smallest node.
        if let Some(k) = (0..m).find(|&k| chain_of[k] == NONE) {
            let s = &spec.segments[k];
            anchors[s.a.min(s.b) as usize] = true;
            continue;
        }
        // Plain segments keep their own ends, and the chains are in the
        // order of their first segment: without any chain, the routing
        // graph is the spec itself, segment for segment.
        for c in out.iter_mut() {
            if c.inner.is_empty() {
                let s = &spec.segments[c.segs[0] as usize];
                (c.a, c.b) = (s.a, s.b);
            }
        }
        out.sort_by_key(|c| c.segs.iter().copied().min());
        for (id, c) in out.iter().enumerate() {
            for &s in &c.segs {
                chain_of[s as usize] = id as u32;
            }
        }
        let mut inner = vec![false; n];
        for c in &out {
            for &u in &c.inner {
                inner[u as usize] = true;
            }
        }
        return Contraction {
            chains: out,
            chain_of,
            inner,
        };
    }
}

/// Step C3 for one chain: where its inner nodes go along the routed cells
/// `cells` (from the chain's `a` to its `b`). Exact dynamic programming
/// over the cell indices `0 < i₁ < … < i_k < L`: a node may sit only where
/// both its ports are within `slack` sectors of its geographic sectors
/// (H6); the cost is `CHAIN_BEND` per bend left inside a piece between two
/// nodes (a bend at a node's cell is not one), `w_sector` per sector of
/// deviation, and the squared distance along the path from the place it
/// would have if the nodes were spaced as their targets (half
/// proportional to the lengths between targets, half regular), in units of the
/// mean gap. Ties by the smaller index. `None`: no placement (too few cells
/// or no port fits).
fn place_chain(
    spec: &FlowSpec,
    inst: &Inst,
    chain: &Chain,
    cells: &[u32],
) -> Option<(Vec<usize>, f64)> {
    let k = chain.inner.len();
    let l = cells.len() - 1;
    if k == 0 {
        return Some((Vec::new(), 0.0));
    }
    if l < k + 1 {
        return None;
    }
    let dir: Vec<u8> = cells
        .windows(2)
        .map(|w| step_dir(inst, w[0], w[1]))
        .collect();
    let mut arc = vec![0.0f64; l + 1];
    for i in 0..l {
        arc[i + 1] = arc[i]
            + if dir[i] % 2 == 0 {
                1.0
            } else {
                std::f64::consts::SQRT_2
            };
    }
    // bends_upto[i]: bends at cells 1..=i.
    let mut bends_upto = vec![0u32; l + 1];
    for i in 1..l {
        bends_upto[i] = bends_upto[i - 1] + u32::from(dir[i - 1] != dir[i]);
    }
    bends_upto[l] = bends_upto[l - 1];
    // Bends strictly between cells i < j.
    let between = |i: usize, j: usize| {
        if j > i + 1 {
            bends_upto[j - 1] - bends_upto[i]
        } else {
            0
        }
    };
    let node = |j: usize| -> u32 {
        if j == 0 {
            chain.a
        } else if j == k + 1 {
            chain.b
        } else {
            chain.inner[j - 1]
        }
    };
    let geo = |u: u32| spec.nodes[u as usize].geo;
    // Lengths between the targets (the geography opened by G2).
    let mut glen = vec![0.0f64; k + 2];
    for j in 1..=k + 1 {
        glen[j] = glen[j - 1]
            + dist(
                inst.target[node(j - 1) as usize],
                inst.target[node(j) as usize],
            );
    }
    let gap = arc[l] / (k + 1) as f64;
    let ideal = |j: usize| {
        let prop = if glen[k + 1] > 0.0 {
            glen[j] / glen[k + 1]
        } else {
            j as f64 / (k + 1) as f64
        };
        arc[l] * (0.5 * prop + 0.5 * j as f64 / (k + 1) as f64)
    };
    let o = &inst.o;
    // Cost of node j (1..=k) at cell index i, if its ports fit.
    let at = |j: usize, i: usize| -> Option<f64> {
        let (u, prev, next) = (node(j), geo(node(j - 1)), geo(node(j + 1)));
        let here = geo(u);
        let back = sector(prev[0] - here[0], prev[1] - here[1])?;
        let fwd = sector(next[0] - here[0], next[1] - here[1])?;
        let (p_back, p_fwd) = ((dir[i - 1] + 4) % 8, dir[i]);
        let (d1, d2) = (cyc(p_back, back), cyc(p_fwd, fwd));
        if d1 > inst.slack || d2 > inst.slack {
            return None;
        }
        let off = (arc[i] - ideal(j)) / gap;
        Some(
            o.w_sector * (d1 + d2) as f64
                + CHAIN_SPACING * off * off
                + inst.disp(u as usize, cells[i]),
        )
    };
    // A piece from cell i to cell j: its bends, and its shortness against
    // half the mean gap.
    let piece = |i: usize, j: usize| {
        let short = (1.0 - (arc[j] - arc[i]) / (0.5 * gap)).max(0.0);
        CHAIN_BEND * between(i, j) as f64 + CHAIN_SHORT * short
    };
    const INF: f64 = f64::INFINITY;
    let mut cost = vec![vec![INF; l + 1]; k + 1];
    let mut from = vec![vec![usize::MAX; l + 1]; k + 1];
    for (i, slot) in cost[1].iter_mut().enumerate().take(l).skip(1) {
        if let Some(c) = at(1, i) {
            *slot = c + piece(0, i);
        }
    }
    for j in 2..=k {
        for i in j..l {
            let Some(c) = at(j, i) else { continue };
            for p in j - 1..i {
                if cost[j - 1][p] < INF {
                    let t = cost[j - 1][p] + piece(p, i) + c;
                    if t < cost[j][i] {
                        cost[j][i] = t;
                        from[j][i] = p;
                    }
                }
            }
        }
    }
    let mut best: Option<(f64, usize)> = None;
    for (i, &ck) in cost[k].iter().enumerate().take(l).skip(k) {
        if ck < INF {
            let t = ck + piece(i, l);
            if best.is_none_or(|b| t < b.0) {
                best = Some((t, i));
            }
        }
    }
    let (total, mut i) = best?;
    let mut idx = vec![0usize; k];
    for j in (1..=k).rev() {
        idx[j - 1] = i;
        i = from[j][i];
    }
    Some((idx, total))
}

/// Cost of a bend left inside a piece of a chain (step C3), against the
/// squared spacing error in mean gaps.
const CHAIN_BEND: f64 = 4.0;

/// Weight of the squared spacing error of an inner node (step C3), in mean
/// gaps of its chain.
const CHAIN_SPACING: f64 = 2.0;

/// Cost of a chain that finds no placement, during the local search.
const CHAIN_FAIL: f64 = 1e6;

/// Cost of a piece of a chain of no length, falling linearly to 0 at half
/// the mean gap of the chain (step C3).
const CHAIN_SHORT: f64 = 6.0;

/// Rounds of step C4 that cut the failed chains before giving up the
/// contraction at a grid.
const MAX_SPLITS: usize = 4;

/// The routing graph of step C2, indexed by chain.
struct Parts {
    ends: Vec<(u32, u32)>,
    bend_w: Vec<f64>,
    ring: Vec<Vec<u32>>,
    sec: Vec<[u8; 2]>,
    pair_w: Vec<Vec<(u32, u32, f64)>>,
}

/// Step C2: a chain is routed as one segment between its ends. At an end
/// it takes the place of its first (last) segment: the same position in
/// the cyclic order, the same geographic sector, the same turns; its bend
/// weight is the largest of its segments. Inner nodes have no ring.
fn contract_parts(
    con: &Contraction,
    seg_ends: &[(u32, u32)],
    ring: &[Vec<u32>],
    sec: &[[u8; 2]],
    bend_w: &[f64],
    pair_w: &[Vec<(u32, u32, f64)>],
    n: usize,
) -> Parts {
    let ends = con.chains.iter().map(|c| (c.a, c.b)).collect();
    let bw = con
        .chains
        .iter()
        .map(|c| {
            c.segs
                .iter()
                .map(|&s| bend_w[s as usize])
                .fold(0.0, f64::max)
        })
        .collect();
    let cs = con
        .chains
        .iter()
        .map(|c| {
            // The sector of the first segment at `a` and of the last at `b`.
            let at = |k: u32, u: u32| sec[k as usize][usize::from(seg_ends[k as usize].0 != u)];
            [at(c.segs[0], c.a), at(c.segs[c.segs.len() - 1], c.b)]
        })
        .collect();
    let mut r: Vec<Vec<u32>> = vec![Vec::new(); n];
    let mut pw: Vec<Vec<(u32, u32, f64)>> = vec![Vec::new(); n];
    for u in 0..n {
        if con.inner[u] {
            continue;
        }
        r[u] = ring[u].iter().map(|&k| con.chain_of[k as usize]).collect();
        let mut list: Vec<(u32, u32, f64)> = pair_w[u]
            .iter()
            .map(|&(e, f, w)| {
                let (x, y) = (con.chain_of[e as usize], con.chain_of[f as usize]);
                (x.min(y), x.max(y), w)
            })
            .filter(|t| t.0 != t.1)
            .collect();
        list.sort_by_key(|x| (x.0, x.1));
        for (e, f, w) in list {
            match pw[u].last_mut() {
                Some(l) if l.0 == e && l.1 == f => l.2 += w,
                _ => pw[u].push((e, f, w)),
            }
        }
    }
    Parts {
        ends,
        bend_w: bw,
        ring: r,
        sec: cs,
        pair_w: pw,
    }
}

/// The layout of every node and segment of the spec.
struct Expanded {
    node_cell: Vec<u32>,
    path: Vec<Vec<u32>>,
}

/// Step C3: the inner nodes of every chain placed along its cells, and the
/// cells cut into the paths of its segments. `Err`: the chains that found
/// no placement.
fn expand(
    spec: &FlowSpec,
    inst: &Inst,
    st: &State,
    con: &Contraction,
) -> Result<Expanded, Vec<u32>> {
    let mut node_cell = st.node_cell.clone();
    let mut path: Vec<Vec<u32>> = vec![Vec::new(); spec.segments.len()];
    let mut failed = Vec::new();
    for (ci, chain) in con.chains.iter().enumerate() {
        let cells = &st.path[ci];
        let Some((idx, _)) = place_chain(spec, inst, chain, cells) else {
            failed.push(ci as u32);
            continue;
        };
        let mut cuts = vec![0usize];
        cuts.extend(&idx);
        cuts.push(cells.len() - 1);
        for (j, &u) in chain.inner.iter().enumerate() {
            node_cell[u as usize] = cells[idx[j]];
        }
        for (j, &k) in chain.segs.iter().enumerate() {
            let mut piece = cells[cuts[j]..=cuts[j + 1]].to_vec();
            let first = if j == 0 { chain.a } else { chain.inner[j - 1] };
            if spec.segments[k as usize].a != first {
                piece.reverse();
            }
            path[k as usize] = piece;
        }
    }
    if failed.is_empty() {
        Ok(Expanded { node_cell, path })
    } else {
        Err(failed)
    }
}

/// The cost of an expanded layout under the objective without contraction
/// ([`State::total`] of the spec's own segments).
fn full_cost(full: &Inst, ex: &Expanded) -> f64 {
    let mut st = State::new(full);
    for (u, &c) in ex.node_cell.iter().enumerate() {
        if c != NONE {
            st.place(full, u, c);
        }
    }
    for (e, cells) in ex.path.iter().enumerate() {
        st.commit(full, e as u32, cells.clone());
    }
    st.total(full)
}

/// Step L2: nodes without segments take the free cell nearest to their
/// target (crowding counted), ties by cell index. The inner nodes of the
/// chains are not placed here (step C3).
fn place_isolated(inst: &Inst, st: &mut State, inner: &[bool]) -> Result<(), Error> {
    for u in 0..inst.n {
        if st.node_cell[u] != NONE || inner[u] {
            continue;
        }
        let mut best: Option<(f64, u32)> = None;
        for c in 0..inst.cells() as u32 {
            if st.free(c) {
                let d = inst.disp(u, c) + inst.o.w_crowding * st.near[c as usize] as f64;
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, c));
                }
            }
        }
        let Some((_, c)) = best else {
            return Err(Error("schematic: no free cell for an isolated node".into()));
        };
        st.place(inst, u, c);
    }
    Ok(())
}

/// Where the grid sits in the input coordinates, and what the run did.
struct Layout {
    grow: f64,
    lo: [f64; 2],
    step: f64,
    pad: i32,
    /// Chains contracted (step C1).
    chains: usize,
}

/// Step F1: the output spec.
fn finish(
    spec: &FlowSpec,
    inst: &Inst,
    ex: &Expanded,
    cost: f64,
    layout: &Layout,
    opts: &SchematicOptions,
) -> FlowSpec {
    let Layout {
        grow,
        lo,
        step,
        pad,
        chains,
    } = *layout;
    let at = |c: u32| {
        let (x, y) = inst.xy(c);
        [
            lo[0] + (x - pad) as f64 * step,
            lo[1] + (y - pad) as f64 * step,
        ]
    };
    let mut out = spec.clone();
    out.boundary.clear();
    for (u, node) in out.nodes.iter_mut().enumerate() {
        node.pos = at(ex.node_cell[u]);
    }
    for (e, seg) in out.segments.iter_mut().enumerate() {
        let cells = &ex.path[e];
        let mut pts = vec![at(cells[0])];
        for i in 1..cells.len() - 1 {
            if step_dir(inst, cells[i - 1], cells[i]) != step_dir(inst, cells[i], cells[i + 1]) {
                pts.push(at(cells[i]));
            }
        }
        pts.push(at(cells[cells.len() - 1]));
        seg.path = pts;
    }
    let record = serde_json::json!({
        "method": "octilinear grid routing",
        "grid": [inst.w, inst.h], "step": step, "cost": cost,
        "spread": opts.spread, "hub_room": opts.hub_room, "cells_per_node": opts.cells_per_node * grow,
        "bridge_cap": opts.bridge_cap, "spacing": opts.spacing, "steps_per_spacing": opts.steps_per_spacing,
        "sector_slack": opts.sector_slack, "radius": opts.radius, "starts": opts.starts,
        "contract_chains": opts.contract_chains, "chains": chains,
        "weights": {
            "length": opts.w_length, "bend": opts.w_bend, "bend_flow": opts.w_bend_flow, "kink": opts.w_kink,
            "turn": opts.w_turn, "straight": opts.w_straight, "angle": opts.w_angle,
            "sector": opts.w_sector, "displacement": opts.w_displacement,
            "clearance": opts.w_clearance, "crowding": opts.w_crowding, "parallel": opts.w_parallel,
        },
    });
    match &mut out.meta.params {
        serde_json::Value::Object(map) => {
            map.insert("schematic".into(), record);
        }
        other => {
            let previous = other.take();
            *other = serde_json::json!({ "geographic": previous, "schematic": record });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Pinned drawing: the nodes stay where they are.

/// A segment whose shorter side is below this fraction of the longer one
/// (or whose two sides differ by less than it) is drawn straight: a jog
/// that small would read as a defect, not as a bend.
const PIN_STRAIGHT: f64 = 0.08;

/// Redraw a geographic spec with **every node at its geographic position**
/// and every segment bent to the eight directions: one diagonal piece and
/// one piece along an axis (in either order), or one of them split in two
/// around the other. The boundary is kept, since nothing is deformed.
///
/// Segments are set from the heaviest to the lightest; each takes, of its
/// four shapes, the one with (in this order) the fewest ports shared with a
/// segment already set at its ends, the fewest crossings with the segments
/// already set (those of the same node included), the fewest other nodes
/// close to its path, the fewest bends, the ports nearest to its straight
/// direction. A few passes follow where each segment, and each pair of
/// segments of a node, may change shape given the others (two segments
/// that leave a node side by side may have to swap their ports together).
/// With `orthogonal`, the pieces are horizontal and vertical alone: one of
/// each, in either order, or one of them split in two around the other.
/// Unlike [`schematize`], nothing is guaranteed: two segments may leave a
/// node in the same direction, cross, or pass by a node. What could not be
/// avoided is counted in a warning of the result. Nearly octilinear
/// segments are drawn straight (within [`PIN_STRAIGHT`]), so the drawing is
/// octilinear only up to that tolerance. Only `+ − × ÷` and comparisons.
pub fn pinned(spec: &FlowSpec, orthogonal: bool) -> Result<FlowSpec, Error> {
    let n = spec.nodes.len();
    for (k, s) in spec.segments.iter().enumerate() {
        if s.a as usize >= n || s.b as usize >= n || s.a == s.b {
            return Err(Error(format!("schematic: segment {k} has an invalid end")));
        }
    }
    if !spec
        .nodes
        .iter()
        .all(|v| v.geo[0].is_finite() && v.geo[1].is_finite())
    {
        return Err(Error(
            "schematic: geographic positions must be finite".into(),
        ));
    }
    let mut out = spec.clone();
    for v in &mut out.nodes {
        v.pos = v.geo;
    }
    let geo: Vec<[f64; 2]> = spec.nodes.iter().map(|v| v.geo).collect();
    // The clearance wanted around a node: an eighth of the side of the
    // square each node would have if they were spread evenly.
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in &geo {
        for c in 0..2 {
            lo[c] = lo[c].min(p[c]);
            hi[c] = hi[c].max(p[c]);
        }
    }
    // (Places on one line: the square of its length.)
    let area = if n > 0 {
        let (w, h) = ((hi[0] - lo[0]).max(0.0), (hi[1] - lo[1]).max(0.0));
        if w * h > 0.0 {
            w * h
        } else {
            w.max(h) * w.max(h)
        }
    } else {
        0.0
    };
    let clear2 = if n > 0 { area / n as f64 / 64.0 } else { 0.0 };

    let mut order: Vec<usize> = (0..spec.segments.len()).collect();
    order.sort_by(|&p, &q| {
        let f = |k: usize| spec.segments[k].flow_ab + spec.segments[k].flow_ba;
        f(q).total_cmp(&f(p)).then(p.cmp(&q))
    });
    let m = spec.segments.len();
    let shapes: Vec<Vec<PinShape>> = spec
        .segments
        .iter()
        .map(|s| pin_shapes(geo[s.a as usize], geo[s.b as usize], orthogonal))
        .collect();
    if let Some(k) = shapes.iter().position(Vec::is_empty) {
        return Err(Error(format!(
            "schematic: segment {k} joins two nodes at the same position"
        )));
    }
    // The port at `a` nearest to the straight direction of each segment.
    let nearest: Vec<u8> = spec
        .segments
        .iter()
        .map(|s| {
            let (p, q) = (geo[s.a as usize], geo[s.b as usize]);
            let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
            let (ax, ay) = (dx.abs(), dy.abs());
            if !orthogonal && ax.min(ay) > (2f64.sqrt() - 1.0) * ax.max(ay) {
                match (dx >= 0.0, dy >= 0.0) {
                    (true, true) => 1,
                    (false, true) => 3,
                    (false, false) => 5,
                    (true, false) => 7,
                }
            } else if ax >= ay {
                if dx > 0.0 { 0 } else { 4 }
            } else if dy > 0.0 {
                2
            } else {
                6
            }
        })
        .collect();
    // Other nodes close to each shape: it does not depend on the others.
    let near: Vec<Vec<u32>> = (0..m)
        .map(|k| {
            let (a, b) = (spec.segments[k].a as usize, spec.segments[k].b as usize);
            shapes[k]
                .iter()
                .map(|(path, _, _)| {
                    (0..n)
                        .filter(|&u| u != a && u != b)
                        .filter(|&u| {
                            path.windows(2)
                                .any(|w| dist2_to_piece(geo[u], w[0], w[1]) < clear2)
                        })
                        .count() as u32
                })
                .collect()
        })
        .collect();
    let crosses = |x: &[[f64; 2]], y: &[[f64; 2]]| {
        x.windows(2)
            .any(|u| y.windows(2).any(|v| pieces_cross(u[0], u[1], v[0], v[1])))
    };
    // The cost of shape `c` of segment `k` against the shapes chosen for
    // the others: shared ports, crossings (also with the segments of the
    // same node), nodes close by, ports away from the straight direction,
    // bends.
    let cost = |k: usize, c: usize, chosen: &[Option<usize>], used: &[[u32; 8]]| {
        let s = &spec.segments[k];
        let (path, pa, pb) = &shapes[k][c];
        let ports =
            used[s.a as usize][*pa as usize].min(1) + used[s.b as usize][*pb as usize].min(1);
        let cross = (0..m)
            .filter(|&j| j != k)
            .filter(|&j| chosen[j].is_some_and(|d| crosses(path, &shapes[j][d].0)))
            .count() as u32;
        let away = u32::from(*pa != nearest[k]) + u32::from(*pb != (nearest[k] + 4) % 8);
        (ports, cross, near[k][c], path.len(), away)
    };
    let mut used = vec![[0u32; 8]; n];
    let mut chosen: Vec<Option<usize>> = vec![None; m];
    // One pass from the heaviest to the lightest, then a few passes where
    // each segment, and each pair of segments of a node, may change its
    // shape given the others.
    for pass in 0..5 {
        let mut changed = false;
        for &k in &order {
            let s = &spec.segments[k];
            let (a, b) = (s.a as usize, s.b as usize);
            if let Some(c) = chosen[k].take() {
                used[a][shapes[k][c].1 as usize] -= 1;
                used[b][shapes[k][c].2 as usize] -= 1;
                chosen[k] = None;
                let best = (0..shapes[k].len())
                    .min_by_key(|&d| (cost(k, d, &chosen, &used), d != c, d))
                    .unwrap_or(c);
                changed |= best != c;
                chosen[k] = Some(best);
            } else {
                chosen[k] = (0..shapes[k].len()).min_by_key(|&d| (cost(k, d, &chosen, &used), d));
            }
            let c = chosen[k].unwrap_or(0);
            used[a][shapes[k][c].1 as usize] += 1;
            used[b][shapes[k][c].2 as usize] += 1;
        }
        // Two segments of a node may need to change together (each one
        // alone would only trade a crossing for a shared port).
        let mut at: Vec<Vec<usize>> = vec![Vec::new(); n];
        for &k in &order {
            at[spec.segments[k].a as usize].push(k);
            at[spec.segments[k].b as usize].push(k);
        }
        let ends = |k: usize, c: usize| {
            let s = &spec.segments[k];
            [
                (s.a as usize, shapes[k][c].1 as usize),
                (s.b as usize, shapes[k][c].2 as usize),
            ]
        };
        for here in &at {
            for (i, &k1) in here.iter().enumerate() {
                for &k2 in &here[i + 1..] {
                    let (Some(c1), Some(c2)) = (chosen[k1], chosen[k2]) else {
                        continue;
                    };
                    for (u, d) in ends(k1, c1).into_iter().chain(ends(k2, c2)) {
                        used[u][d] -= 1;
                    }
                    chosen[k1] = None;
                    chosen[k2] = None;
                    let mut best = ((u32::MAX, 0, 0, 0, 0), true, c1, c2);
                    for d1 in 0..shapes[k1].len() {
                        let x = cost(k1, d1, &chosen, &used);
                        chosen[k1] = Some(d1);
                        for (u, d) in ends(k1, d1) {
                            used[u][d] += 1;
                        }
                        for d2 in 0..shapes[k2].len() {
                            let y = cost(k2, d2, &chosen, &used);
                            let both = (x.0 + y.0, x.1 + y.1, x.2 + y.2, x.3 + y.3, x.4 + y.4);
                            let cand = (both, (d1, d2) != (c1, c2), d1, d2);
                            if cand < best {
                                best = cand;
                            }
                        }
                        for (u, d) in ends(k1, d1) {
                            used[u][d] -= 1;
                        }
                        chosen[k1] = None;
                    }
                    let (_, moved, d1, d2) = best;
                    changed |= moved;
                    chosen[k1] = Some(d1);
                    chosen[k2] = Some(d2);
                    for (u, d) in ends(k1, d1).into_iter().chain(ends(k2, d2)) {
                        used[u][d] += 1;
                    }
                }
            }
        }
        if pass > 0 && !changed {
            break;
        }
    }
    let shared: u32 = used.iter().flatten().map(|&c| c.saturating_sub(1)).sum();
    let mut crossed = 0u32;
    let mut close = 0u32;
    for k in 0..m {
        let c = chosen[k].unwrap_or(0);
        close += near[k][c];
        crossed += (k + 1..m)
            .filter(|&j| crosses(&shapes[k][c].0, &shapes[j][chosen[j].unwrap_or(0)].0))
            .count() as u32;
        out.segments[k].path = shapes[k][c].0.clone();
    }
    if let Some(params) = out.meta.params.as_object_mut() {
        params.insert(
            "schematic".into(),
            serde_json::json!({
                "method": if orthogonal { "pinned orthogonal segments" } else { "pinned octilinear segments" },
                "orthogonal": orthogonal,
                "pin": true,
                "straight_tolerance": PIN_STRAIGHT,
                "shared_ports": shared,
                "crossings": crossed,
                "close_paths": close,
            }),
        );
    }
    if shared + crossed + close > 0 {
        out.meta.warnings.push(format!(
            "pinned layout: {shared} shared ports, {crossed} crossings and {close} paths close to another node could not be avoided"
        ));
    }
    Ok(out)
}

/// A shape of a pinned segment: its path and its ports at the two ends.
type PinShape = (Vec<[f64; 2]>, u8, u8);

/// The shapes a pinned segment from `p` to `q` may take, each with its
/// port at `p` and at `q` (directions `0..8`, counter-clockwise from +x).
fn pin_shapes(p: [f64; 2], q: [f64; 2], orthogonal: bool) -> Vec<PinShape> {
    let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
    let (ax, ay) = (dx.abs(), dy.abs());
    let big = ax.max(ay);
    if big.is_nan() || big <= 0.0 || big.is_infinite() {
        return Vec::new();
    }
    let m = ax.min(ay);
    let (sx, sy) = (
        if dx >= 0.0 { 1.0 } else { -1.0 },
        if dy >= 0.0 { 1.0 } else { -1.0 },
    );
    let axis: u8 = if ax >= ay {
        if dx > 0.0 { 0 } else { 4 }
    } else if dy > 0.0 {
        2
    } else {
        6
    };
    let diag: u8 = match (dx >= 0.0, dy >= 0.0) {
        (true, true) => 1,
        (false, true) => 3,
        (false, false) => 5,
        (true, false) => 7,
    };
    let back = |d: u8| (d + 4) % 8;
    if m <= PIN_STRAIGHT * big {
        return vec![(vec![p, q], axis, back(axis))];
    }
    let add = |u: [f64; 2], v: [f64; 2]| [u[0] + v[0], u[1] + v[1]];
    let half = |v: [f64; 2]| [v[0] / 2.0, v[1] / 2.0];
    if orthogonal {
        // The horizontal piece and the vertical one, in either order, or
        // one of them split in two around the other.
        let (h, v) = ([dx, 0.0], [0.0, dy]);
        let (hd, vd): (u8, u8) = (if dx > 0.0 { 0 } else { 4 }, if dy > 0.0 { 2 } else { 6 });
        return vec![
            (vec![p, add(p, h), q], hd, back(vd)),
            (vec![p, add(p, v), q], vd, back(hd)),
            (
                vec![p, add(p, half(h)), add(add(p, half(h)), v), q],
                hd,
                back(hd),
            ),
            (
                vec![p, add(p, half(v)), add(add(p, half(v)), h), q],
                vd,
                back(vd),
            ),
        ];
    }
    if big - m <= PIN_STRAIGHT * big {
        return vec![(vec![p, q], diag, back(diag))];
    }
    // The diagonal piece and the piece along the longer axis.
    let d = [sx * m, sy * m];
    let s = if ax >= ay {
        [sx * (ax - m), 0.0]
    } else {
        [0.0, sy * (ay - m)]
    };
    vec![
        (vec![p, add(p, d), q], diag, back(axis)),
        (vec![p, add(p, s), q], axis, back(diag)),
        (
            vec![p, add(p, half(s)), add(add(p, half(s)), d), q],
            axis,
            back(axis),
        ),
        (
            vec![p, add(p, half(d)), add(add(p, half(d)), s), q],
            diag,
            back(diag),
        ),
    ]
}

/// Whether two pieces cross at a point interior to both.
fn pieces_cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let side = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let (s1, s2, s3, s4) = (side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b));
    (s1 > 0.0 && s2 < 0.0 || s1 < 0.0 && s2 > 0.0) && (s3 > 0.0 && s4 < 0.0 || s3 < 0.0 && s4 > 0.0)
}

/// Squared distance from `p` to the piece `a`–`b`.
fn dist2_to_piece(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = vx * vx + vy * vy;
    let t = if len2 > 0.0 {
        (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (ex, ey) = (a[0] + t * vx - p[0], a[1] + t * vy - p[1]);
    ex * ex + ey * ey
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Accounting, Legend, Meta, Metrics, SpecNode, SpecSegment};
    use crate::route::tests::{Rng, random_problem};
    use crate::{filter, flowmodel, route, skeleton, spec};

    /// A spec with nodes at `xy` (geo = pos) and straight segments.
    fn spec_of(xy: &[(f64, f64)], edges: &[(u32, u32, f64)]) -> FlowSpec {
        let nodes = xy
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| SpecNode {
                id: format!("n{i}"),
                kind: "place",
                geo: [x, y],
                pos: [x, y],
                size: 1.0,
                internal: 0.0,
                residual_out: 0.0,
                residual_in: 0.0,
                label: format!("n{i}"),
                members: 1,
            })
            .collect::<Vec<_>>();
        let segments = edges
            .iter()
            .enumerate()
            .map(|(k, &(a, b, f))| SpecSegment {
                id: k as u32,
                a,
                b,
                path: vec![
                    [xy[a as usize].0, xy[a as usize].1],
                    [xy[b as usize].0, xy[b as usize].1],
                ],
                flow_ab: f,
                flow_ba: 0.0,
                class: 0,
                lines: Vec::new(),
            })
            .collect();
        FlowSpec {
            version: "0.1",
            crs: None,
            units: None,
            meta: Meta {
                params: serde_json::Value::Null,
                accounting: Accounting::default(),
                metrics: Metrics::default(),
                warnings: vec![],
                aggregation: None,
            },
            nodes,
            segments,
            legend: Legend::default(),
            boundary: vec![vec![[0.0, 0.0], [1.0, 1.0]]],
        }
    }

    fn opts() -> SchematicOptions {
        SchematicOptions::default()
    }

    /// Run the layout and assert that an `Ok` passes the check.
    fn run(geo: &FlowSpec, turns: &[Turn]) -> Result<FlowSpec, Error> {
        run_with(geo, turns, &opts())
    }

    fn run_with(geo: &FlowSpec, turns: &[Turn], o: &SchematicOptions) -> Result<FlowSpec, Error> {
        let out = schematize(geo, turns, o);
        if let Ok(s) = &out {
            let r = check(geo, s, turns, o);
            assert!(r.is_valid(), "{}", r.summary());
            assert!(s.boundary.is_empty());
            for (a, b) in geo.segments.iter().zip(&s.segments) {
                assert_eq!((a.id, a.a, a.b, a.class), (b.id, b.a, b.b, b.class));
            }
        }
        out
    }

    fn set_path(s: &mut FlowSpec, k: usize, pts: &[(f64, f64)]) {
        s.segments[k].path = pts.iter().map(|&(x, y)| [x, y]).collect();
    }

    #[test]
    fn directions_and_sectors() {
        assert_eq!(sector(1.0, 0.0), Some(0));
        assert_eq!(sector(1.0, 0.41), Some(0));
        assert_eq!(sector(1.0, 0.42), Some(1));
        assert_eq!(sector(-1.0, -1.0), Some(5));
        assert_eq!(sector(0.0, -3.0), Some(6));
        assert_eq!(sector(0.0, 0.0), None);
        assert_eq!(octilinear(1.0, 1.0 + 1e-9, 1e-6), Some(1));
        assert_eq!(octilinear(1.0, 0.9, 1e-6), None);
        assert_eq!((cyc(0, 7), cyc(1, 5), bend(0, 4), bend(0, 1)), (1, 4, 0, 3));
        assert!(same_cycle(&[1, 2, 3], &[3, 1, 2]));
        assert!(!same_cycle(&[1, 2, 3], &[3, 2, 1]));
        assert_eq!(
            ranks(&[5.0, 1.0, 5.0, 2.0], &[1.0; 4]),
            vec![1.0, 0.0, 1.0, 0.4]
        );
        assert_eq!(
            ranks(&[0.0, 1.0, 2.0], &[1.0, 2.0, 1.0]),
            vec![0.0, 0.5, 1.0]
        );
    }

    #[test]
    fn check_accepts_an_octilinear_drawing() {
        // A path drawn on the grid: valid as is.
        let s = spec_of(
            &[(0.0, 0.0), (10.0, 0.0), (20.0, 10.0), (20.0, 20.0)],
            &[(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0)],
        );
        let r = check(&s, &s, &[], &opts());
        assert!(r.is_valid(), "{}", r.summary());
        assert_eq!(r.displacement_mean, 0.0);
    }

    #[test]
    fn check_counts_each_violation() {
        let base = spec_of(
            &[(0.0, 0.0), (10.0, 0.0), (20.0, 10.0), (20.0, 20.0)],
            &[(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0)],
        );
        let o = opts();

        // H1: a piece off the eight directions.
        let mut s = base.clone();
        set_path(&mut s, 0, &[(0.0, 0.0), (5.0, 1.0), (10.0, 0.0)]);
        assert_eq!(check(&base, &s, &[], &o).not_octilinear, 2);
        // H1: five pieces.
        let mut s = base.clone();
        set_path(
            &mut s,
            0,
            &[
                (0.0, 0.0),
                (2.0, 0.0),
                (2.0, -2.0),
                (4.0, -2.0),
                (4.0, 0.0),
                (10.0, 0.0),
            ],
        );
        let r = check(&base, &s, &[], &o);
        assert_eq!((r.too_many_pieces, r.not_octilinear, r.bends), (1, 0, 4));
        // Contract: a path that does not end at its node, a moved geo, an id.
        let mut s = base.clone();
        set_path(&mut s, 0, &[(0.0, 0.0), (9.0, 0.0)]);
        s.nodes[3].geo = [0.0, 0.0];
        s.nodes[2].id = "x".into();
        assert_eq!(check(&base, &s, &[], &o).contract, 3);
        // H4: a short segment and two close nodes.
        let mut s = base.clone();
        s.nodes[1].pos = [0.01, 0.0];
        set_path(&mut s, 0, &[(0.0, 0.0), (0.01, 0.0)]);
        set_path(&mut s, 1, &[(0.01, 0.0), (10.01, 10.0), (20.0, 10.0)]);
        let r = check(&base, &s, &[], &o);
        assert_eq!((r.short_segments, r.close_nodes), (1, 1), "{r:?}");
        // H6: segment 2 leaves node 2 towards the east instead of north.
        let mut s = base.clone();
        s.nodes[3].pos = [30.0, 10.0];
        set_path(&mut s, 2, &[(20.0, 10.0), (30.0, 10.0)]);
        let r = check(&base, &s, &[], &o);
        assert_eq!(r.sector_violations, 2, "{r:?}");
        assert!(
            check(
                &base,
                &s,
                &[],
                &SchematicOptions {
                    sector_slack: 2,
                    ..opts()
                }
            )
            .is_valid()
        );

        // H3: a crossing, and a line over a node.
        let x = spec_of(
            &[
                (0.0, 0.0),
                (10.0, 10.0),
                (0.0, 10.0),
                (10.0, 0.0),
                (5.0, 0.0),
            ],
            &[(0, 1, 1.0), (2, 3, 1.0)],
        );
        let r = check(&x, &x, &[], &o);
        assert_eq!((r.crossings, r.through_node), (1, 0));
        let mut y = x.clone();
        y.nodes[4].pos = [5.0, 5.0];
        assert_eq!(check(&x, &y, &[], &o).through_node, 2);

        // H2: a star with its east and west arms swapped, and two arms on
        // the same direction (which also overlap: H3).
        let star = spec_of(
            &[(0.0, 0.0), (10.0, 0.0), (0.0, 10.0), (-10.0, 0.0)],
            &[(0, 1, 1.0), (0, 2, 1.0), (0, 3, 1.0)],
        );
        let mut s = star.clone();
        s.nodes[1].pos = [-10.0, -1.0];
        s.nodes[3].pos = [10.0, 1.0];
        set_path(&mut s, 0, &[(0.0, 0.0), (-10.0, 0.0), (-10.0, -1.0)]);
        set_path(&mut s, 2, &[(0.0, 0.0), (10.0, 0.0), (10.0, 1.0)]);
        let r = check(&star, &s, &[], &o);
        assert_eq!(
            (r.cyclic_order, r.same_direction, r.crossings),
            (1, 0, 0),
            "{r:?}"
        );
        let mut s = star.clone();
        s.nodes[2].pos = [5.0, 0.0];
        set_path(&mut s, 1, &[(0.0, 0.0), (5.0, 0.0)]);
        let r = check(&star, &s, &[], &o);
        assert_eq!(r.same_direction, 1);
        assert!(r.crossings >= 1 && r.through_node == 1, "{r:?}");

        // H5: degree 9.
        let mut xy = vec![(0.0, 0.0)];
        let mut edges = Vec::new();
        for i in 0..9 {
            xy.push((10.0 + i as f64, (i as f64 - 4.0) * 7.0));
            edges.push((0, i + 1, 1.0));
        }
        let big = spec_of(&xy, &edges);
        assert_eq!(check(&big, &big, &[], &o).high_degree, 1);
    }

    #[test]
    fn degenerate_inputs() {
        // Empty, one node, two nodes, nodes without segments.
        let empty = spec_of(&[], &[]);
        let out = run(&empty, &[]).unwrap();
        assert!(out.nodes.is_empty() && out.boundary.is_empty());
        let one = run(&spec_of(&[(3.0, 4.0)], &[]), &[]).unwrap();
        assert_eq!(one.nodes.len(), 1);
        let two = run(&spec_of(&[(0.0, 0.0), (5.0, 1.0)], &[(0, 1, 1.0)]), &[]).unwrap();
        assert_eq!(two.segments[0].path.len(), 2);
        run(&spec_of(&[(0.0, 0.0), (5.0, 1.0), (2.0, 7.0)], &[]), &[]).unwrap();
        run(
            &spec_of(
                &[(0.0, 0.0), (5.0, 1.0), (2.0, 7.0), (9.0, 9.0)],
                &[(0, 1, 2.0)],
            ),
            &[],
        )
        .unwrap();
        // Coincident nodes: fine without a segment between them, refused with one.
        run(
            &spec_of(
                &[(0.0, 0.0), (5.0, 1.0), (5.0, 1.0)],
                &[(0, 1, 1.0), (0, 2, 1.0)],
            ),
            &[],
        )
        .unwrap();
        assert!(
            run(
                &spec_of(&[(0.0, 0.0), (5.0, 1.0), (5.0, 1.0)], &[(1, 2, 1.0)]),
                &[]
            )
            .is_err()
        );
        // Loops and bad ends.
        assert!(
            schematize(
                &spec_of(&[(0.0, 0.0), (1.0, 0.0)], &[(1, 1, 1.0)]),
                &[],
                &opts()
            )
            .is_err()
        );
        let mut bad = spec_of(&[(0.0, 0.0), (1.0, 0.0)], &[(0, 1, 1.0)]);
        bad.segments[0].b = 5;
        assert!(schematize(&bad, &[], &opts()).is_err());
    }

    #[test]
    fn stars_of_degree_eight_and_nine() {
        // Degree 8: the arms in the eight directions, slightly perturbed.
        let mut xy = vec![(0.0, 0.0)];
        let mut edges = Vec::new();
        for d in 0..8 {
            xy.push((
                10.0 * DX[d] as f64 + 0.3 * d as f64,
                10.0 * DY[d] as f64 - 0.2 * d as f64,
            ));
            edges.push((0, d as u32 + 1, 1.0 + d as f64));
        }
        let out = run(&spec_of(&xy, &edges), &[]).expect("degree 8 is feasible");
        let r = check(&spec_of(&xy, &edges), &out, &[], &opts());
        assert_eq!(r.sector_deviations, 0, "{r:?}");
        // Degree 9: infeasible, said so.
        xy.push((7.0, 3.0));
        edges.push((0, 9, 1.0));
        let e = schematize(&spec_of(&xy, &edges), &[], &opts()).unwrap_err();
        assert!(e.0.contains("degree 9"), "{e}");
    }

    #[test]
    fn four_arms_in_one_sector_need_the_fallback() {
        // Four neighbours, all within 22.5° of east: with one sector of
        // slack only NE, E, SE are allowed (H6), so no layout exists.
        let geo = spec_of(
            &[
                (0.0, 0.0),
                (10.0, -3.0),
                (10.0, -1.0),
                (10.0, 1.0),
                (10.0, 3.0),
            ],
            &[(0, 1, 1.0), (0, 2, 1.0), (0, 3, 1.0), (0, 4, 1.0)],
        );
        let e = schematize(&geo, &[], &opts()).unwrap_err();
        assert!(e.0.contains("no valid layout"), "{e}");
        let relaxed = SchematicOptions {
            fallback_slack: Some(2),
            ..opts()
        };
        let out = schematize(&geo, &[], &relaxed).unwrap();
        assert!(out.meta.warnings.iter().any(|w| w.contains("relaxed to 2")));
        let r = check(
            &geo,
            &out,
            &[],
            &SchematicOptions {
                sector_slack: 2,
                ..opts()
            },
        );
        assert!(r.is_valid(), "{}", r.summary());
        assert!(check(&geo, &out, &[], &opts()).sector_violations > 0);
    }

    #[test]
    fn a_long_chain_comes_out_straight() {
        // A gently wavy chain of 40 nodes going east: every turn is 180°.
        let xy: Vec<(f64, f64)> = (0..40)
            .map(|i| (i as f64 * 10.0, if i % 2 == 0 { 0.0 } else { 1.5 }))
            .collect();
        let edges: Vec<(u32, u32, f64)> = (0..39).map(|i| (i, i + 1, 10.0)).collect();
        let turns: Vec<Turn> = (1..39)
            .map(|v| Turn {
                node: v,
                a: v - 1,
                b: v + 1,
                flow: 10.0,
            })
            .collect();
        let geo = spec_of(&xy, &edges);
        let out = run(&geo, &turns).unwrap();
        let r = check(&geo, &out, &turns, &opts());
        assert_eq!((r.bend_cost, r.bends), (0.0, 0), "{r:?}");
    }

    /// The pipeline on a random instance: geographic spec and turns. With
    /// `prune == false` the skeleton is the whole Delaunay triangulation
    /// (degrees up to 8 and more: the hard case).
    fn pipeline(rng: &mut Rng, n: usize, prune: bool) -> (FlowSpec, Vec<Turn>) {
        let p = random_problem(rng, n, 100, 0.25);
        let design = filter::top_k(&p, 2);
        let all = filter::all(&p);
        let start = skeleton::delaunay(&p);
        let sk = if prune {
            let scale = skeleton::reference_scale(&p, &design, &start);
            let po = skeleton::PruneOptions {
                mu: 4.0 * scale,
                max_stretch: None,
                keep_connected: true,
            };
            skeleton::prune(&p, &design, &start, &po)
        } else {
            start
        };
        let r = route::route(&p, &sk, &all);
        let t = flowmodel::turns(&p, &r);
        (
            spec::build(&p, &sk, &r, &all, n, serde_json::Value::Null),
            t,
        )
    }

    /// Runs `count` instances; returns (ok, refused for degree > 8, total).
    fn trial(
        seed: u64,
        count: usize,
        sizes: (usize, usize),
        prune: bool,
        o: &SchematicOptions,
    ) -> (usize, usize, usize) {
        let mut rng = Rng(seed);
        let (mut ok, mut infeasible) = (0, 0);
        for i in 0..count {
            let (geo, turns) = pipeline(&mut rng, sizes.0 + i % (sizes.1 - sizes.0 + 1), prune);
            match run_with(&geo, &turns, o) {
                Ok(_) => ok += 1,
                Err(e) if e.0.contains("degree") => infeasible += 1,
                Err(_) => {}
            }
        }
        (ok, infeasible, count)
    }

    #[test]
    fn random_instances_are_valid_when_ok() {
        // Validity holds for any options: a light setting keeps the test fast.
        let light = SchematicOptions {
            starts: 1,
            improve_rounds: 2,
            ..opts()
        };
        let (ok, inf, total) = trial(11, 24, (5, 20), true, &light);
        eprintln!("pruned skeletons: {ok} ok of {total} ({inf} with degree > 8)");
        assert!(ok * 10 >= (total - inf) * 9, "{ok} of {total}");
        let (ok, inf, total) = trial(12, 12, (5, 14), false, &light);
        eprintln!("full Delaunay: {ok} ok of {total} ({inf} with degree > 8)");
        assert!(ok * 10 >= (total - inf) * 6, "{ok} of {total}");
    }

    /// The success rate on many instances, for the record:
    /// `cargo test --release -p milk -- --ignored --nocapture success_rate`.
    #[test]
    #[ignore]
    fn success_rate() {
        for (prune, sizes) in [(true, (5, 40)), (true, (60, 150)), (false, (5, 40))] {
            let count = if sizes.1 > 100 { 40 } else { 300 };
            let t0 = std::time::Instant::now();
            let (ok, inf, total) = trial(99, count, sizes, prune, &opts());
            eprintln!(
                "prune {prune}, n in {sizes:?}: {ok} ok of {total} ({inf} refused for degree > 8; {} failed) in {:.1} s",
                total - ok - inf,
                t0.elapsed().as_secs_f64()
            );
        }
    }

    #[test]
    fn long_bridges_are_shortened_along_their_direction() {
        // A triangle (no bridge) with a chain of two long bridges to the east.
        let geo = [
            [0.0, 0.0],
            [1.0, 0.0],
            [0.5, 1.0],
            [101.0, 0.0],
            [201.0, 100.0],
        ];
        let ends = [(0, 1), (1, 2), (2, 0), (1, 3), (3, 4)];
        // The 90th percentile is 100: the threshold is 5.
        let out = shorten_bridges(&geo, &ends, 0.05);
        // The triangle stays; the far nodes come closer, in the same direction.
        assert_eq!(&out[..3], &geo[..3]);
        let (d13, d34) = (dist(out[1], out[3]), dist(out[3], out[4]));
        assert!(
            (d13 - 5.0 * 20f64.sqrt().sqrt()).abs() < 1e-9 && d34 < 15.0,
            "{out:?}"
        );
        assert!(out[3][1] == 0.0 && out[3][0] > 1.0);
        let (u, v) = (
            [out[4][0] - out[3][0], out[4][1] - out[3][1]],
            [100.0, 100.0],
        );
        assert!((u[0] * v[1] - u[1] * v[0]).abs() < 1e-9 * d34 * 200.0 && u[0] > 0.0);
        // Disabled, or nothing long: unchanged.
        assert_eq!(shorten_bridges(&geo, &ends, 0.0), geo.to_vec());
        assert_eq!(shorten_bridges(&geo, &ends, 1e9), geo.to_vec());
    }

    #[test]
    fn opening_swells_a_cluster_and_keeps_directions() {
        // A dense cluster of 9 nodes (spacing 0.1) in a sparse ring.
        let mut pos = Vec::new();
        for i in 0..3 {
            for j in 0..3 {
                pos.push([i as f64 * 0.1, j as f64 * 0.1]);
            }
        }
        for k in 0..8 {
            pos.push([10.0 * DX[k] as f64, 10.0 * DY[k] as f64]);
        }
        let mut ends: Vec<(u32, u32)> = vec![
            (0, 1),
            (1, 2),
            (3, 4),
            (4, 5),
            (6, 7),
            (7, 8),
            (0, 3),
            (3, 6),
        ];
        ends.extend((0..8).map(|k| (9 + k, 9 + (k + 1) % 8)));
        ends.push((8, 9));
        let rho = vec![1.0; pos.len()];
        let out = open_up(&pos, &ends, &rho, 2.0, OPEN_ROUNDS);
        let min = |p: &[[f64; 2]], r: std::ops::Range<usize>| {
            let mut m = f64::INFINITY;
            for i in r.clone() {
                for j in r.clone() {
                    if i < j {
                        m = m.min(dist(p[i], p[j]));
                    }
                }
            }
            m
        };
        assert!(min(&out, 0..9) > 1.5, "{}", min(&out, 0..9));
        for &(a, b) in &ends {
            let (a, b) = (a as usize, b as usize);
            let g = [pos[b][0] - pos[a][0], pos[b][1] - pos[a][1]];
            let q = [out[b][0] - out[a][0], out[b][1] - out[a][1]];
            let cos = (g[0] * q[0] + g[1] * q[1]) / (g[0].hypot(g[1]) * q[0].hypot(q[1]));
            assert!(cos > 0.7, "segment {a}-{b} turned: {cos}");
        }
        // The ring keeps its size (it is not crowded).
        let d = diagonal(out[9..].iter().copied());
        assert!(d > 25.0 && d < 40.0, "{d}");
    }

    /// A wide network: a ladder 3 high and 16 long, its east end crowded,
    /// and a far leaf to the south.
    fn wide() -> FlowSpec {
        let mut xy = Vec::new();
        for i in 0..16 {
            let x = if i < 10 {
                i as f64 * 10.0
            } else {
                90.0 + (i - 9) as f64 * 2.0
            };
            for j in 0..3 {
                xy.push((
                    x + 0.3 * j as f64,
                    j as f64 * 10.0 + if i % 2 == 0 { 0.5 } else { 0.0 },
                ));
            }
        }
        xy.push((60.0, -300.0));
        let at = |i: u32, j: u32| i * 3 + j;
        let mut edges = Vec::new();
        for i in 0..16 {
            for j in 0..3 {
                if i + 1 < 16 {
                    edges.push((at(i, j), at(i + 1, j), if j == 1 { 50.0 } else { 5.0 }));
                }
                if j + 1 < 3 && i % 3 == 0 {
                    edges.push((at(i, j), at(i, j + 1), 2.0));
                }
            }
        }
        edges.push((at(6, 0), 48, 1.0));
        spec_of(&xy, &edges)
    }

    #[test]
    fn a_wide_network_stays_wide() {
        let geo = wide();
        let out = run(&geo, &[]).unwrap();
        let aspect = |p: &mut dyn Iterator<Item = [f64; 2]>| {
            let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
            for q in p {
                for k in 0..2 {
                    lo[k] = lo[k].min(q[k]);
                    hi[k] = hi[k].max(q[k]);
                }
            }
            (hi[0] - lo[0]) / (hi[1] - lo[1])
        };
        // Without the far leaf, the geography is 5 times wider than high.
        let g = aspect(&mut geo.nodes[..48].iter().map(|v| v.geo));
        let s = aspect(&mut out.nodes[..48].iter().map(|v| v.pos));
        assert!(
            s > g / 2.0 && s < g * 2.0,
            "geographic {g:.2}, schematic {s:.2}"
        );
        // The far leaf is pulled in: the frame stays wider than high.
        let all = aspect(&mut out.nodes.iter().map(|v| v.pos));
        assert!(all > 1.0, "{all:.2}");
        // The crowded east end opens: its nodes are not closer than the west ones.
        let r = check(&geo, &out, &[], &opts());
        assert!(r.min_gap_ratio > 0.2, "{r:?}");
        let again = schematize(&geo, &[], &opts()).unwrap();
        assert_eq!(
            serde_json::to_string(&out).unwrap(),
            serde_json::to_string(&again).unwrap()
        );
    }

    #[test]
    fn deterministic() {
        let mut rng = Rng(5);
        let (geo, turns) = pipeline(&mut rng, 16, true);
        let a = schematize(&geo, &turns, &opts()).map(|s| serde_json::to_string(&s).unwrap());
        let b = schematize(&geo, &turns, &opts()).map(|s| serde_json::to_string(&s).unwrap());
        assert_eq!(a, b);
        assert!(a.is_ok());
    }

    #[test]
    fn chains_are_found_cut_and_numbered() {
        // A path 0-1-2-3 with a branch 2-4 and a triangle 4-5-6-4 (a loop
        // of degree-2 nodes at 4), and a cycle 7-8-9 of degree 2 only.
        let xy = [
            (0.0, 0.0),
            (10.0, 0.0),
            (20.0, 0.0),
            (30.0, 0.0),
            (20.0, 10.0),
            (15.0, 20.0),
            (25.0, 20.0),
            (100.0, 0.0),
            (110.0, 0.0),
            (105.0, 8.0),
        ];
        let edges = [
            (0, 1, 1.0),
            (1, 2, 1.0),
            (2, 3, 1.0),
            (2, 4, 1.0),
            (4, 5, 1.0),
            (5, 6, 1.0),
            (6, 4, 1.0),
            (7, 8, 1.0),
            (8, 9, 1.0),
            (9, 7, 1.0),
        ];
        let s = spec_of(&xy, &edges);
        let ring = geo_rings(&s);
        let mut anchors = vec![false; s.nodes.len()];
        let c = chains(&s, &ring, &mut anchors, true);
        // Every segment in exactly one chain, chains in the order of their
        // first segment, and no chain closes on itself.
        let mut seen = vec![0; edges.len()];
        for (i, ch) in c.chains.iter().enumerate() {
            assert_ne!(ch.a, ch.b);
            assert_eq!(ch.segs.len(), ch.inner.len() + 1);
            for &k in &ch.segs {
                seen[k as usize] += 1;
                assert_eq!(c.chain_of[k as usize], i as u32);
            }
        }
        assert!(seen.iter().all(|&x| x == 1), "{seen:?}");
        let firsts: Vec<u32> = c
            .chains
            .iter()
            .map(|ch| *ch.segs.iter().min().unwrap())
            .collect();
        assert!(firsts.windows(2).all(|w| w[0] < w[1]));
        // 0-1-2 is a chain with inner node 1; the loop at 4 is cut at 5 or 6.
        assert!(c.chains.iter().any(|ch| ch.inner == vec![1]));
        assert!(anchors[5] || anchors[6]);
        assert!(anchors[7], "the cycle is anchored at its smallest node");
        // Without contraction, chain i is segment i with its own ends.
        let mut all = vec![true; s.nodes.len()];
        let c = chains(&s, &ring, &mut all, true);
        assert_eq!(c.contracted(), 0);
        for (i, ch) in c.chains.iter().enumerate() {
            assert_eq!(
                (ch.segs.clone(), ch.a, ch.b),
                (vec![i as u32], s.segments[i].a, s.segments[i].b)
            );
        }
    }

    #[test]
    fn a_chain_turning_back_is_presplit() {
        // A U: east, then north, then west. The last segment points 180°
        // away from the first: the chain is cut before it.
        let xy = [
            (0.0, 0.0),
            (10.0, 0.0),
            (20.0, 0.5),
            (20.5, 10.0),
            (10.0, 10.5),
            (0.0, 10.0),
        ];
        let edges: Vec<(u32, u32, f64)> = (0..5).map(|i| (i, i + 1, 1.0)).collect();
        let s = spec_of(&xy, &edges);
        let ring = geo_rings(&s);
        let mut anchors = vec![false; s.nodes.len()];
        let c = chains(&s, &ring, &mut anchors, true);
        assert!(
            c.chains.len() >= 2 && anchors.iter().any(|&a| a),
            "{:?}",
            c.chains
        );
        let out = run(&s, &[]).unwrap();
        assert_eq!(out.segments.len(), 5);
    }

    #[test]
    fn contraction_keeps_validity_and_straightens_chains() {
        // A wavy chain of 12 nodes between two hubs: with contraction the
        // bends inside paths do not grow, the check passes both ways, and
        // the record says what was done.
        let mut xy: Vec<(f64, f64)> = (0..12)
            .map(|i| (i as f64 * 10.0, if i % 3 == 1 { 2.0 } else { 0.0 }))
            .collect();
        xy.extend([(-10.0, 10.0), (-10.0, -10.0), (120.0, 10.0), (120.0, -10.0)]);
        let mut edges: Vec<(u32, u32, f64)> = (0..11).map(|i| (i, i + 1, 10.0)).collect();
        edges.extend([(0, 12, 1.0), (0, 13, 1.0), (11, 14, 1.0), (11, 15, 1.0)]);
        let turns: Vec<Turn> = (1..11)
            .map(|v| Turn {
                node: v,
                a: v - 1,
                b: v + 1,
                flow: 10.0,
            })
            .collect();
        let geo = spec_of(&xy, &edges);
        let on = run(&geo, &turns).unwrap();
        let off_o = SchematicOptions {
            contract_chains: false,
            ..opts()
        };
        let off = run_with(&geo, &turns, &off_o).unwrap();
        let (r_on, r_off) = (
            check(&geo, &on, &turns, &opts()),
            check(&geo, &off, &turns, &opts()),
        );
        assert!(r_on.bends <= r_off.bends, "{r_on:?} {r_off:?}");
        assert_eq!(on.meta.params["schematic"]["chains"], 1);
        assert_eq!(off.meta.params["schematic"]["chains"], 0);
        assert_eq!(on.meta.params["schematic"]["contract_chains"], true);
    }

    #[test]
    fn without_degree_two_nodes_contraction_changes_nothing() {
        // A star: no inner node, the same layout with and without.
        let xy = [
            (0.0, 0.0),
            (10.0, 1.0),
            (-1.0, 9.0),
            (-8.0, -3.0),
            (4.0, -10.0),
        ];
        let edges = [(0, 1, 5.0), (0, 2, 3.0), (0, 3, 2.0), (0, 4, 1.0)];
        let geo = spec_of(&xy, &edges);
        let on = run(&geo, &[]).unwrap();
        let off = run_with(
            &geo,
            &[],
            &SchematicOptions {
                contract_chains: false,
                ..opts()
            },
        )
        .unwrap();
        for (a, b) in on.segments.iter().zip(&off.segments) {
            assert_eq!(a.path, b.path);
        }
        for (a, b) in on.nodes.iter().zip(&off.nodes) {
            assert_eq!(a.pos, b.pos);
        }
    }

    #[test]
    fn random_instances_with_and_without_contraction() {
        let light = SchematicOptions {
            starts: 1,
            improve_rounds: 2,
            ..opts()
        };
        let off = SchematicOptions {
            contract_chains: false,
            ..light.clone()
        };
        let (ok_on, inf, total) = trial(21, 24, (5, 24), true, &light);
        let (ok_off, _, _) = trial(21, 24, (5, 24), true, &off);
        eprintln!("contraction: {ok_on} ok; without: {ok_off} ok; of {total} ({inf} degree > 8)");
        assert!(
            ok_on >= ok_off,
            "contraction lost feasibility: {ok_on} < {ok_off}"
        );
    }
}
