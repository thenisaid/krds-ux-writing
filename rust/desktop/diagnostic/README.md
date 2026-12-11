# Native desktop launch diagnostic

Run the already-built, sealed App executable. This crate has no desktop crate
dependency and does not build `WASM`, browser assets, or a replacement App.

```sh
env CARGO_TARGET_DIR="$PWD/rust/desktop/diagnostic/target/isolated-build" CARGO_BUILD_JOBS=4 \
  cargo +1.99.1 run --locked --manifest-path rust/desktop/diagnostic/Cargo.toml -- \
  --binary "$PWD/rust/pipeline/target/primary-ci-initial-macos-runtime/KRDS Offline.app/Contents/MacOS/krds-offline" \
  --out "$PWD/rust/desktop/diagnostic/target/fresh-launch-evidence" \
  --cwd "$PWD"
```

`--out` must be new, with an existing parent. An existing output directory is
rejected before any evidence is overwritten. `--cwd` defaults to the current
directory. Optional `--tool-bin DIRECTORY` reproduces the pipeline Runner's
canonical tool-bin prepend to `PATH`; pass the same tool directory used by the
failed hosted pipeline. Cargo must use an explicit private `CARGO_TARGET_DIR`.
`rust-toolchain.toml` and a build-time check require exactly Rust 1.99.1.

The initial `cleared` launch mirrors `Runner::command` from the failing source,
SHA256 `f6bb571f1700d082a1f83055522ce55f8b4962a1759bfced6522374e74c4042a`.
The parent compiler/system allowlist, inferred compiler homes, fixed locale and
`CI` flags, and isolated `HOME`/`TMP`/Cargo/npm paths match that policy. Every
condition gets a new private directory; directory locations necessarily vary,
and storage is never reset or edited by the controller. Only these parent OS
fields may be added, unchanged when present:

| Condition | Requested parent fields |
| --- | --- |
| `cleared` | none |
| `home` | `HOME` |
| `tmpdir` | `TMPDIR` |
| `identity` | `USER`, `LOGNAME` |
| `cf-identity` | `__CF_USER_TEXT_ENCODING` |
| `home-tmpdir` | `HOME`, `TMPDIR` |
| `home-identity` | `HOME`, `USER`, `LOGNAME`, `__CF_USER_TEXT_ENCODING` |
| `os-launch` | all five |

The controller reads only those explicit OS fields and the pipeline compiler
allowlist. It never enumerates or inherits the full parent environment. Reports
contain field names and presence, never their values or value hashes. An absent
field stays absent for additions, leaving the baseline private override in
place for `HOME`/`TMPDIR`. Empty and non-UTF-8 OS values are preserved.

Each launch executes the same binary with exactly `--smoke`. The binary's
20-second timeout, probes, platform checks, and validation remain unchanged.
The controller enforces a 35-second outer deadline and at most one additional
second to observe termination. Unix children own a process group; that group
is terminated on timeout and after the direct child exits. On other platforms
the direct process is bounded, recorded as `termination_scope: "process"`.
Output goes directly to private files, so descendant pipe handles cannot block
the controller. No shell, output truncation, or replacement decoding is used.

Every condition has raw `stdout.bin`, raw `stderr.bin`, and an immutable
`condition.json`. `report.json` is checkpointed after each result. It records
raw argv and path bytes (Unix bytes or Windows UTF-16LE, in hex), exact output
lengths/hashes, input binary hashes before and after each run, exit code,
signal, deadline, cleanup errors, compiled source hashes, and the unchanged
smoke JSON assertion result. A native path unsupported by the filesystem
returns its real OS error before creating an output directory.

Collect only `report.json` and each condition's `condition.json`, `stdout.bin`,
and `stderr.bin` as diagnostic evidence. The private home directories are
runtime isolation directories; the controller never collects their contents.

Exit 0 requires all conditions to complete with an unchanged binary, exit 0,
no timeout/cleanup failure, and the executable's existing `passed: true` JSON
assertions. Exit 1 means captured smoke failure; exit 2 means controller/setup
failure. The initial failed launch remains failed even if another condition
passes. A controlled condition is diagnostic evidence and cannot qualify a
target whose initial smoke or hosted run failed.

Local checks:

```sh
env CARGO_TARGET_DIR="$PWD/rust/desktop/diagnostic/target/isolated-build" CARGO_BUILD_JOBS=4 \
  cargo +1.99.1 test --locked --offline --manifest-path rust/desktop/diagnostic/Cargo.toml
env CARGO_TARGET_DIR="$PWD/rust/desktop/diagnostic/target/isolated-build" CARGO_BUILD_JOBS=4 \
  cargo +1.99.1 clippy --locked --offline --all-targets --manifest-path rust/desktop/diagnostic/Cargo.toml -- -D warnings
env CARGO_TARGET_DIR="$PWD/rust/desktop/diagnostic/target/isolated-build" \
  cargo +1.99.1 fmt --manifest-path rust/desktop/diagnostic/Cargo.toml -- --check
```

Native fixtures test actual process isolation, exact output bytes, path and
identity byte preservation (including a native filesystem rejection), captured
exit/spawn failures, hard bounds, descendant cleanup, missing smoke assertions,
and an initial failure followed by a passing `HOME` condition. Short fixture
bounds apply only to the fixture executable, following a bounded warm-up; the
sealed App always uses the full 35-second deadline. Tests write only fresh
directories under this crate's ignored target directory.
