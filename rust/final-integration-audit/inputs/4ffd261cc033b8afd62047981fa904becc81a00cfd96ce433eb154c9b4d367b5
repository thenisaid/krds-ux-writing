// WebAssembly bootstrap only. Static byte data avoids fetch, including file://.
// All product behavior, including rulepack validation and linting, is Rust.
const krdsOfflineBytes = Uint8Array.from(atob(KRDS_OFFLINE_WASM_BYTES), ch => ch.charCodeAt(0));
krdsOfflineWasm({ module_or_path: krdsOfflineBytes }).then(() => krdsOfflineWasm.init());
