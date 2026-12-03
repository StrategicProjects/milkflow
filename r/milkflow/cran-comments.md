## Submission

This is a new submission.

The package bundles Rust code. Following "Using Rust in CRAN packages":

* All Rust dependencies are vendored in `src/rust/vendor.tar.xz` (xz),
  together with the package's own Rust core; the build is offline
  (`cargo build --frozen`), uses `-j 2`, and sets `CARGO_HOME` inside the
  build directory, which is removed afterwards.
* `configure` / `configure.win` check for `cargo` and `rustc`, including in
  `~/.cargo/bin`, require rustc >= 1.85 (edition 2024; the core and every
  bundled crate build with it, 'delaunator' being pinned to 1.0.2) and print
  both versions in the installation log. The CRAN check machines currently
  report rustc 1.92 (Windows), 1.93 (macOS) and 1.98/1.99 (Debian, Fedora).
* Authors and licences of the bundled crates are in `inst/AUTHORS` and
  `LICENSE.note`, and are acknowledged in `Authors@R`.

## Test environments

* local macOS 26 (aarch64), R 4.6.0, rustc 1.100.0; installation also
  tested offline (no network, empty `CARGO_HOME`) with rustc 1.85.0 (the
  declared minimum), and refused cleanly with 1.81.0
* GitHub Actions, R 4.6.2, rustc 1.100.1, `R CMD check --as-cran` on the
  source tarball: Ubuntu (x86_64-pc-linux-gnu), macOS (aarch64) and Windows
  (x86_64-w64-mingw32, Rtools45): Status OK on the three
* win-builder (x86_64-w64-mingw32, rustc 1.92.0): R-devel (2026-11-17
  r90926) and R-release (R 4.6.2): 1 note on each (below)

## R CMD check results

0 errors | 0 warnings | 1 note

* New submission. The words reported as possibly misspelled in the
  Description are the names of the cited authors (Nystuen, Dacey, Boguna,
  Vespignani) and "octilinear", the usual term for the layout of transit
  maps (lines at multiples of 45 degrees).

The local run (2026-12-03) has a second note, about the HTML Tidy of that
machine being too old; it is not a package issue.

Tarball 1.8 MB; installation about 30 s (one core crate, 21 vendored
crates, release profile with LTO).

## Reverse dependencies

None (new package).
