# Decisions

## ADR-001: Scope and continuous authorization
Status: accepted (2026-12-05)
Context: user explicitly requests the entire service in Rust and uninterrupted analyze→record→port→diff→gate→replay until completion; dispatched task explicitly releases earlier read-only restriction.
Decision: implement all native/server/API/CLI/authored DOM behavior, extension and offline/desktop paths. Temporary bridges use scaffold end state; final original runtime fallback is zero. Continue between units/waves and activate verified paths without asking again. Only actual semantic decisions not answered by code go to coordinator.
Consequences: skill default plan/first-unit/wave/enable permission pauses are already authorized; production deployment/merge/traffic/original retirement remain coordinator final actions.

## ADR-002: Exact compatibility
Status: accepted (2026-12-05)
Decision: preserve URLs, flags, Korean messages, `HTTP` status/header/body semantics, ordered outputs, UTF-16 positions, score/rounding, env/config/storage formats, themes/drawers/focus/accessibility and existing DOM/CSS. Do not hide differences with wildcard/normalization/tolerance changes. Deterministic clocks/random and local mock/sinks characterize outbound effects without secrets or paid requests.

## ADR-003: Native plus `WASM` architecture
Status: accepted (2026-12-05)
Context: `HTTP` server plus Edge/Cloudflare generation endpoints, Node CLI, shared domain, static GitHub Pages, MV3 extension, offline Electron.
Decision: Axum 0.8/Tower Tokio native server, shared Rust domain/CLI, wasm-bindgen/web-sys with target web for unchanged DOM. HTML/CSS/JSON/image assets preserved. Generated wasm-bindgen JS and minimal Web platform/extension loader adapters only; no authored product business logic JS fallback. Domain and common/product DOM are separate crates, joined in rust/web.
Sources: research/platform.md; Axum https://docs.rs/axum/0.8.*/axum/; https://wasm-bindgen.github.io/wasm-bindgen/reference/deployment.html.

## ADR-004: Platform validation and deployment boundaries
Status: accepted (2026-12-05)
Context: official vercel_runtime 2.4.1 supports Axum 0.8, official @vercel/rust builder exists; product-doc/tenant limits not confirmed. Prior Vercel diagnosis path absent in this worker environment and not treated as present cause.
Decision: build official Vercel Rust adapter and static `WASM` output locally; same Rust Router also supports native runtime without Node. Preserve static GitHub Pages paths. Cloudflare-specific former handler contract covered by local adapter; investigate current native Rust deployment support before claiming target delivery. Tauri/Wry replaces minimal Electron shell; platform checks/builds and unavailable cross-platform checks documented honestly.
Sources: https://github.com/vercel/vercel/tree/main/packages/rust; https://docs.rs/vercel_runtime/2.4.1/; https://v2.tauri.app/concept/architecture/; https://developer.chrome.com/docs/extensions/reference/manifest/content-security-policy.

## ADR-005: Parallel ownership
Status: accepted (2026-12-05)
Decision: at most 3 Orca helpers, same dedicated workspace; domain, common UI and product UI own disjoint rust subdirectories. Primary owns app/tooling/docs/routing/build/integration and validates helper evidence. Helpers do not edit original or shared map/glossary/Cargo workspace files, run front-door/wire/lift, or open PRs.

## ADR-006: Verify native product asset roots
Status: accepted (2026-12-06)
Context: the migration's `KRDS_ASSET_ROOT` override accepted the original source directory and exposed its executable page scripts. The native server and preview share that selection boundary.
Decision: validate explicit and default roots before opening a listener. Require the emitted `rust-assets.json` schema, complete file inventory, byte lengths and hashes, permitted generated binding, pinned bootstrap and rewritten page entry points. Reject symlink payloads and original executable scripts or inline attributes. Package construction and official source assembly use the same validation.
Consequences: an original source directory cannot be a production asset root. The shared reference runtime and immutable characterization cases retain their original static-path contracts. The release audit continues to reproduce generated bindings from the retained raw `WASM` inputs.

## ADR-007: Original host profiles and complete proof matrices
Status: accepted (2026-12-07)
Context: the unchanged original shell and Rust both create Linux symlinks with mode `0777`; the immutable Mac corpus records `0755`. The coordinator chose paired host profiles within the user's authorization to continue the full migration. In the current resume context, a separate `role=user` message quotes the paired-profile proposal and answers `네`; no receipt ID or exact timestamp is exposed to this worker. This confirms the validation method while retaining the Mac corpus and every existing assertion; it permits no product difference or existing recording edit.
Decision: preserve all 33 original proof corpora and 6239 records. Require the complete suite on actual Mac and actual Linux. Select the switch proof by the execution OS; only Linux uses the separately sealed 27-input Linux corpus, derived from two identical unchanged-original captures. Retain all 26 successful cases and the original `E2BIG` error. Verify original sources, ordered arguments, raw streams, file bytes, modes and metadata before selection. Missing inputs, changed provenance or a wrong host fail.
Consequences: no expectation edits, permission normalization or accepted product differences. Independent failed checks retain their exit status, logs and artifacts; later independent checks still run. Linux app lift, Windows and Mac GUI packaging, platform runtimes and the existing 20-second GUI deadline remain required.
Sources: native-support/host-profiles/origins.json; native-support/host-profiles/validation/primary-profile-seal.json; pipeline/proofs/original-inventory.json.

