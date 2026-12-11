import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../..');
const sha = (data) => createHash('sha256').update(data).digest('hex');
function save(name, data) {
  const filename = path.join(here, name);
  fs.writeFileSync(filename, data, { flag: 'wx', mode: 0o644 });
  fs.chmodSync(filename, 0o644);
  return { path: path.relative(root, filename), bytes: data.length, sha256: sha(data), mode: fs.lstatSync(filename).mode & 0o7777 };
}
const bodySource = process.binding('natives')['internal/deps/undici/undici'];
if (typeof bodySource !== 'string') throw new Error('actual Node Fetch body implementation source is unavailable');
const bodySourceSeal = save('node-source-snapshots/internal~deps~undici~undici.js.asset', Buffer.from(bodySource));
const state = (phase, response) => ({ phase, body_used: response.bodyUsed,
  body_locked: response.body?.locked ?? null, has_body: response.body !== null });
const errorValue = (error) => ({ name: error.name, message: error.message, stack: error.stack });
const controls = [];
for (const [name, payload] of [['complete-json', '{"research":"새 입력 🦭"}'], ['malformed-json', '{ malformed new input']]) {
  let controller;
  const response = new Response(new ReadableStream({ start(value) { controller = value; } }, { highWaterMark: 0 }));
  const states = [state('response-created', response)];
  const consumption = response.json();
  states.push(state('json-read-started-still-pending', response));
  const data = Buffer.from(payload);
  controller.enqueue(data);
  states.push(state('body-chunk-enqueued', response));
  controller.close();
  let result;
  let error;
  try { result = await consumption; } catch (value) { error = errorValue(value); }
  states.push(state('json-read-settled', response));
  controls.push({ name, payload: { base64: data.toString('base64'), bytes: data.length, sha256: sha(data) },
    states, actual_result: result ?? null, actual_error: error ?? null });
}
const expiryResponse = new Response('{"new_unconsumed_result":1}');
controls.push({ name: 'unconsumed-response', states: [state('response-created-and-not-read', expiryResponse)] });
let readerController;
const readerResponse = new Response(new ReadableStream({ start(value) { readerController = value; } }, { highWaterMark: 0 }));
const readerStates = [state('response-created', readerResponse)];
const reader = readerResponse.body.getReader();
readerStates.push(state('reader-lock-without-read', readerResponse));
const pending = reader.read();
readerStates.push(state('reader-read-started-still-pending', readerResponse));
readerController.enqueue(new Uint8Array([7, 8]));
readerController.close();
const chunk = await pending;
readerStates.push(state('read-return', readerResponse));
const end = await reader.read();
reader.releaseLock();
readerStates.push(state('reader-released-after-eof', readerResponse));
controls.push({ name: 'explicit-reader-lock', states: readerStates, chunk: [...chunk.value], end });
const checks = [];
const check = (name, passed) => checks.push({ check: name, passed: Boolean(passed) });
for (const control of controls.slice(0, 2)) {
  check(control.name + ':unused-unlocked-before-json', !control.states[0].body_used && !control.states[0].body_locked);
  check(control.name + ':used-locked-during-json', control.states[1].body_used && control.states[1].body_locked);
  check(control.name + ':used-unlocked-after-settlement', control.states.at(-1).body_used && !control.states.at(-1).body_locked);
}
check('malformed-json:actual-SyntaxError', controls[1].actual_error?.name === 'SyntaxError');
check('unconsumed-response:unused-unlocked', !controls[2].states[0].body_used && !controls[2].states[0].body_locked);
check('reader-lock-is-distinct-from-body-use', !readerStates[1].body_used && readerStates[1].body_locked);
check('reader-use-is-visible-before-data-arrives', readerStates[2].body_used && readerStates[2].body_locked);
check('reader-release-is-distinct-from-consumption', readerStates.at(-1).body_used && !readerStates.at(-1).body_locked);
const result = { schema: 'krds/unrecorded-node-fetch-logical-body-lifecycle-controls@1',
  actual_Node_version: process.version, actual_V8_version: process.versions.v8, actual_body_implementation_source: bodySourceSeal,
  controls, checks, passed: checks.every((value) => value.passed),
  original_or_native_callbacks_executed: false, real_network_or_services_called: false,
  oracle_contract_corpus_or_expected_upstream_outputs_read: false,
  these_are_host_lifecycle_controls_not_a_physical_KV_or_native_Runtime_counterpart: true,
  original_76_KV_and_96_physical_transport_gaps_remain_unqualified: true };
process.stdout.write(JSON.stringify({ report: save('05d-unrecorded-body-lifecycle-controls.json',
  Buffer.from(JSON.stringify(result, null, 2) + '\n')), checks: checks.length, passed: result.passed }) + '\n');
if (!result.passed) process.exitCode = 1;
