#!/bin/sh
# Characterization-only tooling. This script is excluded from all runtime bundles.
set -eu
product_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
workspace_dir=$(CDPATH= cd -- "$product_dir/../.." && pwd)
export CARGO_TARGET_DIR="$product_dir/verification-target"
verify_from="${1:-}"

verify_unit() {
  crate_dir="$1"
  evidence_dir="$2"
  unit_name="$3"
  if [ -n "$verify_from" ] && [ "$verify_from" != "$unit_name" ]; then
    return
  fi
  verify_from=""
  rust-anything build "$crate_dir" > "$evidence_dir/$unit_name-build.log" 2>&1
  rust-anything diff "$crate_dir" --json > "$evidence_dir/$unit_name-diff.json" 2> "$evidence_dir/$unit_name-diff-errors.log"
  rust-anything bench "$crate_dir" --resolve-from "$workspace_dir" --json > "$evidence_dir/$unit_name-bench.json" 2> "$evidence_dir/$unit_name-bench-errors.log"
  rm -f "$evidence_dir/$unit_name.shadow.ts"
  rust-anything shadow "$crate_dir" --out "$evidence_dir/$unit_name.shadow.ts" > "$evidence_dir/$unit_name-shadow-generation.log" 2>&1
  node --experimental-strip-types "$product_dir/characterization/exercise-shadow.mjs" "$crate_dir" "$evidence_dir/$unit_name.shadow.ts" > "$evidence_dir/$unit_name-shadow.json" 2> "$evidence_dir/$unit_name-shadow-errors.log"
  rust-anything gate "$crate_dir" --json > "$evidence_dir/$unit_name-gate.json" 2> "$evidence_dir/$unit_name-gate-errors.log"
  printf '%s\n' "$unit_name: build/diff/bench/shadow/gate passed"
}

verify_unit "$product_dir/generator-check" "$product_dir/evidence" generator
verify_unit "$product_dir/lint-check" "$product_dir/evidence" lint
verify_unit "$product_dir/offline-check" "$product_dir/evidence" offline
verify_unit "$product_dir/../extension/popup-check" "$product_dir/../extension/evidence" popup
verify_unit "$product_dir/../extension/icons-check" "$product_dir/../extension/evidence" icons
verify_unit "$product_dir/../extension/content-check" "$product_dir/../extension/evidence" content
verify_unit "$product_dir/../desktop/main-check" "$product_dir/../desktop/evidence" main
verify_unit "$product_dir/tooling/build-check" "$product_dir/evidence" tooling-build
verify_unit "$product_dir/tooling/offline-check" "$product_dir/evidence" tooling-offline
verify_unit "$product_dir/tooling/release-check" "$product_dir/evidence" tooling-release
