#!/usr/bin/env bash
# Install the packed package (pkg/milkflow-<version>.tgz) here, as a user
# would, and run the Node tests and the type checks. Everything stays in
# this directory (node_modules/ is ignored by git).
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$here"
rm -rf node_modules/milkflow
npm install --no-package-lock --no-audit --no-fund --silent
node --test
npx --no-install tsc -p tsconfig.json
echo "types: ok"
