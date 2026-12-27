#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export RUSTFLAGS="--remap-path-prefix=$PWD=/src --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$HOME=/home/build"
CARGO_PROFILE_RELEASE_STRIP=false cargo build --locked --release --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir extension/generated --out-name core \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/chattransit.wasm"
python3 tools/licenses.py extension/generated/licenses wasm32-unknown-unknown
cd extension
npm run check
npm test
vite build
cp ../LICENSE dist/app/
cp -r generated/licenses dist/app/
for package in svelte esm-env fflate; do
  mkdir -p "dist/app/licenses/$package"
  cp "node_modules/$package"/LICENSE* "dist/app/licenses/$package/"
done
node package.mjs
