`rust-anything 5.0.2 bridge . krds-lint.js --force --kind wasm --end-state scaffold --name domain-original-lint --out rust/domain-original-lint`
failed with exit 2: `error: unit krds-lint.js exports no functions; bridge a unit with an exported function API`.
The baseline analyzer reports zero exports for the UMD linter, schema, validator and dictionary; the computed JSON require also marks the linter blocked as dynamic code.
`extract.mjs` copies the exact three factory bodies from the originals, without changing their statements, into a characterization-only module under this directory.
`api.js` supplies named exports for those actual implementations, including the custom dictionary constructor path and data-only dictionary.
The original product files are never edited. This module is never included in the Rust application runtime.
Tool gates on these explicit exports will be supplemented by native Rust fixture replays, unchanged source-suite assertions, CLI process comparisons, and `WASM` checks; a zero-case gate would not establish a port.
