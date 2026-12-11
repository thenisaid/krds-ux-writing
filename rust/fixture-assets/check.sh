#!/usr/bin/env bash
set -euo pipefail
task_crate=$(cd -- "$(dirname -- "$0")" && pwd)
task_repo=$(cd -- "$task_crate/../.." && pwd)
export CARGO_TARGET_DIR="$task_crate/target/native-check"
task_validation="$task_crate/supplemental/v4/validation"
mkdir -p "$task_validation"
cargo +1.99.1 fmt --manifest-path "$task_crate/Cargo.toml" --all -- --check > "$task_validation/fmt.log" 2>&1
cargo +1.99.1 clippy --manifest-path "$task_crate/Cargo.toml" --locked --all-targets -- -D warnings > "$task_validation/clippy.log" 2>&1
cargo +1.99.1 test --manifest-path "$task_crate/Cargo.toml" --locked > "$task_validation/tests.log" 2>&1
task_binary="$CARGO_TARGET_DIR/debug/krds-fixture-assets"
env -i PATH='' "$task_binary" check > "$task_validation/bundle-check.json"
env -i PATH='' "$task_binary" immutable --root "$task_repo" > "$task_validation/immutable-after.json"
env -i PATH='' "$task_binary" immutable-supplement --root "$task_repo" > "$task_validation/immutable-supplement-after.json"
printf '%s\n' 'Fixture assets checks passed.'
