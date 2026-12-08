import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';

// Only new host controls run here. No upstream source is imported or evaluated.
const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../..');
const previousFormatter = Error.prepareStackTrace;
const sha = (data) => createHash('sha256').update(data).digest('hex');
function capture(error) {
  let frames = null;
  Error.prepareStackTrace = (value, sites) => {
    frames = sites.map((site) => ({
      function_name: site.getFunctionName(), method_name: site.getMethodName(),
      type_name: site.getTypeName(), file: site.getFileName(),
      line: site.getLineNumber(), column: site.getColumnNumber(),
      is_async: site.isAsync(), is_constructor: site.isConstructor(),
      is_native: site.isNative(), rendered: String(site),
    }));
    return previousFormatter(value, sites);
  };
  let stack;
  try { stack = error.stack; } finally { Error.prepareStackTrace = previousFormatter; }
  return { name: error.name, message: error.message, stack, frames,
    stack_UTF16_units: Array.from({ length: stack.length }, (_, i) => stack.charCodeAt(i)),
    stack_UTF8_encoding: { bytes: Buffer.byteLength(stack), sha256: sha(Buffer.from(stack)),
      base64: Buffer.from(stack).toString('base64') } };
}
const streams = [];
for (const [highWaterMark, delivered, settleTurns, formatTiming] of [
  [0, 0, 4, 'before-controller-error'], [0, 1, 4, 'before-controller-error'],
  [0, 3, 4, 'before-controller-error'], [0, 0, 0, 'before-controller-error'],
  [0, 1, 0, 'before-controller-error'], [1, 0, 4, 'before-controller-error'],
  [1, 1, 4, 'before-controller-error'], [0, 0, 4, 'after-reader-rejection'],
  [0, 1, 4, 'after-reader-rejection'], [0, 0, 0, 'after-reader-rejection'],
]) {
  const effects = [];
  let index = 0;
  let earlyObservation = null;
  const readable = new ReadableStream({ pull(controller) {
    effects.push({ phase: 'pull', index });
    if (index === delivered) {
      const error = new Error('새 pull phase ' + delivered + '\nnext');
      if (formatTiming === 'before-controller-error') earlyObservation = capture(error);
      effects.push({ phase: 'controller.error', formatted_before_error: earlyObservation !== null });
      controller.error(error);
      return;
    }
    controller.enqueue(new Uint8Array([index++]));
    effects.push({ phase: 'enqueue', index: index - 1 });
  } }, { highWaterMark });
  // This is a new independent host example, not a copy or invocation of a handler.
  const response = new Response(readable);
  for (let turn = 0; turn < settleTurns; turn += 1) await Promise.resolve();
  const reader = response.body.getReader();
  let caughtObservation;
  try {
    while (true) {
      effects.push({ phase: 'reader.read' });
      const item = await reader.read();
      if (item.done) break;
      effects.push({ phase: 'read-return', bytes: [...item.value] });
    }
  } catch (error) {
    caughtObservation = capture(error);
  } finally { reader.releaseLock(); }
  streams.push({ highWaterMark, delivered, settleTurns, formatTiming, effects,
    early_observation: earlyObservation, caught_observation: caughtObservation,
    cached_stack_keeps_pre_error_names: earlyObservation === null ? null
      : earlyObservation.stack === caughtObservation.stack });
}
const receiverFormatting = [];
function createOwnCallback() { return () => { throw new Error('new receiver formatting control'); }; }
for (const removeBeforeFormat of [false, true]) {
  const receiver = { execute: createOwnCallback() };
  let error;
  try { receiver.execute(); } catch (caught) { error = caught; }
  if (removeBeforeFormat) delete receiver.execute;
  receiverFormatting.push({ removeBeforeFormat, observed: capture(error) });
}
const result = { schema: 'krds/unrecorded-host-pull-and-lazy-format-controls@1',
  actual_Node_version: process.version, actual_V8_version: process.versions.v8,
  stack_trace_limit: Error.stackTraceLimit, source_maps_enabled: process.sourceMapsEnabled ?? null,
  streams, receiverFormatting, restored_prepareStackTrace: Error.prepareStackTrace === previousFormatter,
  original_upstream_callbacks_or_native_Rust_callbacks_executed: false,
  oracle_contract_or_corpus_read: false,
  upstream_stack_expectations_read: false,
  these_are_unrecorded_host_semantic_controls_and_not_runtime_qualification: true,
  canonical_source_cache_corpus_or_index_writes: false };
const data = Buffer.from(JSON.stringify(result, null, 2) + '\n');
const output = path.join(here, '05-unrecorded-pull-and-format-controls.json');
fs.writeFileSync(output, data, { flag: 'wx', mode: 0o644 });
fs.chmodSync(output, 0o644);
process.stdout.write(JSON.stringify({ report: { path: path.relative(root, output), bytes: data.length,
  sha256: sha(data), mode: fs.lstatSync(output).mode & 0o7777 },
  streams: streams.length, receiverFormatting: receiverFormatting.length,
  restored_prepareStackTrace: result.restored_prepareStackTrace }) + '\n');
