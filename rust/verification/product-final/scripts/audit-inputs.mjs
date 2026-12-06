// Verification infrastructure only. No release source or immutable expectation is changed.
import assert from 'node:assert/strict';
import { readFile, readdir, stat, mkdir, writeFile } from 'node:fs/promises';
import { resolve, dirname, join, relative } from 'node:path';
import { createHash } from 'node:crypto';

const owner = resolve(import.meta.dirname, '..');
const root = resolve(owner, '../../..');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
await mkdir(join(owner, 'evidence'), { recursive: true });
await mkdir(join(owner, 'inputs'), { recursive: true });

async function inventory(base, prefix = '') {
  const files = [];
  for (const name of (await readdir(join(base, prefix))).sort()) {
    const path = prefix + name;
    if ((await stat(join(base, path))).isDirectory()) files.push(...await inventory(base, path + '/'));
    else {
      const bytes = await readFile(join(base, path));
      files.push({ path, bytes: bytes.length, sha256: sha(bytes) });
    }
  }
  return files;
}

const sourcePaths = [
  'rust/RULES.md', 'rust/web-product/tests/browser.rs', 'rust/web-product/tests/host.js',
  'rust/web-product/characterization/browser/reference.js', 'rust/web-product/prepare-browser-reference.mjs',
  'rust/web-product-report.md', 'rust/extension/tests/packaged.mjs', 'rust/extension/tests/browser.rs',
  'rust/native-support/src/chrome.rs', 'rust/native-support/src/lib.rs',
];
const sources = [];
for (const path of sourcePaths) {
  const bytes = await readFile(join(root, path));
  sources.push({ path, bytes: bytes.length, sha256: sha(bytes) });
}
const referenceBytes = await readFile(join(root, sourcePaths[3]));
const referenceText = referenceBytes.toString('utf8');
const marker = 'window.__krdsReferenceSources = ';
const start = referenceText.indexOf(marker);
assert.ok(start >= 0, 'Original captured sources marker missing');
const reference = JSON.parse(referenceText.slice(start + marker.length, referenceText.lastIndexOf('; }')));
await writeFile(join(owner, 'inputs/reference-sources.json'), JSON.stringify(reference));
const mapping = {
  generator: 'generator/app.js', theme: 'generator/theme-toggle.js', lint: 'lint-ui.js',
  offline: 'offline-app/app.js', popup: 'krds-extension/popup.js', content: 'krds-extension/content.js',
  pageHook: 'krds-extension/page-hook.js', jargon: 'jargon-dictionary.js', engine: 'krds-lint.js',
  schema: 'rulepack-schema.js', validator: 'rulepack-validator.js',
  generatorHtml: 'generator/index.html', lintHtml: 'lint.html', offlineHtml: 'offline-app/index.html',
  popupHtml: 'krds-extension/popup.html',
  markdown: 'rust/web-product/characterization/browser/markdown-it.js',
  purify: 'rust/web-product/characterization/browser/dompurify.js',
};
const referenceMatches = [];
for (const [key, path] of Object.entries(mapping)) {
  const current = await readFile(join(root, path));
  const captured = Buffer.from(reference[key], 'utf8');
  referenceMatches.push({ key, path, currentSha256: sha(current), capturedSha256: sha(captured), matches: current.equals(captured) });
}

const artifacts = {};
for (const path of ['rust/dist/browser-final-compiled', 'rust/dist/browser-final-initial', 'rust/web-product/offline-dist', 'rust/extension/dist']) {
  artifacts[path] = await inventory(join(root, path));
}
const initial = new Map(artifacts['rust/dist/browser-final-initial'].map(x => [x.path, x]));
const compiled = new Map(artifacts['rust/dist/browser-final-compiled'].map(x => [x.path, x]));
const differences = [];
for (const path of [...new Set([...initial.keys(), ...compiled.keys()])].sort()) {
  const a = initial.get(path), b = compiled.get(path);
  if (a?.sha256 !== b?.sha256) differences.push({ path, initial: a || null, compiled: b || null });
}
const served = [];
for (const [path, file] of [
  ['/generator/', 'generator/index.html'], ['/lint.html', 'lint.html'],
  ['/wasm/boot.js', 'wasm/boot.js'], ['/wasm/krds_web.js', 'wasm/krds_web.js'], ['/wasm/krds_web_bg.wasm', 'wasm/krds_web_bg.wasm'],
]) {
  const response = await fetch('http://127.0.0.1:41835' + path, { redirect: 'manual' });
  const bytes = Buffer.from(await response.arrayBuffer());
  const disk = await readFile(join(root, 'rust/dist/browser-final-compiled', file));
  served.push({ url: 'http://127.0.0.1:41835' + path, status: response.status, headers: Object.fromEntries(response.headers), bytes: bytes.length, sha256: sha(bytes), diskSha256: sha(disk), matches: bytes.equals(disk) });
  await mkdir(dirname(join(owner, 'inputs/served', file)), { recursive: true });
  await writeFile(join(owner, 'inputs/served', file), bytes);
}
const scripts = {};
for (const [label, html] of [
  ['original-generator', reference.generatorHtml], ['original-lint', reference.lintHtml],
  ['original-offline', reference.offlineHtml],
  ['compiled-generator', await readFile(join(root, 'rust/dist/browser-final-compiled/generator/index.html'), 'utf8')],
  ['compiled-lint', await readFile(join(root, 'rust/dist/browser-final-compiled/lint.html'), 'utf8')],
]) {
  scripts[label] = [...html.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script\s*>/gi)].map(m => ({
    attributes: m[1], inlineBytes: Buffer.byteLength(m[2]), inlineSha256: sha(Buffer.from(m[2])),
  }));
}
const hostText = await readFile(join(root, 'rust/web-product/tests/host.js'), 'utf8');
// Keep the existing Web-platform sinks byte-for-byte in the extraction. Exclude
// reference-page injection and the setApiRoot dispatcher override, neither of
// which is allowed for verification of the real combined initializer.
const hostPrefix = hostText.slice(0, hostText.indexOf('function inject(win, source)'))
  .replace(/^export /gm, '')
  .replace(/^function setApiRoot\(root\) \{[^\n]*\}\n/m, '');
const host = '(function(){\n' + hostPrefix + '\nwindow.__productFinalHost={resetMocks,queueResponse,setMockFlags,stateJson,fileInput,sleep};resetMocks();\n})();\n';
await writeFile(join(owner, 'inputs/host-sinks.js'), host);
const report = {
  schema: 'krds/product-final-inputs@1', root, sources, referenceMatches, artifacts,
  initialCompiledDifferences: differences,
  identicalWebAssembly: initial.get('wasm/krds_web_bg.wasm')?.sha256 === compiled.get('wasm/krds_web_bg.wasm')?.sha256,
  served, scripts,
  hostExtraction: { source: 'rust/web-product/tests/host.js', sourceSha256: sha(Buffer.from(hostText)), extractedSha256: sha(Buffer.from(host)), excludes: ['originalSnapshot and original Markdown injection', 'setApiRoot product-dispatcher override'], productInitializerReplaced: false },
};
await writeFile(join(owner, 'evidence/input-audit.json'), JSON.stringify(report, null, 2) + '\n');
console.log(JSON.stringify({ report: relative(root, join(owner, 'evidence/input-audit.json')), sourceMatches: referenceMatches.filter(x => x.matches).length, sourceTotal: referenceMatches.length, identicalWebAssembly: report.identicalWebAssembly, fileDifferences: differences.length, servedMatches: served.filter(x => x.matches).length, servedTotal: served.length }));
