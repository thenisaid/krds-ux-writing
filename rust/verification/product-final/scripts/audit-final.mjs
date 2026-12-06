// Read-only artifact audit. Outputs stay in this worker's evidence directory.
import assert from 'node:assert/strict';
import { readFile, readdir, stat, writeFile } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { createHash } from 'node:crypto';

const owner = resolve(import.meta.dirname, '..'), root = resolve(owner, '../../..');
const packageRoot = resolve(process.env.PRODUCT_FINAL_PACKAGE || join(root, 'rust/dist/final-internal'));
const origin = process.env.PRODUCT_FINAL_PREVIEW || 'http://127.0.0.1:41839';
assert.match(origin, /^http:\/\/127\.0\.0\.1:[1-9][0-9]*$/);
const output = process.env.PRODUCT_FINAL_AUDIT || 'final-anchor-initial';
assert.match(output, /^[a-z0-9-]+$/);
const expectedManifest = process.env.PRODUCT_FINAL_MANIFEST_SHA || 'b6501dc006715fe0f95f4178a6b9d436bf6f102f4db090d2f60729ef2903aaa2';
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const initial = JSON.parse(await readFile(join(owner, 'evidence/input-audit.json'), 'utf8'));
const manifestBytes = await readFile(join(packageRoot, 'release-manifest.json'));
const manifest = JSON.parse(manifestBytes), manifestSha256 = sha(manifestBytes);
const buildBytes = await readFile(join(packageRoot, 'build-info.json'));
const build = JSON.parse(buildBytes);

async function inventory(base, prefix = '') {
  const files = [];
  for (const name of (await readdir(join(base, prefix))).sort()) {
    const path = prefix + name, info = await stat(join(base, path));
    if (info.isDirectory()) files.push(...await inventory(base, path + '/'));
    else {
      const bytes = await readFile(join(base, path));
      files.push({ path, bytes: bytes.length, sha256: sha(bytes), mode: info.mode & 0o777 });
    }
  }
  return files;
}

const files = await inventory(packageRoot), byPath = new Map(files.map(file => [file.path, file]));
const manifestDifferences = [];
for (const expected of manifest.files) {
  const actual = byPath.get(expected.path);
  if (!actual || ['bytes', 'sha256', 'mode'].some(key => actual[key] !== expected[key])) manifestDifferences.push({ expected, actual });
}
const extras = files.filter(file => file.path !== 'release-manifest.json' && !manifest.files.some(expected => expected.path === file.path));
const sources = [];
for (const expected of initial.sources) {
  const bytes = await readFile(join(root, expected.path));
  sources.push({ path: expected.path, bytes: bytes.length, sha256: sha(bytes), unchanged: sha(bytes) === expected.sha256 });
}
const referenceMatches = [];
for (const before of initial.referenceMatches) {
  const bytes = await readFile(join(root, before.path));
  referenceMatches.push({ ...before, currentSha256: sha(bytes), matches: sha(bytes) === before.capturedSha256 });
}
const served = [];
for (const [path, file, mime] of [
  ['/generator/', 'site/generator/index.html', 'text/html'],
  ['/lint.html', 'site/lint.html', 'text/html'],
  ['/wasm/boot.js', 'site/wasm/boot.js', 'javascript'],
  ['/wasm/krds_web.js', 'site/wasm/krds_web.js', 'javascript'],
  ['/wasm/krds_web_bg.wasm', 'site/wasm/krds_web_bg.wasm', 'application/wasm'],
]) {
  const response = await fetch(origin + path, { redirect: 'manual' }), bytes = Buffer.from(await response.arrayBuffer());
  const expected = byPath.get(file);
  served.push({ url: origin + path, file, status: response.status, headers: Object.fromEntries(response.headers), bytes: bytes.length, sha256: sha(bytes),
    matchesPackage: response.status === 200 && sha(bytes) === expected.sha256, mimeMatches: (response.headers.get('content-type') || '').includes(mime) });
}
const runtimeJavaScript = [], wasm = [];
for (const file of files.filter(file => /^(?:site|offline|extension)\//.test(file.path))) {
  if (/\.(?:js|mjs|cjs)$/.test(file.path)) {
    const text = await readFile(join(packageRoot, file.path), 'utf8');
    runtimeJavaScript.push({ ...file, manifestRole: manifest.files.find(item => item.path === file.path)?.role,
      manifestReason: manifest.files.find(item => item.path === file.path)?.reason,
      executionNeedles: [...text.matchAll(/\beval\s*\(|new\s+Function\s*\(|\brequire\s*\(|\bprocess\./g)].map(match => ({ index: match.index, match: match[0] })) });
  }
  if (file.path.endsWith('.wasm')) {
    const module = new WebAssembly.Module(await readFile(join(packageRoot, file.path)));
    wasm.push({ ...file, imports: WebAssembly.Module.imports(module), exports: WebAssembly.Module.exports(module) });
  }
}
const bytesScript = await readFile(join(packageRoot, 'offline/dist/offline-wasm-bytes.js'), 'utf8');
const encoded = bytesScript.match(/KRDS_OFFLINE_WASM_BYTES\s*=\s*['"]([A-Za-z0-9+/=]+)['"]/);
assert.ok(encoded, 'Missing embedded offline WASM literal');
const embeddedBytes = Buffer.from(encoded[1], 'base64');
const offlineWasm = byPath.get('offline/dist/krds_web_product_bg.wasm');
const offlineEmbedded = { bytes: embeddedBytes.length, sha256: sha(embeddedBytes), matchesWasm: sha(embeddedBytes) === offlineWasm.sha256 && embeddedBytes.length === offlineWasm.bytes };
const scriptSources = {};
for (const path of ['site/generator/index.html', 'site/lint.html', 'offline/index.html', 'extension/popup.html']) {
  const html = await readFile(join(packageRoot, path), 'utf8');
  scriptSources[path] = { scripts: [...html.matchAll(/<script\b[^>]*>/gi)].map(match => match[0]),
    csp: html.match(/<meta[^>]*http-equiv="Content-Security-Policy"[^>]*>/i)?.[0] || null };
}
const report = {
  schema: 'krds/product-final-anchored-inputs@1', packageRoot, origin, expectedManifest, manifestSha256, manifestMatchesAnchor: manifestSha256 === expectedManifest,
  manifestScope: manifest.manifest_hash_scope, target: manifest.target, payloadFiles: manifest.files.length, files, manifestDifferences, extras,
  buildInfoSha256: sha(buildBytes), buildSourceInputsBefore: build.sources_before, buildSourceInputsAfter: build.sources_after, buildChangedInputs: build.changed_inputs,
  sources, referenceMatches, served, runtimeJavaScript, wasm, offlineEmbedded, scriptSources,
};
report.passed = report.manifestMatchesAnchor && !manifestDifferences.length && !extras.length && sources.every(source => source.unchanged) && referenceMatches.every(source => source.matches) &&
  served.every(response => response.matchesPackage && response.mimeMatches) && offlineEmbedded.matchesWasm && runtimeJavaScript.every(file => !file.executionNeedles.length);
await writeFile(join(owner, 'evidence', output + '.json'), JSON.stringify(report, null, 2) + '\n', { flag: 'wx' });
console.log(JSON.stringify({ output, passed: report.passed, manifestSha256, payloadFiles: manifest.files.length, manifestDifferences: manifestDifferences.length, extras: extras.length,
  unchangedEvidenceSources: sources.filter(source => source.unchanged).length, matchingFrozenReferenceSources: referenceMatches.filter(source => source.matches).length,
  servedMatchingPackage: served.filter(response => response.matchesPackage).length, runtimeJavaScript: runtimeJavaScript.length,
  wasm: wasm.map(({ path, bytes, sha256 }) => ({ path, bytes, sha256 })), offlineEmbedded }));
if (!report.passed) process.exitCode = 1;
