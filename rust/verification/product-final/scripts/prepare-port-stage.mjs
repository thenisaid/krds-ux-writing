// Freeze source and immutable cases under the owned directory before unit gates.
import assert from 'node:assert/strict';
import { readFile, writeFile, mkdir, cp, stat } from 'node:fs/promises';
import { resolve, join, relative } from 'node:path';
import { createHash } from 'node:crypto';
const owner = resolve(import.meta.dirname, '..'), root = resolve(owner, '../../..');
const stage = join(owner, 'inputs/port-stage-final');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
await mkdir(stage);
const excluded = new Set(['target', 'verification-target', 'node_modules', '.git', 'dist', 'offline-dist', 'pkg', 'evidence', 'tooling']);
const copied = [];
for (const directory of ['rust/web-product', 'rust/domain', 'rust/domain-core']) {
  const folders = new Set(directory === 'rust/web-product'
    ? ['src', 'assets', 'tests', 'characterization', 'generator-check', 'lint-check', 'examples']
    : directory === 'rust/domain' ? ['src'] : ['src', 'assets']);
  await cp(join(root, directory), join(stage, directory), {
    recursive: true,
    filter: async path => {
      const child = relative(join(root, directory), path);
      const info = await stat(path);
      if (child && info.isDirectory() && !folders.has(child.split('/')[0])) return false;
      if (child.split('/').some(part => excluded.has(part)) || /\.(?:node|wasm|dylib|so|dll)$/.test(child)) return false;
      if (info.isFile()) copied.push(relative(root, path));
      return true;
    },
  });
}
for (const path of ['generator/index.html', 'lint.html', 'offline-app/index.html', 'rust/RULES.md', 'rust/MAP.md', 'rust/DECISIONS.md', 'rust/GLOSSARY.md',
  'rust/verification/product-final/evidence/coercion-reference.json']) {
  await mkdir(resolve(join(stage, path), '..'), { recursive: true });
  await cp(join(root, path), join(stage, path)); copied.push(path);
}
const frozen = [];
for (const path of [...new Set(copied)].sort()) {
  const [before, after] = await Promise.all([readFile(join(root, path)), readFile(join(stage, path))]);
  assert.equal(sha(before), sha(after), 'Source changed while staging: ' + path);
  frozen.push({ path, bytes: after.length, sha256: sha(after) });
}
const hostPathChanges = [];
for (const unit of ['generator', 'lint']) {
  const path = `rust/web-product/${unit}-check/rust-anything.json`;
  const config = JSON.parse(await readFile(join(stage, path), 'utf8'));
  const originalRoot = config.root;
  config.root = join(stage, `rust/web-product/characterization/${unit}`);
  await writeFile(join(stage, path), JSON.stringify(config, null, 2) + '\n');
  hostPathChanges.push({ path, originalRoot, stagedRoot: config.root, reason: 'Host-only reference source root; cases, source bytes and recorded fingerprints are unchanged.' });
}
const immutable = frozen.filter(file => /(?:cases\.jsonl|recorded-from\.json|Cargo\.lock|\.rs$|reference\.cjs$|coercion-reference\.json$)/.test(file.path));
const report = { schema: 'krds/product-final-private-port-stage@1', root, stage, frozen, immutable, hostPathChanges };
await writeFile(join(owner, 'evidence/port-stage-inputs.json'), JSON.stringify(report, null, 2) + '\n', { flag: 'wx' });
console.log(JSON.stringify({ stage, frozenFiles: frozen.length, immutableFiles: immutable.length, hostOnlyPathChanges: hostPathChanges.length,
  existingCases: immutable.filter(file => file.path.endsWith('cases.jsonl')), productSource: frozen.filter(file => /^rust\/web-product\/src\/(?:text|generator|lint)\.rs$/.test(file.path)) }));
