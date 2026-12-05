**Official Vercel and Cloudflare Rust platform verification — 2026-12-06 KST**

The official Vercel builder produced a Linux x86-64 Rust executable and a complete Build Output API tree containing the function, static website, routes, and `WASM MIME` overrides. The official Cloudflare Rust SDK produced release `WASM`, and Wrangler produced a dry-run upload whose final JavaScript loader and `WASM` were executed in local workerd. Both platforms matched the original application over real local `HTTP`, including Korean/emoji, escaped lone surrogates, invalid bodies, origins, quotas, upstream failures, streaming, and real 30-second aborts. The Linux ELF was built and inspected on this ARM64 Mac; its execution and hosted Vercel routing remain separate Linux/hosted qualifications.

Changes are confined to `rust/vercel/`, `rust/cloudflare/`, `rust/research/platform-runner/`, and this report. Shared generation/domain/`HTTP` sources, website output, recordings, desktop, root manifests, and CI were consumed without modification. No account deployment, authentication, production AI/KV requests, DNS change, wire/lift, or PR occurred.

**Measured results**

| Check | Actual result | Evidence |
| --- | --- | --- |
| Vercel adapter Rust tests | 3/3: selected/client API URIs, methods/preflight, native static interception rejection | [adapter-tests-final.log](vercel/evidence/adapter-tests-final.log) |
| Cloudflare adapter Rust tests | 2/2: directory/prefix routing and Korean/emoji/encoded boundaries | [adapter-tests-final.log](cloudflare/evidence/adapter-tests-final.log) |
| Native source assembler Rust tests | 5/5: byte/hash checking, undeclared JS, traversal/duplicates, route destinations, empty `.nojekyll` | [assembly-tests-final.log](research/platform-runner/evidence/assembly-tests-final.log) |
| Formatting / strict Clippy | All three owned crates passed formatting and native `clippy -D warnings`; Cloudflare also passed `WASM`-target strict Clippy | [Vercel](vercel/evidence/clippy-final.log), [Cloudflare native](cloudflare/evidence/native-clippy-final.log), [Cloudflare wasm](cloudflare/evidence/wasm-clippy-final.log), [assembler](research/platform-runner/evidence/assembly-clippy-final.log) |
| Vercel locked release build | Passed, plus actual pinned official production and development builder invocations | [Cargo](vercel/evidence/cargo-locked-build.log), [official production](vercel/evidence/official-build-verified.log), [official development](vercel/evidence/official-dev-build-verified.log) |
| Cloudflare locked release `WASM` / Wrangler packaging | Passed `worker-build --release --locked` and actual Wrangler dry-run packaging | [SDK build](cloudflare/evidence/official-build-verified.log), [Wrangler](cloudflare/evidence/wrangler-dry-run.log) |
| Official Vercel host executable against original Node `HTTP` handler | Full suite: 251 fixtures / 328 requests, 24 explicit wire-ineligible skips, 27 routing rows, zero differences; 139,749 ms | [local-runtime-final.json](vercel/evidence/local-runtime-final.json) |
| Additional Vercel KV authorization boundaries | 2 fixtures / 16 requests, zero differences, same executable hash; total covered Vercel behavior is 253 fixtures / 344 requests | [kv-bytestring-final.json](vercel/evidence/kv-bytestring-final.json) |
| Official SDK Cloudflare loader in workerd | 253 fixtures / 344 requests, 24 explicit skips, 21 routing rows, zero differences; 203,399 ms | [workerd-runtime-final.json](cloudflare/evidence/workerd-runtime-final.json) |
| Final Wrangler upload loader in workerd | 253 fixtures / 344 requests, 24 explicit skips, 21 routing rows, zero differences; 202,445 ms | [wrangler-runtime-final.json](cloudflare/evidence/wrangler-runtime-final.json) |
| Final Wrangler focused route check | 25 routing rows, including explicit `POST` and `OPTIONS` on both API paths, static GET/`HEAD`, security headers, CSP bytes, `WASM MIME` and private-path 404s | [wrangler-routing-final.json](cloudflare/evidence/wrangler-routing-final.json) |
| Source/assembly/runtime script audit | Dependency closure inside both upload roots; byte-reproducible source assembly; copied inputs still match current shared source/site; no original runtime fallback, external JS script dependency, executable inline script, `eval`, or `new Function` | [artifact-audit.json](research/platform-runner/evidence/artifact-audit.json), [command result](research/platform-runner/evidence/artifact-audit.log) |

The elapsed suite times include process/isolate startup and four sequential 30-second original/Rust timeout waits. They are verification durations, not a performance benchmark. The later focused route check adds four API/preflight rows to the full Cloudflare suite's 21 rows; it is routing evidence alongside the full 253-fixture behavior comparison. The current full Cloudflare verifier therefore emits 253 fixtures, 344 requests, and 25 route rows. The current Vercel full verifier includes the two later KV fixtures and emits 253 fixtures, 344 requests, and 27 route rows.

The original corpora were not changed: Vercel `rust/api-rs/cases.jsonl` has 257 records, SHA-256 `6a5ed57a2867f54cfdcb98cc0af3c7d98748105e2988fc033a8b755246509e93`; Cloudflare `rust/functions-rs/cases.jsonl` has 257 records, SHA-256 `467b5d2ea116f30c361644e240793f6c4a00221710bb9b5dbbf127c56bd08a8a`. Each wire suite skips seven non-object facade inputs, three deliberately nonlocal/custom upstream bases, thirteen failures constructing a Web Request, and one vertical-tab header rejected by Node Fetch `HTTP` serialization (`ERR_INVALID_CHAR`, record 253). Each skip is individually recorded; facade-only behavior continues to belong to the shared-engine records. The coordinator separately reported all 822 unchanged native/Vercel/Cloudflare production-library records and six transport regression tests passing after its shared-source fixes. This worker's platform evidence is the compiled-runtime comparison, rather than an empty bridge gate or an assertion that those 24 cases were exercised over `HTTP`.

The comparisons require identical status, application body bytes, original response contract headers, outbound paths/methods, outbound JSON bytes, and API/KV authorization/header bytes. Only `HTTP` wire metadata (`Date`, `Connection`, `Keep-Alive`, `Content-Length`, `Transfer-Encoding`) is excluded from response-header equality. Security headers are asserted separately. Original `HEAD` responses were served through a real Node `HTTP` server so that `HTTP`'s empty `HEAD` body is applied by the actual transport. Inputs and outputs were not normalized to hide differences.

**Source closure and assembly**

`krds-platform-assembly` is a native Rust CLI. It requires the final website as an explicit `--site` input, verifies `rust-assets.json` and every declared byte/hash, rejects undeclared executable JS, traversal, duplicate paths, output/input overlap, and existing output directories. It accepts the separately added `.nojekyll` only when empty. It copies reference data, not executable original handlers.

Both source projects contain the owned adapter and lockfile, `rust/domain-core/src` and JSON assets, `rust/generation-core/src`, their manifests, and the directly included inputs `rust/server-rs/src/js.rs`, `rust/server-rs/src/port.rs`, `rust/api-shared-rs/src/port.rs`, and `rust/characterization/generation-data.json`. Vercel additionally contains `rust/http-host/src`, its manifest, and `api/generate.rs`. All `#[path]`/`include_str!` inputs and local Cargo dependencies are inside the assembled root. Root manifest paths and explicit workspace exclusions are relocated; shared Rust/data bytes are copied unchanged. Each copy and the few manifest/config transformations are hashed in `platform-inputs.json`.

| Assembled input | Source files | Copied inputs | Local crates |
| --- | ---: | ---: | --- |
| `rust/vercel/dist/project-final` | 110 | 107 | `domain-core`, `krds-generation-core`, `krds-http-host`, `krds-vercel` |
| `rust/cloudflare/dist/project-final` | 106 | 103 | `domain-core`, `krds-generation-core`, `krds-cloudflare` |

Independent `project-repro` assemblies match the source bytes. Site manifest SHA-256 is `94f6c46ac879cd1968de40b747cabea2c4985c61a2da2537d21c710b53ba4e4b`. Vercel provenance SHA-256 is `9b53c970bda7d8c6c6b7fba8be87455c54e1da7962fad5bebe71bbccc74266ae`; Cloudflare provenance SHA-256 is `bf34c880188184ae7b7a467e5e30b3efaa20969c973e2cf5688875a3f0e86a5c`. These identify the supplied site snapshot; the primary's later final-site rebuild must be supplied to another fresh assembly and routing verification.

On a clean checkout with the primary's shared crates and built site available, run from the repository root:

```sh
cargo +1.99.1 run --manifest-path rust/research/platform-runner/Cargo.toml --locked -- vercel --root . --site rust/dist/site --out rust/vercel/dist/project-final
cargo +1.99.1 run --manifest-path rust/research/platform-runner/Cargo.toml --locked -- cloudflare --root . --site rust/dist/site --out rust/cloudflare/dist/project-final
```

The named outputs already exist on this machine. For a rerun here, choose fresh project/output names and pass those same names to the later commands; assembly intentionally does not overwrite a reviewed project. Downloaded tools, SDK/build artifacts, `dist/`, `target/`, `node_modules/`, and reference bundles under the runner's `build/` are ignored dedicated paths. The source projects have Rust, JSON reference data, HTML/CSS/public assets, required Cargo/platform manifests, and the browser `WASM` loader/glue. Node tooling and original executable JS/Python are absent from both upload roots.

**Vercel artifact and build path**

The qualified delivery path is the complete Build Output API tree generated by `build-vercel.mjs`, which invokes the actual pinned `@vercel/rust@24.0.0` builder and `@vercel/build-utils@15.1.0`. It validates routes with official `@vercel/routing-utils@6.6.0`, preserves the lockfile, checks the official result version/runtime/streaming metadata, copies the native executable and public assets, and writes the configuration and `WASM MIME` overrides. It uses `vercel_runtime=2.4.1` with Axum 0.8 (locked resolution 0.8.9). This verifies the native function and assembled static output together; a source-only legacy `builds` upload was not qualified. The guessed `@vercel/static` npm package returned 404 during investigation, so the complete public tree is assembled through the documented Build Output API instead.

The official builder's production path uses Cargo Zigbuild and the Linux x86-64 target. Tools used were Rust 1.99.1, `cargo-zigbuild` 0.24.1, and native Zig 0.15.2. The ARM64 macOS Zig archive was checked against the official index SHA-256 `3cc2bab367e185cdfb27501c4b30b1b0653c28d9f73df8dc91488e66ece5fa6b`; it lives under `rust/research/platform-runner/.tools/zig-aarch64-macos-0.15.2/`. `KRDS_ZIG_BINARY` selects the native binary explicitly, preventing Cargo Zigbuild from choosing a Python package.

Actual Mac invocation, from `rust/research/platform-runner` after installing the pinned package-lock dependencies with Node 22 `npm ci`:

```sh
env CARGO_BUILD_JOBS=4 KRDS_ZIG_BINARY="$PWD/.tools/zig-aarch64-macos-0.15.2/zig" /opt/homebrew/opt/node@22/bin/node build-vercel.mjs ../../vercel/dist/project-final ../../vercel/dist/build-output-final
/opt/homebrew/opt/node@22/bin/node build-vercel.mjs ../../vercel/dist/project-final ../../vercel/dist/dev-build-output-final --dev
/opt/homebrew/opt/node@22/bin/node verify-vercel.mjs ../../vercel/dist/dev-build-output-final ../../vercel/evidence/local-runtime-next.json --timeouts
```

| Actual artifact | Type / bytes / SHA-256 |
| --- | --- |
| `rust/vercel/dist/build-output-final/.vercel/output/functions/api/generate.func/executable` | Linux x86-64 ELF PIE, stripped, dynamically linked; 5,916,248 bytes; `33fe92976866813753f0ce5eca6df5dbf3255a2add603cb9303ad0ea487f8d66` |
| `.vercel/output/functions/api/generate.func/.vc-config.json` | `runtime: executable`, `handler: executable`, `runtimeLanguage: rust`, `architecture: x86_64`, `supportsResponseStreaming: true`; function has exactly one file, the executable |
| `.vercel/output/config.json` | Build Output API version 3; SHA-256 `134fcec24056a1321dba33680b96ddaf4c64115a27bc1d84f467ce7fd3136804` |
| `rust/vercel/dist/build-output-final/official-function.zip` | Official builder function ZIP, 2,620,142 bytes; `2330ce7b34fb6d7b6d69bbe2b0e48546e7cf1625b7f0b315df5f0ecdc80f4bfd`; the complete deployment also needs the adjacent config/static output |
| `rust/vercel/dist/dev-build-output-final/.vercel/output/functions/api/generate.func/executable` | Actual official development build, Mach-O ARM64, 23,564,728 bytes; `4eed0da1a879a4baf7f49bb24e32d80165a56c5414beadec63e66f9da835a8ce`; executed for the local comparisons, marked nondeployable |

The Vercel Cargo.lock remained SHA-256 `6bd2c66b04685ca49dc9639c9a2961f15a3cff655848198f302a4f281db53c9e`. ELF inspection found `/lib64/ld-linux-x86-64.so.2`, `libm.so.6`, `libpthread.so.0`, `libc.so.6`, and `libdl.so.2`; the highest observed required symbol version is `GLIBC_2.30`. There is no Node/Python interpreter or business-JS runtime dependency. Dependency inspection is preserved in [production-elf-dependencies-final.log](vercel/evidence/production-elf-dependencies-final.log).

Official builder/runtime/schema sources were inspected. In `vercel_runtime` 2.4.1, `VercelLayer` reconstructs the Axum request from the original `HTTP` parts without changing its URI; `run` listens on loopback using `VERCEL_DEV_PORT` and optionally uses Vercel's IPC path. The router explicitly handles the client API paths and the selected `/api/generate.rs` function URI, canonicalizing that selected URI while retaining its query. Generated routes also accept the `.rs` entrypoint aliases. The actual executable was exercised on these paths; it returns 404 for `/`, `/generator/`, `/server.js`, and `/.env`, so shared native static-serving code cannot intercept public routing through this function.

The generated config resolves `/`, `/generator`, `/generator/`, nested `principles/structure` pages, `dictionary/full.html`, `/krds-ux-writing` with/without a slash, prefixed generator/nested pages, both canonical API paths, and `WASM`/loader assets. Directory routes are generated from actual site index files. The routing verifier executes the official-schema-validated configuration against actual static/function artifacts. It is a local routing executor, not a hosted Vercel CDN run.

**Cloudflare artifact and build path**

The adapter uses the official `worker`/`worker-build` 0.9.0 SDK, `wasm-bindgen` 0.2.130, and locked `js-sys`/`web-sys` 0.3.107. The assembled `wrangler.toml` sets `main = "build/index.js"`, compatibility date `2026-12-05`, and official `ASSETS` bound to `./public`, with `run_worker_first = true`, `html_handling = "none"`, and `not_found_handling = "none"`. Rust implements root/prefix/directory-index routing and delegates bytes/`MIME` to `ASSETS`. The assembled `public/_headers` carries the four security headers and the `WASM MIME` rule. `POST`/`OPTIONS` on both API paths enter the shared generation engine; the other methods retain the original Pages Functions/`ASSETS` behavior.

Actual build and credential-free dry-run invocation from `rust/cloudflare/dist/project-final`:

```sh
env RUSTUP_TOOLCHAIN=1.99.1 CARGO_BUILD_JOBS=4 worker-build --release --locked
env -i PATH=/opt/homebrew/opt/node@22/bin:/Users/7457948/.cargo/bin:/opt/homebrew/bin:/usr/bin:/bin WRANGLER_SEND_METRICS=false RUSTUP_TOOLCHAIN=1.99.1 CARGO_BUILD_JOBS=4 /opt/homebrew/opt/node@22/bin/node /Users/7457948/orca/workspaces/KRDS/rust-service-migration/rust/research/platform-runner/node_modules/wrangler/bin/wrangler.js deploy --dry-run --config wrangler.toml --outdir ../dry-run-output --outfile ../worker-upload.form
```

Wrangler 4.171.0's actual source guards skip authentication, pre-upload account checks, and asset upload for dry-run. The command read 92 assets and reported total module upload 863.89 KiB / gzip 376.91 KiB. The multipart upload was parsed: `main_module: index.js`, compatibility date `2026-12-05`, `ASSETS` binding, one ES module and one `WASM` module. The form alone lacks a hosted account's asset-upload JWT; the self-contained source/config/public-assets project is the deliverable for a later approved deployment.

| Actual artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `rust/cloudflare/dist/project-final/build/index_bg.wasm` | 841,903 | `d03bb2a1d27357e612f83a6bff93656d7c795b2498e53e12529a706578ce5cfe` |
| `rust/cloudflare/dist/dry-run-output/8f30e44ce469adf5e88645dde10cef7381e5dcd4-index_bg.wasm` | 841,903 | Same `WASM` bytes/hash as SDK output |
| `rust/cloudflare/dist/dry-run-output/index.js` | 42,719 | `c1ded07bacd359931f45f8fcc504f9b68bdbea8af89e82b023b8f5430cea3e48` |
| `rust/cloudflare/dist/worker-upload.form` | 885,319 | `322c56cbdf9ac34c98c9b52d223753302b3aa4fd99b1ee3fe13395e09dfec51c` |

The SDK's intermediate loader is about 25.2 KB. Its complete workerd suite passed separately, and the final 42,719-byte Wrangler loader was then independently selected using `--worker-root` and passed the complete suite. The verifier declares the actual ESModule and sole CompiledWasm module using their built filenames; it does not replace Wrangler's loader with the SDK loader.

Actual final-loader verification commands, from `rust/research/platform-runner`:

```sh
/opt/homebrew/opt/node@22/bin/node verify-cloudflare.mjs ../../cloudflare/dist/project-final ../../cloudflare/evidence/wrangler-runtime-next.json --worker-root=../../cloudflare/dist/dry-run-output --timeouts
/opt/homebrew/opt/node@22/bin/node verify-cloudflare.mjs ../../cloudflare/dist/project-final ../../cloudflare/evidence/wrangler-routing-next.json --worker-root=../../cloudflare/dist/dry-run-output --routes-only
```

Local verification used Node 22.23.5, Miniflare 5.20261201.0-beta and workerd 1.20261201.1 from the pinned runner lockfile. Miniflare 5 requires the V4-options converter, explicit module declarations, and `routerConfig.has_user_worker` for its real assets binding. Its RPC `getWorker().fetch()` proxy rejects otherwise valid untrusted Origin headers before application code, returning `Invalid Origin header`; the initial 11 proxy failures are retained in [workerd-rpc-origin-limit.json](cloudflare/evidence/workerd-rpc-origin-limit.json). The final comparison uses `unsafeDirectSockets` with `proxy: false` and real loopback `HTTP`, preserving incoming headers. A verification-only workerd outbound service permits only `http://127.0.0.1` sinks and performs native workerd Fetch. These fixes address the verification host, not the recorded behavior.

**Platform discrepancies characterized and resolved**

Live workerd `Request.json()` consumes one leading UTF-8 BOM; the characterized Node 22.23.5 Request.json facade consumes two. [workerd-json-bom.json](cloudflare/evidence/workerd-json-bom.json) records 0/1/2/3-BOM Korean/emoji/lone-surrogate inputs and exact results. Rust Cloudflare consumes Request.text's one decoded BOM and supplies host-only `bodyDecoded: true, jsonBomCount: 1`; shared Native default 1 and Node-facade Vercel/Cloudflare default 2 remain unchanged. Two BOMs therefore correctly fail in actual workerd while succeeding in Node's original facade. The corpora were not rerecorded or altered.

Real sinks exposed shared native transport bugs in Latin-1 ByteString API/KV authorization, incoming non-`ASCII` header decoding, successful 204/205 Fetch null bodies, and timeout messages after upstream headers. The coordinator corrected the shared `HTTP`/runtime sources; this worker rebuilt the official targets against those exact corrected inputs. Cloudflare's Rust Web API adapter also sends the original connect error for null bodies and disconnected-stream error when aborting an already received body. Native's distinct timeout/inactivity contract is retained by the shared engine.

Both initial after-headers failures are preserved in [native-timeout-initial.json](vercel/evidence/native-timeout-initial.json) and [workerd-timeout-initial.json](cloudflare/evidence/workerd-timeout-initial.json). Their original body was 124 bytes, `연결이 끊겼습니다. 다시 시도하거나 기본 양식을 사용해 주세요.`, SHA-256 `7bfeddb62036ee8a07d931066f8bfa5189c3fc4a035b0d72248357f7dde5a7d1`; the incorrect Rust body was the 152-byte connect message. The final actual Vercel and both actual Cloudflare loader suites now match the 124-byte after-headers event exactly. Before headers, they match the original 152-byte connect event, SHA-256 `358af7aa78f9ac2230188e19f08d4120fbee171c65722cd5dc57a18b33b9a70c`. The 30-second budget was not shortened. The coordinator's additional injected-clock test covers a real initial Korean/emoji chunk before that same deadline.

**Runtime JavaScript inventory**

| Runtime file | Present on | Bytes | SHA-256 | Reason |
| --- | --- | ---: | --- | --- |
| `wasm/boot.js` | Vercel static and Cloudflare assets | 125 | `dc10ffcb413bda21dde69702277a9f7fc8804527ff70fcfac14ad26dac5396b2` | Minimal ES module initialization of the Rust browser `WASM` |
| `wasm/krds_web.js` | Vercel static and Cloudflare assets | 81,446 | `1985afc66f9db427f9aa02079047148ddb857a5460ffed333c6cb469ce3b1ab2` | wasm-bindgen 0.2.130 generated Web API imports, closures, memory/ABI |
| Wrangler `index.js` | Cloudflare worker only | 42,719 | `c1ded07bacd359931f45f8fcc504f9b68bdbea8af89e82b023b8f5430cea3e48` | Official Worker lifecycle, `cloudflare:workers`, Fetch/Headers/stream bindings and `WASM` instantiation |

The deployable Vercel tree has two JS files; Cloudflare has three including the worker loader. The worker module imports the platform-provided `cloudflare:workers` API and its single hashed `WASM` module. Browser glue imports only the adjacent `WASM ABI` module. The audit inspected HTML script tags as well as JS files: no executable inline script or external JS script dependency remains. Existing JSON/JSON-LD data and HTML/CSS remain assets. The preserved HTML meta CSP uses `connect-src 'self'`, self scripts plus existing hash/CDN allowances where present, and the narrowly required `'wasm-unsafe-eval'`; the supplied meta policies were compared through identical HTML bytes. Four response headers are checked: `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, and `Permissions-Policy: geolocation=(), microphone=(), camera=()`. `WASM` responses are `application/wasm`; static `HEAD` returns no body. The browser `WASM` is 3,770,645 bytes, SHA-256 `606a461d762068a9cac5594a1e7a7f737726cac32b0df45f77ee948d655eb87b`.

The six runner `.mjs` files (`build-vercel`, `runtime-fixtures`, both verifiers, `probe-json`, `audit-artifacts`), their npm dependencies, the extracted original reference worker, and the local sink-guard service are build/verification tooling only. They are excluded from both source uploads and runtime outputs. Neither adapter evaluates original JS, uses a business-logic JS fallback, nor forks the shared generation business logic.

**Linux CI handoff and remaining qualification limits**

The primary owns CI. A clean `ubuntu-latest` x86-64 job needs the committed shared Rust inputs and original reference/case files for comparison, the explicitly built `rust/dist/site`, Rust 1.99.1 with `x86_64-unknown-linux-gnu` and `wasm32-unknown-unknown`, Node 22, `cargo-zigbuild` 0.24.1, native Zig 0.15.2, `worker-build` 0.9.0 and the SDK's wasm tool prerequisites. The platform runtime itself needs none of the reference JS or Node test dependencies. The official Linux Zig archive is `https://ziglang.org/download/0.15.2/zig-x86_64-linux-0.15.2.tar.xz`, official index SHA-256 `02aa270f183da276e5b5920b1dac44a63f1a49e55050ebde3aecc9eb82f93239`; keep it under the ignored runner `.tools/` directory and verify the hash before extracting. Node 22 `npm ci --prefix rust/research/platform-runner` installs the exact pinned build/verification dependencies.

After the two clean assembly commands above, run from `rust/research/platform-runner` on Linux:

```sh
env CARGO_BUILD_JOBS=4 KRDS_ZIG_BINARY="$PWD/.tools/zig-x86_64-linux-0.15.2/zig" node build-vercel.mjs ../../vercel/dist/project-final ../../vercel/dist/build-output-final
node verify-vercel.mjs ../../vercel/dist/build-output-final ../../vercel/evidence/linux-runtime.json --timeouts
```

The second command executes the **production ELF** directly with the official runtime, local-only mock environment and sinks; expected result is `passed: true`, 253 fixtures / 344 requests, 24 explicitly documented skips, 27 routing rows and zero failures. This invocation is ready for Linux CI but was not run on this Mac. Docker/Lima/Colima/`QEMU` were not available here. Hosted Vercel IPC/CDN routing, account/region enablement and function time/memory/bundle quotas remain unverified. Vercel product-document URLs returned a corporate block page with `HTTP` 200 on this network; the official npm builder, routing schema and Cargo runtime sources were accessible and inspected.

For a Linux Cloudflare build, run from `rust/cloudflare/dist/project-final`, then return to the runner:

```sh
env RUSTUP_TOOLCHAIN=1.99.1 CARGO_BUILD_JOBS=4 worker-build --release --locked
env -i PATH="$PATH" WRANGLER_SEND_METRICS=false RUSTUP_TOOLCHAIN=1.99.1 CARGO_BUILD_JOBS=4 node ../../../research/platform-runner/node_modules/wrangler/bin/wrangler.js deploy --dry-run --config wrangler.toml --outdir ../dry-run-output --outfile ../worker-upload.form
```

```sh
node verify-cloudflare.mjs ../../cloudflare/dist/project-final ../../cloudflare/evidence/linux-workerd-runtime.json --worker-root=../../cloudflare/dist/dry-run-output --timeouts
node audit-artifacts.mjs
```

The audit expects the byte-reproduced `project-repro` assemblies as well as the `project-final` inputs; generate those with the same two assembly commands and fresh `--out .../project-repro` paths. Expected Cloudflare full verifier result is `passed: true`, 253 fixtures / 344 requests, 24 explicit skips, 25 routing rows and zero failures. It checks actual Wrangler JS/`WASM` hashes in its output, root/generator/nested/prefix pages, both API paths and preflights, security headers, CSP bytes, `WASM MIME`, original-private path 404s, exact streaming/error events and authorization/JSON bytes. The audit checks current source closure, byte reproduction, multipart upload and the complete JS inventory. A nonzero command result or any `failures` entry should fail the job.

Reproducible owned Rust checks use `cargo +1.99.1 fmt --manifest-path <owned Cargo.toml> --check`, `cargo +1.99.1 clippy --manifest-path <owned Cargo.toml> --all-targets --locked -- -D warnings`, and `cargo +1.99.1 test --manifest-path <owned Cargo.toml> --locked` for all three crates; additionally run Cloudflare Clippy with `--target wasm32-unknown-unknown`. The actual `WASM` behavior tests are workerd execution, not native-only tests pretending to invoke Web APIs.

The staged source/manifests/report whitespace check passes. The all-file `git diff --check` reports captured log blank lines and original official-document/blocked-page whitespace; these evidence bytes are retained as received rather than rewriting the captured output.

Cloudflare account deployment, hosted asset JWT/upload, edge IP injection, hosted product limits and regional behavior remain unverified. The original origin allowlist is preserved: a new `*.vercel.app` or `*.workers.dev` frontend origin still receives 403 unless an independently approved configuration change adds it. Final browser rendering and the primary's final-site rebuild/integration remain primary-owned. These limits do not change the measured local build and runtime results above.
