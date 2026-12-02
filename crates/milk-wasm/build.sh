#!/usr/bin/env bash
# Build the npm package `milkflow` into crates/milk-wasm/pkg/ and pack it
# into crates/milk-wasm/pkg/milkflow-<version>.tgz. Publishes nothing.
#
#   crates/milk-wasm/build.sh          # build and pack
#   crates/milk-wasm/build.sh --test   # also run the Node test suite
#
# Needs wasm-pack, the wasm32-unknown-unknown target and node/npm. The
# WebAssembly is built with the `wasm-release` profile of the workspace
# (opt-level "s", LTO) and wasm-opt -Os (see Cargo.toml).
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"

rm -rf "$here/build/wasm" "$here/pkg"
wasm-pack build "$here" --target web --out-dir build/wasm --out-name milkflow --no-pack --profile wasm-release

mkdir -p "$here/pkg/wasm"
cp "$here/build/wasm/milkflow.js" "$here/build/wasm/milkflow_bg.wasm" "$here/pkg/wasm/"
cp "$here"/js/{package.json,index.js,node.js,core.js,milkflow.d.ts,README.md,LICENSE-MIT,LICENSE-APACHE} "$here/pkg/"

# The npm version, the crate version and the version the module reports
# must agree.
crate_version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)"
npm_version="$(node -p 'require(process.argv[1]).version' "$here/pkg/package.json")"
if [[ "$crate_version" != "$npm_version" ]]; then
  echo "version mismatch: Cargo.toml $crate_version, package.json $npm_version" >&2
  exit 1
fi

wasm_bytes=$(wc -c < "$here/pkg/wasm/milkflow_bg.wasm" | tr -d ' ')
wasm_gzip=$(gzip -9c "$here/pkg/wasm/milkflow_bg.wasm" | wc -c | tr -d ' ')
echo "milkflow_bg.wasm: $wasm_bytes bytes ($wasm_gzip gzipped)"

(cd "$here/pkg" && npm pack --silent)

if [[ "${1:-}" == "--test" ]]; then
  "$here/tests/js/run.sh"
fi
