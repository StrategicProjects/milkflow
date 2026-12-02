//! The reproducibility matrix (plan, section 6): the same input gives the
//! same bytes on every platform.
//!
//! For every case of `tests/bindings/` (`NAME.input.json` +
//! `NAME.options.json`), [`milkflow::pipeline::run_json`] is run and the
//! SHA-256 of five texts is compared with `tests/bindings/checksums.sha256`:
//!
//! | kind | text |
//! |---|---|
//! | `out` | the whole JSON object `run_json` returns |
//! | `spec` | its `spec`, as serialized there |
//! | `svg` | the corridor figure (the string, UTF-8) |
//! | `schematic_spec` | its `schematic_spec` (`null` when there is none) |
//! | `schematic_svg` | the schematic figure (absent when there is none) |
//!
//! The file is versioned, one line per text, `<sha256>  <case>.<kind>`, in
//! the format of `sha256sum`. It was written on macOS ARM64; the CI workflow
//! (`.github/workflows/ci.yml`) runs this test on Linux x86-64 and ARM64,
//! macOS ARM64 and Windows x86-64, and the WebAssembly build checks the same
//! file in its Node test suite (`crates/milk-wasm/tests/js`). A platform
//! that disagrees fails with the case and the kind.
//!
//! The `.out.json` references of `tests/bindings` hold the very bytes;
//! this file holds only their digests, small enough to read in a diff and to
//! compare across machines without the outputs. When an output changes on
//! purpose, regenerate both:
//!
//! ```text
//! MILK_BLESS=1 cargo test -p milkflow --test bindings --test reproducibility
//! ```
//!
//! SHA-256 is computed here (FIPS 180-4), so the check needs no dependency.

use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("bindings")
}

fn bless() -> bool {
    std::env::var_os("MILK_BLESS").is_some_and(|v| !v.is_empty() && v != "0")
}

/// SHA-256 of `data`, as 64 lowercase hexadecimal digits.
fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for (a, b) in h.iter_mut().zip(v) {
            *a = a.wrapping_add(b);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// The text between `start` and `end` in `out` (both must be there).
fn between<'a>(out: &'a str, start: &str, end: &str) -> &'a str {
    let i = out.find(start).unwrap_or_else(|| panic!("no {start}")) + start.len();
    let j = i + out[i..].find(end).unwrap_or_else(|| panic!("no {end}"));
    &out[i..j]
}

/// The digests of one case, as `(kind, sha256)`.
fn digests(out: &str) -> Vec<(&'static str, String)> {
    let v: serde_json::Value = serde_json::from_str(out).unwrap();
    // The top-level keys come in the order of `pipeline::Outputs`; inside a
    // JSON string a quote is escaped, so `,"svg":` can only be the key.
    let spec = between(out, r#"{"spec":"#, r#","svg":"#);
    let schematic_spec = between(out, r#","schematic_spec":"#, r#","schematic_svg":"#);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(spec).unwrap(),
        v["spec"]
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(schematic_spec).unwrap(),
        v["schematic_spec"]
    );
    let mut d = vec![
        ("out", sha256(out.as_bytes())),
        ("spec", sha256(spec.as_bytes())),
        ("svg", sha256(v["svg"].as_str().unwrap().as_bytes())),
        ("schematic_spec", sha256(schematic_spec.as_bytes())),
    ];
    if let Some(s) = v["schematic_svg"].as_str() {
        d.push(("schematic_svg", sha256(s.as_bytes())));
    }
    d
}

#[test]
fn sha256_of_known_texts() {
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        sha256(&[b'a'; 1000]),
        "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
    );
}

#[test]
fn reproducibility_matrix() {
    let mut names: Vec<String> = std::fs::read_dir(dir())
        .unwrap()
        .filter_map(|e| e.unwrap().file_name().into_string().ok())
        .filter_map(|f| f.strip_suffix(".input.json").map(str::to_owned))
        .collect();
    names.sort();
    assert!(names.len() >= 5);
    let read = |file: String| {
        std::fs::read_to_string(dir().join(&file)).unwrap_or_else(|e| panic!("{file}: {e}"))
    };
    let mut lines = Vec::new();
    for name in &names {
        let out = milkflow::pipeline::run_json(
            &read(format!("{name}.input.json")),
            &read(format!("{name}.options.json")),
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        for (kind, hash) in digests(&out) {
            lines.push(format!("{hash}  {name}.{kind}"));
        }
    }
    let got = lines.join("\n") + "\n";
    let path = dir().join("checksums.sha256");
    if bless() {
        std::fs::write(&path, &got).unwrap();
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let want: Vec<&str> = want
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let platform = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    let differ: Vec<String> = want
        .iter()
        .zip(&lines)
        .filter(|(w, g)| **w != g.as_str())
        .map(|(w, g)| format!("  want {w}\n  got  {g}"))
        .collect();
    assert!(
        differ.is_empty() && want.len() == lines.len(),
        "{platform}: the outputs differ from {} ({} of {} lines; MILK_BLESS=1 to accept):\n{}",
        path.display(),
        differ.len(),
        want.len().max(lines.len()),
        differ.join("\n")
    );
}
