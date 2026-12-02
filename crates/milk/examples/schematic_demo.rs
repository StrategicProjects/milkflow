//! The schematic layout on real data, to look at.
//!
//! `cargo run --release -p milk --example schematic_demo -- DATA_DIR OUT_DIR [case]`
//!
//! For each case (`rmr_municipios`, `rmr_zonas`, `regic_pe`) reads
//! `DATA_DIR/<case>.json`, runs the pipeline as the command line does, then
//! the schematic layout, and writes in `OUT_DIR` the geographic and the
//! schematic SVG (and PNG, when `rsvg-convert` is found), with a summary of
//! the check on standard output. Options of the layout can be given as
//! `key=value` after the arguments (see `main`); with `DIAG=1` in the
//! environment the 25 heaviest turns are listed with their angles.

use milkflow::model::{Error, Input};
use milkflow::schematize::{SchematicOptions, check, schematize};
use milkflow::{filter, flowmodel, problem, route, skeleton, spec, svg};
use std::path::{Path, PathBuf};
use std::time::Instant;

const RSVG: &str = "/opt/homebrew/bin/rsvg-convert";

fn png(svg_path: &Path) {
    if Path::new(RSVG).exists() {
        let out = svg_path.with_extension("png");
        let _ = std::process::Command::new(RSVG)
            .arg("-o")
            .arg(&out)
            .arg(svg_path)
            .status();
    }
}

fn run(
    data: &Path,
    out: &Path,
    name: &str,
    group: bool,
    k: usize,
    sopts: &SchematicOptions,
) -> Result<(), Error> {
    let path = data.join(format!("{name}.json"));
    let text =
        std::fs::read_to_string(&path).map_err(|e| Error(format!("{}: {e}", path.display())))?;
    let input: Input = serde_json::from_str(&text).map_err(|e| Error(e.to_string()))?;
    let problem = problem::build(&input, group)?;
    let design = filter::top_k(&problem, k);
    let represent = filter::all(&problem);
    let start = skeleton::delaunay(&problem);
    let scale = skeleton::reference_scale(&problem, &design, &start);
    let opts = skeleton::PruneOptions {
        mu: 4.0 * scale,
        max_stretch: None,
        keep_connected: true,
    };
    let skel = skeleton::prune(&problem, &design, &start, &opts);
    let routing = route::route(&problem, &skel, &represent);
    let turns = flowmodel::turns(&problem, &routing);
    let geo = spec::build(
        &problem,
        &skel,
        &routing,
        &represent,
        input.nodes.len(),
        serde_json::json!({}),
    );

    let mut style = svg::Style {
        title: format!("{name} — geográfico"),
        ..Default::default()
    };
    if geo.nodes.len() > 60 {
        style.radius_min = 1.6;
        style.radius_max = 8.0;
        style.class_widths = vec![1.2, 2.4, 4.2, 6.5, 10.0];
    }
    let height = |s: &milkflow::FlowSpec| {
        let pts: Vec<[f64; 2]> = s.nodes.iter().map(|n| n.pos).collect();
        let sx = pts.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max)
            - pts.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
        let sy = pts.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max)
            - pts.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        if sx > 0.0 && sy > 0.0 {
            (900.0 * sy / sx + 200.0).clamp(520.0, 1500.0)
        } else {
            700.0
        }
    };
    let mut geo_plain = geo.clone();
    geo_plain.boundary.clear();
    style.height = height(&geo_plain);
    let f = out.join(format!("{name}-geo.svg"));
    std::fs::write(&f, svg::render(&geo_plain, &style)).map_err(|e| Error(e.to_string()))?;
    png(&f);

    let t0 = Instant::now();
    let result = schematize(&geo, &turns, sopts);
    let dt = t0.elapsed().as_secs_f64();
    let deg = {
        let mut d = vec![0usize; geo.nodes.len()];
        for s in &geo.segments {
            d[s.a as usize] += 1;
            d[s.b as usize] += 1;
        }
        d.into_iter().max().unwrap_or(0)
    };
    println!(
        "{name}: {} nós, {} trechos, grau máximo {deg}, {} turns",
        geo.nodes.len(),
        geo.segments.len(),
        turns.len()
    );
    match result {
        Ok(sch) => {
            let r = check(&geo, &sch, &turns, sopts);
            let g = check(
                &geo,
                &geo,
                &turns,
                &SchematicOptions {
                    sector_slack: 4,
                    ..sopts.clone()
                },
            );
            println!("  esquemático em {dt:.3} s; violações: {}", r.summary());
            println!(
                "  dobras: custo ponderado {:.0} (médio {:.3} por unidade de fluxo de passagem; geográfico, por setor: {:.3}); {} dobras internas",
                r.bend_cost, r.bend_cost_mean, g.bend_cost_mean, r.bends
            );
            println!(
                "  setores fora do mais próximo: {} pontas; deslocamento médio {:.3}, máximo {:.3} (fração da diagonal)",
                r.sector_deviations, r.displacement_mean, r.displacement_max
            );
            println!(
                "  comprimento relativo {:.2}; menor distância entre nós / mediana dos trechos: {:.3} (geográfico {:.3})",
                r.length_ratio, r.min_gap_ratio, r.geo_min_gap_ratio
            );
            println!("  params {}", sch.meta.params["schematic"]);
            if std::env::var("DIAG").is_ok() {
                let dir = |s: &milkflow::FlowSpec, k: usize, u: u32| {
                    let g = &s.segments[k];
                    let (p, q) = if g.a == u {
                        (g.path[0], g.path[1])
                    } else {
                        (g.path[g.path.len() - 1], g.path[g.path.len() - 2])
                    };
                    // Diagnostics only: trigonometry is fine here.
                    (q[1] - p[1]).atan2(q[0] - p[0]).to_degrees()
                };
                let seg = |u: u32, v: u32| {
                    geo.segments
                        .iter()
                        .position(|g| (g.a == u && g.b == v) || (g.a == v && g.b == u))
                };
                let mut ts = turns.clone();
                ts.sort_by(|a, b| b.flow.total_cmp(&a.flow));
                for t in ts.iter().take(25) {
                    let (Some(e), Some(f)) = (seg(t.node, t.a), seg(t.node, t.b)) else {
                        continue;
                    };
                    let ang = |s: &milkflow::FlowSpec| {
                        let d = (dir(s, e, t.node) - dir(s, f, t.node)).abs();
                        if d > 180.0 { 360.0 - d } else { d }
                    };
                    println!(
                        "    turn at {:>24} flow {:>9.0}: geo {:5.1}°, sch {:5.1}° (deg {})",
                        geo.nodes[t.node as usize].label,
                        t.flow,
                        ang(&geo),
                        ang(&sch),
                        geo.segments
                            .iter()
                            .filter(|g| g.a == t.node || g.b == t.node)
                            .count()
                    );
                }
            }
            let mut st = style.clone();
            st.title = format!("{name} — esquemático");
            st.height = height(&sch);
            let f = out.join(format!("{name}-esquematico.svg"));
            std::fs::write(&f, svg::render(&sch, &st)).map_err(|e| Error(e.to_string()))?;
            png(&f);
        }
        Err(e) => println!("  esquemático falhou em {dt:.3} s: {e}"),
    }
    Ok(())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let data = PathBuf::from(args.next().unwrap_or_else(|| "data".into()));
    let out = PathBuf::from(args.next().unwrap_or_else(|| "out".into()));
    let mut only = None;
    let mut sopts = SchematicOptions::default();
    // Options as `key=value` (exploration): spread, cells, radius, slack,
    // length, bend, turn, straight, sector, disp, clear, crowd.
    for a in args {
        let Some((k, v)) = a.split_once('=') else {
            only = Some(a);
            continue;
        };
        let x: f64 = v.parse().expect("number");
        match k {
            "spread" => sopts.spread = x,
            "bridge" => sopts.bridge_cap = x,
            "spacing" => sopts.spacing = x,
            "sps" => sopts.steps_per_spacing = x,
            "cells" => sopts.cells_per_node = x,
            "radius" => sopts.radius = x as i32,
            "slack" => sopts.sector_slack = x as u8,
            "rounds" => sopts.improve_rounds = x as usize,
            "par" => sopts.w_parallel = x,
            "kink" => sopts.w_kink = x,
            "starts" => sopts.starts = x as usize,
            "hub" => sopts.hub_room = x,
            "move" => sopts.move_radius = x as i32,
            "length" => sopts.w_length = x,
            "bend" => sopts.w_bend = x,
            "turn" => sopts.w_turn = x,
            "straight" => sopts.w_straight = x,
            "sector" => sopts.w_sector = x,
            "disp" => sopts.w_displacement = x,
            "clear" => sopts.w_clearance = x,
            "crowd" => sopts.w_crowding = x,
            _ => panic!("unknown option {k}"),
        }
    }
    std::fs::create_dir_all(&out).expect("output directory");
    let cases = [
        ("rmr_municipios", false, 3),
        ("rmr_zonas", true, 3),
        ("regic_pe", false, 1),
    ];
    for (name, group, k) in cases {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        if let Err(e) = run(&data, &out, name, group, k, &sopts) {
            eprintln!("{name}: {e}");
        }
    }
}
