#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
BUCKET="cadillion-personal-site-152394638991"
DIST_ID="E17QJKTO0N2BXY"

"${ROOT}/build.sh"

echo "==> [3/4] Syncing static bundle to s3://${BUCKET}..."
aws s3 sync "${ROOT}/dist" "s3://${BUCKET}" --exclude "*.br" --delete --region us-east-1

# Serve pre-compressed Brotli binaries directly for minimal wire transfer
for br in "${ROOT}"/dist/assets/*.wasm.br "${ROOT}"/dist/assets/*.js.br "${ROOT}"/dist/assets/*.json.br; do
  [ -f "${br}" ] || continue
  base="$(basename "${br}" .br)"
  case "${base}" in
    *.wasm) ctype="application/wasm" ;;
    *.js)   ctype="application/javascript" ;;
    *.json) ctype="application/json" ;;
    *)      ctype="application/octet-stream" ;;
  esac
  aws s3 cp "${br}" "s3://${BUCKET}/assets/${base}" \
    --content-type "${ctype}" \
    --content-encoding br \
    --cache-control "public, max-age=31536000, immutable" \
    --region us-east-1
done

echo "==> [4/4] Invalidating CloudFront distribution ${DIST_ID}..."
aws cloudfront create-invalidation --distribution-id "${DIST_ID}" --paths "/*" --query "Invalidation.{Id:Id,Status:Status}"
echo "Deployed to https://cadillion.com and https://coltondillion.com"
