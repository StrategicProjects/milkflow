## Draft: not submitted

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
* FIXME: win-builder (devel, release), R-hub (linux, windows, macos),
  a Linux with the distribution's rustc (e.g. Debian/Ubuntu/Fedora) >= 1.85

## R CMD check results

0 errors | 0 warnings | 2 notes (local run, 2026-12-02, after the update to
the current core: group levels, junctions, the TikZ picture drawn from the
scene of the SVG)

* New submission (maintainer field still a placeholder in the draft).
* HTML Tidy not recent enough on the local machine (not a package issue).

Tarball 1.4 MB; installation about 30 s (one core crate, 21 vendored
crates, release profile with LTO).

## Reverse dependencies

None (new package).
