# Native support migration evidence

Verified on the named local workspace on 2026-12-05–06: macOS arm64, Rust/Cargo 1.99.1, rust-anything 5.0.2 and CPython 3.15.2 (SipHash13). Status: DONE_WITH_CONCERNS. The Python JSON and full original Playwright verification gaps from the previous report are closed: five proof gates pass 467/467 cases, 446 OWL process fixtures match the release CLI, and the full unchanged original Chrome process matches native Rust in 12/12 pairs plus a final executable recheck. Remaining comparison boundaries are stated below.

The three original tools have native Rust implementations and a standalone executable. Native execution does not launch Node, Python, Bash, awk, grep, cp or mv. The Chrome verifier launches the installed headed Chromium and uses Rust `HTTP`/WebSocket CDP calls; its DOM expressions are browser interaction glue. Original scripts, process facades, Python adapters, generated `NAPI` bindings and shadows are characterization artifacts.

## Integration and invocation

The stable adapter is exported both from native_support::port and the crate root:

~~~rust
pub fn run_tool(
    name: &str,
    args: &[String],
    root: &std::path::Path,
) -> Result<(String, String, i32), String>
~~~

The tuple is stdout, stderr and exit status. The executable writes these channels separately and exits with that status; adapter/transport errors print to stderr and exit 1. Accepted names include full original paths because dispatch uses the final path segment:

| Original path | Short command | Native implementation |
|---|---|---|
| scripts/export-owl.py | export-owl | [owl.rs](native-support/src/owl.rs), [port.rs](native-support/src/port.rs) |
| scripts/switch-ai-mode.sh | switch-ai-mode | [switch.rs](native-support/src/switch.rs) |
| krds-extension/scripts/verify-real-chrome.py | verify-real-chrome | [chrome.rs](native-support/src/chrome.rs) |

The original filename forms ending in .py or .sh also work. The original OWL and Chrome tools ignore argv; this remains true after selecting the tool. The switch tool uses its first argument, defaults to local, ignores later arguments, and preserves invalid-mode output and exit 1.

The primary can add this dependency from rust/app without using any proof crate:

~~~toml
[dependencies]
native-support = { path = "../native-support" }
~~~

~~~sh
cargo build --manifest-path rust/native-support/Cargo.toml --release --locked
rust/native-support/target/release/krds-native-support --root /absolute/project-root export-owl
rust/native-support/target/release/krds-native-support --root /absolute/fixture-root switch-ai-mode local
rust/native-support/target/release/krds-native-support --root /absolute/fixture-root switch-ai-mode cloud
rust/native-support/target/release/krds-native-support --root /absolute/project-root verify-real-chrome
~~~

`ROOT` contains jargon-dictionary.json and agency-issues.json for OWL; outputs remain `ROOT`/krds-ontology.owl and `ROOT`/ontology-report.json. The switch tool operates on `ROOT`/.env and `ROOT`/.env.cloud-backup. Its usage/error labels retain `ROOT`/scripts/switch-ai-mode.sh. No original executable script needs to exist at runtime.

The Chrome adapter uses `ROOT`/rust/extension/dist, or `ROOT` itself when `ROOT` contains manifest.json. It retains the original URL http://127.0.0.1:8300/lint.html and the 30-second deadline. KRDS_CHROMIUM_EXECUTABLE selects an installed extension-capable Chromium; the local discovery path also finds the existing Playwright Chromium cache. KRDS_CHROME_EVIDENCE optionally writes measurements, a screenshot, browser metadata and context observations; KRDS_CDP_TRACE optionally records protocol traffic. These settings require no Node runtime.

For the local packaged Rust site, the owned read-only server can be run separately:

~~~sh
cargo run --manifest-path rust/native-support/Cargo.toml --locked --example fixture_server
~~~

It serves rust/dist/site on loopback port 8300 with `WASM MIME` types. The server is an example, outside the production tool dispatcher. The public ChromeOptions and verify_with_options adapter also allow a caller to select an explicit local URL, executable, extension, deadline and evidence directory.

## Recorded behavior and final gates

Claims were already present in the shared MAP; shared docs and integration were left to the primary. The final loop built each proof, ran exact diff and bench, generated and actually executed shadow/new modes, and passed gate. No key-order ignoring, wildcards, output normalization, float tolerance or known-diff exemption was used.

| Proof | Recorded cases | Exact diff | Final gate | Rust replay tests |
|---|---:|---:|---:|---:|
| [OWL](native-support/proof/owl-rs/followup-gate.log) | 67 | 67/67 | passed | 1 |
| [Switch](native-support/proof/switch-rs/followup-gate.log) | 27 | 27/27 | passed | 1 |
| [Chrome checks](native-support/proof/chrome-rs/followup-gate.log) | 15 | 15/15 | passed | 1 |
| [OWL Python json](native-support/proof/owl-json-rs/gate.log) | 350 | 350/350 | passed | 1 |
| [OWL serializer errors](native-support/proof/owl-error-rs/gate.log) | 8 | 8/8 | passed | 1 |

Each proof delegates to actual computations in the shared native library and its replay test compares original recordings. Native [release cargo test](native-support/evidence/followup-native-tests-complete.log) independently passes 16 integration tests: eight CDP tests, four actual-process replay loops, three strict facade replay loops and one full-driver error presentation test. The four process loops execute the real release CLI on 88 baseline OWL records, 350 Python JSON records, eight serializer error records and the switch scenarios. The library/main harnesses contain no additional unit tests; the 16 tests are under tests/.

Final generated shadow comparisons are 67 OWL, 26 switch, 15 Chrome, 350 Python JSON and eight serializer errors, with zero mismatches; all 467 cases also pass in new mode. The switch set includes one E2BIG launcher throw. The generated shadow skips its native comparison when the original throws, so [replay-shadow.mjs](native-support/reference/replay-shadow.mjs) performs a supplemental actual native call and compares the exact error message. This yields 27/27 switch comparisons and 467/467 native comparisons overall. The actual native process test separately requires OS `error 7` and verifies that no .env was created for that oversized argv. The [json](native-support/proof/owl-json-rs/shadow-replay.json) and [error](native-support/proof/owl-error-rs/shadow-replay.json) shadow logs require every comparison to execute.

All final native fmt, Clippy with --all-targets --locked -- -D warnings, tests and --locked release build pass. See [fmt](native-support/evidence/followup-fmt-complete.log), [Clippy](native-support/evidence/followup-clippy-complete.log), [release tests](native-support/evidence/followup-native-tests-complete.log) and [release build](native-support/evidence/followup-release-build-complete.log). All six Cargo.lock files are retained, with independent proof workspaces. The original three gate logs, 88 process records, 109 facade cases, original source assertions and previous input audit remain byte-identical to commit 076c08d2825624136b1446fb6e18de685110c432; [followup-baseline.json](native-support/evidence/followup-baseline.json) retains their recording hashes.

The native library denies unsafe code except one narrowly scoped Darwin temporary-directory query. Its two libc::confstr calls have `SAFETY` comments and a justified expect attribute: the installed BSD mktemp ignores `TMPDIR` and uses Darwin's user temp directory. Each temporary `NAPI` proof has three justified unsafe binding/wire operations; those bindings are not the native production adapter.

## OWL and process evidence

[Actual release replay](native-support/evidence/followup-owl-process-release-replay.json) again matches 88/88 original process records, including raw stdout, stderr, exit, file presence and exact XML/JSON bytes. Each original process record was repeated twice with identical results. The full public dataset contains 283 dictionary entries and 820 agency issues; generated output preserves the original six classes, five object properties, four datatype properties, three principles, three agencies and the actual instance/link counts.

Recordings include Korean, emoji, long replacements sliced by Python code points, Unicode slugs, duplicate/repeated categories, missing and invalid fields, JSON diagnostics, XML escaping and illegal XML tokens, sequential input-read failures, output failures and CR/`CRLF`/LF reading. Additional actual process cases cover invalid UTF-8, second-input failures and invalid hash-seed values. Files are written in the original OWL-then-report order, including partial-write/error behavior.

KRDS_OWL_NOW supplies an explicit fixed naive ISO datetime for characterization; the original sees the same clock through reference-only sitecustomize. Normal execution uses the local native clock with Python-style microseconds. `PYTHONHASHSEED` is explicit in every deterministic record. Seeds 0, 1, 42 and 4294967295 and insertion-set sizes through 400 are covered. Rust reproduces CPython hashing and insertion-only set table iteration rather than sorting categories. Unspecified/random seeds use process-local OS randomness.

The added [350 raw process records](native-support/reference/owl-json-processes.jsonl) and [eight error records](native-support/reference/owl-error-processes.jsonl) are separate from the unchanged 88. Every added original invocation was repeated twice identically with clock 2026-12-05T12:34:56.123456 and an explicit seed. The 350 records contain 210 successful processes and 140 error processes; errors are full channel/status/file comparisons, including failures after successful parsing. The release tests replay all 358 added records through the actual native executable, bringing OWL process coverage to 446/446.

The raw loader now uses [pydata.rs](native-support/src/pydata.rs), a private Python value model. It retains NaN/Infinity and overflowing float literals, arbitrary integers, negative zero, integer versus float spelling, booleans, ordered keys and Python numeric equality/hash behavior. Strings retain code points including lone surrogates; valid JSON surrogate pairs combine as Python does. Python repr uses the owned [Unicode 17 printable table](native-support/assets/python-printable.json). Ignored non-scalar strings/keys are accepted, while observable encoding failures occur at the original operation with the exact surrogate position and full traceback. Values are computed without lossy conversion through serde_json.

Fixtures cover constants and malformed spellings, Unicode values and keys, duplicate/escaped keys and dictionary repr order, floating notation/subnormals/infinities, integers beyond i64, the 4300-digit default and `PYTHONINTMAXSTRDIGITS` limits/startup diagnostics. Array/object/mixed nesting spans the former serde_json boundary and actual CPython behavior. This installed CPython accepts unused arrays and objects nested 100,000 levels, and replacement repr through 10,000 levels; the native parser, repr and destruction are iterative. Deep non-string banned values still produce the source TypeError. [Depth source evidence](native-support/evidence/owl-json-depth-record.log) records those outcomes rather than assuming a 1000-level recursion limit.

Exact output snapshots include preserved preexisting files, XML-before-report writes, report-directory failure after the new OWL file is written, OWL-directory failure, and parse/serializer/surrogate failures before output writes. The separate eight cases preserve ElementTree's six list/dict exception contexts for &, < and > with Korean, emoji and surrogates, plus category subscripting failures for string/list entries containing cat. [Source error recording](native-support/evidence/owl-error-source-record.log) and the release replay compare the authored exception, complete source frame, stdout and unchanged file state. No expected recording was revised to absorb a mismatch.

The independent [Python source coverage report](native-support/evidence/owl-python-coverage.json) reaches 171/171 executable original lines and checks 67 exact reference replays. This is statement coverage, not branch coverage or proof for every possible JSON value.

## Switch behavior and process evidence

The 27 proof scenarios contain 42 argv steps, including the single pre-launch E2BIG failure. The native actual-process loop checks stdout/stderr bytes, exit, file bytes, modes, symlink targets and backups. It covers default/local/cloud modes, repeated switching, existing/absent backups, duplicate and `CRLF` lines, comments, empty and binary/NUL-containing files, directory destinations, symlinks, same-file copy rejection and original awk/grep behavior.

[Thirteen additional release process comparisons](native-support/evidence/followup-switch-env-diff.json) again match 13/13 original records. They exercise unreadable/write-only env files, readonly backups/directories/roots, absent env creation failures, `TMPDIR` variants and umask 077. Snapshot descriptors are opened before chmod, so reading recorded file bytes does not change the process-visible permission state.

The original [switch source suite](../tests/switch-ai-mode-script.test.js) passes seven tests against its byte-identical reference copy and the same seven against the release Rust executable: [14/14 tests](native-support/evidence/followup-source-tests-final.log). Only fixture roots and process-runner plumbing change; assertion lines are checked unchanged. All env fixture values are dummy data. No production .env, backup, actual credential or paid service was read, printed or modified by this verification.

## Headed Chromium and failure checks

The full unchanged original verify-real-chrome.py now runs with official Python Playwright 1.65.0 and greenlet 3.5.6 installed into the ignored owned reference/playwright-env. [Pinned requirements](native-support/reference/playwright-requirements.txt) and the [successful official wheel install log](native-support/evidence/playwright-install-1.65.0.log) identify the driver. No global runtime/browser was upgraded. The native CDP verifier and original Python process both load the actual unpacked Rust extension into headed Chromium revision 1254, Chrome/158.0.8127.18, navigate to the packaged Rust lint page, click the sample button and physically click a mark. No legacy extension business logic is injected.

The [12-pair full process comparison](native-support/evidence/chrome-followup-verified-full-python-pairs.json) matches raw stdout, stderr and status in all cases: real extension success, optimized Python, real site without the extension, six authored assertion failure scenarios, two missing-locator timeouts and refused local navigation. The [latest release recheck](native-support/evidence/chrome-followup-current-full-python-pair.json) supplies another exact successful original/native pair after the final OWL changes. All five original explicit checks pass on the real `WASM` extension.

Both the full original Python process and native Rust process produced:

~~~json
{
  "backdrop_present_before_sample": true,
  "live_region_after_sample": "KRDS 원칙 위반 16건 발견",
  "mark_count_after_sample": 11,
  "popover_visible_after_click": true,
  "popover_text": "문제: 과도한 수식\n행정어/금지어: \"귀하의 소득 및 재산 현황을 검토한 결과, 지원 대상에 해당되지 않음을 알려드립니다\"\n대안: 지원 대상이 아닙니다. 소득 기준을 초과했습니다."
}
~~~

Both printed `PASS`: 실제 확장 로딩 기준 종단간 검증 통과, with exit 0 and empty stderr. The paired runs consume frozen copies of the packaged rust/dist/site and rust/extension/dist under reference/runs/full-python-chrome, and assert their input hashes unchanged. The [consumed artifact manifest](native-support/evidence/chrome-followup-consumed-artifacts.json) contains every site file, all 12 extension files, the original script, Chromium and guard launcher hashes. The final one-pair manifest identifies the current release executable; the earlier 12-pair executable differs only because OWL code subsequently changed.

| Consumed input | SHA256 |
|---|---|
| Site lint.html | c98472c180e95e44fe609609f1ffe9d4a6c02650f2e9e92d431db5a6da7beacd |
| Site wasm/krds_web_bg.wasm | 606a461d762068a9cac5594a1e7a7f737726cac32b0df45f77ee948d655eb87b |
| Extension pkg/krds_extension_bg.wasm | c4c074aa644851ea91c09eb529800100f52d1c13ce93d47f48f1adb02fa746eb |
| Final krds-native-support executable | e72b5ae9e3db0c44506cbe78f2686988011d1a9dd64ea246321848753fd7c5d9 |

The original five `FAIL` diagnostics and their order are preserved. Full pinned-driver stderr is also exact for a missing sample button, missing .sr-only and refused navigation, including the original 30-second locator deadline. Native operations determine the error and its message; static source-frame assets supply compatible presentation without executing Python. [Three error recordings](native-support/reference/chrome-driver-errors.jsonl) and a Rust test independently compare that presentation. Driver tracebacks and authored `FAIL` output are separate fields in the full process evidence.

The native and earlier [reference context observations](native-support/evidence/chrome-playwright/context-defaults.json) both show 1280×720 viewport/screen, focused document, light media, no reduced motion/forced colors/high contrast, ko-KR navigator language and ko Intl locale. Playwright 1.65.0 emulates light media and focus while retaining the OS locale when no locale is supplied; the native path reproduces those defaults. The [current native context](native-support/evidence/chrome-followup-current-success-native/context-defaults.json) retains those observations.

The [native full-page screenshot](native-support/evidence/chrome-native-final/headed-extension.jpg) and [reference viewport screenshot](native-support/evidence/chrome-playwright/headed-playwright.jpg) were opened and visually inspected; their shared viewport shows the same light Korean page and popover. Screenshot dimensions differ because the native evidence capture is full-page; screenshots are supplemental evidence, not an output-equality oracle. The original tool produces no screenshot.

The project's gstack browse path was used first with an isolated owned state file: [follow-up gstack log](native-support/evidence/gstack-followup.log) and [viewed screenshot](native-support/evidence/gstack-followup.png). That log includes a 404 resource response. Actual extension validation comes from the headed process pairs. A native guard launcher routes background non-loopback attempts into an owned rejecting proxy, bypasses loopback, restricts DNS and disables `QUIC`; [rejected request lines](native-support/evidence/chrome-followup-rejected-requests.log) show no forwarding. No production service or external data was contacted by these browser checks.

Eight loopback `HTTP`/WebSocket tests require failures for invalid JSON, missing result, CDP error, closed connection, absent response, handshake timeout and remote endpoint, and verify that unsolicited events cannot replace the matching response. The preserved 15 original check-tail cases cover all five failures, their message order, missing/empty values and Python TypeErrors. The full original/native pairs additionally exercise actual failure and timeout processes with the real browser and local fixture pages.

## Measured benchmarks

These are the final rust-anything bench measurements, in milliseconds per facade call:

| Facade | Original subprocess facade | Rust in-process `NAPI` | Ratio |
|---|---:|---:|---:|
| OWL, 67 cases | 49.6266 | 0.887323 | 55.93× |
| Switch, 27 cases | 105.0626 | 4.59061 | 22.89× |
| Chrome assertion tail, 15 cases | 37.3378 | 0.005710 | 6539.14× |
| OWL Python JSON, 350 cases | 132.5099 | 13.0903 | 10.12× |
| OWL serializer errors, 8 cases | 253.4434 | 16.1658 | 15.68× |

The [OWL](native-support/proof/owl-rs/followup-bench.json), [switch](native-support/proof/switch-rs/followup-bench.json), [Chrome](native-support/proof/chrome-rs/followup-bench.json), [json](native-support/proof/owl-json-rs/bench.json) and [error](native-support/proof/owl-error-rs/bench.json) files contain measured nanoseconds from local runs with --min-ms 20. These ratios include original subprocess startup and, for process facades, fixture filesystem costs; the Rust side calls actual native computations through `NAPI`. They are not isolated algorithm or standalone CLI startup benchmarks. Chrome launch, navigation and extension interaction are outside its assertion-tail benchmark; the full headed pair timings are retained as process evidence, without a browser speedup claim.

## Analyzer and genuine verification limits

The installed [Python analyzer](native-support/evidence/analyze-python.json) reports zero exports/zero bridgeable symbols for both top-level Python scripts and misclassifies their process shape as a library. It flags OWL as blocked despite its actual standard-library computations. Shell is unsupported. Consequently the [TS/JS process facades](native-support/evidence/analyze-facades.json) were bridged in scaffold mode and recorded against byte-identical originals, with actual native process tests and original source checks supplying the missing proof. The tool's facade line-coverage/size metrics are not coverage/size measurements of the entire Rust library or original Python/shell application.

The original Python driver is now installed and its full process is compared. Three recorded driver-error contexts have exact pinned-driver frame presentation. Eight bounded native CDP tests cover protocol failures. Third-party Python/Playwright traceback bytes for protocol, strict-locator, mark-click and browser-launch failures have not been compared; the adapter supplies native diagnostics outside its three recorded frame contexts. The earlier Node action-sequence and Python-tail evidence remains preserved, while the new full unchanged Python process closes its original dependency limitation.

Python-only JSON constants, lone surrogates, arbitrary integers, numeric/string/key behavior and extreme nesting are now characterized and computed by the native Python value model. Finite suites establish the recorded paths: unrecorded value combinations, nesting beyond 100,000 and other CPython versions remain outside the comparison. In particular, the observed CPython 3.15 deep-input behavior is not a claim about earlier Python recursion limits.

Validation is for the named macOS machine, its installed Bash/BSD utilities, CPython and Chromium build. Other operating systems, utility variants and Chromium versions have not been validated; executable discovery outside the local cache needs KRDS_CHROMIUM_EXECUTABLE. File snapshots prove contents/types/modes/targets, not equivalence of nondeterministic filesystem timestamps.

The [follow-up input audit](native-support/evidence/followup-input-audit-complete.json) and [details](native-support/evidence/followup-input-audit-details.json) verify all three product scripts and both public data files unchanged, all five reference copies byte-identical, five passing gates and six lockfiles. The previous input audit and baseline recordings/gates are preserved. No original product file, shared Rust doc, root manifest, integration crate, CI file or another worker directory was edited. The primary still owns app routing, packaging/lift, the final website rebuild and a final-input browser rerun after changing the consumed site or extension bundle. [Owned teardown](native-support/evidence/followup-teardown.json) confirms ports 8300 and 63537 closed and the isolated gstack state removed; no owned-profile Chromium main process remains. Only owned native-support files and this report are committed.

## Reproduce on the named workspace

The following commands use the owned recorded fixtures and current release executable. Python and Node here run reference verification only; cargo test replays the native implementation without either runtime.

~~~sh
cd /Users/7457948/orca/workspaces/KRDS/rust-service-migration
cargo fmt --manifest-path rust/native-support/Cargo.toml --check
cargo clippy --manifest-path rust/native-support/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path rust/native-support/Cargo.toml --release --locked
cargo build --manifest-path rust/native-support/Cargo.toml --release --locked
python3 rust/native-support/reference/replay-processes.py rust/native-support/target/release/krds-native-support
python3 rust/native-support/reference/process-switch-env.py rust/native-support/target/release/krds-native-support
python3 rust/native-support/reference/audit-inputs.py
KRDS_NATIVE_BINARY=/Users/7457948/orca/workspaces/KRDS/rust-service-migration/rust/native-support/target/release/krds-native-support npx --no-install vitest run --config rust/native-support/reference/vitest.config.mjs
node rust/native-support/reference/replay-shadow.mjs owl rust/native-support/proof/owl-rs/shadow-followup.ts
node rust/native-support/reference/replay-shadow.mjs switch rust/native-support/proof/switch-rs/shadow-followup.ts
node rust/native-support/reference/replay-shadow.mjs chrome rust/native-support/proof/chrome-rs/shadow/native-chrome-proof.shadow.ts
node rust/native-support/reference/replay-owl-json-shadow.mjs
node rust/native-support/reference/replay-owl-error-shadow.mjs
~~~

The five proof directories are proof/owl-rs, proof/switch-rs, proof/chrome-rs, proof/owl-json-rs and proof/owl-error-rs under native-support. Each supports rust-anything build, diff --json, bench --min-ms 20 --json and gate. Keep process replay/bench/shadow/gate operations for a unit sequential because they reset the same owned fixture roots. Python source recording preparers are retained for provenance; replay consumes the immutable existing records rather than regenerating expected behavior.

For the archived headed pair, build the owned fixture_server, guarded_chromium and reject_proxy examples with cargo build --manifest-path rust/native-support/Cargo.toml --release --locked --examples. Start target/release/examples/reject_proxy with an owned log path; it prints its allocated loopback address. Set KRDS_REJECT_PROXY to that address and run reference/playwright-env/bin/python reference/current-full-chrome.py from native-support. This harness starts and stops its own server on port 8300, refuses an occupied port, runs both complete original/native processes and asserts frozen artifact hashes unchanged. reference/verified-full-chrome.py repeats the 12-pair matrix on the same frozen inputs. The official package pins and owned cache symlink to the native guard launcher are retained in the ignored environment; installation is reference-only. Stop only that reject proxy after the run. The primary must supply freshly rebuilt website/extension inputs for any later final-bundle comparison.
