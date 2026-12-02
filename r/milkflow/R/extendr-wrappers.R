# The one `.Call` entry point of the Rust library (src/rust/src/lib.rs).
# Written by hand: the package has a single, stable entry point, so the
# wrapper generator of extendr is not run at install time.

#' @usage NULL
#' @useDynLib milkflow, .registration = TRUE
NULL

milkflow_run_json <- function(input, options) .Call(wrap__milkflow_run_json, input, options)
