//! A synthetic corridor figure and its baseline, to look at the drawing.
//!
//! `cargo run -p milkflow --example svg_demo -- <dir>` writes `corredores.svg`
//! and `pares.svg` in `<dir>` (default: the current directory). The data are
//! invented: places of Pernambuco at roughly their positions (km), a
//! corridor network drawn by hand and loads that look plausible.

use milkflow::svg::{Style, render, render_pairs};
use milkflow::{
    Accounting, FlowSpec, Legend, Meta, Metrics, Pair, Place, Problem, SpecNode, SpecSegment,
    WidthClass,
};

/// (id, label, longitude, latitude, size, internal, residual).
const PLACES: [(&str, &str, f64, f64, f64, f64, f64); 26] = [
    ("rec", "Recife", -34.88, -8.05, 182_000.0, 40_000.0, 6_000.0),
    ("oli", "Olinda", -34.86, -8.01, 61_000.0, 0.0, 1_500.0),
    (
        "jab",
        "Jaboatão dos Guararapes",
        -34.99,
        -8.13,
        88_000.0,
        9_000.0,
        2_200.0,
    ),
    ("pau", "Paulista", -34.88, -7.94, 42_000.0, 0.0, 900.0),
    (
        "cab",
        "Cabo de Santo Agostinho",
        -35.03,
        -8.29,
        30_000.0,
        0.0,
        1_800.0,
    ),
    ("cam", "Camaragibe", -34.98, -8.02, 27_000.0, 0.0, 0.0),
    (
        "slm",
        "São Lourenço da Mata",
        -35.03,
        -7.99,
        15_000.0,
        0.0,
        600.0,
    ),
    ("iga", "Igarassu", -34.91, -7.83, 14_000.0, 0.0, 700.0),
    ("goi", "Goiana", -35.00, -7.56, 9_000.0, 0.0, 1_100.0),
    (
        "vit",
        "Vitória de Santo Antão",
        -35.29,
        -8.12,
        16_000.0,
        2_000.0,
        500.0,
    ),
    ("car", "Caruaru", -35.98, -8.28, 38_000.0, 12_000.0, 2_500.0),
    ("gra", "Gravatá", -35.56, -8.20, 7_000.0, 0.0, 0.0),
    ("bez", "Bezerros", -35.75, -8.23, 4_000.0, 0.0, 300.0),
    ("lim", "Limoeiro", -35.45, -7.87, 5_500.0, 0.0, 400.0),
    ("cpa", "Carpina", -35.25, -7.85, 8_000.0, 0.0, 0.0),
    ("naz", "Nazaré da Mata", -35.23, -7.74, 3_000.0, 0.0, 200.0),
    ("pal", "Palmares", -35.59, -8.68, 5_000.0, 0.0, 800.0),
    ("esc", "Escada", -35.22, -8.36, 4_200.0, 0.0, 0.0),
    ("ipo", "Ipojuca", -35.06, -8.40, 11_000.0, 0.0, 1_000.0),
    (
        "gar",
        "Garanhuns",
        -36.49,
        -8.89,
        13_000.0,
        4_000.0,
        1_600.0,
    ),
    ("bjd", "Belo Jardim", -36.42, -8.33, 4_800.0, 0.0, 200.0),
    (
        "scc",
        "Santa Cruz do Capibaribe",
        -36.20,
        -7.95,
        9_500.0,
        0.0,
        1_200.0,
    ),
    ("sur", "Surubim", -35.75, -7.83, 3_500.0, 0.0, 0.0),
    ("pes", "Pesqueira", -36.69, -8.36, 3_200.0, 0.0, 400.0),
    ("arc", "Arcoverde", -37.05, -8.42, 6_500.0, 0.0, 900.0),
    (
        "ser",
        "Serra Talhada",
        -38.30,
        -7.99,
        7_500.0,
        1_500.0,
        1_300.0,
    ),
];

/// Corridor junctions (no origin nor destination).
const JUNCTIONS: [(&str, f64, f64); 2] = [("j-br232", -35.12, -8.10), ("j-br101n", -34.95, -7.90)];

/// Segments as (from, to, flow a→b, flow b→a).
const SEGMENTS: [(&str, &str, f64, f64); 35] = [
    ("rec", "oli", 52_000.0, 48_000.0),
    ("rec", "jab", 60_000.0, 63_000.0),
    ("rec", "cam", 30_000.0, 27_000.0),
    ("oli", "pau", 34_000.0, 31_000.0),
    ("pau", "iga", 14_000.0, 13_500.0),
    ("iga", "goi", 6_000.0, 5_800.0),
    ("jab", "cab", 24_000.0, 22_000.0),
    ("cab", "ipo", 9_000.0, 9_400.0),
    ("cab", "esc", 3_000.0, 2_600.0),
    ("esc", "pal", 2_500.0, 2_300.0),
    ("cam", "slm", 9_000.0, 8_500.0),
    ("jab", "j-br232", 21_000.0, 20_000.0),
    ("j-br232", "vit", 18_000.0, 17_500.0),
    ("slm", "j-br232", 3_000.0, 2_800.0),
    ("vit", "gra", 11_000.0, 10_000.0),
    ("gra", "bez", 9_500.0, 9_000.0),
    ("bez", "car", 9_000.0, 8_700.0),
    ("car", "bjd", 4_500.0, 4_200.0),
    ("bjd", "pes", 2_800.0, 2_600.0),
    ("pes", "arc", 2_400.0, 2_300.0),
    ("arc", "ser", 1_500.0, 1_400.0),
    ("car", "gar", 3_800.0, 3_600.0),
    ("car", "scc", 4_200.0, 4_000.0),
    ("scc", "sur", 1_200.0, 1_000.0),
    ("sur", "lim", 1_600.0, 1_400.0),
    ("lim", "cpa", 3_200.0, 3_000.0),
    ("cpa", "naz", 1_900.0, 1_700.0),
    ("cpa", "j-br101n", 5_500.0, 5_000.0),
    ("j-br101n", "pau", 7_000.0, 6_800.0),
    ("j-br101n", "slm", 1_200.0, 1_100.0),
    ("naz", "goi", 900.0, 800.0),
    ("pal", "gar", 700.0, 650.0),
    ("ipo", "esc", 1_100.0, 900.0),
    ("cam", "j-br101n", 2_000.0, 1_900.0),
    ("vit", "cpa", 1_300.0, 1_200.0),
];

/// Longitude and latitude to rough planar km.
fn km(lon: f64, lat: f64) -> [f64; 2] {
    [(lon + 35.0) * 110.0, (lat + 8.0) * 110.0]
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut nodes: Vec<SpecNode> = PLACES
        .iter()
        .map(
            |&(id, label, lon, lat, size, internal, residual)| SpecNode {
                id: id.into(),
                kind: "place",
                geo: km(lon, lat),
                pos: km(lon, lat),
                size,
                internal,
                residual_out: residual * 0.6,
                residual_in: residual * 0.4,
                label: label.into(),
                members: if internal > 0.0 { 3 } else { 1 },
            },
        )
        .collect();
    for &(id, lon, lat) in &JUNCTIONS {
        nodes.push(SpecNode {
            id: id.into(),
            kind: "junction",
            geo: km(lon, lat),
            pos: km(lon, lat),
            size: 0.0,
            internal: 0.0,
            residual_out: 0.0,
            residual_in: 0.0,
            label: String::new(),
            members: 0,
        });
    }
    let index = |id: &str| nodes.iter().position(|n| n.id == id).expect("known id") as u32;

    let breaks = [0.0, 5_000.0, 12_000.0, 30_000.0, 70_000.0, 130_000.0];
    let class_of = |f: f64| (0..5).rev().find(|&k| f >= breaks[k]).unwrap_or(0) as u8;
    let segments: Vec<SpecSegment> = SEGMENTS
        .iter()
        .enumerate()
        .map(|(k, &(a, b, ab, ba))| {
            let (ia, ib) = (index(a), index(b));
            SpecSegment {
                id: k as u32,
                a: ia,
                b: ib,
                path: vec![nodes[ia as usize].pos, nodes[ib as usize].pos],
                flow_ab: ab,
                flow_ba: ba,
                class: class_of(ab + ba),
                lines: Vec::new(),
            }
        })
        .collect();
    let width_classes = (0..5)
        .map(|k| WidthClass {
            class: k as u8,
            min: breaks[k].max(1_300.0),
            max: breaks[k + 1],
        })
        .collect();

    // A rough outline of the state, closed.
    let outline: Vec<[f64; 2]> = [
        (-34.80, -7.50),
        (-35.30, -7.45),
        (-36.40, -7.70),
        (-37.20, -7.40),
        (-38.60, -7.60),
        (-38.70, -8.30),
        (-37.40, -8.80),
        (-36.40, -9.10),
        (-35.40, -8.95),
        (-35.05, -8.60),
        (-34.95, -8.30),
        (-34.85, -8.00),
        (-34.80, -7.50),
    ]
    .iter()
    .map(|&(lon, lat)| km(lon, lat))
    .collect();

    let spec = FlowSpec {
        version: "0.0",
        crs: Some("local".into()),
        units: Some("km".into()),
        meta: Meta {
            params: serde_json::Value::Null,
            accounting: Accounting {
                total: 1_000_000.0,
                routed: 820_000.0,
                internal: 60_000.0,
                filtered: 110_000.0,
                unroutable: 10_000.0,
                pairs: 650,
                pairs_routed: 180,
            },
            metrics: Metrics::default(),
            warnings: vec![],
            aggregation: None,
        },
        nodes,
        segments,
        legend: Legend {
            width_classes,
            categories: Vec::new(),
        },
        boundary: vec![outline],
    };

    // The baseline: pairs by a gravity model between the places.
    let places: Vec<Place> = PLACES
        .iter()
        .map(|&(id, label, lon, lat, _, internal, _)| {
            let [x, y] = km(lon, lat);
            Place {
                id: id.into(),
                label: label.into(),
                x,
                y,
                internal,
                members: 1,
            }
        })
        .collect();
    let mut pairs = Vec::new();
    for (o, p) in PLACES.iter().enumerate() {
        for (d, q) in PLACES.iter().enumerate() {
            if o == d {
                continue;
            }
            let (a, b) = (&places[o], &places[d]);
            let dist = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt().max(3.0);
            let value = (p.4 * q.4).sqrt() * 20.0 / dist;
            pairs.push(Pair {
                o: o as u32,
                d: d as u32,
                value: value.round(),
            });
        }
    }
    let total = pairs.iter().map(|p| p.value).sum::<f64>() + 60_000.0;
    let mut by_value: Vec<usize> = (0..pairs.len()).collect();
    by_value.sort_by(|&a, &b| pairs[b].value.total_cmp(&pairs[a].value));
    let mut show = vec![false; pairs.len()];
    for &p in by_value.iter().take(120) {
        show[p] = true;
    }
    let problem = Problem {
        places,
        pairs,
        total,
        internal: 60_000.0,
        user_edges: None,
        boundary: spec.boundary.clone(),
        crs: None,
        units: None,
        warnings: vec![],
    };

    let style = Style {
        title: "Viagens diárias entre municípios de Pernambuco (dados fictícios)".into(),
        ..Style::default()
    };
    let corridors = render(&spec, &style);
    let baseline = render_pairs(&problem, &show, &spec, &style);
    std::fs::write(format!("{dir}/corredores.svg"), corridors).expect("write corredores.svg");
    std::fs::write(format!("{dir}/pares.svg"), baseline).expect("write pares.svg");
    eprintln!("wrote {dir}/corredores.svg and {dir}/pares.svg");
}
