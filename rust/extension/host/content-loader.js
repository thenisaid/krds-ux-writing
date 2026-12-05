// Chrome's classic content-script entry loads the Rust WebAssembly module.
(async function () {
  const module = await import(chrome.runtime.getURL('pkg/krds_extension.js'));
  await module.default({ module_or_path: chrome.runtime.getURL('pkg/krds_extension_bg.wasm') });
  module.init_content();
})();
