# Vercel preview build diagnosis

Deployment `8359466858` is bound to `7cc7c954c446cde6e444a82fa2c477a723870826` and `dpl_7RFosU1759VA3h31nf5qDAJ7xk45`.

The confirmed defect in that source is an incomplete generated Rust source inventory. The assembler copies `rust/server-rs/src/port.rs` but omits its required sibling `shared.rs` and `generation-data.json`. Both files exist in the original commit; they are lost when the deployment project is assembled.

The actual official builder, outer default builder and sealed Linux bootstrap in GitHub run `47910547115`, all at the same commit, retain this first internal compilation failure:

```text
cargo zigbuild --target x86_64-unknown-linux-gnu --bin generate --quiet --release
error: couldn't find file `rust/generation-core/src/../../server-rs/src/shared.rs`
   --> rust/generation-core/src/../../server-rs/src/port.rs:865:1
865 | pub mod shared;
error: could not compile `krds-generation-core` (lib) due to 1 previous error
```

The outer provider invokes `node bootstrap-loader.mjs ../..`; the root script invokes `node rust/default-build/bootstrap-loader.mjs .`. Both `verciel-build` and `vercel-build` are defined with identical commands at each entry. All eleven bootstrap input seals and the executable seal match the exact deployed commit. The ten pinned bootstrap preparation and verification commands succeed before the producer fails.

The existing reviewed correction adds only the two missing source inventory entries. Its exact current source still matches `17-final-source-delivery.json`. The retained eight assembly controls, complete locked dependency resolution, generated-source compilation and pipeline formatting/strict checks/build pass; those source checks do not establish a successful fresh Linux provider runtime or preview deployment.

The Vercel dashboard still redirects to the corporate web filter. GitHub exposes the failed deployment status and the inspection command but no private internal build stderr. Thus the compiler failure above is confirmed same-commit GitHub evidence and a deterministic defect in the deployed source; it is not claimed to be an observed first line of the external preview's Build Logs.

The original archive was reused, its full SHA256 and ZIP CRCs were checked, and exported command/stderr bytes match their original event seals. Implementation files, canonical inputs and the shared index were not changed. New diagnostic evidence is in `02-source-and-command-diagnosis.json`.
