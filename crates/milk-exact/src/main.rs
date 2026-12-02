//! Heuristic against optimum: random instances of growing size.
//!
//! ```text
//! cargo run --release --manifest-path crates/milk-exact/Cargo.toml -- [SIZES…]
//! ```

use milkflow::model::{Pair, Place, Problem};
use milkflow::skeleton::{self, PruneOptions};
use milk_exact::optimal_skeleton;
use std::time::{Duration, Instant};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Places on a square, volumes of a gravity model with noise, the `keep`
/// heaviest pairs of each origin.
fn instance(rng: &mut Rng, n: usize, keep: usize) -> Problem {
    let places: Vec<Place> = (0..n)
        .map(|i| Place { id: format!("p{i}"), label: format!("p{i}"), x: (rng.unit() * 1000.0).round(), y: (rng.unit() * 1000.0).round(), internal: 0.0, members: 1 })
        .collect();
    let mass: Vec<f64> = (0..n).map(|_| 1.0 + 20.0 * rng.unit() * rng.unit()).collect();
    let mut pairs = Vec::new();
    for o in 0..n {
        let mut out: Vec<Pair> = (0..n)
            .filter(|&d| d != o)
            .map(|d| {
                let (dx, dy) = (places[o].x - places[d].x, places[o].y - places[d].y);
                let value = mass[o] * mass[d] / (1.0 + (dx * dx + dy * dy).sqrt() / 100.0) * (0.5 + rng.unit());
                Pair { o: o as u32, d: d as u32, value }
            })
            .collect();
        out.sort_by(|a, b| b.value.total_cmp(&a.value).then(a.d.cmp(&b.d)));
        out.truncate(keep);
        pairs.extend(out);
    }
    pairs.sort_by_key(|p| (p.o, p.d));
    let total = pairs.iter().map(|p| p.value).sum();
    Problem { places, pairs, total, internal: 0.0, user_edges: None, boundary: vec![], crs: None, units: None, warnings: vec![] }
}

fn main() {
    let sizes: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let sizes = if sizes.is_empty() { vec![6, 8, 10, 12] } else { sizes };
    let limit = Duration::from_secs(60);
    println!("{:>3} {:>4} {:>5} {:>6} {:>6} {:>10} {:>9} {:>9} {:>8} {:>8}", "n", "seed", "pares", "arest.", "colun.", "status", "heur.", "exato", "gap %", "tempo s");
    for &n in &sizes {
        for seed in 1..=5u64 {
            let mut rng = Rng(1000 * n as u64 + seed);
            let p = instance(&mut rng, n, 4);
            let design = vec![true; p.pairs.len()];
            let start = skeleton::delaunay(&p);
            let mu = 4.0 * skeleton::reference_scale(&p, &design, &start);
            let h = skeleton::prune(&p, &design, &start, &PruneOptions { mu, max_stretch: None, keep_connected: false });
            let jh = skeleton::objective(&p, &design, &h, mu);
            let t = Instant::now();
            match optimal_skeleton(&p, &design, &start, mu, Some(&h), limit) {
                Err(e) => println!("{n:>3} {seed:>4} erro: {e}"),
                Ok(x) => {
                    let secs = t.elapsed().as_secs_f64();
                    // The exact skeleton, valued by the library, not by the solver.
                    let je = x.skeleton.as_ref().map_or(f64::NAN, |s| skeleton::objective(&p, &design, s, mu));
                    let gap = 100.0 * (jh - je) / je;
                    let agree = (je - x.obj).abs() <= 1e-6 * je.abs().max(1.0);
                    println!(
                        "{n:>3} {seed:>4} {:>5} {:>6} {:>6} {:>10} {jh:>9.1} {je:>9.1} {gap:>8.3} {secs:>8.2}{}",
                        p.pairs.len(), start.edges.len(), x.cols, format!("{:?}", x.status),
                        if agree { "" } else { "  (valor do solver difere do recalculado)" }
                    );
                    if x.bound.is_finite() && (x.obj - x.bound).abs() > 1e-6 * x.obj.abs() {
                        println!("          limite inferior provado: {:.1}", x.bound);
                    }
                }
            }
        }
    }
}
