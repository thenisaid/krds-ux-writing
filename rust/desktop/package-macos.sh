#!/bin/sh
set -eu
desktop_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
sh "$desktop_dir/../web-product/package-offline.sh"
cargo build --manifest-path "$desktop_dir/Cargo.toml" --target aarch64-apple-darwin --release --bin krds-offline
bundle_dir="$desktop_dir/dist/KRDS Offline.app/Contents"
mkdir -p "$bundle_dir/MacOS"
cp "$desktop_dir/target/aarch64-apple-darwin/release/krds-offline" "$bundle_dir/MacOS/krds-offline"
cp "$desktop_dir/assets/Info.plist" "$bundle_dir/Info.plist"
printf '%s\n' "Native macOS bundle: $desktop_dir/dist/KRDS Offline.app"
