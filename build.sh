#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
DIST="${ROOT}/dist"

# Ensure rust-objcopy can locate libLLVM.dylib under rustup on macOS
RUST_LIB="$(rustc --print sysroot)/lib"
export DYLD_FALLBACK_LIBRARY_PATH="${RUST_LIB}${DYLD_FALLBACK_LIBRARY_PATH:+:${DYLD_FALLBACK_LIBRARY_PATH}}"

echo "==> [1/2] Building unified pure-Rust Dioxus WASM release bundle..."
rm -rf "${ROOT}/target/dx/cadillion-site/release/web/public"
(cd "${ROOT}" && dx bundle --release --platform web)

echo "==> [2/2] Assembling static site + SPA subpath fallbacks into ${DIST}..."
rm -rf "${DIST}"
mkdir -p "${DIST}/goose-creek-3d" "${DIST}/archive" "${DIST}/playground" "${DIST}/assets"
cp -R "${ROOT}/target/dx/cadillion-site/release/web/public/." "${DIST}/"

# Guarantee manganis-hashed assets embedded in the WASM binary are present and fresh
WASM_FILE="$(ls "${DIST}"/assets/cadillion-site_bg-*.wasm | head -n 1)"
if [ -n "${WASM_FILE}" ]; then
  ARCHIVE_HASH="$(strings "${WASM_FILE}" | grep -oE 'archive-2012-[0-9a-f]+' | head -n 1 || true)"
  GIS_HASH="$(strings "${WASM_FILE}" | grep -oE 'goose_creek_gis-[0-9a-f]+\.json' | head -n 1 || true)"
  AERIAL_HASH="$(strings "${WASM_FILE}" | grep -oE 'aerial_ortho-[0-9a-f]+\.jpg' | head -n 1 || true)"

  if [ -n "${ARCHIVE_HASH}" ]; then
    rm -rf "${DIST}/assets/${ARCHIVE_HASH}"
    mkdir -p "${DIST}/assets/${ARCHIVE_HASH}"
    cp -R "${ROOT}/assets/archive-2012/." "${DIST}/assets/${ARCHIVE_HASH}/"
  fi
  if [ -n "${GIS_HASH}" ]; then
    cp "${ROOT}/goose-creek-3d/data/goose_creek_gis.json" "${DIST}/assets/${GIS_HASH}"
  fi
  if [ -n "${AERIAL_HASH}" ]; then
    cp "${ROOT}/goose-creek-3d/assets/aerial_ortho.jpg" "${DIST}/assets/${AERIAL_HASH}"
  fi
fi

# Generate Brotli-compressed variants for direct Content-Encoding: br serving on S3/CloudFront
if command -v brotli >/dev/null 2>&1; then
  for f in "${DIST}"/assets/*.wasm "${DIST}"/assets/*.js "${DIST}"/assets/*.json; do
    [ -f "${f}" ] || continue
    brotli -f -q 11 -o "${f}.br" "${f}"
  done
fi

# Enable direct loads to /goose-creek-3d, /archive, /playground, and SPA fallbacks on any static host
cp "${DIST}/index.html" "${DIST}/goose-creek-3d/index.html"
cp "${DIST}/index.html" "${DIST}/archive/index.html"
cp "${DIST}/index.html" "${DIST}/playground/index.html"
cp "${DIST}/index.html" "${DIST}/404.html"

echo ""
echo "Unified static bundle ready at: ${DIST}"
echo "  Local dev server: cd \"${ROOT}\" && dx serve --platform web"
echo "  Static preview:   python3 -m http.server 8080 --directory \"${DIST}\""
echo "  Routes:           /  |  /archive  |  /playground  |  /goose-creek-3d"
