#!/bin/sh
# Interactive operator procedure only. Product validation is native Rust.
set -eu
if [ "$#" -ne 4 ]; then
  printf '%s\n' 'Usage: rust/cutover.sh PRODUCT_DIRECTORY MANIFEST_SHA256 FIXTURE_DIRECTORY NEW_VERIFICATION_REPORT'
  exit 2
fi
KRDS_CUTOVER_PRODUCT=$1
KRDS_CUTOVER_DIGEST=$2
KRDS_CUTOVER_FIXTURES=$3
KRDS_CUTOVER_REPORT=$4
"$KRDS_CUTOVER_PRODUCT/krds-release" verify --release "$KRDS_CUTOVER_PRODUCT" --fixtures "$KRDS_CUTOVER_FIXTURES" --manifest-sha256 "$KRDS_CUTOVER_DIGEST" --report "$KRDS_CUTOVER_REPORT"
printf '%s\n' 'Native validation passed. This procedure leaves production actions to the release owner.'
printf '%s\n' 'Save the previous healthy deployment ID, URL, source SHA and Pages source setting outside the product. Press Enter after saving them.'
read -r KRDS_CUTOVER_ANSWER
printf '%s\n' 'Review all PR checks, browser evidence and platform reports. Merge only after the release owner approves. Press Enter after that review.'
read -r KRDS_CUTOVER_ANSWER
printf '%s\n' 'Pages: change Settings > Pages > Source to GitHub Actions, then run Rust GitHub Pages on main with publish=true. Rollback: restore the previous Pages source and healthy deployment. Press Enter after completing or skipping this channel.'
read -r KRDS_CUTOVER_ANSWER
printf '%s\n' 'Vercel: confirm project/region/quota and existing environment names, then run Vercel Production deployment on the verified main commit. Use the official Rust Build Output API artifact. Rollback: promote the saved healthy deployment ID. Press Enter after completing or skipping this channel.'
read -r KRDS_CUTOVER_ANSWER
printf '%s\n' 'Cloudflare: follow platform-report.md for the verified Wrangler upload and existing bindings. Confirm account limits and existing Origin policy first. Rollback: select the saved healthy worker version. Press Enter after completing or skipping this channel.'
read -r KRDS_CUTOVER_ANSWER
printf '%s\n' 'Check the existing root, prefix, generator and nested-page URLs, WASM MIME/CSP, storage/focus flows and authorized API success/error/SSE on the hosted product. If a result differs, restore the saved healthy deployment and investigate before changing traffic.'
printf '%s\n' 'Keep the original source and recovery artifacts until the release owner separately approves retirement.'
