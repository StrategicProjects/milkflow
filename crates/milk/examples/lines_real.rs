//! The lines mode on a real input that has no category: an artificial one
//! is made in memory, to measure time and crossings on a realistic network
//! and to look at the drawing. Nothing is written but the figures asked
//! for with `--svg`.
//!
//! ```text
//! cargo run --release -p milkflow --example lines_real -- INPUT.json [band|origin|distance] [--schematic] [--svg DIR] [--flow]
//! ```
//!
//! - `band` (default): the category of a flow is its volume band, eight
//!   bands of equal count over the flows sorted by value;
//! - `origin`: the last character of the origin id;
//! - `distance`: the straight distance from origin to destination, in
//!   three bands of equal count (`curta`, `média`, `longa`).
//!
//! `--svg DIR` writes `DIR/<stem>-<scheme>-linhas.svg` (and
//! `-linhas-esquematico.svg` with `--schematic`); `--flow` draws the lines
//! with widths by volume.

use milkflow::lanes;
use milkflow::model::Input;
use milkflow::pipeline::{self, Options};
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args
        .first()
        .expect("usage: lines_real INPUT.json [band|origin] [--schematic]");
    let scheme = args.get(1).map(String::as_str).unwrap_or("band");
    let schematic = args.iter().any(|a| a == "--schematic");
    let flow = args.iter().any(|a| a == "--flow");
    let out = args
        .iter()
        .position(|a| a == "--svg")
        .and_then(|k| args.get(k + 1))
        .map(std::path::PathBuf::from);
    let text = std::fs::read_to_string(path).expect("readable input");
    let mut input: Input = serde_json::from_str(&text).expect("an input");
    match scheme {
        "distance" => {
            let at: std::collections::HashMap<&str, (f64, f64)> = input
                .nodes
                .iter()
                .map(|n| (n.id.as_str(), (n.x, n.y)))
                .collect();
            let dist: Vec<f64> = input
                .flows
                .iter()
                .map(
                    |f| match (at.get(f.origin.as_str()), at.get(f.destination.as_str())) {
                        (Some(a), Some(b)) => ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt(),
                        _ => 0.0,
                    },
                )
                .collect();
            let mut order: Vec<usize> = (0..dist.len()).collect();
            order.sort_by(|&a, &b| dist[a].total_cmp(&dist[b]).then(a.cmp(&b)));
            let n = order.len().max(1);
            let names = ["curta", "média", "longa"];
            let mut cats = vec![String::new(); dist.len()];
            for (r, &k) in order.iter().enumerate() {
                cats[k] = names[r * 3 / n].to_string();
            }
            for (f, c) in input.flows.iter_mut().zip(cats) {
                f.category = Some(c);
            }
        }
        "origin" => {
            for f in &mut input.flows {
                f.category = f.origin.chars().last().map(|c| c.to_string());
            }
        }
        _ => {
            let mut order: Vec<usize> = (0..input.flows.len()).collect();
            order.sort_by(|&a, &b| {
                input.flows[a]
                    .value
                    .total_cmp(&input.flows[b].value)
                    .then(a.cmp(&b))
            });
            let n = order.len().max(1);
            for (r, &k) in order.iter().enumerate() {
                input.flows[k].category = Some(format!("band{}", r * 8 / n));
            }
        }
    }
    let opts = Options {
        schematic,
        ..Options::default()
    };
    let t0 = Instant::now();
    let run = pipeline::run(&input, &opts).expect("a run");
    let total = t0.elapsed();
    let s = &run.spec;
    let t1 = Instant::now();
    let orders = lanes::order(s);
    let ordering = t1.elapsed();
    let (forced, free) = lanes::crossings_by_kind(s);
    let bound = lanes::lower_bound(s);
    let lines: usize = s.segments.iter().map(|g| g.lines.len()).sum();
    println!(
        "{path} ({scheme}): {} places, {} pairs, {} segments, {} lines, {} categories; crossings {} ({forced} forced, \
         {free} by the order), lower bound {bound}; run {total:.2?}, ordering alone {ordering:.2?}",
        s.nodes.len(),
        run.problem.pairs.len(),
        s.segments.len(),
        lines,
        s.legend.categories.len(),
        s.meta.metrics.line_crossings.unwrap_or(0),
    );
    let same = orders
        .iter()
        .zip(&s.segments)
        .all(|(o, g)| o.iter().copied().eq(g.lines.iter().map(|l| l.category)));
    println!("  order recomputed equal: {same}");
    if let Some(r) = &run.schematic {
        match r {
            Ok(sch) => {
                let again = lanes::order(sch);
                let equal = again
                    .iter()
                    .zip(&s.segments)
                    .all(|(o, g)| o.iter().copied().eq(g.lines.iter().map(|l| l.category)));
                println!(
                    "  schematic: crossings {}, order recomputed on the schematic geometry equal to the geographic: {equal}",
                    sch.meta.metrics.line_crossings.unwrap_or(0)
                );
            }
            Err(e) => println!("  schematic: none ({e})"),
        }
    }
    if let Some(dir) = out {
        let stem = std::path::Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut run = run;
        if flow {
            run.style.line_width = milkflow::svg::LineWidth::Flow;
        }
        let suffix = if flow { "-fluxo" } else { "" };
        let geo = dir.join(format!("{stem}-{scheme}-linhas{suffix}.svg"));
        std::fs::write(&geo, run.svg()).expect("writable");
        println!("  {}", geo.display());
        if let Some(svg) = run.schematic_svg() {
            let sch = dir.join(format!("{stem}-{scheme}-linhas{suffix}-esquematico.svg"));
            std::fs::write(&sch, svg).expect("writable");
            println!("  {}", sch.display());
        }
    }
}
