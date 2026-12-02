#!/usr/bin/env bash
# The minimal example of the home page in the four languages must write the
# same mapa.svg, byte for byte. Needs the built packages:
#   PYTHONPATH with the milkflow Python package (maturin develop, or
#   crates/milk-py/python with the compiled module), R_LIBS with milkflow.
# Usage: site/check/examples.sh   (after site/build.sh)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
root="$(cd "$here/.." && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp"/{rs,js/node_modules,py,r}
(cd "$tmp/rs" && "$CARGO_TARGET_DIR/release/examples/minimo" >/dev/null)
ln -s "$root/crates/milk-wasm/pkg" "$tmp/js/node_modules/milkflow"
cp "$here/examples/minimo.mjs" "$tmp/js/" && (cd "$tmp/js" && node minimo.mjs >/dev/null)
(cd "$tmp/py" && PYTHONPATH="${PYTHONPATH:-$root/crates/milk-py/python}" python3 "$here/examples/minimo.py" >/dev/null)
(cd "$tmp/r" && Rscript "$here/examples/minimo.R" >/dev/null)
for l in js py r; do cmp "$tmp/rs/mapa.svg" "$tmp/$l/mapa.svg"; done
echo "examples: Rust, JavaScript, Python and R wrote the same mapa.svg"
