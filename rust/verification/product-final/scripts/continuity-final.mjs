// Read-only source/artifact continuity checks. Never change captures or pass flags.
import assert from 'node:assert/strict';
import { readFile, readdir, stat, writeFile } from 'node:fs/promises';
import { resolve, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';

const owner = resolve(import.meta.dirname, '..'), root = resolve(owner, '../../..');
const evidence = join(owner, 'evidence');
const packageRoot = resolve(process.env.PRODUCT_FINAL_PACKAGE);
const origin = process.env.PRODUCT_FINAL_FIXTURE_URL;
assert.match(origin, /^http:\/\/127\.0\.0\.1:[1-9][0-9]*$/);
assert.ok(packageRoot.startsWith(join(root, 'rust/dist') + '/'));
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = async path => JSON.parse(await readFile(path, 'utf8'));
const manifestBytes = await readFile(join(packageRoot, 'release-manifest.json'));
const manifest = JSON.parse(manifestBytes), manifestSha256 = sha(manifestBytes);
const expectedManifest = '44e1d2ea56d4de2cc6721acd8b5178cc25a4007ece2b68aaeb75f1ac61586010';
const files = [];
async function inventory(directory, prefix = '') {
  for (const name of (await readdir(join(directory, prefix))).sort()) {
    const path = prefix + name, info = await stat(join(directory, path));
    if (info.isDirectory()) await inventory(directory, path + '/');
    else { const bytes = await readFile(join(directory, path)); files.push({ path, bytes: bytes.length, sha256: sha(bytes), mode: info.mode & 0o777 }); }
  }
}
await inventory(packageRoot);
const actualFiles = new Map(files.map(file => [file.path, file]));
const payloadDifferences = [];
for (const expected of manifest.files) {
  const actual = actualFiles.get(expected.path);
  if (!actual || ['bytes', 'sha256', 'mode'].some(key => actual[key] !== expected[key])) payloadDifferences.push({ expected, actual });
}
const extraFiles = files.filter(file => file.path !== 'release-manifest.json' && !manifest.files.some(expected => expected.path === file.path));
const sourceReady = await json(join(evidence, 'coercion-source-ready.json'));
const primaryAnchor = await json(join(root, 'rust/verification/coercion-product-anchor.json'));
const correctedSources = [];
for (const [path, pinned] of Object.entries(primaryAnchor.sources)) {
  const bytes = await readFile(join(root, path)), currentSha256 = sha(bytes);
  correctedSources.push({ path, currentSha256, packageBuildSha256: pinned.sha256, sourceReadySha256: sourceReady.sourceHashes[path], matches: currentSha256 === pinned.sha256 && currentSha256 === sourceReady.sourceHashes[path] });
}
const stage = await json(join(evidence, 'port-stage-inputs.json'));
const immutableChecks = [];
for (const expected of stage.immutable) {
  const current = await readFile(join(root, expected.path)), restored = await readFile(join(stage.stage, expected.path));
  immutableChecks.push({ path: expected.path, expectedSha256: expected.sha256, currentSha256: sha(current), restoredSha256: sha(restored), currentMatches: sha(current) === expected.sha256, restoredMatches: sha(restored) === expected.sha256 });
}
const consumed = [];
for (const group of ['browser-pairs-sse-coercion-final', 'browser-pairs-final-coercion-all']) {
  for (const file of (await readdir(join(evidence, group))).sort()) {
    if (!file.endsWith('.json') || file.startsWith('summary')) continue;
    const capture = await json(join(evidence, group, file));
    for (const resource of capture.rust.observations.consumed || []) {
      const url = new URL(resource.url);
      let path;
      if (url.protocol === 'file:') path = relative(packageRoot, fileURLToPath(url));
      else if (url.origin === origin) {
        const requested = url.pathname;
        path = requested.startsWith('/offline/') ? 'offline/' + (requested.slice(9) || 'index.html') : 'site' + (requested.endsWith('/') ? requested + 'index.html' : requested);
      } else continue;
      const expected = actualFiles.get(path);
      consumed.push({ group, scenario: capture.name, url: resource.url, path, bytes: resource.bytes, sha256: resource.sha256, expectedSha256: expected?.sha256, matches: Boolean(expected && resource.bytes === expected.bytes && resource.sha256 === expected.sha256) });
    }
  }
}
const before = await json(join(evidence, 'final-coercion-anchor-before.json'));
const after = await json(join(evidence, 'final-coercion-anchor-after.json'));
const report = {
  schema: 'krds/product-final-continuity@1', packageRoot, origin, expectedManifest, manifestSha256,
  payloadFiles: manifest.files.length, payloadDifferences, extraFiles, correctedSources, immutableChecks, consumed,
  frozenReferenceSources: after.referenceMatches,
  retainedStrictAudits: { beforePassed: before.passed, afterPassed: after.passed, changedEvidenceSources: after.sources.filter(source => !source.unchanged) },
  artifactAndCorrectedSourceIdentityPasses: manifestSha256 === expectedManifest && !payloadDifferences.length && !extraFiles.length && correctedSources.every(source => source.matches) && immutableChecks.every(check => check.currentMatches && check.restoredMatches) && consumed.every(resource => resource.matches) && after.referenceMatches.every(source => source.matches),
};
await writeFile(join(evidence, 'final-continuity.json'), JSON.stringify(report, null, 2) + '\n', { flag: 'wx' });
console.log(JSON.stringify({ artifactAndCorrectedSourceIdentityPasses: report.artifactAndCorrectedSourceIdentityPasses, manifestSha256, payloadFiles: manifest.files.length, correctedSources: correctedSources.length, immutableChecks: immutableChecks.length, consumedResources: consumed.length, consumedDifferences: consumed.filter(resource => !resource.matches).length, retainedStrictAudits: report.retainedStrictAudits }));
if (!report.artifactAndCorrectedSourceIdentityPasses) process.exitCode = 1;
