#!/usr/bin/env bash
# Quick rebuild while editing the site: redo only the steps named, on top of
# the site/dist that a full site/build.sh left, and skip the guards. Not for
# publishing: run site/build.sh and the checks before that.
#
#   site/dev.sh                 # pages and assets (a few seconds)
#   site/dev.sh gallery         # the gallery figures (site/gallery.json), then pages
#   site/dev.sh figs            # the figures of Styles, Lines and Filters, then pages
#   site/dev.sh gallery figs    # both
#   site/dev.sh serve           # pages, then http://127.0.0.1:8801/
#
# With `gallery` or `figs` the command line is rebuilt first (incremental).
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"
bin="$CARGO_TARGET_DIR/release"
dist="$here/dist"
pkg="$root/crates/milk-wasm/pkg"

if [[ ! -d "$dist/fig" ]]; then
  echo "site/dist is missing: run SKIP_WASM=1 site/build.sh once" >&2
  exit 1
fi

serve=0
built=0
cli() {
  if [[ "$built" == 0 ]]; then
    cargo build --release -q --manifest-path "$root/Cargo.toml" -p milkflow-cli
    built=1
  fi
}
for step in "$@"; do
  case "$step" in
    gallery)
      cli
      cp "$here"/data/*.json "$dist/data/"
      node "$here/src/gallery-run.mjs" "$bin/milkflow" "$dist" >/dev/null
      ;;
    figs)
      cli
      cp "$here"/data/*.json "$dist/data/"
      node "$here/src/figs-run.mjs" "$bin/milkflow" "$dist" "$pkg" >/dev/null
      ;;
    serve) serve=1 ;;
    *)
      echo "unknown step: $step (gallery, figs, serve)" >&2
      exit 1
      ;;
  esac
done

cp "$here"/src/assets/* "$dist/assets/"
node "$here/src/gen.mjs" "$dist" >/dev/null
echo "site/dist: pages rebuilt"

if [[ "$serve" == 1 ]]; then
  echo "http://127.0.0.1:8801/  (Ctrl-C to stop)"
  cd "$dist" && exec python3 -m http.server 8801 --bind 127.0.0.1
fi
