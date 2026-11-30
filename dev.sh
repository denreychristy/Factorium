#!/usr/bin/env bash
set -euo pipefail

PORT="${1:-8080}"

echo "==> Running simulation unit tests..."
cargo test -p factorium-sim

echo "==> Building factorium-web for wasm32-unknown-unknown..."
cargo build -p factorium-web --target wasm32-unknown-unknown --release

echo "==> Generating JS/Wasm bindings into crates/web/pkg..."
wasm-bindgen target/wasm32-unknown-unknown/release/factorium_web.wasm \
  --out-dir crates/web/pkg \
  --target web

echo "==> Starting local test server at http://localhost:${PORT}/web/"
echo "    Press Ctrl+C to stop."
python3 -m http.server "$PORT"