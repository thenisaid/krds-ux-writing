# Lossless validation inputs

Four independently sealed native archives now preserve the lint-blocking reference and error inputs. Their 61 files and three link targets contain 875,713 original payload bytes; 48 deterministic gzip objects occupy 244,559 bytes. Raw comparison inputs are restored at their exact old paths only in private validation source views.

The supplied integration audit attributed 931 new errors to the first seven archived paths and 113 to the next 19. This includes the 916-error principles copy and the nul-bearing detail input that failed the existing linter closed. Eleven later assigned audit captures are sealed separately. Fixture encoding changes no lint selection or delta policy, ignore markers, case records, assertions, expected outputs or product algorithms.

| Archive under fixture-assets | Entries | Files | Directories | Links | Raw bytes | Gzip objects | Gzip bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `bundle` | 58 | 31 | 24 | 3 | 569124 | 25 | 165825 |
| `supplemental/v1/bundle` | 39 | 19 | 20 | 0 | 235260 | 18 | 62993 |
| `supplemental/v3/bundle` | 4 | 2 | 2 | 0 | 13183 | 2 | 5755 |
| `supplemental/v4/bundle` | 14 | 9 | 5 | 0 | 58146 | 3 | 9986 |

The original report's `raw_bytes` includes 569,094 file bytes and 30 link-target bytes. Consumers must sum file and link-target lengths; that original field remains 569124. Each manifest records exact repository-relative path bytes as base64, readable Unicode where possible, kind, permission bits, byte length and sha256. Symlink targets retain their original bytes.

The manifest seals, in table order, are:

```text
6c79a2fc50c7af2e824e062c7d4460e26b4da1cce8f1ccf96db62406adcf56b8
2748973d0c32bd0aea5c907d142160994b510ac187d3b0c63ea6b75ed706bbc4
bb906d39b8effe6706aa82cb07ce9eadc703fcb8d47a95e7d6dcb7775ea9c581
d5a09cebe317d35fc38c448e35f21968fe494afa639640b04f9b7813fdacbaff
```

The first archive includes the complete 29-entry CLI seed plus its input root, extractor read fixtures, copied principles source, binary detail input and seven original project documentation copies. V1 adds the 19 paths named in its `selection.json`, including the unchanged compile-time `tools/tests/fixtures/raw-env-summary.md` input. V3 preserves the two final integration-audit captures. V4 preserves all nine base-document comparisons under the three original audit-output directories, including their 0444 file modes. Their bytes equal the three original document objects already in the first archive. Operational outputs and current reports remain outside reference-only archives.

## Native setup and API

Run from the repository root:

```sh
bash rust/fixture-assets/check.sh
python3 rust/fixture-assets/audit.py supplement-after
python3 rust/fixture-assets/audit.py integration-after
python3 rust/fixture-assets/audit.py lint-base-after
```

The check script pins Cargo 1.99.1, uses `rust/fixture-assets/target/native-check` and runs formatting, strict clippy, ten native integration tests, embedded-object validation and both immutable-record checks. Python supplies an independent standard-library byte comparison; native staging and tests require no Python or original application runtime.

For a fresh, exclusively owned complete private source view that already exists:

```sh
env -i PATH='' rust/fixture-assets/target/native-check/debug/krds-fixture-assets materialize --root /absolute/private/source-view
env -i PATH='' rust/fixture-assets/target/native-check/debug/krds-fixture-assets verify --root /absolute/private/source-view
env -i PATH='' rust/fixture-assets/target/native-check/debug/krds-fixture-assets immutable --root /absolute/private/source-view
env -i PATH='' rust/fixture-assets/target/native-check/debug/krds-fixture-assets immutable-supplement --root /absolute/private/source-view
```

The binary embeds every manifest and object. It needs no original runtime, archive utility, network or original raw files. `check` validates embedded data without writing. `inspect`, `inspect-supplement`, `inspect-integration-audit` and `inspect-lint-base` print their respective manifests.

The Rust library exposes `materialize(root)` and `verify(root)` returning `CompleteVerification`: its `original`, `supplemental`, `integration_audit` and `lint_base` members retain independent `Verification` records. `embedded_archive`, `supplemental_archive`, `integration_audit_archive` and `lint_base_archive` expose each sealed archive separately.

CLI materialize/verify stdout preserves every original top-level field and adds `supplemental`, `integration_audit` and `lint_base`, each using `krds/fixture-verification@1`. The exact complete JSON is retained in `supplemental/v4/validation/decoded-after.json` under `materialized`. The original 70-record `immutable` output remains unchanged. `immutable-supplement` uses V2 metadata, schema `krds/immutable-supplemental-records@2`, two records and seal `3306e04423c7c7aad22082db7dd0bd74ad84afc66f4f8c094083cd471b59d48b`.

Materialization validates all compressed and decoded digests and globally preflights all four archives before any writes. It rejects duplicate or traversing paths, confines operations to directory capabilities, opens parents without following links and refuses existing files or links even when their bytes agree. Existing directories merge only with identical metadata. It also rejects additions to another archive's closed fixture tree before writing. Loop and dangling fixture links remain data and are never followed.

## Pipeline staging and counter qualification

Build current pipeline code before staging:

```sh
cargo +1.99.1 build --locked --manifest-path rust/pipeline/Cargo.toml --bin krds-pipeline --target-dir /absolute/isolated/pipeline-target
/absolute/isolated/pipeline-target/debug/krds-pipeline stage --source "$PWD" --out /absolute/new-validation-run
```

The pipeline builds the native materializer with the locked toolchain and verifies each report against its independently consumed manifest, counts, bytes and seal. Materialize and verify must finish before Cargo compiles test include files, gate discovery or process replay. Apply this API to the complete current source view; the separate clean 231-file base reference-test view remains separate.

V2 metadata qualifies the primary's authorized counter-input correction. The unchanged blank recording remains 350 bytes with digest `5853d54cbe768b770e4f286147d368586a80cb00b0be5f0b9607b2299792014b`. Its original assertion remains exact. Primary corrected its input counters to blank and added a separate 355-byte zero-counter recording, digest `c62c8cd1cfe21d80735e8e6f92dadcd52e264687ad479ec9a6301d686482cf5b`.

The original 2981-byte test source is retained exactly under `supplemental/v1/source-assertions/raw_argv.rs`. `supplemental/v2/authorized-setup-transition.json` seals the old and current records and proves that every original source and assertion byte reconstructs from the authorized 4211-byte current source. It cites primary's unchanged `verification/ci-summary-counter-boundaries/report.json`, which records original 8/8 and native 4/4 exact matches.

Fresh final pipeline staging passes and retains all four sealed archive reports plus both immutable-record reports in `supplemental/v4/validation/pipeline-staging`. Before compiling the staged tools crate, `tools-compile-inputs.json` verifies the current test source, zero asset and exact restored 350-byte Markdown include. All four current tools `raw_argv` tests pass with the dedicated `target/native-tools-check` cache; `tools-raw-argv.log` retains the actual compilation and results.

## Proof and gate status

The original `bundle`, 70-file immutable snapshot and all original `validation` evidence remain byte-for-byte unchanged. The 70 records include all 33 `cases.jsonl` files and their 6,239 cases; their consumed seal remains `461c24a89e3bba84883a26618b516d91baace0910c762584482511b93fb96dc0`. The existing 42-case CLI process record and 24 tool process records remain unchanged. The root principles source still has digest `cf6d39036ceff8c80f15dcc6a1a2fe39c1e9e7cb8e0eeb977a6aa5565b09f707`.

Before/after evidence under each supplemental version compares source bytes, digests, paths and permissions with a fresh native extraction. V3 and V4 removal occurred only after an exact private reconstruction; their retirement records list only explicitly assigned raw paths. Deterministic recapture proofs preserve every manifest, seal and gzip byte. V4 verification additionally checks the original, V1, V2 and V3 evidence and all prior report fields.

Formatting, strict clippy and all ten native tests pass. The materializer test clears its environment and uses an empty executable search path. The initial closed-tree collision test failure remains in `supplemental/v4/validation/initial-closed-tree-test.log`; the missing cross-archive check was fixed and the full suite passes. Earlier raw-name and clippy failures remain in the original validation evidence.

The staged whitespace review passes for source and other content. Four captured Cargo logs retain their original EOF blank lines; `supplemental/v4/validation/whitespace-review.json` records the full-check diagnostics and exact preserved log digests. No captured output byte or CI policy was changed to satisfy that formatting check.

An initial fresh staging attempt stopped at a pipeline report check after native extraction succeeded. Its command records and sealed stdout remain in `supplemental/v2/validation/failed-staging`. The current pipeline checks both file and link-target bytes against the manifest. The earlier published CLI-seed regeneration is retained in V1's incident and retirement records: all 30 entries matched the original archive before retirement. Pipeline preflights recorded working directories before path-bound tests so relocated local views cannot seed the published source.

Retained extractor gate logs report 216/216 pure cases and 24/24 filesystem cases; the retained CLI bridge gate reports 43/43. These are prior gate proof. Fresh full gates and delivered process replay remain pipeline qualification work. On an ephemeral Linux runner, the exclusively created complete view uses `/Users/7457948/orca/workspaces/KRDS/rust-service-migration` to satisfy immutable absolute-path guards. Local Mac path-bound suites remain explicitly unqualified. This report establishes fixture preservation and does not establish overall migration completion.

This Mac filesystem rejects malformed filename bytes with the original illegal-byte-sequence error. The native test compares that result and rejects replacement-character filenames; supporting filesystems must reconstruct exact bytes. Linux fixes physical symlink modes at 0777, while the original Mac links record 0755. The manifest retains 0755 and native verification reports that physical limitation explicitly. File and directory modes, paths, targets and contents remain strict.

## Remaining paths and publication

`supplemental/v2/validation/remaining-audited-lint-paths.tsv` retains the 41 prospective findings outside the original and V1 archive coverage; `audit-coverage.json` seals its supplied audit and table. These are historical audit findings for the other owners, not fresh lint verdicts. The formerly listed raw suffixes, research captures and summary include are now encoded. The three pipeline reference snapshots are absent from the current published source and remain pipeline-owned. Primary separately preserves the ontology context as its compile resource.

Primary replaced the broad `/rust/**/fixture-*/` ignore with the two actual temporary CI-reference directories so archive sources and supplementary immutable evidence enter normal Git selection. This worker changed no ignore or lint policy and excludes every `target` path from its commit. Any generated-output ignore for `/rust/tools-core/fixtures/real/root/` remains a primary decision. Published comparisons run in private views so generated prose cannot return to the committed tree.
