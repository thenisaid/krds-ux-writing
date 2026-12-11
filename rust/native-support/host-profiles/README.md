# Original host process profiles

The existing macOS switch corpus remains unchanged. The Linux counterpart contains the same 27 ordered function arguments, with 26 successful returns and the original `argv-too-large` launch error. Its expected values come exclusively from two identical executions of the unchanged original on Linux. The original and repeated observations retain stdout, stderr, exit status, signals, file bytes and OS permission modes.

[origins.json](origins.json) seals the source paths, source bytes and permissions, both corpus hashes, recording metadata, the original raw capture and its source staging. Initial custody checks also verified the retained published archive and the original script against the base Git blob before adding the counterpart. The published archive remains at [the original hosted evidence](../../pipeline/evidence/hosted-originals-20261207/index.json).

| Input | SHA256 |
| --- | --- |
| Unchanged macOS corpus | `b2c4c68373ef842492cc148251dcbe6f5d8d64ea1e5d31a6171f45cbf1c7d5eb` |
| Original Linux capture | `94ee56496e2f4d789b7385a2a1f13a59651d6d5ba96ceb8233f788d993f50804` |
| Linux corpus | `67f5ae3ef6e75c06d76cc266c490141136dff82b9eff6db03efbf51b57c678fa` |
| Provenance manifest | `e5992ebb8836a77f610eb464c15cba53de7d8469e5ab420d3508f3c205fd4c26` |

`krds_host_profiles::select(source_root, std::env::consts::OS)` validates both corpora and their source custody before choosing the actual host. Missing inputs, changed bytes or permissions, redirects through symlinks, unsupported hosts and a requested host different from the execution OS fail. Object order is compared through serialized bytes. `verify(source_root)` returns the custody receipt without executing a product or constructing an expectation from Rust output.

The native process test uses the selected corpus and retains every existing stdout, stderr, exit, file-byte, file-mode and launch-error assertion. The separate Linux proof calls the same production library, preserves the general Linux kernel argument budget and refuses other hosts. The profile library is a development dependency of the product crate.

The complete gate matrix remains mandatory on real macOS and Linux hosts. macOS executes all 33 original units and 6239 records. Linux executes the corresponding complete matrix, using the 27-case Linux counterpart only for the switch execution slot. Additional profile integrity checks do not replace these gates. Execute path-bound tests in an exclusive private source view; the live original workspace must never be overwritten or used to reconstruct retired raw fixtures.

Local validation passes nine integrity tests, strict native profile Clippy and Linux-target proof Clippy. Local compilation is distinct from an actual Linux process run and from the required complete hosted gates. The retained hosted run at `01c8ed8` directly matches both original Linux repetitions and native execution for all 27 cases, with zero raw byte differences; its earlier full job still fails against the unchanged Mac mode corpus. These historical results are retained independently of later qualification.
