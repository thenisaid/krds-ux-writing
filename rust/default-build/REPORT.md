# Default delivery implementation qualification

Current primary checkpoint (2026-12-07): the prepared Linux x64 native tool
bootstrap and thin Node loader pass twenty native tests, pinned strict checks
and the locked static ELF cross-build. [The new qualification report](evidence/bootstrap-native-1/qualification.md)
preserves the four exact-head missing-Cargo controls and separates the unknown
remote first error. Actual isolated Linux setup and the unchanged complete
Vercel runtime verifier are mandatory on the next published head. The earlier
implementation and qualification observations below remain historical.

The new native Rust default-build crate implements root npm build/start/preview,
the single explicit nested Vercel package producer, and the root Cloudflare
Workers custom build. All orchestration, output ownership, selection, publication
and launcher logic is Rust. A thin Node host loader selects the prepared native
producer and forwards its streams and exit status.

Vercel manual/provider builds select the unchanged official production helper
without --dev and publish the complete Build Output API directory at
rust/default-build/.vercel/output. Root .vercel account/diagnostic state is
preserved. Cloudflare selects the newly assembled official worker and verified
public assets through root wrangler.toml. Every original handler remains.

Native builds call the existing audited release helper. Immutable selection
records point to immutable owned runs; start/preview require a completed
selection and verify bytes, Unix permissions and the site before invoking a
native executable. They cannot select the old rust/dist/product or original
Node/static assets. Previously published platform outputs must match owned
receipts before replacement; previous bytes are retained. Unknown outputs are
never overwritten. No current owned preview product was touched.

Lightweight checks performed with Rust 1.99.1 and a private target:

- Locked offline unit tests: 14 passed on macOS, no failures/skips. This includes
  raw UTF-16 rooted drive/case-insensitive UNC conversion, unsupported namespace
  retention and unpaired units, explicit CARGO_TARGET_DIR preservation, failed
  build selection, unknown/changed output rejection, prior-product continuity,
  artifact/permission tampering, and production-vs-development Vercel metadata.
- Formatting check and strict Clippy with all targets: passed.
- Root Vercel relevant official schema fields, pinned builds schema, Wrangler
  4.171.0 schema and the selected nested package producer: passed.
- Native/Vercel/Cloudflare tool preflights accepted already installed Cargo
  1.99.1, wasm-bindgen 0.2.130, Node 22.23.5, worker-build 0.9.0,
  cargo-zigbuild 0.24.1, native Zig 0.15.2 and committed runner npm versions.
  No tools were installed or acquired for execution.
- The provider's locked sibling installCommand is enabled by the pinned
  builder-internal zeroConfig flag and runs from the nested entrypoint directory.
  Exact source support was checked by streaming the 377,713-byte public tarball
  in memory, without installation or execution.
- Seventeen frozen helper/handler/bootstrap/corpus files match published `HEAD`
  852d1e4eb718e670033120edc1bb075df30b9625 byte-for-byte.
- The production source include inspection found tracked production literal
  inputs. One missing tools-test fixture is excluded from the lib/bin build;
  the existing proof pipeline continues materializing fixtures for all-target
  checks. This is source inspection, not a clean-checkout product build.

One initial unit fixture used macOS's noncanonical temporary-root alias; the
fixture now models the canonical source root used by the CLI. The original
assertions and corpus files were never changed. Reviewer feedback narrowed
Windows prefix conversion and corrected npm acquisition documentation to use
two distinct empty config files. The primary reproduced the earlier npm
double-loading failure without a product build/download; that finding is saved.

Qualification limits: no native product, new production SDK artifact, actual
outer static-builder invocation, Wrangler upload or deployment was built here.
No account calls, credentials, production API requests, CI edits, commits or
pushes were performed. Platform/runtime and Windows executable qualification
remain with the primary after sufficient space is available. The existing owned
Orca preview at 38417 remains on its sealed product; saved preview overrides
remain unqualified.

Exact remaining operations, in isolated source checkouts with the documented
pinned tool prerequisites and fresh owned outputs:

    npm run build:rust
    npm start
    npm run preview
    npm run vercel-build
    npm run build:cloudflare

The actual pinned outer builder invocation/result and verified entrypoint/workPath
behavior are recorded in evidence/outer-builder-api.md. The primary is preparing
its separate @vercel/static-build2.12.8/build-utils14.2.0 validator; the inner
frozen helper independently uses runner Rust24/build-utils15.1/routing-utils6.6.

Root Cloudflare dry-run qualification:

    node rust/research/platform-runner/node_modules/wrangler/bin/wrangler.js deploy --dry-run --config wrangler.toml --outdir rust/build/default-cloudflare/dry-run-output --outfile rust/build/default-cloudflare/worker-upload.form

That custom build performs a fresh native driver build before packaging. Then
run unchanged Cloudflare workerd fixtures/routing/timeouts against the default
project and final upload, and the existing Linux/hosted qualification against
the default Vercel production ELF. Retain all fresh default stores and complete
output directories separately from the earlier pipeline's proof products.

Implementation paths/hashes are in evidence/source-ready-manifest.json.
The native/npm acquisition commands and output locations are in `README.md`.
The workspace also contains primary-owned desktop/pipeline/fixture changes;
they are not part of this worker's edit scope.

Primary publication preserves the exact historical `unit-tests.log` in
`evidence/unit-tests.log.asset` as gzip data. Its adjacent receipt retains the
original path, byte count and hash; the historical check summary is unchanged.
Pre-format documentation bytes are retained in the hosted-boundary evidence.
