# Independent audit evidence

This directory belongs only to the dispatched review. Product source, existing implementations, CI, original/reference recordings and release bundles were read-only. Compiled probes and empty temporary fixtures under `target/` are ignored.

- `consumed-inputs.jsonl` is the timestamped SHA-256 ledger; `consumed-inputs.json` groups every path/version. `inputs/<sha256>` contains content-addressed text copies. Binary files are hashed, not committed.
- `base-integrity-{initial,final}.json` compares all original Git-base bytes. `recording-integrity-{initial,final}.json` independently checks corpus metadata/FNV/full hashes and original prefixes. `artifact-state-{initial,final}.json` names the inspected working artifacts.
- `coverage-map.json` maps all 50 original programs, 30 pages and five workflows to actual target symbols/files, retaining the eight inline handlers. It establishes source presence and delivery boundaries, not universal equivalence.
- `saved-validation-results.json`, `validation-summary.json` and `platform-count-check.json` summarize actual saved gates/diffs/replays. Successive runs overlap; do not add their totals as distinct cases. Historical failures stay visible.
- The generation replay logs record fresh offline/locked production tests in the owned target directory. Body-order before/after files retain unchanged observations across the primary's fix.
- `json-fix-follow-up.json` / `.log` and `byte-fix-follow-up.json` / `.log` are separate fresh-release checks after the primary's fixes. They preserve the earlier observations. The latter also records the remaining used-byte summary-path divergence; fixtures under `target/byte-follow-up-fixtures` are single-use.
- `release-evidence-follow-up.json` independently checks the active macOS release's 101 declared files plus manifest, file modes, 127 immutable fixture hashes, 412 build-source versions and actual saved validation counts. Its initial blanket source-drift wording was corrected after the full hash comparison found no drift. It is not final browser/platform/hosting acceptance.
- `browser-evidence-follow-up.json` distinguishes the passing synchronized five-state radar comparison from the remaining index class difference and older failed logs. `deep-json-follow-up-gates.json` retains the new 80-case passing facade gate and the separately failing server/API proof gate attempts; `server-proof-follow-up-check.json` records a fresh passing pinned-toolchain all-target check.
- `argv-observations.json` and `environment-observations.json` compare actual native entry points with original operations using owned, empty fixtures and constructed environments. Existing fixture directories are single-use and intentionally not overwritten.
- `json-observations-final.json` compares the actual original handler's JSON/agency validation branches to the optimized Rust host on a 2 MiB worker stack. `json-observations.json`/`.log` are the initial harness setup diagnostic and are not the original baseline. No service was started. The original harness controls Origin/rate helpers, uses the real original object predicate and JSON.parse, and stops before any unmodeled branch.
- `graft-review.json` / `graft-binding-scan.json` record structural queries and their genuine call-resolution limits. CLI guidance was obtained from Orca 1.4.288; no upgrade was performed.

To build the in-memory JSON qualification case with installed tools (current fixed source returns 400; the earlier abort is retained in the before observations):

```sh
env CARGO_TARGET_DIR=rust/final-audit/target cargo +1.99.1 build --offline --locked --release --manifest-path rust/final-audit/probes/Cargo.toml --bin json-input
python3 -c 'import sys; sys.stdout.write("{\"padding\":" + "["*8192 + "null" + "]"*8192 + "}")' | rust/final-audit/target/release/json-input
```

Feed the same payload to `node rust/final-audit/body-json-original.cjs` to inspect the original's 400 response. Use an explicit secret-free environment. These are finite probes, not a load test or a production listener.

To rerun the binding-free immutable generation replay without producing product files:

```sh
env CARGO_TARGET_DIR=rust/final-audit/target cargo +1.99.1 test --offline --locked --manifest-path rust/generation-core/Cargo.toml --test json_records
```

Audit scripts write only here. Rechecks should use new output names and preserve existing original observations. Do not run record, gate mutation, build assembly, wire/lift or deployment as part of this review.
