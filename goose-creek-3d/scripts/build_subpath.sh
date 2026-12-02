#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

echo "Building Dioxus 0.6 WASM release bundle for subpath /goose-creek-3d..."
dx bundle --release --platform web

OUT_DIR="target/dx/goose-creek-3d/release/web/public"
echo ""
echo "Static release output ready at: ${OUT_DIR}"
echo "Deploy this directory to /goose-creek-3d on cadillion.com (mirrored at coltondillion.com)."
