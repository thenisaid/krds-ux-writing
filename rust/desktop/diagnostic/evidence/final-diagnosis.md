The standalone native controller is complete and ready for hosted use. The final source passes all 11 native tests, Rust 1.99.1 fmt, and locked/offline clippy --all-targets -D warnings in an explicit private target. Its build-time compiler version subprocess also clears the environment. There are no desktop/`WASM` dependencies or product rebuilds.

Use the API documented in `../README.md`:

```sh
env CARGO_TARGET_DIR="$PWD/rust/desktop/diagnostic/target/isolated-build" CARGO_BUILD_JOBS=4 \
  cargo +1.99.1 run --locked --manifest-path rust/desktop/diagnostic/Cargo.toml -- \
  --binary "$SEALED_APP_EXECUTABLE" --out "$FRESH_DIAGNOSTIC_DIRECTORY" \
  --cwd "$PWD" --tool-bin "$PIPELINE_TOOL_BIN"
```

`--out` must be fresh with an existing parent; `--cwd` and `--tool-bin` are optional. Match the failed Runner's tool-bin on the hosted runner. The controller fixes the initial cleared pipeline policy at runner source SHA256 `f6bb571f1700d082a1f83055522ce55f8b4962a1759bfced6522374e74c4042a`. It varies only `HOME`, `TMPDIR`, `USER`/`LOGNAME` and `__CF_USER_TEXT_ENCODING`, separately and in focused groups. Field names and presence are recorded; values and value hashes are never recorded.

Each condition executes the same already-built binary with exactly `--smoke`, unchanged 20-second internal wait and `passed:true` JSON assertions. The external process bound is 35 seconds plus at most one second of termination observation. Exact native argv/path bytes, stdout/stderr, exit/signal/timeout/cleanup details and binary hashes are retained. Unix children and descendants share an owned process group, terminated after deadline or normal direct-child exit. Evidence checkpoints retain the initial failure even if another condition passes. Exit 0 requires every condition to pass; exit 1 means captured smoke failure, exit 2 means setup/controller failure.

The final local case is `../target/local-sealed-matrix-20261206-02/report.json`. All eight conditions passed on macOS 26.6.2 ARM64 in 1.175–1.430 seconds, each with 1751 stdout bytes and empty stderr. The exact sealed App remained SHA256 `b6d112bb00418b3b54045ee9c319256085f1deb734436db84f0a1dceb4047faa`, 9,658,016 bytes. All 16 raw stream lengths/hashes and all seven compiled source hashes were verified. The earlier local case, raw logs, sources/cases/assertions/fixtures/recordings and evidence outside this new crate were preserved unchanged. No shared index, commit, push, workflow, pipeline or product file was edited by this worker.

The hosted macOS 15.8.2 job 145860414492 in run 47579453112 remains failed. These local results show no differential and prove no launch-environment fix. The actual hosted runner must run the same diagnostic; a fresh successful hosted qualification is still required before calling the macOS target fixed. Collect only `report.json` and each condition's `condition.json`/`stdout.bin`/`stderr.bin`, without collecting private runtime-home contents.

Final source and evidence hashes are in `final-validation.json`. Key hashes:

| Source/evidence | SHA256 |
| --- | --- |
| `build.rs` | `99a0aa690694f2900f117b6f90e37a388ea0a426c95ffc84839642d9de6cf372` |
| `Cargo.lock` | `ce941fd63c35700313cc787849afccf32f0cec0b4849bbd57fceab5f9281d215` |
| `src/lib.rs` | `3e8bb60bcfd9cce95a7a6edb7d143c54aca782396dac4dc6cdf492047bbb33b6` |
| `src/main.rs` | `ced979037049f31dfe8b5347f5309ca7c945c957486e8a67f263e91d6c60381b` |
| `src/process.rs` | `8dcc9c8bcbb10c5247a78ef0082a3bbe2bdcf13cc78b1017fbb9f176903759af` |
| Final local controller executable | `990832f54d33a73aef98849b6f0bd6976e85cce03bf79c265e2d059396107f44` |
| Final local `report.json` | `faffd3f9dcdede4ea7e508af813002c897149a3b74dc70a7dab8d55ddf66cb48` |

