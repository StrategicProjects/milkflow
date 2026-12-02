//! Reference outputs for the byte-for-byte tests of the R package.

use std::{env, fs, path::Path};

fn main() {
    let dir = env::args().nth(1).expect("usage: milkflow-reference DIR");
    let mut cases: Vec<_> = fs::read_dir(&dir)
        .expect("read DIR")
        .filter_map(|e| {
            e.ok()?
                .file_name()
                .into_string()
                .ok()?
                .strip_suffix(".input.json")
                .map(str::to_owned)
        })
        .collect();
    cases.sort();
    for case in cases {
        let read = |ext: &str| {
            fs::read_to_string(Path::new(&dir).join(format!("{case}.{ext}"))).unwrap_or_default()
        };
        let out =
            milk::pipeline::run_json(&read("input.json"), &read("options.json")).expect("run_json");
        fs::write(Path::new(&dir).join(format!("{case}.expected.json")), &out).expect("write");
        println!("{case}: {} bytes", out.len());
    }
}
