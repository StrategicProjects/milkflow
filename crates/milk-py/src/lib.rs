//! # The Python binding
//!
//! The extension module `milkflow._milkflow` exports one function, the
//! native JSON door [`milkflow::pipeline::run_json`], with the GIL released
//! while it runs. The Python package (`python/milkflow/`) builds the JSON
//! from lists of dicts or data frames and wraps the output in a `Result`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// run_json(input_json, options_json="", /)
/// --
///
/// The pipeline from JSON text to JSON text. Raises `ValueError` with the
/// core's message when the input or the options are refused.
#[pyfunction]
#[pyo3(signature = (input_json, options_json = "", /))]
fn run_json(py: Python<'_>, input_json: &str, options_json: &str) -> PyResult<String> {
    // The strings are copied so that the computation runs without the GIL.
    let (input, options) = (input_json.to_owned(), options_json.to_owned());
    py.detach(move || milkflow::pipeline::run_json(&input, &options))
        .map_err(|e| PyValueError::new_err(e.0))
}

#[pymodule]
fn _milkflow(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(run_json, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
