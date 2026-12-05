# Windows desktop replacement — 2026-12-05

The actual `x86_64-pc-windows-msvc` release executable and portable ZIP were built
on this ARM64 Mac. The executable is **PE32+ AMD64, Windows GUI subsystem**, with
static `MSVC CRT` and static WebView2 loader. Windows source compilation, linking,
import inspection and packaging passed. **The Windows UI has not run here**;
the exact native Windows smoke invocation below completes that qualification.

## Delivered source and behavior

- [Desktop shell](desktop/src/shell.rs) retains the production Wry/Tao window,
  Korean title, 1000×760 Windows outer size, 640×480 Windows outer minimum,
  GET/`HEAD` embedded-asset
  transport, exact offline CSP, denied new windows and navigation policy. It
  registers no IPC handler and introduces no Node, Electron or Python runtime.
- [Navigation policy](desktop/src/lib.rs) preserves the existing macOS predicate
  and handles WebView2's documented mapping from
  `krds-offline://localhost/index.html` to
  `http://krds-offline.localhost/index.html`. Windows permits only that origin and
  entry document, including query/fragment navigation; credentials, foreign or
  lookalike hosts, alternate ports and other documents are rejected. Default
  port 80 and URL-normalized dot segments preserve equivalent navigation.
  Windows explicitly uses `with_https_scheme(false)`.
- Original Electron defaults to `useContentSize=false`, so its Windows size
  options include the frame. The Rust shell uses the actual styles/menu and
  `AdjustWindowRectExForDpi` to convert these outer sizes to Tao's inner-size API,
  including minimum constraints refreshed when DPI changes. Smoke checks outer
  bounds and records content bounds separately. Geometry tests cover 100%, 125%
  and 200% DPI plus invalid scales/oversized frames. macOS retains the previous
  Rust content-size behavior and smoke assertions as explicitly requested;
  Electron's macOS outer/client distinction was not requalified in this follow-up.
- [Executable](desktop/src/main.rs) has the Windows GUI subsystem and a real
  `--smoke` switch. [Smoke module](desktop/src/smoke.rs) runs the production shell
  and actual Rust `WASM DOM` handlers. The existing example delegates to it.
  Windows also synchronously queries Tao's actual `WM_GETMINMAXINFO` minimum
  tracking size and checks its DPI/frame-adjusted dimensions. This native window
  query is isolated with a `SAFETY` explanation; it exposes no renderer IPC.
- [Build script](desktop/build.rs) embeds the five parent-produced offline files
  and accepts `KRDS_DESKTOP_ASSETS_DIR`. It never regenerates web assets and does
  not require assets with `--no-default-features`. Original HTML/CSS and product
  sources were not edited. [Cargo.lock](desktop/Cargo.lock) is retained; Wry
  0.58.2, Tao 0.38.0 and Windows bindings 0.62.2 are pinned.
- [Windows packager](desktop/package-windows.ps1),
  [native smoke invoker](desktop/smoke-windows.ps1),
  [PE/report validator](desktop/windows-common.ps1), and
  [cross-build script](desktop/cross-windows.sh) are complete runnable tools.
  The packager checks GUI/AMD64 headers and rejects dynamic CRT, loader and
  legacy runtime imports. Archive order/timestamps are fixed; repeating
  packaging with the same executable and inputs produced the identical ZIP.

## Actual checks and evidence

| Check | Measured result | Evidence |
| --- | --- | --- |
| Locked Windows release cross-build | Linked successfully, no warnings in final build | [Final build](desktop/evidence/windows-build-final.log) |
| Windows Clippy, all targets, `-D warnings` | Passed; Windows code and test sources compiled | [Clippy](desktop/evidence/windows-clippy.log) |
| Native macOS fmt / Clippy / tests | Passed; **8/8** Rust tests | [Tests](desktop/evidence/windows-followup-native-tests.log), [Clippy](desktop/evidence/windows-followup-native-clippy.log), [fmt](desktop/evidence/windows-fmt.log) |
| Original desktop characterization gate / diff | **12/12**, no mismatches; nonempty gate | [Gate](desktop/evidence/windows-followup-main-gate.json), [diff](desktop/evidence/windows-followup-main-diff.json) |
| Original/Rust shadow | **12 calls, 0 mismatches** | [Shadow](desktop/evidence/windows-followup-shadow.json) |
| Facade benchmark | Original 172,981 ns; Rust 1,984 ns; **87.20×** | [Benchmark](desktop/evidence/windows-followup-main-bench.json) |
| Real macOS WKWebView smoke, example | Passed, actual Rust `WASM` UI | [Example](desktop/evidence/windows-followup-macos-smoke.json) |
| Real ARM64 macOS release `.app` executable `--smoke` | Passed, title/size and Korean/emoji/rulepack/clear/focus/CSP/script checks | [Packaged smoke](desktop/evidence/windows-followup-macos-package-smoke.json) |
| PowerShell scripts / real PE / negative validator cases | **23 checks**, passed on Mac; no Windows UI run | [Script tests](desktop/evidence/windows-script-tests.json), [test source](desktop/tests/windows-scripts.ps1) |
| Asset input paths and error boundary | Korean/emoji directory accepted; library build without assets accepted; missing shell assets rejected; normal build restored | [Checks](desktop/evidence/windows-asset-path-checks.log) |
| Actual ZIP extraction and integrity | **6 files, 5 checksum entries**, correct EXE bytes; repeatable ZIP | [Archive verification](desktop/evidence/windows-package-verification.json) |

The characterization facade maps to original `offline-app/electron/main.js` and
records its window options and file-navigation predicate through inert Electron
stubs. Those 12 cases remain unchanged; they do not cover toolkit DOM behavior or
a Windows UI run. The benchmark includes the original VM facade overhead and is
not a Windows startup/UI performance measurement. The supplemental native policy
tests include Korean/emoji URLs, wrong UTF-16 columns, encoded paths, malformed
URLs, foreign resources, lost retained results and unexpected native globals.
The actual macOS smoke retains `😀귀하` at **1행 3열**, `서울😀시`, invalid JSON
failure text and the previous result after invalid Rule Pack application.

## Cross-build provenance and resolved problems

[Tool versions](desktop/evidence/windows-toolchain.txt): Rust **1.99.1**
(`58cf8f9c3`, `LLVM` **23.1.1**), cargo-xwin **0.24.2**, Apple Clang **21.0.0**.
Official SDK selection is **10.0.26100** and CRT payload **14.44.17.14**;
[installed payload list](desktop/evidence/windows-sdk-payloads.txt) records it.
Named `cargo +1.99.1` avoids the separate stable-alias target installation.
No tool was upgraded because of a version notice.

The unchanged-source baseline reached a real linker failure: cargo-xwin's
`-flavor link` collided with Rust's `gcc-ld/lld-link` wrapper, which added it
again. The cross script selects the direct `rust-lld` multicall binary under a
dedicated ignored host-tools directory. The Windows-only `SendMessageW` probe
also exposed the actual 0.62.2 binding signature: its `WPARAM`/`LPARAM` are Options;
the source now passes `Some(...)`. Initial static-CRT builds emitted LNK4099
warnings for Microsoft's missing CRT PDBs. A fresh pinned SDK cache with
`XWIN_INCLUDE_DEBUG_SYMBOLS=true` supplied the official symbols and removed
those warnings without suppressing diagnostics. The final script uses that
validated cache by default. Failed baseline logs are retained as evidence.

SDKs, symbols, compiler adapters, PowerShell download and target outputs remain
under ignored `desktop/build/`, `.windows-tools/` and `dist/`. Cargo excludes
those directories and the reference/proof directories from its package inputs.
Locally installed PowerShell **7.7.0** was downloaded from the official release;
its SHA256 matched the published digest. It is a build/diagnostic tool, not an
application runtime dependency.

## Actual artifact and runtime inventory

- EXE: `rust/desktop/build/windows-target/x86_64-pc-windows-msvc/release/krds-offline.exe`,
  **9,346,048 bytes**, SHA256
  `b294d168139371bc3f5a5c48843ce43449bea31a9043e9354a800313c739beb4`.
- ZIP: `rust/desktop/dist/krds-offline-windows-x64.zip`, **3,146,035 bytes**, SHA256
  `acba91a1b569d37846b2e3148bee4b0a1c2125bf19fb1018bdf2bac5ed06518e`.
  The extracted folder contains `krds-offline.exe`, `WINDOWS.md`,
  `smoke-windows.ps1`, `windows-common.ps1`, `manifest.json` and `SHA256SUMS`.
  Its `.zip.sha256` is alongside the ZIP. The portable package is unsigned.
- [Actual PE imports](desktop/evidence/windows-pe.txt): `user32.dll`,
  `kernel32.dll`, `shell32.dll`, `api-ms-win-core-synch-l1-2-0.dll`, `ntdll.dll`,
  `bcryptprimitives.dll`, `imm32.dll`, `oleaut32.dll`, `combase.dll`, `ole32.dll`,
  `gdi32.dll`, `dwmapi.dll`, `shlwapi.dll`, `comctl32.dll`, `ADVAPI32.dll`.
  These are Windows system components. WebView2 Evergreen x64 Runtime must be
  installed separately; the EXE has no dynamic Visual C++ runtime or
  `WebView2Loader.dll` import.
- Normal renderer JavaScript is exactly **three** embedded files:
  `krds_web_product.js` (generated wasm-bindgen Web API bindings),
  `offline-wasm-bytes.js` (static `WASM`-byte data/bootstrap), and
  `offline-loader.js` (Rust `WASM` initialization). Authored product behavior runs
  in Rust `WASM`. No marked, DOMPurify or legacy business module is loaded.
- The Rust smoke module additionally contains a diagnostic JavaScript DOM driver,
  executed only for `--smoke`. Wry/WebView2 supply platform host/engine glue.
  Node reference wrappers, `NAPI` proof bindings and shadow modules are confined
  to build-excluded characterization/evidence directories (with the reference
  extraction driver `characterize.mjs` also excluded) and are absent from
  the application package. PowerShell files in the ZIP are optional diagnostics.

## Reproduce locally and qualify in Windows CI

The tested Mac path is `sh rust/desktop/cross-windows.sh`, followed by:

```sh
pwsh -NoProfile -File rust/desktop/package-windows.ps1 \
  -PrebuiltExecutable rust/desktop/build/windows-target/x86_64-pc-windows-msvc/release/krds-offline.exe
```

Use the default `shell` feature. Prerequisites for a `windows-latest` job are
PowerShell 7, Visual Studio 2022 C++ Build Tools/`MSVC`/Windows SDK, Rust 1.99.1 with
rustfmt/Clippy and the `MSVC` target, and the parent-produced offline bundle. Deliver
the five files under `rust/web-product/offline-dist/`, or pass an absolute
`-AssetsDirectory` to the packager; no npm execution is needed by these desktop
commands. The executable embeds the files, so they are not runtime disk inputs.
The following commands run from the repository root:

```powershell
$ErrorActionPreference = 'Stop'
rustup toolchain install 1.99.1 --profile minimal --component rustfmt --component clippy
if ($LASTEXITCODE -ne 0) { throw 'Rust toolchain installation failed' }
rustup target add x86_64-pc-windows-msvc --toolchain 1.99.1
if ($LASTEXITCODE -ne 0) { throw 'MSVC target installation failed' }
$env:KRDS_DESKTOP_ASSETS_DIR = (Resolve-Path 'rust/web-product/offline-dist').Path
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
cargo +1.99.1 fmt --manifest-path rust/desktop/Cargo.toml -- --check
if ($LASTEXITCODE -ne 0) { throw 'Desktop fmt failed' }
cargo +1.99.1 clippy --manifest-path rust/desktop/Cargo.toml --target x86_64-pc-windows-msvc --locked --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'Desktop Clippy failed' }
cargo +1.99.1 test --manifest-path rust/desktop/Cargo.toml --target x86_64-pc-windows-msvc --locked
if ($LASTEXITCODE -ne 0) { throw 'Desktop tests failed' }
& ./rust/desktop/package-windows.ps1 -AssetsDirectory $env:KRDS_DESKTOP_ASSETS_DIR
& ./rust/desktop/smoke-windows.ps1 `
  -Executable rust/desktop/dist/krds-offline-windows-x64/krds-offline.exe `
  -OutputDirectory rust/desktop/build/windows-ci-smoke
```

Install WebView2 before the last smoke invocation if the runner lacks it. The
Microsoft bootstrapper URL below was checked to resolve to
`MicrosoftEdgeWebview2Setup.exe` on Microsoft's delivery service. For an offline
Windows machine, use Microsoft's standalone x64 installer instead.

```powershell
$installer = Join-Path $env:RUNNER_TEMP 'MicrosoftEdgeWebview2Setup.exe'
Invoke-WebRequest 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $installer
$signature = Get-AuthenticodeSignature -LiteralPath $installer
if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') { throw 'Invalid Microsoft WebView2 installer signature' }
$install = Start-Process -FilePath $installer -ArgumentList '/silent','/install' -Wait -PassThru
if ($install.ExitCode -ne 0) { throw "WebView2 installation failed: $($install.ExitCode)" }
```

The smoke invoker checks Evergreen's documented registry `pv`, waits explicitly
for the GUI EXE, enforces a 60-second outer timeout, requires exit 0 and one
success JSON report, then validates the actual Windows window/title/minimum
tracking size, mapped entry URL, Rust `WASM` behavior, exact CSP, absent native
globals and script/resource inventory. Upload `build/windows-ci-smoke/` plus the
ZIP and checksum as CI artifacts. The GUI has a 20-second initialization timeout.
No root workflow was edited. Native Windows `MSVC` execution and the actual
WebView2 GUI smoke remain for the primary's Windows job; Mac cross-checks and
PowerShell fixtures do not assert that runtime success.

## Official sources

- [Wry 0.58.2 builder / custom URL mapping / callback serialization](https://docs.rs/wry/0.58.2/wry/struct.WebViewBuilder.html)
- [Wry Windows extension / http-vs-https scheme](https://docs.rs/wry/0.58.2/wry/trait.WebViewBuilderExtWindows.html)
- [Tao 0.38.0 Windows minimum tracking implementation](https://github.com/tauri-apps/tao/blob/tao-v0.38.0/src/platform_impl/windows/event_loop.rs)
- [Microsoft WM_GETMINMAXINFO](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-getminmaxinfo)
- [Microsoft AdjustWindowRectExForDpi](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-adjustwindowrectexfordpi)
- [Electron constructor outer/content-size defaults](https://github.com/electron/electron/blob/v40.0.0/docs/api/structures/base-window-options.md)
- [WebView2 distribution / detection / runtime prerequisites](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)
- [webview2-com-sys 0.39.1 static-loader build](https://docs.rs/crate/webview2-com-sys/0.39.1/source/build.rs)
- [cargo-xwin 0.24.2](https://github.com/rust-cross/cargo-xwin/tree/v0.24.2)
