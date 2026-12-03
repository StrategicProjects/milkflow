#!/usr/bin/env Rscript
# Vendor the Rust sources into the package, for an offline build (CRAN).
#
# Run from the package root, inside the monorepo, before `R CMD build`:
#
#     Rscript tools/vendor.R [path/to/crates/milk]
#
# What it does:
#
# 1. Copies the core crate `milk` (default: ../../crates/milk) into a
#    staging directory as `milk/`, with a stand-alone `Cargo.toml` (the
#    workspace inheritance resolved from `cargo metadata`). Only `src/` is
#    copied: tests, examples and golden files stay in the monorepo.
# 2. Runs `cargo vendor --locked` on src/rust/Cargo.toml (pinned by
#    src/rust/Cargo.lock) into the staging directory as `vendor/`.
# 3. Packs both into src/rust/vendor.tar.xz (xz, as CRAN asks).
# 4. Writes inst/AUTHORS and LICENSE.note: the authors and licences of the
#    bundled crates, from their manifests.
#
# Nothing is duplicated in the repository: vendor.tar.xz, inst/AUTHORS and
# LICENSE.note are generated (see .gitignore). Re-run after any change to the
# core crate or to Cargo.lock. Set MILKFLOW_VENDOR_OFFLINE=1 to let cargo use
# only its local cache.

args <- commandArgs(trailingOnly = TRUE)
stopifnot(
  "run from the root of the milkflow package" =
    file.exists("DESCRIPTION") && read.dcf("DESCRIPTION")[, "Package"] == "milkflow"
)
milk_dir <- normalizePath(if (length(args)) args[1] else file.path("..", "..", "crates", "milk"), mustWork = TRUE)
offline <- if (nzchar(Sys.getenv("MILKFLOW_VENDOR_OFFLINE"))) "--offline" else character()

# The output of cargo, as lines. On Windows R splits a captured line longer
# than its buffer, so the JSON of `cargo metadata` (one long line) must be
# joined with nothing between the pieces: see `cargo_json()`.
cargo <- function(args) {
  out <- system2("cargo", args, stdout = TRUE)
  status <- attr(out, "status")
  if (!is.null(status) && status != 0) stop("cargo ", paste(args, collapse = " "), " failed", call. = FALSE)
  out
}
cargo_json <- function(args) {
  jsonlite::fromJSON(paste(cargo(args), collapse = ""), simplifyVector = FALSE)
}
toml_str <- function(x) paste0('"', gsub('(["\\\\])', "\\\\\\1", x), '"')
toml_arr <- function(x) paste0("[", paste(toml_str(x), collapse = ", "), "]")

# Step 1: the core crate, stand-alone. --------------------------------------
meta <- cargo_json(c("metadata", "--format-version", "1", "--no-deps", offline,
                     "--manifest-path", file.path(milk_dir, "Cargo.toml")))
milk <- Filter(function(p) p$name == "milkflow", meta$packages)[[1]]

staging <- tempfile("milkflow-vendor-")
dir.create(file.path(staging, "milk"), recursive = TRUE)
invisible(file.copy(file.path(milk_dir, "src"), file.path(staging, "milk"), recursive = TRUE))

manifest <- c(
  "# Written by tools/vendor.R from the monorepo's crates/milk, with the",
  "# workspace inheritance resolved. Do not edit: edit crates/milk instead.",
  "[package]",
  paste("name =", toml_str(milk$name)),
  paste("version =", toml_str(milk$version)),
  paste("edition =", toml_str(milk$edition)),
  if (!is.null(milk$rust_version)) paste("rust-version =", toml_str(milk$rust_version)),
  if (!is.null(milk$license)) paste("license =", toml_str(milk$license)),
  if (!is.null(milk$description)) paste("description =", toml_str(milk$description)),
  "autobins = false", "autoexamples = false", "autotests = false", "autobenches = false",
  "", "[lib]", 'path = "src/lib.rs"', "", "[dependencies]"
)
for (d in milk$dependencies) {
  if (!is.null(d$kind)) next # dev- and build-dependencies are not needed
  spec <- c(
    paste("version =", toml_str(d$req)),
    if (length(d$features)) paste("features =", toml_arr(unlist(d$features))),
    if (!isTRUE(d$uses_default_features)) "default-features = false",
    if (isTRUE(d$optional)) "optional = true"
  )
  manifest <- c(manifest, sprintf("%s = { %s }", d$name, paste(spec, collapse = ", ")))
}
writeLines(manifest, file.path(staging, "milk", "Cargo.toml"))

# Step 2: the crates of crates.io. ------------------------------------------
# cargo needs a Cargo.toml: write the development one (core taken by path).
txt <- gsub("@MILK_PATH@", normalizePath(milk_dir, winslash = "/"), readLines("src/rust/Cargo.toml.in"), fixed = TRUE)
writeLines(txt, "src/rust/Cargo.toml")
invisible(cargo(c("vendor", "--locked", offline, "--manifest-path", "src/rust/Cargo.toml",
        file.path(staging, "vendor"))))

# Step 3: pack. ---------------------------------------------------------------
old <- setwd(staging)
files <- c(list.files("vendor", recursive = TRUE, all.files = TRUE, full.names = TRUE),
           list.files("milk", recursive = TRUE, all.files = TRUE, full.names = TRUE))
tarball <- file.path(old, "src", "rust", "vendor.tar.xz")
utils::tar(tarball, files = sort(files), compression = "xz", tar = "internal")
setwd(old)
message("Wrote src/rust/vendor.tar.xz (", format(file.size(tarball) / 1024, digits = 3), " KiB).")

# Step 4: authors and licences. ---------------------------------------------
full <- cargo_json(c("metadata", "--format-version", "1", "--locked", offline,
                     "--manifest-path", "src/rust/Cargo.toml"))
vendored <- list.dirs(file.path(staging, "vendor"), recursive = FALSE, full.names = FALSE)
pkgs <- Filter(function(p) {
  p$name %in% vendored || paste0(p$name, "-", p$version) %in% vendored
}, full$packages)
pkgs <- pkgs[order(vapply(pkgs, function(p) p$name, ""), vapply(pkgs, function(p) p$version, ""))]
strip_email <- function(a) trimws(sub("\\s*<[^>]*>", "", unlist(a)))
dir_of <- function(p) if (p$name %in% vendored) p$name else paste0(p$name, "-", p$version)

authors <- c(
  "The authors of the Rust crates bundled in src/rust/vendor.tar.xz.",
  "Emails removed; see each crate's manifest (vendor/<crate>/Cargo.toml).",
  "",
  sprintf("%s (version %s), the core crate: the milkflow authors (see DESCRIPTION)", milk$name, milk$version),
  ""
)
note <- c(
  "This package bundles Rust source code in src/rust/vendor.tar.xz: the core",
  "crate 'milkflow' (directory milk/; by the milkflow authors, MIT OR",
  "Apache-2.0, the licence of this package) and the crates.io dependencies",
  "listed below, with their",
  "authors and licences as declared in their manifests. Each crate's own",
  "licence files are kept in its directory inside the archive.",
  "",
  "Licences marked 'A OR B' are dual-licensed; this package uses them under",
  "the MIT licence where that is an option. The 'Unicode-3.0' term of",
  "unicode-ident covers Unicode data tables it is generated from; see its",
  "README on crates.io.",
  "",
  "==============================="
)
for (p in pkgs) {
  who <- strip_email(p$authors)
  if (!length(who)) who <- sprintf("the %s developers", p$name)
  authors <- c(authors, sprintf("%s (version %s):", p$name, p$version), paste0("  ", who), "")
  note <- c(note, "",
    paste("Name:      ", p$name),
    paste("Version:   ", p$version),
    paste("Files:     ", sprintf("vendor/%s/*", dir_of(p))),
    paste("Authors:   ", paste(who, collapse = ", ")),
    paste("License:   ", if (is.null(p$license)) "see the crate's license file" else p$license),
    if (!is.null(p$repository)) paste("Repository:", p$repository),
    "", "-------------------------------")
}
dir.create("inst", showWarnings = FALSE)
writeLines(authors, "inst/AUTHORS")
writeLines(note, "LICENSE.note")
unlink(staging, recursive = TRUE)
message("Wrote inst/AUTHORS and LICENSE.note (", length(pkgs), " crates).")
