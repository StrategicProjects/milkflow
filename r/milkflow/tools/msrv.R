# Check that `cargo` and `rustc` are present and recent enough, and report
# their versions in the installation log (CRAN, "Using Rust in CRAN
# packages"). The minimum version is read from `SystemRequirements` in
# DESCRIPTION, e.g. "rustc (>= 1.85.0)", so that it is stated once.

desc <- read.dcf("DESCRIPTION")
sysreqs <- if ("SystemRequirements" %in% colnames(desc)) desc[, "SystemRequirements"] else ""
sysreqs <- gsub("\\s+", " ", sysreqs)
if (!grepl("cargo", sysreqs, ignore.case = TRUE) || !grepl("rustc", sysreqs)) {
  stop("DESCRIPTION must declare `SystemRequirements: Cargo (Rust's package manager), rustc (>= x.y)`")
}
msrv <- regmatches(sysreqs, regexpr("rustc \\(>= *[0-9]+\\.[0-9]+(\\.[0-9]+)?\\)", sysreqs))
msrv <- if (length(msrv)) sub(".*>= *([0-9.]+)\\).*", "\\1", msrv) else NA_character_

# A personal toolchain (rustup) lives in ~/.cargo/bin, often not on the PATH.
home_bin <- file.path(Sys.getenv("HOME"), ".cargo", "bin")
sep <- if (.Platform$OS.type == "windows") ";" else ":"
Sys.setenv(PATH = paste(Sys.getenv("PATH"), home_bin, sep = sep))

not_found <- function(tool) {
  stop(paste(c(
    sprintf("------------------ [%s NOT FOUND] ------------------", toupper(tool)),
    sprintf("The '%s' command was not found on the PATH.", tool),
    sprintf("milkflow needs Rust (rustc and cargo) %s or later.", msrv),
    "Install it from https://rust-lang.org/tools/install/ (rustup),",
    "or with the system package manager:",
    " - Debian/Ubuntu: apt-get install cargo rustc",
    " - Fedora: dnf install cargo rustc",
    " - macOS (Homebrew): brew install rust",
    "----------------------------------------------------"
  ), collapse = "\n"), call. = FALSE)
}

tool_version <- function(tool) {
  if (!nzchar(Sys.which(tool))) not_found(tool)
  out <- tryCatch(
    suppressWarnings(system2(tool, "--version", stdout = TRUE, stderr = TRUE)),
    error = function(e) character()
  )
  if (!length(out) || !grepl("[0-9]+\\.[0-9]+", out[1])) not_found(tool)
  out[1]
}

semver <- function(x) sub("^[^0-9]*([0-9]+\\.[0-9]+(\\.[0-9]+)?).*$", "\\1", x)

rustc_version <- tool_version("rustc")
cargo_version <- tool_version("cargo")
message("Using ", cargo_version)
message("Using ", rustc_version)

if (!is.na(msrv)) {
  for (v in c(rustc_version, cargo_version)) {
    if (utils::compareVersion(msrv, semver(v)) == 1) {
      stop(sprintf(paste0(
        "\n------------------ [UNSUPPORTED RUST VERSION] ------------------\n",
        "- milkflow needs Rust %s or later (edition 2024).\n",
        "- Found: %s\n",
        "- Update with `rustup update` or the system package manager.\n",
        "-----------------------------------------------------------------"
      ), msrv, v), call. = FALSE)
    }
  }
}
