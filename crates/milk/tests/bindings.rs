//! Native references for the bindings (plan, section 6: the same input
//! gives the same bytes on every platform, WASM included).
//!
//! Each case in `tests/bindings/` is a pair `NAME.input.json` +
//! `NAME.options.json`; `NAME.out.json` is what [`milkflow::pipeline::run_json`]
//! returns for them, natively. The JavaScript (`crates/milk-wasm`) and Python
//! (`crates/milk-py`) test suites feed the same two files, as text, to their
//! raw entry points and require the very same bytes, and the same `spec` and
//! `svg` through their idiomatic APIs.
//!
//! When a change of the output is intended, regenerate the references and
//! read the diff:
//!
//! ```text
//! MILK_BLESS=1 cargo test -p milkflow --test bindings
//! ```

use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("bindings")
}

fn bless() -> bool {
    std::env::var_os("MILK_BLESS").is_some_and(|v| !v.is_empty() && v != "0")
}

/// The case names, sorted: every `*.input.json` of the directory.
fn cases() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir())
        .unwrap()
        .filter_map(|e| e.unwrap().file_name().into_string().ok())
        .filter_map(|f| f.strip_suffix(".input.json").map(str::to_owned))
        .collect();
    names.sort();
    names
}

#[test]
fn native_references() {
    let names = cases();
    assert!(
        names.len() >= 5,
        "expected the binding cases in {}",
        dir().display()
    );
    for name in names {
        let read = |suffix: &str| {
            let path = dir().join(format!("{name}{suffix}"));
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        };
        let got = milkflow::pipeline::run_json(&read(".input.json"), &read(".options.json"))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let path = dir().join(format!("{name}.out.json"));
        if bless() {
            std::fs::write(&path, &got).unwrap();
            continue;
        }
        let want = read(".out.json");
        assert!(
            want == got,
            "{name}: the output differs from {} (MILK_BLESS=1 to accept)",
            path.display()
        );
    }
}
