#!/bin/sh
set -eu
product_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
workspace_dir=$(CDPATH= cd -- "$product_dir/../.." && pwd)
cargo build --manifest-path "$product_dir/Cargo.toml" --target wasm32-unknown-unknown --release --locked --lib
wasm-bindgen "$product_dir/target/wasm32-unknown-unknown/release/krds_web_product.wasm" --target no-modules --no-modules-global krdsOfflineWasm --out-dir "$product_dir/pkg" --out-name krds_web_product
cargo run --manifest-path "$product_dir/tooling/Cargo.toml" --release --bin krds-product-tools -- --root "$workspace_dir" build-offline-app
cargo run --manifest-path "$product_dir/tooling/Cargo.toml" --release --bin krds-product-tools -- --root "$workspace_dir" verify-offline-app-bundle --offline-root rust/web-product/offline-dist --manifest rust/web-product/offline-dist/release-manifest.json
