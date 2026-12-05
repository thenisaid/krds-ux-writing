# Port map: rust-service-migration

5 of 118 units have a Rust port; no original changed since it was recorded.

## Ports

| Unit | Crate | In Rust | Kept in the original | Cases | Last diff | Original |
| --- | --- | --- | --- | ---: | ---: | --- |
| `api/` | `rust/api-rs` | `scenario` | - | 257 | 257/257 | unchanged |
| `api/shared/` | `rust/api-shared-rs` | `buildApiEndpoint`, `getAnthropicApiKey`, `readOptionalStringField`, `buildUserMessage`, `buildOntologyMessage` | - | 577 | 577/577 | unchanged |
| `functions/api/` | `rust/functions-rs` | `scenario` | - | 257 | 257/257 | unchanged |
| `rust/tools-reference/index.ts` | `rust/tools-rs` | `scenario` | - | 114 | 114/114 | unchanged |
| `server.js` | `rust/server-rs` | `nativeScenario` | - | 308 | 308/308 | unchanged |

## Whole app

| Glue | Runs |
| --- | --- |
| `rust/app/src/units/server.rs` | Rust only |

## Not ported yet

In the order `analyze` suggests.

| Unit | Status | Lines | Exports | Readiness |
| --- | --- | ---: | ---: | ---: |
| `rust/ci-ops-reference/` | ready | 106 | 3 | 73 |
| `rust/extension/characterization/icons/` | ready | 84 | 1 | 97 |
| `rust/extension/characterization/content/` | ready | 55 | 1 | 91 |
| `rust/ci-shell-reference/reference.mjs` | ready | 60 | 2 | 81 |
| `rust/native-support/reference/common.js` | ready | 47 | 4 | 89 |
| `rust/extension/characterization/popup/` | ready | 42 | 1 | 88 |
| `rust/web-product/characterization/generator/` | ready | 42 | 1 | 88 |
| `rust/web-product/characterization/lint/` | ready | 42 | 1 | 88 |
| `rust/domain-reference/make-inputs.mjs` | ready | 63 | 0 | 92 |
| `rust/web-product/tooling/` | ready | 72 | 0 | 92 |
| `rust/final-audit/` | ready | 75 | 0 | 85 |
| `rust/web-product/` | ready | 137 | 0 | 82 |
| `rust/config-reference/` | ready | 84 | 0 | 80 |
| `rust/ci-reference/prepare-inputs.mjs` | ready | 70 | 0 | 98 |
| `rust/ci-reference/prepare.mjs` | ready | 16 | 0 | 94 |
| `rust/web-product/host/` | ready | 2 | 0 | 98 |
| `rust/ci-reference/git-mock.cjs` | ready | 14 | 0 | 93 |
| `rust/extension/` | ready | 29 | 0 | 88 |
| `rust/native-support/reference/replay-owl-error-shadow.mjs` | blocked | 19 | 0 | 96 |
| `rust/ci-shell-reference/prepare.mjs` | ready | 37 | 0 | 97 |
| `rust/domain-reference/extract.mjs` | ready | 64 | 0 | 81 |
| `rust/domain-reference/extract/` | blocked | 241 | 0 | 78 |
| `rust/quality-reference/make-inputs.mjs` | ready | 29 | 0 | 96 |
| `rust/tools-reference/make-inputs.mjs` | ready | 34 | 0 | 96 |
| `rust/verification/product-final/scripts/` | ready | 104 | 0 | 69 |
| `rust/cli/reference/` | ready | 117 | 0 | 93 |
| `rust/native-support/reference/replay-owl-json-shadow.mjs` | blocked | 23 | 0 | 96 |
| `rust/tools-core/characterization/` | ready | 112 | 0 | 92 |
| `rust/web-product/tooling/characterization/offline/` | ready | 11 | 1 | 96 |
| `rust/web-product/tooling/characterization/release/` | ready | 11 | 1 | 96 |
| `rust/ci-reference/source-manual.js` | ready | 63 | 0 | 98 |
| `rust/quality-reference/replay-original.mjs` | ready | 13 | 0 | 94 |
| `rust/domain-reference/prepare-tests.mjs` | ready | 15 | 0 | 100 |
| `rust/verification/browser-final/common-attempt4/` | blocked | 21 | 0 | 73 |
| `rulepack-validator.js` | ready | 127 | 0 | 92 |
| `rust/native-support/reference/api-switch.js` | ready | 18 | 1 | 100 |
| `rust/verification/browser-final/common-attempt2/` | blocked | 16 | 0 | 73 |
| `rust/verification/browser-final/common-final-1/` | blocked | 18 | 0 | 73 |
| `rust/verification/browser-final/common-final-2/` | blocked | 18 | 0 | 73 |
| `rust/verification/browser-final/common-final-3/` | blocked | 17 | 0 | 73 |
| `rust/verification/browser-final/common-final-4/` | blocked | 18 | 0 | 73 |
| `rust/verification/browser-final/common-final-5-repeat/` | blocked | 18 | 0 | 73 |
| `rust/verification/browser-final/common-final-5/` | blocked | 18 | 0 | 73 |
| `rust/verification/browser-final/common/` | blocked | 16 | 0 | 73 |
| `rulepack-schema.js` | ready | 34 | 0 | 100 |
| `rust/characterization/` | blocked | 172 | 0 | 53 |
| `rust/native-support/reference/replay-shadow.mjs` | blocked | 47 | 0 | 94 |
| `rust/ci-reference/original-replay.mjs` | ready | 20 | 0 | 97 |
| `rust/web-product/characterization/` | blocked | 54 | 0 | 79 |
| `offline-app/` | ready | 193 | 0 | 96 |
| `rust/ci-reference/index.ts` | ready | 4 | 1 | 100 |
| `rust/quality-reference/replay-shadow.mjs` | ready | 12 | 0 | 95 |
| `rust/verification/browser-final/` | ready | 113 | 0 | 70 |
| `rust/ci-reference/source-comment.js` | ready | 68 | 0 | 92 |
| `dictionary/` | ready | 240 | 0 | 92 |
| `script.js` | ready | 238 | 0 | 84 |
| `rust/domain-reference/extract/source/scripts/` | ready | 231 | 8 | 80 |
| `rust/quality-reference/replay-process.mjs` | ready | 39 | 0 | 95 |
| `rust/research/platform-runner/audit-artifacts.mjs` | ready | 127 | 0 | 59 |
| `rust/web-product/characterization/offline/` | ready | 42 | 1 | 88 |
| `rust/ci-reference/reference.cjs` | blocked | 75 | 0 | 76 |
| `rust/domain-reference/replay-shadow.mjs` | blocked | 33 | 0 | 73 |
| `rust/desktop/` | ready | 23 | 0 | 100 |
| `rust/domain-reference/make-api.mjs` | ready | 19 | 0 | 99 |
| `rust/domain-reference/make-json-fixtures.mjs` | ready | 22 | 0 | 99 |
| `rust/ci-reference/lint-mock.cjs` | blocked | 14 | 0 | 99 |
| `rust/desktop/characterization/main/` | ready | 15 | 1 | 98 |
| `rust/domain-reference/run-tests.mjs` | ready | 6 | 0 | 100 |
| `rust/native-support/reference/api-chrome.js` | ready | 4 | 1 | 100 |
| `rust/native-support/reference/api-owl-errors.js` | ready | 4 | 1 | 100 |
| `rust/native-support/reference/api-owl-json.js` | ready | 4 | 1 | 100 |
| `rust/native-support/reference/api-owl.js` | ready | 4 | 1 | 100 |
| `rust/research/platform-runner/runtime-fixtures.mjs` | ready | 181 | 16 | 72 |
| `rust/web/host/` | ready | 2 | 0 | 100 |
| `archive.js` | ready | 307 | 0 | 75 |
| `rust/extension/host/` | blocked | 28 | 0 | 92 |
| `rust/native-support/reference/chrome-playwright.mjs` | ready | 45 | 0 | 88 |
| `shared/` | caution | 1041 | 0 | 49 |
| `rust/tools-reference/reference.cjs` | ready | 89 | 0 | 84 |
| `krds-lint.js` | blocked | 768 | 0 | 27 |
| `rust/research/platform-runner/probe-json.mjs` | ready | 32 | 0 | 86 |
| `offline-app/electron/main.js` | ready | 51 | 0 | 92 |
| `rust/quality-reference/reference.cjs` | ready | 25 | 0 | 97 |
| `rust/research/platform-runner/verify-cloudflare.mjs` | ready | 173 | 0 | 60 |
| `rust/cli-reference/api.js` | ready | 11 | 1 | 99 |
| `rust/pipeline/references/` | ready | 380 | 6 | 67 |
| `krds-extension/` | ready | 610 | 0 | 66 |
| `offline-app/electron/preload.js` | ready | 1 | 0 | 100 |
| `rust/deep-json-reference/reference.mjs` | ready | 10 | 1 | 97 |
| `rust/ci-shell-reference/index.ts` | ready | 2 | 1 | 98 |
| `rust/quality-reference/index.ts` | ready | 6 | 1 | 97 |
| `rust/cli-reference/make-inputs.mjs` | ready | 4 | 0 | 96 |
| `rust/desktop/evidence/` | caution | 244 | 2 | 51 |
| `rust/research/platform-runner/build-vercel.mjs` | ready | 108 | 1 | 62 |
| `rust/research/platform-runner/verify-vercel.mjs` | blocked | 217 | 0 | 43 |
| `rust/verification/desktop/reference/probe.cjs` | blocked | 32 | 0 | 84 |
| `rust/web-common/characterization/browser/` | caution | 771 | 2 | 44 |
| `jargon-dictionary.js` | ready | 1656 | 0 | 63 |
| `rust/domain-reference/api.js` | caution | 919 | 7 | 15 |
| `rust/domain-reference/extract/source/` | ready | 1656 | 0 | 63 |
| `rust/reference-cloudflare/source.mjs` | ready | 392 | 1 | 57 |
| `rust/extension/evidence/` | caution | 366 | 3 | 40 |
| `rust/reference-edge/source.mjs` | ready | 409 | 1 | 56 |
| `rust/web-product/characterization/browser/` | caution | 3 | 1 | 16 |
| `generator/` | caution | 1101 | 0 | 47 |
| `lint-ui.js` | caution | 1019 | 0 | 42 |
| `rust/web-common/characterization/` | blocked | 891 | 0 | 0 |
| `rust/domain-reference/original-factories.js` | caution | 905 | 3 | 6 |
| `rust/reference-native/source.mjs` | caution | 883 | 1 | 42 |
| `rust/web-common/characterization/reference/` | caution | 16205 | 71 | 0 |
| `scripts/` | caution | 1767 | 50 | 0 |
| `rust/web-product/evidence/` | caution | 732 | 6 | 17 |
| `krds-extension/lib/` | blocked | 2424 | 0 | 0 |

24 of these units have no port on purpose (24 blocked, 0 kept in the original), so 89 units are left to port:

- `rust/native-support/reference/replay-owl-error-shadow.mjs`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/domain-reference/extract/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/native-support/reference/replay-owl-json-shadow.mjs`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/verification/browser-final/common-attempt4/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/verification/browser-final/common-attempt2/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/verification/browser-final/common-final-1/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/verification/browser-final/common-final-2/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/verification/browser-final/common-final-3/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/verification/browser-final/common-final-4/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/verification/browser-final/common-final-5-repeat/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/verification/browser-final/common-final-5/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/verification/browser-final/common/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/characterization/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/native-support/reference/replay-shadow.mjs`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/web-product/characterization/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/ci-reference/reference.cjs`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/domain-reference/replay-shadow.mjs`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/ci-reference/lint-mock.cjs`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/extension/host/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `krds-lint.js`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/research/platform-runner/verify-vercel.mjs`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/verification/desktop/reference/probe.cjs`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `rust/web-common/characterization/`: blocked, Uses dynamic code (eval, new Function or computed imports)
- `krds-extension/lib/`: blocked, Uses dynamic code (eval, new Function or computed imports)

Regenerate with `rust-anything map --write`. Commit this file: when the original changes upstream, the next map marks every port whose recording it outdated.
