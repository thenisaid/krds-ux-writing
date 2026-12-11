# Native default delivery

The root npm scripts build and launch Rust products through this native CLI.
Original handlers remain available to explicit reference tests and
npm run start:reference. No shell is required for npm start or preview.
Run npm run build:rust before start or preview. A missing selection fails;
neither launcher selects old assets or another product directory automatically.

Run from the repository root:

    npm run build:rust
    npm start
    npm run preview
    npm run vercel-build
    npm run build:cloudflare

Each build reserves a fresh run under rust/build/default-<platform>/runs/.
Native builds call the existing release builder, which audits before publishing.
Immutable JSON selection records are published only after success. Start and
preview verify the selected release inventory and site, then execute its native
binary with that immutable site's asset root. The existing sealed product and
owned Orca preview are not used or replaced by this selector.

Vercel uses the single explicit @vercel/static-build@2.12.8 entry at
rust/default-build/package.json. That builder resolves Build Output relative
to its package entrypoint. Both the provider's package script and the manual
root npm run vercel-build emit **rust/default-build/.vercel/output**.
The frozen rust/research/platform-runner/build-vercel.mjs invokes the real
@vercel/rust@24.0.0 production builder without --dev; the native CLI checks
the ELF architecture, executable runtime, streaming metadata, security headers,
`WASM MIME` and verified static site before publishing the complete output.
Root .vercel account and diagnostic files are neither read nor replaced.
The outer builder's configured install command runs npm ci against the sibling
rust/research/platform-runner prefix before invoking the native producer, using
its unchanged committed lockfile. Its builder-internal zeroConfig flag enables
that installCommand; the root explicit builds list still disables API discovery.
Manual root builds require the installed pinned dependencies described below.

On Linux x64, both vercel-build and the provider's verciel-build alias first
launch the shipped static Rust bootstrap through bootstrap-loader.mjs. The
bootstrap verifies its executable and source manifest before selecting the
existing producer. If tools or Rust targets are missing, it prepares Rust
1.99.1, wasm-bindgen 0.2.130, cargo-zigbuild 0.24.1, Node 22.23.5 and native
Zig 0.15.2 in a fresh private run under rust/build/default-vercel-bootstrap/.
Supplier archives are checksum-verified. Rustup uses --no-modify-path and
private Cargo, Rustup and target directories; it does not change shell profiles.
Other hosts continue using the installed native producer.

The provider installs the unchanged npm lockfile; npm does not supply Cargo,
the Rust targets or Zig. The bootstrap closes that missing-tool boundary.
It retains each preparation command's stdout, stderr, exit or launch error in
numbered files and commands.json. A complete result.json binds the output
site manifest, executable and routing configuration to the consumed bundle.
A failed setup retains its evidence and does not write a success result.

For an actual Linux qualification with a new explicit setup directory:

    node rust/default-build/bootstrap-loader.mjs . --isolated --out rust/build/default-vercel-bootstrap/qualification-1

--out requires --isolated, refuses an existing directory and must stay within
the source root. bootstrap-input.json records the initial missing-tool finding;
the setup's commands.json and exact streams prove which tools were installed.
The complete existing Vercel runtime verifier remains required after this build.

Cloudflare's root Workers configuration selects
rust/build/default-cloudflare/project/build/index.js and that project's
verified public/ assets. Its custom build runs the native CLI, the existing
source assembler and worker-build --release --locked. It does not invoke
Wrangler recursively. The _headers asset is checked against the existing
assembler's exact security and `WASM MIME` rules.

Previously published platform outputs are replaced only when they match an
owned successful receipt. Their previous bytes remain under the owned store's
retired/ directory. Unknown or changed outputs cause an error. An interrupted
publication remains unselected; restore the retained completed output or move
the incomplete owned output aside before retrying. No automatic cleanup removes
unknown directories.

## Pinned tools

The native producer reuses installed tools after checking their versions.
Linux Vercel's separate bootstrap prepares missing build tools as described
above. Neither command links provider accounts or deploys a product.
Inspect prerequisites without a product build:

    cargo +1.99.1 run --locked --manifest-path rust/default-build/Cargo.toml -- check-tools native --source .
    cargo +1.99.1 run --locked --manifest-path rust/default-build/Cargo.toml -- check-tools vercel --source .
    cargo +1.99.1 run --locked --manifest-path rust/default-build/Cargo.toml -- check-tools cloudflare --source .

Install missing prerequisites explicitly; do not repeat acquisitions that the
checks already accept:

    rustup toolchain install 1.99.1 --profile minimal --target wasm32-unknown-unknown,x86_64-unknown-linux-gnu
    cargo +1.99.1 install wasm-bindgen-cli --version 0.2.130 --locked
    cargo +1.99.1 install worker-build --version 0.9.0 --locked
    cargo +1.99.1 install cargo-zigbuild --version 0.24.1 --locked

Node is pinned to 22.23.5. `--node PATH` or KRDS_NODE_BINARY selects an
installed copy. The committed platform-runner lockfile installs
@vercel/rust@24.0.0, build-utils 15.1.0, routing-utils 6.6.0, and Wrangler
4.171.0. Set KRDS_NPM_USER_CONFIG and KRDS_NPM_GLOBAL_CONFIG to two separately
created empty configuration files inside an ignored owned tool directory.
They must be distinct paths: npm refuses loading one file as both user and
global configuration.

    npm --userconfig "$KRDS_NPM_USER_CONFIG" --globalconfig "$KRDS_NPM_GLOBAL_CONFIG" --prefix rust/research/platform-runner ci --no-audit --no-fund

Use the provider's pinned Node setup or an official Node 22.23.5 distribution.
The nested Vercel package selects Node's 22.x runtime channel; the CLI checks
the exact installed patch version before using the frozen builder.

Vercel additionally requires a native Zig 0.15.2 binary. `--zig PATH` or
KRDS_ZIG_BINARY selects it; the CLI also searches the existing reviewed native
tool directories and `PATH`. It rejects script shims and verifies zig version.

| Host | Official archive under https://ziglang.org/download/0.15.2/ | SHA-256 |
| --- | --- | --- |
| Linux x86-64 | zig-x86_64-linux-0.15.2.tar.xz | 02aa270f183da276e5b5920b1dac44a63f1a49e55050ebde3aecc9eb82f93239 |
| macOS ARM64 | zig-aarch64-macos-0.15.2.tar.xz | 3cc2bab367e185cdfb27501c4b30b1b0653c28d9f73df8dc91488e66ece5fa6b |

After selecting KRDS_ZIG_ARCHIVE, KRDS_ZIG_SHA256 and KRDS_ZIG_DIR from this
table, a `POSIX` acquisition into a new owned KRDS_TOOL_DIR is:

    curl --fail --silent --show-error --location "https://ziglang.org/download/0.15.2/$KRDS_ZIG_ARCHIVE" --output "$KRDS_TOOL_DIR/$KRDS_ZIG_ARCHIVE"
    printf '%s  %s\n' "$KRDS_ZIG_SHA256" "$KRDS_TOOL_DIR/$KRDS_ZIG_ARCHIVE" | shasum -a 256 --check
    tar -xJf "$KRDS_TOOL_DIR/$KRDS_ZIG_ARCHIVE" -C "$KRDS_TOOL_DIR"
    export KRDS_ZIG_BINARY="$KRDS_TOOL_DIR/$KRDS_ZIG_DIR/zig"

The native build commands themselves are implemented in src/lib.rs: locked
website Cargo build, pinned web wasm-bindgen output, shared package verification,
existing source assembly, and the official platform build. They use fresh output
paths and a compiler environment that does not forward application/deployment
keys or npm authentication settings.
An explicitly set CARGO_TARGET_DIR is preserved for native helper compilation;
the website and official platform builds use their fresh explicit target paths.

The production lib/bin source includes inspected for the native release are
tracked inputs. The missing raw-env-summary.md include belongs to a tools test,
which this product build does not compile. The existing proof pipeline must
continue materializing Unix fixtures before its all-target checks. A complete
clean-checkout native build has not yet been exercised by this change.

## Deferred full qualification

The implementation's unit checks do not substitute for complete platform builds.
When disk space permits, run the five default npm commands above in an isolated
checkout without credential files. Check that native start/preview serve their
selected sealed site and reject tampering before binding.

After a successful Cloudflare build, package with pinned Wrangler:

    node rust/research/platform-runner/node_modules/wrangler/bin/wrangler.js deploy --dry-run --config wrangler.toml --outdir rust/build/default-cloudflare/dry-run-output --outfile rust/build/default-cloudflare/worker-upload.form

The custom build runs again for that command, producing a fresh verified source
project before packaging. Root send_metrics = false disables metrics.
Run the unchanged verify-cloudflare.mjs against that project and dry-run
output, including the existing timeouts and routing qualification.

Validate the Vercel outer builder through the pinned 2.12.8 builder API in an
isolated source checkout; plain vercel build can require project linking.
The production ELF requires the existing Linux/hosted runtime qualification.
A separately built development artifact belongs only to that existing validator;
the default CLI offers no development-build flag.

Deployments, CI wiring and hosted runtime proof remain release-owner actions.
