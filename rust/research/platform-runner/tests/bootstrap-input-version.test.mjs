import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { createHash } from 'node:crypto';
import { chmod, copyFile, lstat, mkdir, mkdtemp, readFile, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { nativeDeploymentInputs, productionInputs, verificationInputs } from '../upstream-runtime-fixtures.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../../..');
const manifestPath = 'rust/default-build/bootstrap/bootstrap-manifest.json';
const selectedSha = '740a2d2c5a40a1c816b795f57b75e50c512c49a37b6cb5881c36a685ded779b6';
const previousSha = '3e7bc92314724778c9587aa209d8beaf9d5aacb7d9994ec7fe547d707324beae';
const digest = raw => createHash('sha256').update(raw).digest('hex');
const originalManifest = await readFile(join(root, manifestPath));
assert.equal(digest(originalManifest), selectedSha, 'The test consumes the reviewed manifest version');
const manifest = JSON.parse(originalManifest);
const proofRoot = join(root, 'rust/research/platform-runner/target/bootstrap-input-version');
await mkdir(proofRoot, { recursive: true });

async function fixture(label) {
  const directory = await mkdtemp(join(proofRoot, label + '-'));
  const paths = new Set([manifestPath, ...Object.keys(manifest.inputs), manifest.binary.path,
    'tools/local-server.js', 'rust/upstream-reference/fd64901/source-manifest.json',
    ...productionInputs, ...verificationInputs.map(name => 'rust/research/platform-runner/' + name)]);
  const inputs = {};
  for (const path of paths) {
    const source = join(root, path), target = join(directory, path);
    const before = await readFile(source), mode = (await lstat(source)).mode & 0o7777;
    await mkdir(dirname(target), { recursive: true });
    await copyFile(source, target);
    await chmod(target, mode);
    assert.deepEqual(await readFile(target), before, path);
    assert.deepEqual(await readFile(source), before, 'Original input remains unchanged: ' + path);
    inputs[path] = { bytes: before.length, sha256: digest(before), mode };
  }
  return { directory, inputs };
}

async function proof(state, result) {
  await writeFile(join(state.directory, 'bootstrap-input-version-proof.json'),
    JSON.stringify({ inputs: state.inputs, ...result }, null, 2) + '\n', { flag: 'wx', mode: 0o644 });
}

test('the selected reviewed version retains all eleven seals and the existing ELF', async () => {
  const state = await fixture('reviewed');
  for (const [path, expected] of Object.entries(manifest.inputs)) {
    assert.deepEqual({ bytes: state.inputs[path].bytes, sha256: state.inputs[path].sha256 }, expected, path);
  }
  assert.equal(Object.keys(manifest.inputs).length, 11);
  assert.deepEqual(state.inputs[manifest.binary.path], {
    bytes: 735904, sha256: '89281187c21705c928cfd4ae9dcc17a8ed9a4ea2941f91105808cc4cf3c1d1c0', mode: 0o755,
  });
  const result = await nativeDeploymentInputs(root);
  assert.equal(result.bootstrap.sha256, selectedSha);
  await proof(state, { actual_source_root: root, selected_manifest_sha256: selectedSha,
    native_deployment_inputs_passed: true });
});

async function mustRefuse(label, raw) {
  const state = await fixture(label);
  await writeFile(join(state.directory, manifestPath), raw);
  let refusal;
  await assert.rejects(nativeDeploymentInputs(state.directory), error => {
    assert.equal(error.code, 'ERR_ASSERTION');
    assert.ok(error.message.includes('Exact reviewed package input version'));
    assert.equal(error.expected, selectedSha);
    assert.equal(error.actual, digest(raw));
    refusal = { code: error.code, message: error.message, expected: error.expected, actual: error.actual };
    return true;
  });
  await proof(state, { supplied_manifest_sha256: digest(raw), expected_manifest_sha256: selectedSha,
    exact_manifest_selection_refusal: refusal, refused: true });
}

test('the separately preserved previous version cannot satisfy the new selection', async () => {
  const { stdout } = await promisify(execFile)('git', ['show',
    '4adbd99dada0d052ebd3e61919f197ff9800f878:' + manifestPath], { cwd: root, encoding: 'buffer' });
  assert.equal(digest(stdout), previousSha, 'The original previous manifest bytes');
  const previous = JSON.parse(stdout), oldInputs = { ...previous.inputs }, newInputs = { ...manifest.inputs };
  // Two seals are revised on purpose against this preserved version: the loader entry
  // added for diagnostics and the vercel.json entry moved to the provider-normalized
  // compact bytes. Every other input seal must still be byte-identical.
  for (const revised of ['rust/default-build/bootstrap-loader.mjs', 'vercel.json']) {
    delete oldInputs[revised];
    delete newInputs[revised];
  }
  assert.deepEqual(oldInputs, newInputs, 'The nine other input seals stay unchanged');
  assert.deepEqual(previous.binary, manifest.binary, 'The native ELF stays unchanged');
  await mustRefuse('previous', stdout);
});

test('a one-byte manifest change remains a strict byte refusal', async () => {
  await mustRefuse('changed', Buffer.concat([originalManifest, Buffer.from('\n')]));
});
