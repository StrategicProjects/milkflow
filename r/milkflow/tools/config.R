# Configure step (run by `configure` and `configure.win`).
#
# Writes `src/Makevars` (or `src/Makevars.win`) from its `.in` template and
# `src/rust/Cargo.toml` from `Cargo.toml.in`. Variables prefixed with `.`
# are substituted into the templates.
#
# Two ways to build:
#
# - Vendored (a source tarball made after `tools/vendor.R`, as on CRAN):
#   `src/rust/vendor.tar.xz` holds the crates of crates.io (`vendor/`) and
#   the core crate (`milk/`). The build is offline (`--frozen`), uses at most
#   two jobs and keeps `CARGO_HOME` inside the build directory.
# - Development, inside the monorepo: the core crate is taken from
#   `MILKFLOW_MILK_DIR` or `../../crates/milk`, and the other crates from
#   crates.io as usual.

source("tools/msrv.R")

is_debug <- Sys.getenv("DEBUG") != ""
vendored <- file.exists("src/rust/vendor.tar.xz")

if (vendored) {
  message("Building offline from the vendored sources (src/rust/vendor.tar.xz).")
  .milk_path <- "../milk"
  .cran_flags <- "-j 2 --frozen"
  # CARGO_HOME inside the build directory: nothing is read from or written
  # to the user's ~/.cargo (the directory is removed after the build).
  .cargo_home <- "export CARGO_HOME=$(CARGOTMP) && "
} else {
  candidates <- c(Sys.getenv("MILKFLOW_MILK_DIR"), file.path("..", "..", "crates", "milk"))
  found <- candidates[nzchar(candidates) & file.exists(file.path(candidates, "Cargo.toml"))]
  if (!length(found)) {
    stop(paste(c(
      "The Rust sources of the core crate `milk` were not found.",
      "A source package must contain src/rust/vendor.tar.xz (run",
      "`Rscript tools/vendor.R` before `R CMD build`); in the monorepo,",
      "crates/milk is found automatically, or set MILKFLOW_MILK_DIR."
    ), collapse = "\n"), call. = FALSE)
  }
  .milk_path <- normalizePath(found[1], winslash = "/")
  message("Development build: core crate from ", .milk_path, " (network allowed).")
  .cran_flags <- "-j 2"
  # The user's CARGO_HOME, so that the registry cache is reused.
  .cargo_home <- ""
}

.profile <- if (is_debug) "" else "--release"
.clean_targets <- if (is_debug) "" else "$(TARGET_DIR)"
.libdir <- if (is_debug) "debug" else "release"

# webR builds for wasm32-unknown-emscripten, where a panic must abort.
is_wasm <- identical(R.version$platform, "wasm32-unknown-emscripten")
if (is_wasm) {
  message("Building for webR.")
  .libdir <- paste0("wasm32-unknown-emscripten/", .libdir)
}
.target <- if (is_wasm) "--target=wasm32-unknown-emscripten" else ""
.panic_exports <- if (is_wasm) {
  "CARGO_PROFILE_DEV_PANIC=\"abort\" CARGO_PROFILE_RELEASE_PANIC=\"abort\" "
} else {
  ""
}

write_from_template <- function(template, output, subs) {
  txt <- readLines(template)
  for (key in names(subs)) txt <- gsub(key, subs[[key]], txt, fixed = TRUE)
  if (file.exists(output)) invisible(file.remove(output))
  con <- file(output, open = "wb")
  on.exit(close(con))
  writeLines(txt, con, sep = "\n")
  message("Wrote `", output, "`.")
}

is_windows <- .Platform$OS.type == "windows"
write_from_template(
  if (is_windows) "src/Makevars.win.in" else "src/Makevars.in",
  if (is_windows) "src/Makevars.win" else "src/Makevars",
  list(
    "@CRAN_FLAGS@" = .cran_flags, "@PROFILE@" = .profile,
    "@CLEAN_TARGET@" = .clean_targets, "@LIBDIR@" = .libdir,
    "@TARGET@" = .target, "@PANIC_EXPORTS@" = .panic_exports,
    "@CARGO_HOME_EXPORT@" = .cargo_home
  )
)
write_from_template("src/rust/Cargo.toml.in", "src/rust/Cargo.toml", list("@MILK_PATH@" = .milk_path))
