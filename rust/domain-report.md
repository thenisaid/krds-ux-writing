# Shared domain, CLI and jargon extraction migration evidence

Assigned behavior is implemented in Rust and all four non-empty unit gates pass on this machine. Owned paths are `rust/domain*`, `rust/cli*`, and this report. Original product sources, shared integration/docs/manifests, CI and other workers' directories were not edited.

## Integration surface

`rust/domain` is the stable facade crate `domain`, depending on the native/`WASM`-compatible `rust/domain-core` implementation. `rust/cli` is the standalone `krds-lint` binary and crate `krds-cli`, depending on `domain`. The `NAPI` crates `cli-bridge` and `domain/tooling/{extract-rs,extract-files-rs}` are temporary proof bindings and are absent from the production dependency path.

Required adapters are present:

```rust
pub fn lint_text(text: &str, options: Option<&serde_json::Value>) -> serde_json::Value;
pub fn format_cli(result: &serde_json::Value) -> String;
// Native only:
pub fn run_tool(
    name: &str, args: &[String], root: &std::path::Path,
) -> Result<(String, String, i32), String>;
```

They are exposed through `domain::port`. `run_tool` accepts `extract-jargon`, `extract-jargon.js`, and `scripts/extract-jargon.js`; stdout, stderr and exit code are returned in that order. `root` is the original script's project root. Main uses the real UTC date, while the proof bridges use the recording tool's pinned clock. Filesystem errors propagate as the original exception class/message.

`try_lint_text` and `try_format_cli` retain `Result` errors. Dynamic `lint` and lossless `format_cli_value` retain JavaScript/UTF-16 value transport. Public validator adapters are `validate_rulepack(&str) -> Value`, `validate_rulepack_value(&Value) -> Result<Value, String>`, and `validate_rule_pack(Value) -> Result<Value, String>`. Dictionary, browser dictionary, schema, pattern-rule and compound-exception JSON assets are public through the facade.

The typed infallible lint adapter returns a `$error` value for invalid dynamic options; the throwing adapter preserves the exception. Ordinary options return the exact original `{issues, summary, score}` shape. Native formatting follows Node stdout's UTF-8 replacement encoding for unpaired units; the lossless formatter preserves them for JavaScript.

`domain::port::json_stringify(value, pretty)` preserves JSON.stringify output, including unpaired surrogate escapes, non-finite/null handling and key order. JavaScript integrations can JSON.parse that serialized result to restore strings and keys exactly. `$utf16` retains unpaired string units and `$object16` retains ordered object keys serde_json cannot represent. The temporary `domain-core/index.cjs` decoder supports both; refreshing generated bindings can overwrite that decoder patch. Literal JSON objects resembling transport tags are retained as data.

## Originals and tool limitations

Root, extension/lib and offline/dist linter sources are byte-identical, SHA-256 `34b9046bd69cdfb7c7340c74f2900fd6c5842583ffb47e27422985edd48cef78`. All three browser dictionaries are byte-identical, SHA-256 `54d0ce99e6ab7163bfffc02e7f7f7f6c6427cfad6d4085fc94d42a0e4920f0d6`, and their entries match the JSON dictionary. Root/offline schema and validator copies are also byte-identical. Original hashes are in [domain-reference/original-sha256.json](domain-reference/original-sha256.json) and [extract/original-sha256.json](domain-reference/extract/original-sha256.json). All sixteen recorded hash checks still match; see [original-integrity.json](domain/original-integrity.json).

`rust-anything 5.0.2 bridge . krds-lint.js --force --kind wasm --end-state scaffold` fails with `error: unit krds-lint.js exports no functions; bridge a unit with an exported function API`. The analyzer finds zero exports in the UMD/`IIFE` files and mistakes a computed JSON require for dynamic code. It omits the extensionless CLI. Unchanged extracted factory bodies and named wrappers in `domain-reference/api.js` expose the actual original functions. `cli-reference/api.js` executes the actual original CLI process. These limitations are documented in [tool-limitation.md](domain-reference/%54%4F%4F%4C-%4C%49%4D%49%54%41%54%49%4F%4E.md).

For the extractor, the coordinator reported scripts-wide duplicate `main` names. File-specific facades execute the byte-identical original in owned fixture roots. The gate initially misclassified a caught mock-write error as an uncaught export failure. Extracting that callback to a private reference helper left the 216-case recording byte-identical, then the gate passed. Its failed gate and before/after SHA-256 evidence remain in `domain/tooling/extract-rs`. The detailed [extractor limitation report](domain-reference/extract/%54%4F%4F%4C-%4C%49%4D%49%54%41%54%49%4F%4E.md) explains the `JSONL` surrogate codec, dynamic-copy coverage accounting, source-suite callbacks and exception boundary. No original assertions, expected results, recordings, tolerances or ordering checks were weakened or normalized.

## Implemented behavior

The linter merges all 283 JSON dictionary entries and seven inline terms in original order, producing 290 normalized/deduplicated entries; fallback behavior retains all 88 terms. Twenty common patterns and all three agency groups are implemented. JSON assets hold data and regex/message descriptors; Rust performs all matching and interpolated messages.

Matching uses ECMAScript `regress 0.12` over UCS-2/UTF-16, preserving `ASCII` word boundaries, non-u case behavior, lookaround/backreferences and lazy placeholders splitting an emoji. Literal matching uses Aho-Corasick over safe UTF-16 byte sequences, followed by original longest-term priority, stable ties, occupied ranges, suppressed long terms, compound exceptions and parenthetical exclusions. Masking retains the script/doctype/fence/code/comment/style/ignored-element order, malformed/unterminated policies, `CRLF`/container fences and crossed-tag overlap duplication. Positions and scores use the original masked text and JS rounding. Dynamic option coercion, prototype-name errors and formatter output are retained.

Schema/validator behavior preserves error order/messages, duplicate term order, UTF-16 field limits, the 100 KB UTF-8 limit, Date.UTC's year 0–99 handling, numeric overflow/-0, integer-key enumeration, duplicate JSON keys and surrogate strings/keys. Twelve exact original JSON-output fixtures independently verify serialized results at these boundaries.

The standalone CLI preserves argv, stdin, files and recursion; aggregate vs single shapes; lexical deduplication; Korean ICU ordering; hidden files; binary detection at the first-1024-byte boundary; explicit vs nested `.git`/`node_modules`; symlinks; output and exits. The original ignores `--version` as an unknown long flag, and Rust preserves it. Both help flags take precedence. Native tests restore exact fixture data from JSON, including directories and files Git cannot retain. An actual TTY comparison captures equal raw stdout/stderr and exit 1, without line-ending normalization.

The extractor retains section/category/table parsing, header and placeholder exclusions, leading-vs-all tilde normalization, JS whitespace, UTF-16 description lengths, exact duplicate suppression, stable banned-key order and first-on-tie behavior. It drops stale entries instead of merging them back. Metadata strings and dates are preserved only under the original conditions, including the unusual empty-existing-string result and key-order-sensitive entry equality. JSON comparison uses reserialized parsed data, so a compact equivalent file remains untouched. JSON has no trailing newline; browser compatibility output does. Dry-run, unknown flags, idempotency, no-op messages, write order and partial failures are preserved. `ELOOP`, `EISDIR` and `ENOENT` paths have real filesystem records. The original principles document produces 283 extracted and 283 output entries.

Browser JS output exists solely for the original generator's compatibility contract. Rust web packaging uses the JSON asset. There is no executable JS dictionary, Node/Python runtime, or legacy business-logic fallback in the domain/CLI runtime dependencies.

## Measured gates and tests

| Unit | Final recorded diff/gate | Shadow | Evidence |
| --- | --- | --- | --- |
| Shared lint/dictionary/schema/validator | 1,715/1,715; gate passed | 1,672 success calls, zero mismatches; 43 original throws checked by diff/native replay | [gate](domain-core/gate.log), [diff](domain-core/diff.json), [shadow](domain-core/shadow-replay.json) |
| Original CLI process facade → real Rust CLI | 43/43; gate passed | 42 success calls, zero mismatches; one adapter-boundary throw | [gate](cli-bridge/gate.log), [diff](cli-bridge/diff.json), [shadow](cli-bridge/shadow-replay.json) |
| Extractor pure/effect API → domain | 216/216; gate passed | 183 success calls, zero mismatches; 33 original throws | [gate](domain/tooling/extract-rs/gate.log), [diff](domain/tooling/extract-rs/diff.json), [shadow](domain/tooling/extract-rs/shadow-replay.json) |
| Actual extractor main/filesystem → native adapter | 24/24; gate passed, 42 main runs with ten errors | 24 facade calls, zero mismatches | [gate](domain/tooling/extract-files-rs/gate.log), [diff](domain/tooling/extract-files-rs/diff.json), [shadow](domain/tooling/extract-files-rs/shadow-replay.json) |

Core records comprise lint 1,104, formatCLI 27, simple replacements 328, custom-dictionary lint 121, validator 114, plain-object checks 19, dictionary 2. The tool captures 325 calls from 321 passing source tests in four files; the unchanged copied assertions pass again in [source-tests.log](domain-reference/source-tests.log). Core V8 coverage is 1,142/1,152 lines (99%); malformed-tag tails and an environment-specific Buffer branch are not credited. VM introspection and mutable-RegExp-only assertions characterize the original JS internals; captured function calls replay through Rust. They are not claimed as native tests of those JS internals.

The actual native CLI matches all 42 stable original stdout/stderr/exit/file fixtures. The release binary also matches all 42 in the process benchmark. All sixteen original CLI source tests pass against both original and native binaries; see [source](cli/reference/source-tests.log), [native](cli/reference/native-tests.log), [native Rust replay](cli/test.log), and the raw TTY files under `cli/fixtures/`.

All 29 extractor source tests pass, with 24 calls captured from the suite. `runExtractCase` supplies 32 effect records. Native domain tests replay all 184 pure calls and all 24 filesystem scenarios with serialized key-order comparisons, and verify public-adapter idempotency without changing mtimes. Nineteen original Date-expression cases cover UTC day/leap/year/TimeClip boundaries. Five domain tests pass in [test.log](domain/test.log); native Clippy has no warnings in [clippy.log](domain/clippy.log), and the entire facade checks for wasm32 in [wasm-check.log](domain/wasm-check.log).

Extractor pure coverage is 275/332 (82%) and file-facade coverage 116/334 (34%). The denominators include the other facade and inventoried original pathname, while actual main runs dynamically copied scripts under fixture paths. These are explicitly limited coverage figures, supplemented by real Rust behavior/file tests and non-empty gates. They are not empty-gate or complete-line-coverage conversion claims.

All gates check formatting, Clippy with warnings denied, Cargo tests, lockfiles, implementation completion, API presence and recorded behavior. Domain/core implementation forbids unsafe code. The three unsafe uses in each temporary `NAPI` bridge are generated bindings with `SAFETY` comments. All six owned Cargo lockfiles are retained with the implementation. wasm-bindgen is pinned to `=0.2.130`; native/wasm checks use the specified stable toolchain and installed tool versions, without tool upgrades.

Git whitespace checking flags only deliberate `CRLF` fixture bytes, untouched Markdown hard breaks in the copied principles document, and trailing blank lines in raw test logs. Those evidence bytes are preserved; Rust code passes formatting and whitespace checks.

## Benchmarks and practical limits

Times include the recorded wrapper/binding path unless explicitly described as standalone processes. Speedup below one means Rust is slower for that measurement.

| Measurement | Original | Rust | Speedup |
| --- | ---: | ---: | ---: |
| Standalone CLI, 42 cases, startup included, two samples after warm-up | 68.93 ms/process | 9.01 ms/process, release | 7.65× |
| CLI proof facade, child-process original vs in-process native adapter | 68.77 ms/call | 0.119 ms/call | 575.67×; includes different startup paths |
| `WASM` lint | 0.943 ms/call | 3.949 ms/call | 0.239× |
| `WASM` formatCLI | 4.596 µs/call | 8.332 µs/call | 0.552× |
| `WASM` simple replacement | 27.36 ns/call | 406.48 ns/call | 0.067× |
| `WASM` custom-dictionary lint | 65.76 µs/call | 797.89 µs/call | 0.082× |
| `WASM` validator | 33.47 µs/call | 120.43 µs/call | 0.278× |
| `WASM` plain-object check | 7.85 ns/call | 312.50 ns/call | 0.025× |
| Dictionary getter, cached JS reference vs serialized Rust JSON | 17.57 ns/call | 421.27 µs/call | 0.000042× |
| Extractor `NAPI` parse | 25.92 µs/call | 128.37 µs/call | 0.202× |
| Extractor `NAPI` merge | 14.02 µs/call | 32.66 µs/call | 0.429× |
| Extractor `NAPI` buildOutput | 26.51 µs/call | 100.71 µs/call | 0.263× |
| Extractor compatibility bundle | 7.23 µs/call | 107.76 µs/call | 0.067× |
| Extractor effect facade | 284.71 µs/call | 1,105.33 µs/call | 0.258× |
| Extractor filesystem facade, 24 cases including fixture reset | 8.69 ms/case | 13.14 ms/case | 0.661× |

Raw measurements: [standalone CLI](cli/process-bench.json), [CLI facade](cli-bridge/bench.json), [core](domain-core/bench.json), [extractor API](domain/tooling/extract-rs/bench.json), [extractor files](domain/tooling/extract-files-rs/bench.json). Small boundary calls and dictionary serialization regress. The complete Rust replacement remains authorized; these measured costs do not introduce a legacy fallback. Larger UI/server integration performance remains primary's validation responsibility.

The same unchanged initial 1,700-case native debug replay improved from 226.39 s to 55.47 s after dictionary/sentence lookup optimizations, with exact `WASM`/native replay retained. Final 1,715-case gate/native replay passes. This is a before/after Rust implementation timing, distinct from the JS comparisons above.

## Remaining integration

No known mismatch remains in the assigned recorded behavior. Primary owns app/server/web/extension/offline integration, final packaging/lift and production assets. Use the stable facade and standalone CLI; reference sources, `NAPI` proof bindings and shadow modules are characterization artifacts. Source retirement and deployment were not performed. Browser mutable-object identity/VM hooks and the uncredited source lines are outside the asserted native evidence, and the binding refresh caveat remains explicit. No production requests, secrets or external side effects were used.
