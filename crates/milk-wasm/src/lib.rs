//! # The WebAssembly binding
//!
//! The npm package `milkflow` is a thin JavaScript layer (`js/`) over the
//! two functions exported here. Everything else happens in JavaScript:
//! objects become JSON text on the way in and are parsed on the way out, so
//! the WebAssembly side is exactly the native JSON door,
//! [`milkflow::pipeline::run_json`], and its output bytes are the native ones
//! (plan, section 6: the reproducibility of levels 1–3 is tested between
//! the native build and this one).
//!
//! The crate also compiles for the native target, where the exported
//! functions are never called from JavaScript; [`run`] holds the logic so
//! that it can be tested there.

use wasm_bindgen::prelude::*;

/// The pipeline from JSON text to JSON text; the error is the core's message.
pub fn run(input: &str, options: &str) -> Result<String, String> {
    milkflow::pipeline::run_json(input, options).map_err(|e| e.0)
}

/// `flowmapJson(input, options)`: the raw entry point. Takes the input and
/// the options as JSON text (`options` may be `""`), returns the outputs as
/// JSON text: `{spec, svg, schematic_spec, schematic_svg, schematic_error}`.
/// Throws an `Error` whose message is the core's.
#[wasm_bindgen(js_name = flowmapJson)]
pub fn flowmap_json(input: &str, options: &str) -> Result<String, JsError> {
    run(input, options).map_err(|e| JsError::new(&e))
}

/// The version of the package.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"{"nodes":[{"id":"a","x":0,"y":0},{"id":"b","x":10,"y":0},{"id":"c","x":5,"y":8}],
        "flows":[{"origin":"a","destination":"b","value":5},{"origin":"b","destination":"c","value":3}]}"#;

    #[test]
    fn same_bytes_as_the_core() {
        assert_eq!(
            run(INPUT, "{}").unwrap(),
            milkflow::pipeline::run_json(INPUT, "{}").unwrap()
        );
    }

    #[test]
    fn errors_carry_the_core_message() {
        let e = run(INPUT, r#"{"mu":-1}"#).unwrap_err();
        assert_eq!(e, "option `mu` must be finite and not negative");
        assert!(run("{", "").unwrap_err().starts_with("input: "));
    }

    #[test]
    fn version_is_the_package_version() {
        assert_eq!(version(), "0.1.0");
    }
}
