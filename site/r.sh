#!/usr/bin/env bash
# The site of the R package (pkgdown: the help pages, the vignette with its
# figures, the news), written into site/dist/r, next to the main site, and
# published with it at https://strategicprojects.github.io/milkflow/r/.
#
#   site/r.sh            # after site/build.sh, which starts site/dist afresh
#
# Needs R with pkgdown and the packages of r/milkflow's DESCRIPTION, pandoc,
# and Rust (the package is built from the core crate of this repository,
# into a library of its own: nothing is installed in the user's library).
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
dest="$here/dist/r"
export CARGO_TARGET_DIR="$root/target-r"

if [[ ! -d "$here/dist" ]]; then
  echo "site/dist is missing: run site/build.sh first" >&2
  exit 1
fi

lib="$(mktemp -d)"
trap 'rm -rf "$lib"' EXIT

cd "$root/r/milkflow"
Rscript tools/vendor.R
R CMD INSTALL --library="$lib" .
rm -rf "$dest"
MILKFLOW_R_LIB="$lib" MILKFLOW_R_DEST="$dest" Rscript -e '
  .libPaths(c(Sys.getenv("MILKFLOW_R_LIB"), .libPaths()))
  options(warn = 2)
  pkgdown::check_pkgdown()
  pkgdown::build_site(override = list(destination = Sys.getenv("MILKFLOW_R_DEST")),
                      preview = FALSE, install = FALSE, new_process = FALSE)
'
test -s "$dest/index.html" && test -s "$dest/articles/milkflow.html"
# The vignette is worth publishing only with its figures.
grep -q "<svg" "$dest/articles/milkflow.html"
# The diagrams of the other vignettes (vignettes/figures, drawn with rpic).
for f in architecture call object pipeline; do test -s "$dest/articles/figures/$f.svg"; done
# The web-only article with the MapLibre map (needs the packages sf and mapgl).
grep -q "maplibregl" "$dest/articles/maplibre.html"
echo "site/dist/r: $(find "$dest" -type f | wc -l | tr -d ' ') files, $(du -sh "$dest" | cut -f1)"
