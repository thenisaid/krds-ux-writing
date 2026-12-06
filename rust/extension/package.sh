#!/bin/sh
set -eu
extension_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
workspace_dir=$(CDPATH= cd -- "$extension_dir/../.." && pwd)
cargo build --manifest-path "$extension_dir/Cargo.toml" --target wasm32-unknown-unknown --release --lib
wasm-bindgen "$extension_dir/target/wasm32-unknown-unknown/release/krds_extension.wasm" --target web --out-dir "$extension_dir/target/extension-bindgen" --out-name krds_extension
mkdir -p "$extension_dir/dist/pkg" "$extension_dir/dist/icons"
cp "$extension_dir/target/extension-bindgen/krds_extension.js" "$extension_dir/dist/pkg/krds_extension.js"
cp "$extension_dir/target/extension-bindgen/krds_extension_bg.wasm" "$extension_dir/dist/pkg/krds_extension_bg.wasm"
cp "$extension_dir/manifest.json" "$extension_dir/dist/manifest.json"
cp "$extension_dir/host/page-hook.js" "$extension_dir/dist/page-hook.js"
cp "$extension_dir/host/content-loader.js" "$extension_dir/dist/content-loader.js"
cp "$extension_dir/host/popup-loader.js" "$extension_dir/dist/popup-loader.js"
cp "$workspace_dir/krds-extension/popup.css" "$extension_dir/dist/popup.css"
cp "$workspace_dir/krds-extension/content.css" "$extension_dir/dist/content.css"
sed -e 's@<script src="popup.js"></script>@<script type="module" src="popup-loader.js"></script>@' "$workspace_dir/krds-extension/popup.html" > "$extension_dir/dist/popup.html"
cargo run --manifest-path "$extension_dir/Cargo.toml" --features icons-cli --release --bin generate-icons -- "$extension_dir/dist/icons"
printf '%s\n' "Chrome MV3 extension: $extension_dir/dist"
