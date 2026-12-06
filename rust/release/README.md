# Native release tooling

`krds-release` assembles and audits the actual shared Rust products, then compares
their native processes with the immutable original recordings. Build, audit and
verification are native Rust commands. The builder invokes Cargo, rustup,
wasm-bindgen and Git as infrastructure. Audit and verification invoke no source
language interpreter or external binding generator.

Build the tool with its own workspace and lockfile:

```sh
cargo +1.99.1 build --locked --release --manifest-path rust/release/Cargo.toml
```

Rust 1.99.1, its `wasm32-unknown-unknown` target and wasm-bindgen CLI **0.2.130**
must already be installed. The command checks their versions and does not install
or upgrade tools. Existing product lockfiles must match their manifests.

```sh
rust/release/target/release/krds-release build --source /absolute/project --out /absolute/new-release
/absolute/new-release/krds-release audit --release /absolute/new-release --manifest-sha256 BUILD_RESULT_HASH --report /absolute/audit.json
/absolute/new-release/krds-release verify --release /absolute/new-release --fixtures /absolute/project/rust --manifest-sha256 BUILD_RESULT_HASH --report /absolute/verification.json
```

`build` defaults to the public site; `--internal` passes the settled package
library's internal-page option. Output must not exist, even as an empty directory
or symlink. Each build uses a private staging directory and the owned
`rust/release/target/product-builds` cache. The final directory is reserved with
exclusive creation, its entries are linked without replacing existing files,
and its manifest is installed last. A publish error retains its partial output
and reports failure. Source input bytes and modes are hashed before and after
building; a changed input prevents publication.

The concrete directory contains:

```text
krds-server                   actual rust/http-host binary
krds-lint                     actual rust/cli binary
krds-preview                  actual rust/http-host preview binary
krds-tools                    actual rust/tools maintenance binary
krds-release                  this native audit and verification command
site/                         krds_package::build + integrated rust/web WASM
offline/                      native product tooling + rust/web-product WASM
extension/                    MV3 manifest, Rust icons, original CSS/HTML content,
                              three reviewed host adapters + actual Rust WASM
audit-inputs/                 raw Cargo WASM for independent binding reproduction
build-info.json               commands, outputs, input hashes and tool versions
release-manifest.json         every other file's hash, bytes, mode and derived role
```

The four service/tool binaries sit next to `site/` so the existing `HTTP` settings
adapter discovers packaged assets and its own release root. Desktop packaging
can consume `offline/` with the primary's existing native platform commands.

Audit enumerates real files and directories, compares hashes and modes, derives
permitted roles from the package contract, and rejects symlinks, traversal,
extra files, interpreter sources and reference/test/secret directories. It parses
HTML/SVG to check scripts and handlers; compares site CSP with original input
directives; retains offline `connect-src 'none'`; and rejects broad
`'unsafe-eval'`. Offline embedded bytes are decoded and compared to the actual
`WASM`. Generated JavaScript and processed `WASM` are reproduced with the native
`wasm-bindgen-cli-support =0.2.130` library. Its CLI-compatible configuration
includes `omit_default_module_path(false)`, whose library default differs from
the CLI default. The emitted directory must contain exactly the expected JS and
`WASM` pair; empty crate snippet groups are metadata, not additional files.

Keep the build result's manifest SHA-256 in a trusted CI output or signing
system, outside this directory. `--manifest-sha256` checks that anchor; the
manifest excludes its own hash to avoid a circular digest. The audit validates
artifact structure and provenance, and the process verifier validates behavior.

`verify` audits before executing anything. It launches the delivered server on
an injected owned loopback port, supplies a local SSE upstream and dummy
credentials, clears the environment of each native process, and leaves `PATH`
empty. It preserves the HTTP41 saved order, adds fresh source-recorded JSON
validation cases, checks actual packaged site/prefix/generator/`WASM` responses,
and runs the delivered preview, linter and maintenance entrypoints. Captures
contain original expectations and complete native status, headers, body bytes,
process streams, exits, filesystem snapshots and local outbound requests. All
owned server children are killed and reaped when observations finish.

The `HTTP` recorder omitted unselected response headers and server process streams
and gave its local sink the alias `http://sink`. Reports retain complete native
observations alongside the exact original tool-format effect projection. `HTTP`
bodies use normal Content-Length/chunk framing, without requiring socket EOF.
No recorded expectation is rewritten.

The CLI recorder includes four `ENOENT` messages containing its absolute working
directory and one absolute file argument. When the complete public fixture tree
exists at its recorded path, it is used read-only and checked before and after.
The seed is also restored and validated in owned temporary storage. On another
host, path-independent cases run against that seed; unavailable path-bound cases
are reported as limitations and make strict verification fail. A Linux CI can
mount the public CLI input fixture read-only at the original recorded path
`/Users/7457948/orca/workspaces/KRDS/rust-service-migration/rust/cli/fixtures/input`
to complete the exact comparison. The rest of the fixtures can be supplied at
any explicit `--fixtures` root. No Node/Python installation is needed.

Reports must be new files outside the release directory. Success exits 0;
audit/behavior differences exit 1; invalid arguments or infrastructure failures
exit 2. Structured JSON is printed to stdout and can also be written with
`--report`; build progress goes to stderr.

Public Rust entrypoints are `build::run(&build::Options)`,
`audit::run(release, expected_manifest_sha256)`,
`verify::run(release, fixtures, expected_manifest_sha256)` and
`cli::run(&[String])`. The release crate reuses the settled package, product
tooling and procedural icon APIs; it adds no product-library fork.

