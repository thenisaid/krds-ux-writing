import fs from 'node:fs';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const hash = data => createHash('sha256').update(data).digest('hex');
const seal = file => {
  const before = fs.lstatSync(file);
  const data = fs.readFileSync(file);
  const after = fs.lstatSync(file);
  assert.ok(before.isFile() && before.nlink === 1);
  assert.equal(before.ino, after.ino); assert.equal(before.mtimeMs, after.mtimeMs);
  return { path: file, bytes: data.length, sha256: hash(data), mode: after.mode & 0o7777 };
};
const self = seal(fileURLToPath(import.meta.url));
const checks = [];
const observations = [];
const check = (name, condition) => checks.push({ check: name, passed: condition === true });
const state = response => ({ has_body: response.body !== null, body_used: response.bodyUsed,
  body_locked: response.body?.locked ?? null });
check('pinned-Node-version', process.version === 'v22.23.5');
check('pinned-V8-version', process.versions.v8 === '12.4.254.21-node.57');
const builtin = process.binding('natives')['internal/deps/undici/undici'];
check('actual-Node-Fetch-body-source', Buffer.byteLength(builtin) === 670291
  && hash(builtin) === 'd08718040d24190751622ae2ec1b96bad378c9f8d7aad856fe7a3fb44266bba8');

for (const [name, payload] of [['json-success', '{"newControl":"원본과 별개의 입력 🦭"}'],
  ['json-malformed', '{ unrecorded malformed body']]) {
  let controller;
  const response = new Response(new ReadableStream({ start(value) { controller = value; } }, { highWaterMark: 0 }));
  const before = state(response);
  const promise = response.json();
  const pending = state(response);
  controller.enqueue(new TextEncoder().encode(payload)); controller.close();
  let result = null;
  let error = null;
  try { result = await promise; } catch (failure) { error = { name: failure.name, message: failure.message }; }
  const settled = state(response);
  check(name + ':unused-and-unlocked-before-json', !before.body_used && !before.body_locked);
  check(name + ':used-and-locked-while-json-pending', pending.body_used && pending.body_locked);
  check(name + ':used-and-still-locked-after-json-settlement', settled.body_used && settled.body_locked);
  check(name + ':expected-settlement', name === 'json-success' ? result?.newControl === '원본과 별개의 입력 🦭'
    && error === null : result === null && error?.name === 'SyntaxError');
  observations.push({ name, payload: { bytes: Buffer.byteLength(payload), sha256: hash(payload),
    base64: Buffer.from(payload).toString('base64') }, before, pending, settled, result, error });
}
const unconsumed = new Response('an unconsumed response body');
check('unconsumed-response:unused-and-unlocked', !unconsumed.bodyUsed && !unconsumed.body.locked);
observations.push({ name: 'unconsumed', settled: state(unconsumed) });
const explicit = new Response(new Uint8Array([19, 23]));
const reader = explicit.body.getReader();
const lockedUnused = state(explicit);
check('explicit-reader:locked-before-use', lockedUnused.body_locked && !lockedUnused.body_used);
await reader.read();
await reader.read();
const usedLocked = state(explicit);
reader.releaseLock();
const released = state(explicit);
check('explicit-reader:used-and-locked-before-release', usedLocked.body_used && usedLocked.body_locked);
check('explicit-reader:release-changes-only-lock', released.body_used && !released.body_locked);
observations.push({ name: 'explicit-reader', lockedUnused, usedLocked, released });
check('control-source-unchanged', JSON.stringify(seal(fileURLToPath(import.meta.url))) === JSON.stringify(self));
const passed = checks.every(value => value.passed);
process.stdout.write(JSON.stringify({ schema: 'krds/actual-node-json-reader-lock-controls@1',
  actual_Node_version: process.version, actual_V8_version: process.versions.v8,
  actual_Node_executable: seal(process.execPath), producer_source: self, builtin_source: {
    module: 'internal/deps/undici/undici', bytes: Buffer.byteLength(builtin), sha256: hash(builtin) },
  observations, checks, passed, network_called: false, original_or_native_callbacks_executed: false,
  oracle_expected_values_or_case_ids_consumed: false,
  historical_unlocked_after_JSON_research_assertions_remain_failed: true }) + '\n');
process.exitCode = passed ? 0 : 1;
