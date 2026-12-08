# Compatibility rules

- User authorizes continuous full migration and verified activation between all units; scaffold bridges are temporary and final original runtime fallback is zero.
- Preserve every original product path including UI/editor/extension/offline/desktop/tooling; analyzer keep/blocked is a research flag, not permission to omit.
- Preserve exact Korean output, Unicode/emoji UTF-16 offsets and lengths, insertion order, score and JS rounding.
- Preserve original `HTTP` security/origin/rate-limit/path traversal/env precedence/errors; do not weaken handlers or fix semantics during the port.
- Preserve DOM, theme/storage/drawer/keyboard/focus/accessibility behavior; generated Web platform loader/host glue only may remain in JS.
- Record with local mock/sink and deterministic clock/random; never expose actual secrets or contact charged/production side effects.
- A diff/replay mismatch means fix Rust; do not edit recorded expected behavior, weaken assertions, add broad normalization or hardcode cases.
- No unsafe unless minimal isolated with `SAFETY` justification; return errors rather than panic where original errors.
- Only this workspace may be edited; original /Users/7457948/KRDS uncommitted changes and other workspaces remain untouched.
- Primary owns shared docs, app integration, production assets and CI; helpers own only their assigned rust directories and reports.
- Proof adapters depend on binding-free Rust libraries, never on another N-API cdylib: multiple module registration symbols can hide the adapter's native exports.
- Native server rate limits use only the TCP peer and ignore spoofable forwarded-IP headers; Vercel uses the last nonempty forwarded value and Cloudflare retains its original first-value/CF-IP precedence.
- `HTTP` headers carry Latin-1 bytes, not UTF-8. Preserve Fetch ByteString conversion, successful204/205 null bodies and post-headers abort stream errors; native `HTTP` retains its distinct empty-stream and inactivity-timeout behavior.
- Host-only jsonBomCount describes total BOM consumption: native1, recorded Node Fetch2, actual workerd1; bodyDecoded marks the one BOM already consumed by the transport, and metadata never comes from public JSON payloads.
- Route/preflight/Origin/rate checks precede body subscription. Never await a denied or static request body; count accepted requests once before body decoding and retain the original unbounded native size contract and JSON/`CORS` errors.
- JSON request nesting is not bounded by the Rust worker stack. Parse and dispose JsonNode containers iteratively, including malformed input and duplicate-key replacement; project only the scalar/sample shapes actually read by the original validation before constructing serde_json values.
- Native shell-facing output and filesystem paths retain OS bytes. Unrelated malformed environment values never abort collection; preserve Bash redirection splitting/globbing and the actual platform's filesystem error rather than writing a replacement-character path.
- All proof gates use the pinned toolchain and an explicit dedicated CARGO_TARGET_DIR. A passing direct Cargo test does not replace a failed gate; retain its diagnostics and rerun the unchanged gate in a clean private cache.

- SSE string concatenation preserves ECMAScript primitive conversion and conversion failures at the original per-event catch boundary, including array element failures; retain the accumulator, empty output and quality state when conversion fails.
- Native server and preview serve only a manifest-verified Rust site: verify exact asset hashes and inventory, permit only the generated binding and pinned bootstrap, and reject original scripts or inline executable attributes before opening a listener.

- Follow `ADR-007`: require all 33 original proof slots and 6239 records on actual Mac and Linux, selecting only the separately sealed unchanged-original 27-case Linux switch profile on Linux while preserving the immutable Mac corpus, all 26 returns and one error, exact permissions, provenance, assertions and deadlines without normalization or an accepted product difference.
- An explicit recording clock belongs to the comparison adapter; ordinary native tooling retains the original current `UTC` clock, and immutable expected records and historical false document-hash observations remain unchanged.
- Preserve each upstream revision as an immutable source and unchanged-test profile, and require every corresponding Rust product requirement; fd649013 adds the production Vercel Origin only to its Vercel and Cloudflare APIs, while native retains the original five fixed origins plus its conditional LAN origin.
