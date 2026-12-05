// Test-only source capture. These bytes are never copied into product packages.
import fs from 'node:fs';
const root = new URL('../../', import.meta.url);
const read = (path) => fs.readFileSync(new URL(path, root), 'utf8');
const sources = {
  generator: read('generator/app.js'),
  theme: read('generator/theme-toggle.js'),
  lint: read('lint-ui.js'),
  offline: read('offline-app/app.js'),
  popup: read('krds-extension/popup.js'),
  content: read('krds-extension/content.js'),
  pageHook: read('krds-extension/page-hook.js'),
  jargon: read('jargon-dictionary.js'),
  engine: read('krds-lint.js'),
  schema: read('rulepack-schema.js'),
  validator: read('rulepack-validator.js'),
  markdown: read('rust/web-product/characterization/browser/markdown-it.js'),
  purify: read('rust/web-product/characterization/browser/dompurify.js'),
  generatorHtml: read('generator/index.html'),
  lintHtml: read('lint.html'),
  offlineHtml: read('offline-app/index.html'),
  popupHtml: read('krds-extension/popup.html'),
};
fs.writeFileSync(new URL('./characterization/browser/reference.js', import.meta.url),
  '// Reference only: baseline authored sources and pinned third-party libraries.\n' +
  'export function installReferenceSources() { window.__krdsReferenceSources = ' + JSON.stringify(sources) + '; }\n');
