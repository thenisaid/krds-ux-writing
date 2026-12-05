# KRDS Offline for Windows

Run `krds-offline.exe` from this extracted, writable folder. The native Rust
Wry/Tao shell runs the embedded Rust `WASM` offline inspector; it needs no server,
Node, Python, Electron, or native IPC. The title is **KRDS UX 라이팅 검사기
(오프라인)**, the initial outer window size is 1000×760, and its outer minimum
is 640×480. Windows frame dimensions are accounted for at the active DPI.
Renderer network connections and new windows are blocked. WebView2 may create its
normal user-data directory beside the executable; that directory is not a package
dependency. OS/runtime updates remain the responsibility of Windows.

Install the **Microsoft Edge WebView2 Evergreen x64 Runtime** before launching.
Edge browser installation alone does not prove the separate runtime is present.
The static WebView2 loader and `MSVC CRT` are inside the executable; only Windows
system DLLs and the installed WebView2 Runtime are required. The unsigned portable
ZIP is a local build artifact, not a signed installer.

Microsoft's official installation/detection instructions and offline standalone
installers are at:
https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution

To smoke-test the actual packaged Windows application in PowerShell 7:

```powershell
pwsh -NoProfile -File .\smoke-windows.ps1
```

The script checks the installed runtime, starts the GUI executable with `--smoke`,
waits for exit (60-second outer timeout; 20-second UI initialization limit), and
validates its exit code and JSON. Assertions cover the actual native size/title,
Win32 minimum tracking size, mapped custom-protocol entry, Rust `WASM` Korean/emoji
UTF-16 column, valid/invalid Rule Pack and retained results, clear/focus, exact
offline CSP, absent Node/require/IPC globals, and the embedded script/resource
inventory. It writes `smoke-evidence/windows-smoke.json` and stdout/stderr logs.
This invocation needs an actual Windows graphical session and installed WebView2;
cross-compilation or header checks cannot substitute for it.

## Build and package from the repository

Prerequisites: Rust **1.99.1**, target `x86_64-pc-windows-msvc`, Visual Studio 2022
Build Tools with Desktop development with C++ and a Windows SDK, PowerShell 7,
and the parent-produced Rust offline bundle. All five files are embedded at build
time: `index.html`, `dist/offline-loader.js`, `dist/offline-wasm-bytes.js`,
`dist/krds_web_product.js`, `dist/krds_web_product_bg.wasm`. Their default input is
`rust/web-product/offline-dist`; the packager's `-AssetsDirectory` or Cargo's
`KRDS_DESKTOP_ASSETS_DIR` accepts a delivered bundle without rebuilding web assets.

```powershell
rustup toolchain install 1.99.1 --profile minimal
rustup target add x86_64-pc-windows-msvc --toolchain 1.99.1
pwsh -NoProfile -File rust/desktop/package-windows.ps1
pwsh -NoProfile -File rust/desktop/smoke-windows.ps1 `
  -Executable rust/desktop/dist/krds-offline-windows-x64/krds-offline.exe `
  -OutputDirectory rust/desktop/build/windows-ci-smoke
```

The packager uses the locked default `shell` feature and static CRT, validates
AMD64 PE32+ / Windows GUI headers and imports, and produces
`rust/desktop/dist/krds-offline-windows-x64.zip`, its `.zip.sha256`, and the extracted
folder. The folder contains the EXE, this guide, the smoke script and validator,
`manifest.json` (actual imports and input hashes), and `SHA256SUMS`. Asset-input
hashes describe packager inputs; prebuilt mode does not independently extract or
prove their equivalence to embedded bytes. SHA256SUMS verifies payload integrity.

On macOS, install the **pinned cargo-xwin 0.24.2** and matching `llvm-tools` component,
then use the actual cross-build path:

```sh
cargo install cargo-xwin --version 0.24.2 --locked --root rust/desktop/.windows-tools
rustup target add x86_64-pc-windows-msvc --toolchain 1.99.1
rustup component add llvm-tools --toolchain 1.99.1
sh rust/desktop/cross-windows.sh
pwsh -NoProfile -File rust/desktop/package-windows.ps1 \
  -PrebuiltExecutable rust/desktop/build/windows-target/x86_64-pc-windows-msvc/release/krds-offline.exe
```

The cross script uses Apple Clang in clang-cl mode and Rust's direct `rust-lld`,
selects Windows SDK 10.0.26100 / `MSVC CRT` 14.44.17.14, downloads them into ignored
`rust/desktop/build/windows-sdk-pinned` (including Microsoft's CRT debug symbols),
and emits the same target EXE in `build/windows-target`. This builds/packages
Windows code on the Mac; it does not run the Windows UI. Use the Windows smoke
script in a `windows-latest` CI job to finish runtime qualification.
