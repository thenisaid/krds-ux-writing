# Native asset-root verification

The native server and preview now reject an original source directory before starting a listener. Explicit and default roots pass shared `krds_package::verify_site`: emitted schema and zero-fallback counters, complete regular-file inventory, lengths and hashes, fixed binding/bootstrap paths, exact bootstrap bytes, required pages and rewritten script entry points. Original executable files, inline executable attributes and symlink payloads are rejected. Package construction and official source assembly use the same validator. The shared comparison `Runtime` and immutable recordings remain unchanged.

The initial finding and probe remain under `final-integration-audit/final-source-review/`. The corrected [in-memory reproduction](verification/sealed-site/asset-probe.stdout) accepts the pinned Rust site, returns404 for `/generator/app.js` and `/krds-lint.js`, returns200 for its rewritten index and rejects the workspace root with zero listeners or upstream calls. Actual delivered binaries reject all four [startup cases](verification/sealed-site/delivered-startup.json): server/preview with an explicit original root and an unverified sibling default root containing a genuine manifest.

| Verification | Result |
| --- | --- |
| Package tests including new manifest/markup failures |9/9 |
| Host body-order, settings, transport and root tests |14/14 |
| Unchanged platform manifest/routing tests |5/5 |
| Package, host, app and platform formatting/strict checks |Pass |
| Vercel native strict check and assembled source build |Pass |
| Both official target source assemblies |Pass |
| Source-build and delivered empty-`PATH` `HTTP` replay |41/41 each |
| Delivered internal/public pinned audits |103/101 payloads; zero violations |

Internal manifest: `2c0dc142b3a817cecd90d664a19176731fc7c7f6196a89fc00a5f7f4874b5c79`. Public manifest: `c1bdd2af28a0db127f167ee9549a2f0edfa1b3fee21d23b23e332478b3884031`. The delivered auditor runs with empty `PATH` and includes the manifest in104/102 inspected-file counts. [Source pins](verification/sealed-site/source-ready.json) and per-command records retain actual stdout/stderr. Vercel assembly copies the dependency and bootstrap include. Checked source trees remain byte-identical under the existing ignored `target/` directory, with original commands preserved.

[Payload continuity](verification/sealed-site/payload-continuity.json) proves all web, offline and extension bytes and modes match the previously tested final products. Only `build-info.json`, `krds-server`, `krds-preview` and `krds-release` changed. Existing SSE19/19, offline36/36, MV3 28/28 and full-browser qualifications therefore refer to identical consumed assets; historical raw results and failures were not altered. The release audit separately reproduces bindings from retained raw `WASM` inputs.

Both empty-`PATH` replays pass with the old switch set to `original`. Removed fallback telemetry remains `null`. Automated app lift, final committed-tree lint, actual Linux interpreter-free/platform execution, Windows/macOS final packaging and hosting qualification remain whole-service work. The new rule was appended to `RULES.md`; original source-audit predicates and prior false results remain preserved.
