//! Golden tests: small fixed inputs whose spec JSON and SVG are compared
//! byte for byte with the files in `tests/golden/` (plan, section 6,
//! levels 1–3: the same input gives the same bytes).
//!
//! ## Updating the expected files
//!
//! When a change of the output is intended, regenerate the files, read the
//! diff, and commit them together with the change:
//!
//! ```text
//! MILK_BLESS=1 cargo test -p milkflow --test golden
//! git diff crates/milk/tests/golden/
//! ```
//!
//! Without `MILK_BLESS`, a missing or different file is a failure, and the
//! message shows the first line that differs.

mod common;

use common::*;
use milkflow::model::Input;
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
}

fn bless() -> bool {
    std::env::var_os("MILK_BLESS").is_some_and(|v| !v.is_empty() && v != "0")
}

fn compare(file: &str, got: &str) {
    let path = dir().join(file);
    if bless() {
        std::fs::create_dir_all(dir()).unwrap();
        std::fs::write(&path, got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{}: {e}; run with MILK_BLESS=1 to create it",
            path.display()
        )
    });
    if want != got {
        let line = want
            .lines()
            .zip(got.lines())
            .position(|(a, b)| a != b)
            .unwrap_or(want.lines().count().min(got.lines().count()));
        panic!(
            "{file} differs from the golden file at line {}:\n  want: {}\n  got:  {}\n(run with MILK_BLESS=1 to accept the new output)",
            line + 1,
            want.lines().nth(line).unwrap_or("<end of file>"),
            got.lines().nth(line).unwrap_or("<end of file>")
        );
    }
}

fn golden(name: &str, input: &Input, o: &Opts) {
    let out = run_checked(name, input, o);
    let pretty = serde_json::to_string_pretty(&out.spec).unwrap() + "\n";
    compare(&format!("{name}.spec.json"), &pretty);
    compare(&format!("{name}.svg"), &out.svg);
    compare(&format!("{name}-pares.svg"), &out.svg_all);
}

/// A triangle with a tail: the smallest case where pruning removes an edge.
#[test]
fn golden_triangle() {
    let i = input(
        vec![
            labelled("a", 0.0, 0.0, "Alfa"),
            labelled("b", 40.0, 0.0, "Beta"),
            labelled("c", 20.0, 30.0, "Gama"),
            labelled("d", 60.0, 25.0, "Delta"),
        ],
        vec![
            flow("a", "b", 120.0),
            flow("b", "a", 80.0),
            flow("a", "c", 15.0),
            flow("c", "d", 40.0),
            flow("d", "a", 7.5),
            flow("b", "b", 9.0),
        ],
    );
    golden("triangulo", &i, &Opts::default());
}

/// Groups, internal flow, a filtered pair and a boundary.
#[test]
fn golden_groups() {
    let mut i = input(
        vec![
            grouped("r1", 0.0, 0.0, "Recife"),
            grouped("r2", 4.0, 2.0, "Recife"),
            grouped("o1", 6.0, 12.0, "Olinda"),
            labelled("j", -10.0, -6.0, "Jaboatão"),
            labelled("c", 30.0, -4.0, "Cabo & <Ipojuca>"),
            labelled("p", 20.0, 14.0, "Paulista"),
        ],
        vec![
            flow("r1", "r2", 500.0),
            flow("r1", "o1", 300.0),
            flow("o1", "r2", 260.0),
            flow("j", "r1", 410.0),
            flow("r2", "j", 380.0),
            flow("c", "r1", 90.0),
            flow("p", "o1", 120.0),
            flow("p", "c", 2.0),
            flow("c", "p", 1.0),
            flow("j", "p", 3.0),
        ],
    );
    i.boundary = vec![vec![
        [-14.0, -10.0],
        [34.0, -10.0],
        [34.0, 18.0],
        [-14.0, 18.0],
        [-14.0, -10.0],
    ]];
    i.crs = Some("EPSG:31985".into());
    i.units = Some("km".into());
    golden(
        "grupos",
        &i,
        &Opts {
            group: true,
            k: 1,
            represent_all: false,
            ..Opts::default()
        },
    );
}

/// A star given as the user's skeleton: the hub is a pass-through.
#[test]
fn golden_user_star() {
    let mut nodes = vec![node("hub", 0.0, 0.0)];
    let leaves = [
        (10.0, 0.0),
        (0.0, 10.0),
        (-10.0, 0.0),
        (0.0, -10.0),
        (7.0, 7.0),
    ];
    for (k, &(x, y)) in leaves.iter().enumerate() {
        nodes.push(labelled(&format!("f{k}"), x, y, &format!("Folha {k}")));
    }
    let mut i = input(
        nodes,
        vec![
            flow("f0", "f2", 50.0),
            flow("f1", "f3", 50.0),
            flow("f4", "f2", 5000.0),
            flow("f3", "f0", 0.5),
            flow("hub", "f4", 1200.0),
        ],
    );
    i.skeleton = Some(
        (0..5)
            .map(|k| ["hub".to_string(), format!("f{k}")])
            .collect(),
    );
    golden(
        "estrela",
        &i,
        &Opts {
            user_skeleton: true,
            ..Opts::default()
        },
    );
}

/// Collinear places and values across six orders of magnitude.
#[test]
fn golden_line() {
    let nodes = (0..6)
        .map(|k| {
            labelled(
                &format!("l{k}"),
                100.0 * k as f64,
                50.0 * k as f64,
                &format!("L{k}"),
            )
        })
        .collect();
    let flows = vec![
        flow("l0", "l5", 1_000_000.0),
        flow("l5", "l0", 2.0),
        flow("l1", "l3", 4_500.0),
        flow("l2", "l4", 12_000.0),
        flow("l4", "l1", 350.0),
    ];
    golden(
        "linha",
        &input(nodes, flows),
        &Opts {
            k: 0,
            mu: 2.0,
            ..Opts::default()
        },
    );
}
