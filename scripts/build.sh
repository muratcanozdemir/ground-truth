#!/bin/sh
# Builds the book, then puts the wasm module beside the script that loads it.
set -eu
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
mdbook build
cargo build --release --locked --target wasm32-unknown-unknown -p web
cp target/wasm32-unknown-unknown/release/web.wasm book/demo/ground_truth.wasm
node scripts/version_assets.mjs
