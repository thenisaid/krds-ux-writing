# Markdown command quality tools

The original Python programs embedded in `.claude/commands/principles-lint.md`
and `deploy-krds.md` now run through `krds-tools principles-lint` and its
`--deploy` output variant. The active command documents and preview/deployment
instructions point at native Rust products. Exact original documents and Python
programs are retained in `reference-project/` and `quality-reference/`.

The scaffold `quality-rs` proof adapter delegates to the binding-free
`quality-core` library. Gate and diff match **286/286** immutable records; two
original replays match **572/572** returns. The exercised shadow returns all
**286** results and records zero mismatches. Four boundary tests plus the full
native corpus replay test pass, and strict native Clippy passes. The actual
release maintenance dispatcher, with **`PATH` empty**, matches **288/288** process
cases, including the two exact real `principles.md` variants. No Python process
or original program is launched by the native tool.

Inputs cover all Python line separators and whitespace, empty documents,
Korean/emoji, greedy whitespace-only headers, title levels, duplicate ordering,
empty table cells, separator rows, interrupted tables, missing/directory files
and malformed UTF-8. Existing errors in real content are preserved, not fixed.
Captured stdout, stderr, exit status and input/binary SHA-256 values are in
[validation.json](quality-reference/validation.json) and
[process-replay.json](quality-reference/process-replay.json). The initial
49 table-label mismatches are retained in `diff-initial.json`; correcting the
Rust position label resolves them without changing any recording or weakening
an assertion.

The wrapper benchmark measures approximately **11,549×** original/Rust because
the reference invokes a Python interpreter for each scenario while Rust uses a
native library. This is a fixture transport comparison, not a browser or
whole-service speed claim. Python decoder traceback line metadata and Unix
filesystem diagnostics match the characterized local Python/runtime; another
OS or Python version needs separate original/native qualification. The final
combined release and CI checks remain primary integration work.

```sh
cargo +1.99.1 test --locked --manifest-path rust/quality-core/Cargo.toml
cargo +1.99.1 clippy --locked --all-targets --manifest-path rust/quality-core/Cargo.toml -- -D warnings
RUSTUP_TOOLCHAIN=1.99.1 CARGO_TARGET_DIR="$PWD/rust/build/proof-target" rust-anything gate rust/quality-rs
node rust/quality-reference/replay-original.mjs
node rust/quality-reference/replay-shadow.mjs
node rust/quality-reference/replay-process.mjs
```

Node/Python in these replay commands are reference-test infrastructure only;
production runs the built `krds-tools --root . principles-lint` command.
