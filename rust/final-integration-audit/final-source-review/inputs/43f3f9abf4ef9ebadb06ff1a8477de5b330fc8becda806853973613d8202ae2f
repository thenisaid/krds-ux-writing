#!/bin/sh
# Infrastructure wrapper only: argument handling and product assembly are Rust.
set -eu
KRDS_BUILD_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
exec cargo +1.99.1 run --locked --release --manifest-path "$KRDS_BUILD_ROOT/rust/release/Cargo.toml" -- build --source "$KRDS_BUILD_ROOT" "$@"
