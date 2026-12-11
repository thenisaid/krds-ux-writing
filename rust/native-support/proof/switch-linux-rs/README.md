# Original Linux switch proof

This temporary proof uses the unchanged original `switchAi` facade and the separately sealed Linux corpus. All 27 function arguments and their order match the existing Mac corpus; the original `E2BIG` error remains included. The source fingerprint is inherited from the verified unchanged facade, and the Linux case hash is computed from the original Linux capture. No new coverage claim is invented.

Production callers use `native_support` directly. The proof preserves Linux kernel argv limits at the temporary launcher boundary and returns an error before execution on any other host. Its native tests retain every original result assertion. [The host profile documentation](../../host-profiles/%52%45%41%44%4D%45.md) describes custody and mandatory complete platform gates.

Run this proof only through the complete pipeline in an exclusive Linux source view at the original recorded path. Its passing 27-case result supplements the corresponding full 33-unit and 6239-record verification; it is insufficient by itself to qualify the migration.
