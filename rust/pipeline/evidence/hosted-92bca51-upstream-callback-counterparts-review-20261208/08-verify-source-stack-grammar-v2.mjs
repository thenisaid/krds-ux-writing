import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { renderReachedFault, formatStackFromHostFields, formatErrorHeader, metadataIdentity }
  from './07-source-derived-stack-grammar-v2.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../..');
const hash = (data) => createHash('sha256').update(data).digest('hex');
function save(filename, data) {
  const target = path.join(here, filename);
  fs.mkdirSync(path.dirname(target), { recursive: true });
  fs.writeFileSync(target, data, { flag: 'wx', mode: 0o644 });
  fs.chmodSync(target, 0o644);
  return { path: path.relative(root, target), bytes: data.length, sha256: hash(data),
    mode: fs.lstatSync(target).mode & 0o7777 };
}
const inputs = {};
function read(name) {
  const target = path.join(here, name);
  const before = fs.lstatSync(target);
  const data = fs.readFileSync(target);
  const after = fs.lstatSync(target);
  if (!after.isFile() || after.nlink !== 1 || before.size !== after.size
      || before.mtimeMs !== after.mtimeMs || before.ino !== after.ino || before.mode !== after.mode) {
    throw new Error('unrecorded control or metadata changed while reading');
  }
  inputs[name] = { path: path.relative(root, target), bytes: data.length, sha256: hash(data), mode: after.mode & 0o7777 };
  return data;
}
const first = JSON.parse(read('04-unrecorded-host-stack-controls.json'));
const pulls = JSON.parse(read('05-unrecorded-pull-and-format-controls.json'));
const asynchronous = JSON.parse(read('05b-unrecorded-async-parent-controls.json'));
const metadata = JSON.parse(read('06-source-derived-stack-sites-host-flags-v2.json'));
read('07-source-derived-stack-grammar-v2.mjs');
const checks = [];
function check(name, passed, observed = null) { checks.push({ check: name, passed: Boolean(passed), observed }); }
const utf16 = (text) => Array.from({ length: text.length }, (_, index) => text.charCodeAt(index));
const equal = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const sourceFieldsOnly = (fields) => Object.fromEntries(['function_name', 'method_name', 'type_name',
  'file', 'line', 'column', 'is_async', 'is_constructor', 'is_native'].map((key) => [key, fields[key]]));
let reconstructed = 0;
const constructorExamples = [];
function verifyObserved(name, observed) {
  // The renderer receives raw CallSite properties, never the captured rendered
  // frame lines or stack. Those independent host strings are comparator-only.
  const stack = formatStackFromHostFields(observed.name, observed.message, observed.frames.map(sourceFieldsOnly));
  reconstructed += 1;
  check(name + ':exact-stack-UTF16', stack === observed.stack && equal(utf16(stack), observed.stack_UTF16_units));
  const encoded = Buffer.from(stack);
  check(name + ':exact-stack-UTF8', encoded.length === observed.stack_UTF8_encoding.bytes
    && hash(encoded) === observed.stack_UTF8_encoding.sha256 && encoded.toString('base64') === observed.stack_UTF8_encoding.base64);
  check(name + ':exact-JSON-string-encoding', JSON.stringify(stack) === JSON.stringify(observed.stack));
}
for (const [index, item] of first.constructors.entries()) {
  verifyObserved('constructor-' + index, item.observed);
  const input = { schema: 'krds/reached-native-callback-fault-trace@1', fault_site_id: 'mock-api-throw', platform: 'vercel',
    constructor: { kind: item.input.kind, name: item.observed.name, message: item.observed.message },
    phase: 'handler-resumed-background-fetch-before-await' };
  const candidate = renderReachedFault(input);
  check('constructor-' + index + ':source-derived-header', candidate.recorded_error.stack.startsWith(
    formatErrorHeader(item.observed.name, item.observed.message) + '\n    at '));
  if (item.input.kind === 'DOMException') {
    check('constructor-' + index + ':actual-node-constructor-frame', candidate.frames[0].rendered === item.observed.frames[0].rendered);
  }
  const encodedInput = { ...input, constructor: { ...input.constructor,
    name: { utf16_units: utf16(item.observed.name) }, message: { utf16_units: utf16(item.observed.message) } } };
  check('constructor-' + index + ':explicit-UTF16-protocol', equal(renderReachedFault(encodedInput), candidate));
  constructorExamples.push({ input, candidate,
    full_upstream_stack_compared: false, header_and_shared_constructor_frame_only: true });
}
for (const [index, item] of first.namespace.entries()) verifyObserved('namespace-' + index, item.observed);
for (const [index, item] of first.streams.entries()) verifyObserved('initial-pull-control-' + index, item.observed);
for (const [index, item] of pulls.receiverFormatting.entries()) verifyObserved('lazy-receiver-format-' + index, item.observed);
const pullExamples = [];
for (const [index, item] of pulls.streams.entries()) {
  const observed = item.early_observation ?? item.caught_observation;
  verifyObserved('pull-and-format-' + index, observed);
  if (item.early_observation) check('pull-and-format-' + index + ':cached-stack-preserved',
    item.cached_stack_keeps_pre_error_names === true && item.early_observation.stack === item.caught_observation.stack);
  // This phase is determined by the new control's declared scheduling setup,
  // then checked against the independently captured host stack. Production
  // integration must provide actual reached-phase witnesses, not this table.
  let trigger;
  if ((item.highWaterMark === 1 && item.delivered === 0) || (item.settleTurns === 0 && item.delivered === 0)) {
    trigger = 'controller-start-fulfilled';
  } else if (item.settleTurns === 0) trigger = 'controller-pull-again-fulfilled';
  else if (item.highWaterMark === 1) trigger = 'reader-queued-chunk';
  else trigger = 'reader-empty-queue';
  const input = { schema: 'krds/reached-native-callback-fault-trace@1', fault_site_id: 'mock-api-stream-error', platform: 'vercel',
    constructor: { kind: 'Error', name: observed.name, message: observed.message },
    phase: { pull_trigger: trigger, stack_format_timing: item.early_observation ? 'before-controller-clear' : 'after-controller-clear' } };
  const candidate = renderReachedFault(input);
  const last = trigger.startsWith('reader-') ? -1 : undefined;
  const shared = candidate.frames.slice(1, last).map((frame) => frame.rendered);
  const actualShared = observed.frames.slice(1, last).map((frame) => frame.rendered);
  check('pull-and-format-' + index + ':source-derived-full-host-frame-chain', equal(shared, actualShared),
    { phase: input.phase, source_derived: shared, actual_unrecorded_host: actualShared });
  check('pull-and-format-' + index + ':unawaited-background-has-no-module-parent',
    candidate.frames.every((frame) => !frame.fields.is_async && frame.fields.type_name !== 'Module'));
  pullExamples.push({ control_index: index, input, candidate,
    full_upstream_stack_compared: false, exact_shared_host_chain_compared: true });
}
const asynchronousExamples = [];
for (const item of asynchronous.controls) {
  verifyObserved('async-parent-' + item.phase, item.observed);
  let input;
  if (item.phase.startsWith('callee-')) {
    const expiry = item.phase === 'callee-after-await';
    const route = expiry ? 'expiry' : 'increment';
    input = { schema: 'krds/reached-native-callback-fault-trace@1', fault_site_id: expiry ? 'mock-kv-expire-throw' : 'mock-kv-incr-throw',
      platform: 'vercel', constructor: { kind: 'Error', name: 'Error',
        message: metadata.source_sites['mock.kv.' + route + '.error'].constructor_message_literal },
      phase: expiry ? 'kv-fetch-after-increment-json-await' : 'kv-fetch-before-handler-first-await' };
    const sourceParents = renderReachedFault(input).frames.slice(-2).map((frame) => [frame.fields.type_name, frame.fields.is_async]);
    const ownParents = item.observed.frames.slice(-2).map((frame) => [frame.type_name, frame.is_async]);
    check(item.phase + ':actual-native-compatible-async-parent-kind', equal(sourceParents, ownParents));
  } else if (item.phase === 'background-before-await') {
    input = { schema: 'krds/reached-native-callback-fault-trace@1', fault_site_id: 'mock-api-throw', platform: 'cloudflare',
      constructor: { kind: 'DOMException', name: 'ResearchDenied', message: '새 unrecorded origin 🦭\nnext' },
      phase: 'handler-resumed-background-fetch-before-await' };
    const sourceParents = renderReachedFault(input).frames.slice(-2).map((frame) => [frame.fields.type_name, frame.fields.is_async]);
    const ownParents = item.observed.frames.slice(-2).map((frame) => [frame.type_name, frame.is_async]);
    check(item.phase + ':active-namespace-and-async-root', equal(sourceParents, ownParents));
  } else check(item.phase + ':unawaited-child-does-not-inherit-parent', item.observed.frames.length === 1
    && item.observed.frames[0].type_name === null && item.observed.frames[0].is_async === false);
  asynchronousExamples.push({ phase: item.phase, input: input ?? null, source_derived_candidate: input ? renderReachedFault(input) : null });
}
const fullFrameControls = JSON.parse(read('05c-unrecorded-full-frame-flags.json'));
for (const [name, observed] of Object.entries(fullFrameControls)) {
  if (name.endsWith('Observation')) verifyObserved('full-frame-flags-' + name, observed);
}
const valid = { schema: 'krds/reached-native-callback-fault-trace@1', fault_site_id: 'mock-api-throw', platform: 'vercel',
  constructor: { kind: 'Error', name: 'Error', message: '새 valid control 🦭' },
  phase: 'handler-resumed-background-fetch-before-await' };
const refusalControls = [];
for (const [name, input] of [
  ['unknown-fault', { ...valid, fault_site_id: 'invented-error' }],
  ['native-platform', { ...valid, platform: 'native' }],
  ['missing-phase', Object.fromEntries(Object.entries(valid).filter(([key]) => key !== 'phase'))],
  ['unknown-phase', { ...valid, phase: 'invented-async-phase' }],
  ['case-specific-input', { ...valid, case_id: 'forbidden-output-selection' }],
  ['recorded-stack-input', { ...valid, expected_stack: 'forbidden' }],
  ['wrong-Error-constructor', { ...valid, constructor: { ...valid.constructor, name: 'ResearchDenied' } }],
  ['wrong-DOMException-path', { ...valid, constructor: { ...valid.constructor, kind: 'DOMException' } }],
  ['bad-UTF16-input', { ...valid, constructor: { ...valid.constructor, message: { utf16_units: [65536] } } }],
  ['missing-body-message', { ...valid, constructor: { kind: 'Error', name: 'Error' } }],
  ['KV-on-Cloudflare', { ...valid, platform: 'cloudflare', fault_site_id: 'mock-kv-incr-throw', phase: 'kv-fetch-before-handler-first-await' }],
  ['wrong-KV-message', { ...valid, fault_site_id: 'mock-kv-incr-throw', phase: 'kv-fetch-before-handler-first-await' }],
  ['missing-pull-trigger', { ...valid, fault_site_id: 'mock-api-stream-error', phase: { stack_format_timing: 'before-controller-clear' } }],
  ['unknown-pull-trigger', { ...valid, fault_site_id: 'mock-api-stream-error',
    phase: { pull_trigger: 'invented-pull', stack_format_timing: 'before-controller-clear' } }],
  ['missing-format-witness', { ...valid, fault_site_id: 'mock-api-stream-error',
    phase: { pull_trigger: 'reader-empty-queue', stack_format_timing: null } }],
]) {
  let refused;
  try { renderReachedFault(input); } catch (error) { refused = { name: error.name, message: error.message, stack: error.stack }; }
  check(name + ':must-refuse', Boolean(refused));
  refusalControls.push({ name, input, actual_refusal: refused ?? null });
}
const driftModule = save('08-metadata-drift-control-2/07-source-derived-stack-grammar-v2.mjs', read('07-source-derived-stack-grammar-v2.mjs'));
const originalMetadata = read('06-source-derived-stack-sites-host-flags-v2.json');
const driftMetadata = save('08-metadata-drift-control-2/06-source-derived-stack-sites-host-flags-v2.json', Buffer.concat([originalMetadata, Buffer.from(' ')]));
let driftRefusal;
try { await import(pathToFileURL(path.join(root, driftModule.path)).href); }
catch (error) { driftRefusal = { name: error.name, message: error.message, stack: error.stack }; }
check('metadata-drift:must-refuse', driftRefusal?.message === 'source-derived stack metadata bytes/mode differ');
check('metadata-identity-exact', equal(metadataIdentity, { bytes: originalMetadata.length, sha256: hash(originalMetadata), mode: 0o644 }));
const result = { schema: 'krds/source-derived-stack-grammar-unrecorded-host-review@1',
  upstream: metadata.upstream, source_host: metadata.host,
  input_seals: inputs, reconstructed_unrecorded_host_stacks: reconstructed,
  constructorExamples, pullExamples, asynchronousExamples, refusalControls,
  metadata_drift_control: { module: driftModule, metadata: driftMetadata, refusal: driftRefusal ?? null },
  checks, passed: checks.length > 0 && checks.every((item) => item.passed),
  oracle_contract_or_corpus_or_expected_upstream_stack_values_read: false,
  original_or_native_callbacks_executed: false,
  canonical_source_cache_corpus_or_index_writes: false,
  native_reached_fault_sites_or_vendor_runtime_qualified: false,
  integrated_208_callback_qualification_remains_false: true,
  original_1324_missing_counterpart_checks_are_not_cleared: true,
  limitations: ['Original absolute source URLs remain pinned; no path or frame normalization is performed.',
    'Native fault-site, suspension, reader-trigger and first-format witnesses still require source/binary-bound integration.',
    'UTF16 units are required when native error text contains lone surrogates; Rust String replacement is not exact.',
    'Alias/eval/native-only CallSite shapes and changed Node/V8/source-map/formatter inputs refuse pending new evidence.',
    'These controls prove host formatting and source-site correspondence, not actual production transport or timeout enforcement.'] };
const sealed = save('08-source-grammar-unrecorded-control-review-2.json', Buffer.from(JSON.stringify(result, null, 2) + '\n'));
process.stdout.write(JSON.stringify({ report: sealed, passed: result.passed, checks: checks.length,
  reconstructed_unrecorded_host_stacks: reconstructed, failures: checks.filter((item) => !item.passed) }) + '\n');
if (!result.passed) process.exitCode = 1;
