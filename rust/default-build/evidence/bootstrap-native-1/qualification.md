# Private Vercel tool setup

The exact external message is `Command "npm run verciel-build" exited with 1`.
Published head `9d7d9ab48b10c37ecf6d039942c8cdbcab5c35ac` already contains
both script names at both package entries. The outer builder installs the
unchanged sibling npm lockfile, which supplies no Rust compiler or build tools.
The existing successful hosted platform job installs those tools separately.

[The retained control](node-only-original.json) runs all four published scripts
with pinned Node 22.23.5 and system-only `PATH`. Each exits 127 at
`sh: cargo: command not found`. It uses two empty npm configuration files,
no credentials and no network. This is a local macOS shell reproduction of the
missing-tool boundary; the remote first internal error remains unobserved.
The external wrapper's exit 1 is preserved separately.

The new Linux x64 entry launches the shipped static Rust bootstrap through
minimal Node process glue. It verifies eleven exact source inputs and its own
executable before preparing missing tools in a new private directory. It uses
pinned Rust 1.99.1, wasm-bindgen 0.2.130, cargo-zigbuild 0.24.1, Node 22.23.5
and native Zig 0.15.2. Supplier archives are checksum-verified. Rustup keeps
private homes and uses `--no-modify-path`.

[Source readiness](source-ready.json) binds manifest
`81884b5ccc6c8771ee6cd1e1b3bd476c0e03184bd75bdbb734a42a34160044fe`,
executable `2fa95d492a793bc3af82a103710dd4a6631470085c378c082e7ca12a8848c341`
and loader `463395d10db2933ad836bc2bb8c1b89b0c9c96d17bba4b2167b713268bd3da50`.
The prepared executable is a stripped static x86-64 ELF with no interpreter.
The native suite passes all twenty tests, including the fourteen original tests.
Pinned formatting, strict all-target Clippy and the locked Linux cross-build pass.
Exact streams remain adjacent to this report.

Actual isolated Linux execution remains required. Its separate hosted step must
use absolute pinned Node and initial `PATH=/usr/bin:/bin`, demonstrate absence of
Cargo, wasm-bindgen, cargo-zigbuild and Zig, retain every installation stream,
and bind the actual produced site, executable and routing bytes. The unchanged
complete production verifier must then compare all 253 fixtures, 344 requests,
27 routing checks and its timeout cases. The two outer builder checks remain
required. Local source readiness does not establish external deployment success.

The command is `PINNED_NODE rust/default-build/bootstrap-loader.mjs ROOT --isolated --out NEW_SOURCE_RELATIVE_DIRECTORY`.
Its new directory retains `bootstrap-input.json`, `commands.json`, numbered
stdout/stderr and a `result.json` written only after a completed producer and
fresh output verification. Existing outputs and unknown paths are refused.
No provider account, dashboard configuration or corporate filter changes apply.
