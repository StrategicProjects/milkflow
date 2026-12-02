//! The `.Call` entry point of the R package `milkflow`.
//!
//! The package is a thin layer over the JSON door of the core crate,
//! `milk::pipeline::run_json` (chapter 10 of `milk`): the R side builds the
//! input and the options as JSON text, this crate runs the pipeline and hands
//! the output JSON back unchanged, byte for byte, so that R and the native
//! library draw the same figure.
//!
//! **Algorithm C (one call across the boundary).**
//! C1. Run `run_json` under `catch_unwind`: no panic unwinds into R.
//! C2. Return a character vector of length two, `c(status, payload)`, with
//!     `status` one of `"ok"` (payload: the output JSON), `"error"` (payload:
//!     the core's message) or `"panic"` (payload: the panic's message). The
//!     R wrapper turns the last two into R conditions; nothing here throws
//!     an R error, so no R `longjmp` ever crosses Rust frames.

#![forbid(unsafe_code)]

use std::panic::{AssertUnwindSafe, catch_unwind};

use extendr_api::prelude::*;

fn panic_message(p: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        (*s).to_owned()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "panic with a non-string payload".to_owned()
    }
}

/// Algorithm C. `input` and `options` are JSON text (`options` may be "").
/// @noRd
#[extendr]
fn milkflow_run_json(input: &str, options: &str) -> Vec<String> {
    match catch_unwind(AssertUnwindSafe(|| {
        milk::pipeline::run_json(input, options)
    })) {
        Ok(Ok(out)) => vec!["ok".to_owned(), out],
        Ok(Err(e)) => vec!["error".to_owned(), e.0],
        Err(p) => vec!["panic".to_owned(), panic_message(&*p)],
    }
}

extendr_module! {
    mod milkflow;
    fn milkflow_run_json;
}
