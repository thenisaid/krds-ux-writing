The standalone diagnostic is ready for the actual hosted macOS ARM64 runner. All 11 native tests, pinned Rust 1.99.1 fmt, and clippy with -D warnings pass. The exact sealed App passed all eight local launch conditions on macOS 26.6.2; this provides no observed differential and cannot qualify the failing macOS 15.8.2 target.

Run with an explicit private Cargo target directory:

```sh
env CARGO_TARGET_DIR="$PWD/rust/desktop/diagnostic/target/isolated-build" CARGO_BUILD_JOBS=4 \
  cargo +1.99.1 run --locked --manifest-path rust/desktop/diagnostic/Cargo.toml -- \
  --binary "$SEALED_APP_EXECUTABLE" --out "$FRESH_DIAGNOSTIC_DIRECTORY" \
  --cwd "$PWD" --tool-bin "$PIPELINE_TOOL_BIN"
```

The binary must already exist; no desktop or `WASM` assets are rebuilt. The output directory must be new with an existing parent. Pass the failed Runner's actual tool-bin directory to reproduce its `PATH` prepend. Without `--tool-bin` the original parent `PATH` is retained, as in the local run.

The fixed groups are cleared; `HOME`; `TMPDIR`; `USER`/`LOGNAME`; `__CF_USER_TEXT_ENCODING`; `HOME`/`TMPDIR`; `HOME`/`USER`/`LOGNAME`/`CF`; and all five. Values are copied unchanged only when present and are never recorded. Each condition has a fresh private isolation directory. The executable always receives exactly `--smoke` and retains its 20-second probe deadline and existing JSON `passed:true` assertion. The controller's outer process bound is 35 seconds with at most one second for termination observation, and Unix descendants share an owned group that is terminated after timeout or direct-child exit.

Raw argv/path bytes, exact stdout/stderr, exit/signal/timeout/cleanup results, and binary hashes before and after every condition are recorded. `report.json` checkpoints the initial result; a later passing group cannot turn an initial failure into success. Exit 0 requires every condition to pass, exit 1 reports captured smoke failure, and exit 2 reports setup/controller failure. Collect only `report.json` and each condition's `condition.json`/`stdout.bin`/`stderr.bin` as evidence, preserving the private runtime directories without collecting their contents.

The failing hosted case remains run 47579453112, job 145860414492, head e0b4615f896ac7128cff45e51e63ab3ef1acfcac, merge SHA 3fb2755439474112afb538a77185d883cfb13594, macOS 15.8.2 build 24H232. Its original exit 1 and "`WASM` UI did not initialize within 20 seconds" remain failed. No product, pipeline, workflow, smoke assertion, fixture, prior recording, commit, push, or shared index was modified by this worker.

The local sealed matrix is `../target/local-sealed-matrix-20261206-01/report.json`. Every condition exited 0 without timeout or signal in 1.228–1.397 seconds, with 1751 stdout bytes and empty stderr. All 16 raw stream lengths/hashes and all seven compiled source hashes were verified. Full native check logs, selected source hashes, original case identifiers, and matrix verification are retained in `local-validation.json`.

| Input or source | SHA256 |
| --- | --- |
| Exact sealed App executable | `b6d112bb00418b3b54045ee9c319256085f1deb734436db84f0a1dceb4047faa` |
| Local controller executable | `0cd08c4acedc0471bb8e8e740168db1ca2087022912ef8223305d49f7e48244c` |
| Initial immutable pipeline Runner source | `f6bb571f1700d082a1f83055522ce55f8b4962a1759bfced6522374e74c4042a` |
| `Cargo.lock` | `ce941fd63c35700313cc787849afccf32f0cec0b4849bbd57fceab5f9281d215` |
| `src/lib.rs` | `3e8bb60bcfd9cce95a7a6edb7d143c54aca782396dac4dc6cdf492047bbb33b6` |
| `src/main.rs` | `ced979037049f31dfe8b5347f5309ca7c945c957486e8a67f263e91d6c60381b` |
| `src/process.rs` | `8dcc9c8bcbb10c5247a78ef0082a3bbe2bdcf13cc78b1017fbb9f176903759af` |
| Local `report.json` | `26a8ffb640e4c100eff435b8bd269b477cf76462a9320a2c47181fe6aa5e92a1` |

Wry 0.58.2 `wkwebview/mod.rs` selects `WKWebsiteDataStore` through WebKit (source SHA256 `4924238c832e40ed132c8a04e5aeccf21fc2b6fcd2ea578a3126de6a1a5b0b42`). Tao 0.38.0's macOS event loop uses `NSApplication` (source SHA256 `1e168937896c85f563bdd59b0a81841fd07d4b2daed0a42adbcbc8836502882d`). These observations motivate a native launch-environment differential; they do not prove its cause. The earlier pipeline `macos_launch_matrix` example and all of its observations were read as reference and retained unchanged.

