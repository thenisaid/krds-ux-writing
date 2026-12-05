#!/bin/sh
# Actual Windows MSVC cross-build; SDK and compiler adapters stay under build/.
set -eu
krds_desktop_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
krds_toolchain=${KRDS_WINDOWS_TOOLCHAIN:-1.99.1}
krds_host_tools="$krds_desktop_dir/build/windows-host-tools"
mkdir -p "$krds_host_tools"
krds_libdir=$(rustc "+$krds_toolchain" --print target-libdir)
krds_rust_bin=$(dirname "$krds_libdir")/bin
if [ ! -x "$krds_rust_bin/rust-lld" ] || [ ! -x "$krds_rust_bin/llvm-ar" ]; then
    printf '%s\n' "Install the matching llvm-tools component: rustup component add llvm-tools --toolchain $krds_toolchain" >&2
    exit 1
fi
# rustc passes -flavor link for lld-link. Use the direct multicall linker,
# rather than Rust's gcc-ld/lld-link wrapper (which adds that argument again).
ln -sf "$krds_rust_bin/rust-lld" "$krds_host_tools/lld-link"
ln -sf "$krds_rust_bin/llvm-ar" "$krds_host_tools/llvm-ar"
if [ "$(uname -s)" = Darwin ]; then
    cat > "$krds_host_tools/clang-cl" <<'EOF'
#!/bin/sh
exec xcrun clang --driver-mode=cl "$@"
EOF
    chmod u+x "$krds_host_tools/clang-cl"
fi
PATH="$krds_host_tools:$krds_desktop_dir/.windows-tools/bin:$PATH"
export PATH
XWIN_CACHE_DIR=${XWIN_CACHE_DIR:-"$krds_desktop_dir/build/windows-sdk-pinned"}
XWIN_ARCH=x86_64
XWIN_SDK_VERSION=${XWIN_SDK_VERSION:-10.0.26100}
XWIN_CRT_VERSION=${XWIN_CRT_VERSION:-14.44.17.14}
XWIN_INCLUDE_DEBUG_SYMBOLS=true
CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS='-C target-feature=+crt-static'
export XWIN_CACHE_DIR XWIN_ARCH XWIN_SDK_VERSION XWIN_CRT_VERSION XWIN_INCLUDE_DEBUG_SYMBOLS CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS
cargo "+$krds_toolchain" xwin build --manifest-path "$krds_desktop_dir/Cargo.toml" \
    --target x86_64-pc-windows-msvc --target-dir "$krds_desktop_dir/build/windows-target" \
    --release --locked --bin krds-offline
printf '%s\n' "Windows PE executable: $krds_desktop_dir/build/windows-target/x86_64-pc-windows-msvc/release/krds-offline.exe"
