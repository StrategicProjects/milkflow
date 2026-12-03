#!/usr/bin/env bash
# Build the documentation site into site/dist/. Deterministic (the same
# sources give the same bytes) and offline; publishes nothing.
#
#   site/build.sh              # everything, the WebAssembly package included
#   SKIP_WASM=1 site/build.sh  # reuse crates/milk-wasm/pkg as it is
#
# Needs cargo, node (≥ 18) and, unless SKIP_WASM=1, wasm-pack with the
# wasm32-unknown-unknown target. pdflatex and pdftoppm are optional: with
# them the TikZ figures are compiled; without them (or with SKIP_TEX=1) the
# PNGs kept in site/src/tikz are shown. Settings: site/config.json (REPO_URL,
# version, whether the packages are published); gallery: site/gallery.json.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"
bin="$CARGO_TARGET_DIR/release"
dist="$here/dist"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

step() { printf '\n== %s\n' "$*"; }

rm -rf "$dist"
mkdir -p "$dist/assets" "$dist/data" "$dist/pkg/wasm"

step "native build: the command line, the figures tool and its examples"
cargo build --release --manifest-path "$root/Cargo.toml" -p milkflow-cli
cargo build --release --manifest-path "$here/tools/figuras/Cargo.toml" --bins --examples

step "WebAssembly package"
if [[ "${SKIP_WASM:-0}" != "1" ]]; then
  "$root/crates/milk-wasm/build.sh"
fi
pkg="$root/crates/milk-wasm/pkg"
cp "$pkg/index.js" "$pkg/core.js" "$pkg/LICENSE-MIT" "$pkg/LICENSE-APACHE" "$dist/pkg/"
cp "$pkg/wasm/milkflow.js" "$pkg/wasm/milkflow_bg.wasm" "$dist/pkg/wasm/"

step "figures of 'How it works' (site/tools/figuras) and the synthetic city"
"$bin/milkflow-site-figuras" "$dist"
mv "$dist/cidade.json" "$dist/data/cidade.json"
cp "$here/data/rmr_municipios.json" "$here/data/regic_pe.json" "$here/data/regic_pe_redes.json" "$here/data/rmr_municipios_linhas.json" "$here/data/cidade_linhas.json" "$dist/data/"
"$bin/examples/etapas" "$dist/data/cidade.json"

step "minimal example: Rust and JavaScript must write the same bytes"
mkdir -p "$tmp/rs" "$tmp/js/node_modules"
(cd "$tmp/rs" && "$bin/examples/minimo" >/dev/null)
ln -s "$pkg" "$tmp/js/node_modules/milkflow"
cp "$here/examples/minimo.mjs" "$tmp/js/"
(cd "$tmp/js" && node minimo.mjs >/dev/null)
cmp "$tmp/rs/mapa.svg" "$tmp/js/mapa.svg"
cp "$tmp/rs/mapa.svg" "$dist/fig/minimo.svg"

step "gallery (the command line on public and synthetic data)"
node "$here/src/gallery-run.mjs" "$bin/milkflow" "$dist" >/dev/null

step "maps over MapLibre GL (the only pages that use the network)"
# The geographic drawing and the pinned one of two examples, as layers over
# a base map: gallery/[LANG/]mapa-NAME.html.
for lang in pt en es fr; do
  case "$lang" in
    pt) dir="$dist/gallery"; geo="geográfico"; pin="posições fixas"; over="sobre um mapa" ;;
    en) dir="$dist/gallery/en"; geo="geographic"; pin="pinned"; over="over a map" ;;
    es) dir="$dist/gallery/es"; geo="geográfico"; pin="posiciones fijas"; over="sobre un mapa" ;;
    fr) dir="$dist/gallery/fr"; geo="géographique"; pin="positions fixes"; over="sur une carte" ;;
  esac
  mkdir -p "$dir" "$tmp/map"
  for name in regic rmr; do
    # The drawn figure, exported by the core (--geojson), with one line per
    # category in the colours of the gallery's figures. On the map,
    # hovering over a place highlights the paths of its own flows.
    case "$name" in
      regic) data="regic_pe_redes.json"; what="REGIC, Pernambuco"; faint=()
        draw=(--k 1 --frame boundary --max-categories 12 --line-colours "#1F77B4,#E66100,#7F7F7F,#9C2A6B,#3F2B96,#D45FB3,#8C5A00,#1D1E20,#17A2B8,#C9372C,#2CA02C") ;;
      # The municipal limits kept faint.
      rmr) data="rmr_municipios_linhas.json"; what="RMR"; faint=(--faint-boundary)
        draw=(--line-colours "#1F77B4,#2CA02C,#C9372C,#E66100") ;;
    esac
    if [[ "$lang" == pt ]]; then
      "$bin/milkflow" "$dist/data/$data" --pin --corners smooth --place-shape square --geojson "${draw[@]}" --out "$tmp/map" --name "$name" >/dev/null
    fi
    python3 "$root/tools/maplibre.py" --lang "$lang" ${faint[@]+"${faint[@]}"} "$dir/mapa-$name.html" "$what $over" \
      "$geo=$tmp/map/$name.geojson" "$pin=$tmp/map/$name-esquematico.geojson"
  done
done

step "figures of 'Styles', 'Lines' and 'Filters': WebAssembly, checked against the command line"
node "$here/src/figs-run.mjs" "$bin/milkflow" "$dist" "$pkg"

step "TikZ: the same runs as SVG and as a compiled standalone document"
# pdflatex and pdftoppm when on PATH; otherwise the PNGs kept in
# site/src/tikz (TIKZ_REFRESH=1 updates them from a compiled build).
node "$here/src/tikz-run.mjs" "$bin/milkflow" "$dist"

step "pages"
cp "$here"/src/assets/* "$dist/assets/"
node "$here/src/gen.mjs" "$dist"

step "guards"
# The zone-level OD of the metropolitan region is not publishable.
if grep -rIl "rmr""_zonas" "$here" --exclude-dir=target; then
  echo "error: a file of site/ mentions the zone-level data" >&2
  exit 1
fi
node "$here/check/links.mjs" "$dist"
# Every option of the core and every flag of the command line in the reference.
node "$here/check/options.mjs" "$dist"

files=$(find "$dist" -type f | wc -l | tr -d ' ')
size=$(du -sh "$dist" | cut -f1)
echo "site/dist: $files files, $size"
