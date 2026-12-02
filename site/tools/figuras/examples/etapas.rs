//! The pipeline step by step, as shown on the site, checked against
//! `pipeline::run`: `cargo run --example etapas -- cidade.json`.
use milkflow::model::Input;
use milkflow::pipeline::{self, Options};
use milkflow::schematize::{self, SchematicOptions};
use milkflow::skeleton::{self, PruneOptions};
use milkflow::svg::{self, Style};
use milkflow::{filter, flowmodel, problem, route, spec};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: etapas cidade.json")?;
    let input: Input = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let params = serde_json::json!({ "group": true, "k": 3, "mu": 4.0, "max_stretch": null,
                                     "skeleton": "delaunay", "represent": "all" });
    // ---8<--- steps
    let problem  = problem::build(&input, true)?;                        // (a) (b)
    let design   = filter::top_k(&problem, 3);                           // (c)
    let start    = skeleton::delaunay(&problem);                         // (d)
    let scale    = skeleton::reference_scale(&problem, &design, &start);
    let prune    = PruneOptions { mu: 4.0 * scale, max_stretch: None, keep_connected: true };
    let corridor = skeleton::prune(&problem, &design, &start, &prune);    // (e)
    let all      = filter::all(&problem);
    let routing  = route::route(&problem, &corridor, &all);              // (f)
    let spec     = spec::build(&problem, &corridor, &routing, &all, input.nodes.len(), params); // (g) (h)
    let turns    = flowmodel::turns(&problem, &routing);
    let esq      = schematize::schematize(&spec, &turns, &SchematicOptions::default()); // (i)
    let svg      = svg::render(&spec, &Style::fitted(&spec, &Style::default()));       // (j)
    // ---8<---
    let one = pipeline::run(&input, &Options { group: true, schematic: true, ..Options::default() })?;
    assert_eq!(serde_json::to_string(&spec)?, serde_json::to_string(&one.spec)?);
    assert_eq!(svg, one.svg());
    let esq = esq?;
    assert_eq!(serde_json::to_string(&esq)?, serde_json::to_string(one.schematic.unwrap().as_ref().unwrap())?);
    println!("etapas: the same spec, figure and schematic layout as pipeline::run");
    Ok(())
}
