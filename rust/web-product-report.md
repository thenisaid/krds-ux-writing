# Product, extension, desktop, and packaging migration evidence

The assigned Rust implementations are complete and verified on this Mac. Ten
characterization units match **634/634** recorded cases, with ten passing gates
and **zero mismatches across 634 exercised shadow calls**. Product `WASM` passes
10/10 tests, extension `WASM` 4/4, native Rust 21/21, the packaged MV3 extension
nine browser checks, and the actual ARM64 macOS application its smoke test.
Windows and final whole-service integration remain unverified.

Ownership was limited to `rust/web-product`, `rust/extension`, `rust/desktop`,
and this report. A comparison against base
`ba286e065f7cb1f27019db3e1518466ac60fe2b0` found no changes to the original
owned product sources or the three original packaging scripts. Shared Rust
maps, rules, root manifests, CI, and sibling implementations were not edited.

## Baseline associations and delivered implementations

| Original source | Rust implementation / output | Characterization crate |
| --- | --- | --- |
| `generator/app.js`, `generator/theme-toggle.js` | `web-product/src/generator.rs`, `dom.rs`, `core.rs`, `text.rs` | `web-product/generator-check` |
| `lint-ui.js` | `web-product/src/lint.rs`, `engine.rs`, `dom.rs`, `text.rs`, `core.rs` | `web-product/lint-check` |
| `offline-app/app.js` and its dist runtime | `web-product/src/offline.rs`; `web-product/offline-dist` | `web-product/offline-check` |
| `krds-extension/popup.js` | `extension/src/popup.rs`, `core.rs`; `extension/dist/popup.html` | `extension/popup-check` |
| `krds-extension/content.js`, `page-hook.js` | `extension/src/content.rs`, `core.rs`, `page_hook.rs`; native setter adapter in `extension/host/page-hook.js` | `extension/content-check` plus actual `WASM`/MV3 tests |
| `krds-extension/generate-icons.js` | `extension/src/icons.rs`, `src/bin/generate-icons.rs`; three PNG assets | `extension/icons-check` |
| `offline-app/electron/main.js`, `preload.js` | `desktop/src/main.rs`, `shell.rs`, `lib.rs`; native Wry/Tao application | `desktop/main-check` plus actual native smoke |
| `scripts/build-offline-app.js` | `web-product/tooling/src/core.rs`, `runtime.rs`, `main.rs`; Rust `WASM` packaging | `web-product/tooling/build-check` |
| `scripts/verify-offline-app-bundle.js` | `web-product/tooling/src/core.rs`, `runtime.rs` | `web-product/tooling/offline-check` |
| `scripts/verify-release-manifest.js` | `web-product/tooling/src/core.rs`, `runtime.rs` | `web-product/tooling/release-check` |

Production browser crates are `rlib` + `cdylib`. The product exports
`pub fn init() -> Result<(), JsValue>`; the parent browser crate calls this
alongside common initialization. The extension exports `init_content`,
`init_popup`, and `init_page_hook`. Linting and rulepack validation call the
sibling Rust domain directly. Lossless browser text uses its `lint`,
`format_cli_value`, `validate_rulepack_value`, and `json_stringify` adapters;
ordinary `lint_text` remains a domain API. No original JS engine is a runtime
fallback.

The source extraction/facades are in the owned `characterization` directories,
including `web-product/tooling/characterization`. Each check crate's
`rust-anything.json` identifies its source facade. N-API adapters, original
source snapshots, `tests/host.js`, the Markdown comparison libraries, Node
scripts, and shadows are characterization only. Production Cargo dependencies
and both delivery inventories exclude them. Local target directories and
browser profiles are ignored inside the owned directories.

## Measured unit results

Every row below passed build, diff, bench, an exercised shadow, and gate. The
final aggregate is [final-verification.json](web-product/evidence/final-verification.json).
Each evidence directory retains `<unit>-diff.json`, `-bench.json`,
`-shadow.json`, `-gate.json`, record/build logs, and error logs.

| Unit | Matching cases / shadow calls | Gate | Original µs | Rust µs | Original / Rust |
| --- | ---: | --- | ---: | ---: | ---: |
| generator | 141 / 141 | pass | 257.593 | 118.277 | 2.18× |
| lint | 112 / 112 | pass | 205.110 | 1.463 | 140.19× |
| offline | 10 / 10 | pass | 201.893 | 7.721 | 26.15× |
| popup | 57 / 57 | pass | 207.176 | 4.404 | 47.04× |
| icons | 7 / 7 | pass | 38.183 | 29.285 | 1.30× |
| content | 25 / 25 | pass | 3.152 | 9.518 | **0.33×** |
| desktop main | 12 / 12 | pass | 164.582 | 1.851 | 88.89× |
| tooling build | 20 / 20 | pass | 198.390 | 6.700 | 29.61× |
| tooling offline verifier | 46 / 46 | pass | 1.786 | 4.989 | **0.36×** |
| tooling release verifier | 204 / 204 | pass | 1.109 | 1.914 | **0.58×** |

Content and both verification facades are slower through the measured N-API/
JSON boundary. Wrapped DOM-helper benchmarks also include original VM/source
extraction cost. These are facade measurements, not browser frame time,
whole-page latency, or desktop startup measurements.

The toolkit's reported line coverage is 40/43 for generator, lint, and popup;
38/43 for offline; 96/96 for icons; 56/56 for content; 15/15 for desktop main;
10/10 for tooling build; 187/379 for the offline verifier; and 169/221 for the
release verifier. These percentages describe the loaded/extracted facade and
its dependencies. In particular, 93% of a 43-line wrapper is not 93% of the
original generator or lint DOM implementation. Unexecuted tool `main`/npm
paths are listed verbatim in their gate JSON.

The original saved suites passed before porting:

- [original-tests.json](web-product/evidence/original-tests.json): 328/328,
  comprising generator 143, generator theme 17, lint UI 125, popup 26, and
  offline bundle verifier 17.
- [tooling-original-tests.json](web-product/evidence/tooling-original-tests.json):
  41/41, comprising offline verifier 17 and release verifier 24. The 17 offline
  verifier tests occur in both saved runs; the runs contain 352 distinct tests.
- [utf16-original.json](web-product/evidence/utf16-original.json): eight
  supplementary records executed against the originals with lone surrogate
  units and Korean/emoji. The escaped lone units are retained; this reference
  JSON is read by JavaScript, since ordinary Rust serde JSON rejects them.

## Browser and native behavior evidence

[Product wasm result](web-product/evidence/wasm-result.txt): **10/10**, 3.19s.
The tests execute the actual Rust `WASM` against original HTML/IDs, with real
native DOM events and comparison frames running the unchanged originals.
They cover all generator modes' shared behavior, validation boundaries,
Korean/emoji payloads, one-byte SSE chunks, malformed stream lines, early EOF,
missing readers, `HTTP` errors, network failure, retry, busy state, abort and
stale-response suppression, fallback templates, downloads, query prefill,
menu wrapping/focus/Tab/Shift-Tab/Escape, and theme storage/icons.

Lint checks cover exact DOM/highlight/improvement/score/rulepack rendering,
UTF-16 columns, option keyboard toggles, all severity filters, history preview
splitting an emoji at unit 80, full history restoration, file import
and size/error boundaries, export BOM and URL revocation, consent, 499/500/501
trimmed UTF-16 share limits, redacted AI snippets, stream errors/timeouts and
abort, and clipboard success/fallback/unavailability/failure. Offline checks
cover empty/clear/focus, valid and invalid rulepacks, retained prior results,
file failures, and no network requests.

Lossless input, history, highlights, improvements, clipboard content, agency
names, generated chunks, rulepack status, and extension application use
`Vec<u16>` at browser boundaries. Domain transport represents malformed strings
as `{"$utf16":[...]}`. Markdown uses reversible tokens absent from the original
text while passing through Rust's UTF-8 parser, then restores the original
units before DOM/clipboard/network use. Tests include both lone halves and
private-use characters. No output normalization or changed recording hides a
difference. Markdown HTML is compared exactly against the pinned original
Markdown/DOMPurify libraries, which exist only in characterization. Production
uses the Rust `markdown-it` crate and Rust-controlled DOM sanitization.

[Extension wasm result](extension/evidence/wasm-result.txt): **4/4**, 2.40s.
This covers popup search/escaping/routes/chips/focus, surrogate-split overlay
HTML, isolated content with lone units, 400ms debounce, stale range guards,
application, and native undo. [Packaged MV3 result](extension/evidence/packaged-result.json)
passes **nine** checks with the real built extension in an isolated persistent
Chromium profile. `MAIN`-world setter changes reach the isolated Rust overlay;
real clicks, Escape/outside clicks, scroll/resize geometry, product option
chips, exact-range application and undo, popup keyboard navigation, category
state, and full-guide routes work. Console errors/warnings and external/paid
requests are zero. Only Chrome's navigation API is mocked; external `HTTPS` is
blocked. Screenshots are retained as `extension/evidence/packaged-content.png`
and `packaged-popup.png` and were inspected.

Native Rust tests pass **21/21**: product 7, extension 5, tooling 7, desktop 2.
They test replacement guards and UTF-16 positions, JS whitespace/stream
boundaries, history expiry, private-use token safety, regex/case behavior,
ordered classification and duplicate/unknown paths, delivered inventories,
missing inputs, traversal/exclusion behavior, PNG encoding, and navigation.
Production checks pass fmt and clippy with warnings denied; product's new
`WASM` tests also pass clippy. Logs are in each owned evidence directory.

`web-product/evidence/wasm-errors.log` retains the long-lived browser console
history, including earlier corrected test failures and the test runner's
deprecated-initialization warning. It is not a fresh console capture of the
latest 10/10 run. The latest result text and the packaged MV3 console capture
are separate evidence; production bootstraps use the current initialization API.

[macOS smoke output](desktop/evidence/macos-smoke.json) passes against the
actual embedded `WASM`/HTML. It checks the 1000×760 window, Korean/emoji column 3,
valid/invalid rulepacks, retained results, clearing/focus, original title,
`connect-src 'none'`, and `require`, Node, and IPC being undefined. The raw
output retains its trailing `Native desktop smoke: passed` line. The binary
is a real Mach-O ARM64 executable, with system WebKit/AppKit dependencies and
no Node/Electron dependency; see [binary evidence](desktop/evidence/macos-binary.txt)
and [libraries](desktop/evidence/macos-libraries.txt).

## Final packaging and adapter

Run from the workspace root:

```sh
sh rust/web-product/package-offline.sh
sh rust/extension/package.sh
sh rust/desktop/package-macos.sh
```

These commands were executed successfully. The product script builds the
release `WASM` into `web-product/pkg`, then invokes Rust packaging and the Rust
offline verifier. Final outputs are:

- `rust/web-product/offline-dist`: original HTML/CSS structure with Rust runtime
  scripts; five release assets and two repository files verify successfully.
  Static byte data permits file/custom-protocol use without fetch.
- `rust/extension/dist`: an actual MV3 manifest, original popup/content CSS,
  popup HTML with the Rust bootstrap, the generated Rust module, and three
  procedurally generated icons. All three icons match the originals byte for
  byte, and both CSS files are unchanged.
- `rust/desktop/dist/KRDS Offline.app`: local macOS application built explicitly
  for `aarch64-apple-darwin`. Assets are embedded; an allowlisted custom protocol
  serves only the offline UI. Navigation/new-window restrictions, minimum
  640×480 size, title, no network, and no native IPC remain. Original preload
  exposes nothing, so no Node/preload shim is needed.

The native tools crate exports the requested adapter:

```rust
pub fn run_tool(
    name: &str,
    args: &[String],
    root: &std::path::Path,
) -> Result<(String, String, i32), String>
```

It is available as `krds_product_tooling::run_tool`. Tool names accept the
original script names or extensionless names. The binary is
`krds-product-tools`. `--packed-paths`, `--actual-paths`, and `--input-json`
accept delivered inventories/options; arrays of path strings, `{paths:[...]}`,
`{files:[{path:...}]}`, and recorded npm dry-run inventory shapes are supported.
The adapter performs verification without invoking npm. An absent packed
inventory is a reported failure; it is not derived from the allowlist.
`--manifest`, `--package`, `--manifest-markdown`, `--offline-root`, `--wasm-pkg`,
and `--output-dir` supply explicit paths. For the final offline package:

```sh
cargo run --manifest-path rust/web-product/tooling/Cargo.toml --release --bin krds-product-tools -- --root . verify-offline-app-bundle --offline-root rust/web-product/offline-dist --manifest rust/web-product/offline-dist/release-manifest.json
```

The final Rust packaging path is separate from the legacy build facade's
recorded copy/classification behavior. The latter preserves the original
logic for verification; final packaging copies Rust artifacts and excludes
the original linter, validator, dictionary script, and offline application JS.
Root npm/release assembly remains the parent's integration responsibility.

## Complete remaining JavaScript inventory

[artifact-audit.json](web-product/evidence/artifact-audit.json) lists every
delivered file, size, hash, JS role, resolved browser dependency version, and
icon/CSS comparison. These are all seven executable/loaded JS files in the
owned final distributions:

| Delivered JS file | Role |
| --- | --- |
| `web-product/offline-dist/dist/krds_web_product.js` | wasm-bindgen generated Web API bindings |
| `web-product/offline-dist/dist/offline-loader.js` | `WASM` bootstrap and native base64 byte decoding |
| `web-product/offline-dist/dist/offline-wasm-bytes.js` | static byte constant, verified identical to the `.wasm` |
| `extension/dist/pkg/krds_extension.js` | wasm-bindgen generated Web API bindings |
| `extension/dist/content-loader.js` | Chrome content-script `WASM` bootstrap |
| `extension/dist/popup-loader.js` | popup `WASM` bootstrap |
| `extension/dist/page-hook.js` | native textarea descriptor setter delegation and a custom event |

The desktop embeds the same three offline files. The native setter adapter
preserves JavaScript's dynamic `this` and `MAIN`-world document-start hook; it
contains no lint, selection, search, replacement, or network decisions. The
original page hook does **not** intercept fetch. The original popup contains
link/search flows and no copy/save feature. The generator contains no
persistent generation-history feature; lint owns examination history. HWP and
Word conversions are explicitly “준비 중” and retain their original failure
messages. These source findings prevent invented replacement behavior.

The final scan found no `eval`, Function constructor, original lint engine,
DOMPurify, markdownit, or marked execution. Authored business logic is Rust;
there is no Node/Python runtime. Resolved versions are Rust 1.99.1,
wasm-bindgen/CLI 0.2.130, web-sys/js-sys 0.3.107,
wasm-bindgen-futures 0.4.80, wasm-bindgen-test 0.3.80, and Rust markdown-it 0.6.1.

## Tool limitations and remaining integration

The analyzer does not export internal DOM `IIFE` handlers and misclassifies
legacy UMD loaders. Raw `IIFE` bridge scaffolds can therefore produce empty
exports/records, while extracted reference wrappers appear as additional
units. Their source associations above are explicit; **an empty gate is not
conversion evidence**. The scripts directory also contains multiple `main`
symbols, so a whole-directory bridge fails; the three tools use file-specific
facades/check crates. Real Rust/`WASM`/native/MV3 tests supplement recorded
helpers and the original suites. The gate coverage figures do not prove every
original DOM branch or toolkit-unmodeled filesystem/tool entry path.

The `WASM` fixtures mount original body HTML and cannot reproduce all original
CSS-dependent focus/layout behavior. Geometry and real isolated-world behavior
are therefore checked in the packaged MV3 test and native WKWebView smoke.
gstack `/browse` was used in an isolated session for `WASM` tests; its navigation
policy blocks `chrome-extension:` URLs. Packaged popup testing uses the already
installed local Playwright with an isolated profile. No browser tools were
upgraded.

Original lint CSP blocks WebAssembly compilation. Final browser HTML assembly
must include minimal `script-src 'self' 'wasm-unsafe-eval'`; this was demonstrated
in the real fixture. Extension pages and the offline custom protocol already
include this allowance, without broad `unsafe-eval`. Preserve unchanged HTML,
CSS, and IDs while replacing script entry points and applying that allowance.

Windows is **unbuilt and unverified**. Installed targets are ARM64 macOS and
`WASM` only. Windows still needs a Windows Rust/`MSVC` environment, WebView2,
platform custom-protocol/navigation qualification, an actual native build,
and a UI smoke test. No Windows success or signed/notarized release is claimed.

The parent owns final site HTML/script assembly, routing, domain/common/product
integration, root manifests and CLI adapter wiring, release inventories, and
whole-service verification. The owned implementations and their output paths
are concrete and complete; no first-unit-only scaffold remains. This report
does not claim completion of the parent service migration.

## Reproduction and durable learnings

`sh rust/web-product/verify-units.sh` reruns all ten unit loops sequentially;
an optional unit label resumes the loop. It deliberately uses the isolated
`web-product/verification-target`, since toolkit global build/cache state can
resolve another unit's dependency paths. Shadows are actually exercised by
`characterization/exercise-shadow.mjs`; call counts must equal recorded counts.

For actual `WASM` tests, build `--target wasm32-unknown-unknown --test browser
--no-run` in each browser crate, then pass the executable path printed by Cargo
to `wasm-bindgen-test-runner --nocapture`. The recorded product/extension
interactive addresses are ports 18765/18766, set through
`WASM_BINDGEN_TEST_ADDRESS`, with `NO_HEADLESS=1` and a 120-second timeout.
Native commands are `cargo test --locked --all-targets` for each owned crate
(and `--features icons-cli` for extension). The packaged MV3 test is
`node rust/extension/tests/packaged.mjs` with the read-only Rust
`web-product/examples/fixture-server.rs` serving port 8300. Node runs these
characterization harnesses only.

Two implementation lessons should be folded into the parent rules/map:
primitive JS strings require `JsString::slice`, not Reflect property access,
when history must retain a split surrogate; native WKWebView probes must wait
until initial navigation can receive their callback. The first immediate
native probe timed out and was corrected in the test harness; the production
shell did not need a timing workaround. The latest corrected runs and raw evidence
are retained. Owned test servers/browser sessions are closed at handoff.
