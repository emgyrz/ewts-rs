#!/bin/bash
# Builds the npm package into ./pkg and checks it; `./build.sh --publish` also publishes it.
# The package is the web build; in Node.js, `exports` gives node.js (from npm/), which initializes it at import.

set -e
cd "$(dirname "$0")"

rm -rf ./pkg
wasm-pack build --release --no-pack --out-name index --target web --out-dir pkg
rm pkg/.gitignore

cp -rL npm/. README.md LICENSE-APACHE LICENSE-MIT pkg/
version="$(cargo metadata --no-deps --format-version 1 | node -p 'JSON.parse(require("fs").readFileSync(0)).packages.find(p => p.name === "ewts-wasm").version')"
(cd pkg && npm pkg set version="${version}" && npm pack --silent)

./check_package.mjs "pkg/ewts-${version}.tgz"

if [ "${1}" = "--publish" ]; then
  npm publish "pkg/ewts-${version}.tgz"
fi
