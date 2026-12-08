import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../..');
const previous = Error.prepareStackTrace;
const sha = (data) => createHash('sha256').update(data).digest('hex');
function capture(error) {
  let frames;
  Error.prepareStackTrace = (value, sites) => {
    frames = sites.map((site) => ({ function_name: site.getFunctionName(), method_name: site.getMethodName(),
      type_name: site.getTypeName(), file: site.getFileName(), line: site.getLineNumber(), column: site.getColumnNumber(),
      is_async: site.isAsync(), is_constructor: site.isConstructor(), is_native: site.isNative(),
      is_toplevel: site.isToplevel(), is_eval: site.isEval(), eval_origin: site.getEvalOrigin(),
      is_promise_all: site.isPromiseAll(), promise_index: site.getPromiseIndex(), rendered: String(site) }));
    return previous(value, sites);
  };
  let stack;
  try { stack = error.stack; } finally { Error.prepareStackTrace = previous; }
  return { name: error.name, message: error.message, stack, frames,
    stack_UTF16_units: Array.from({ length: stack.length }, (_, i) => stack.charCodeAt(i)),
    stack_UTF8_encoding: { bytes: Buffer.byteLength(stack), sha256: sha(Buffer.from(stack)),
      base64: Buffer.from(stack).toString('base64') } };
}
let streamObservation;
const stream = new ReadableStream({ pull(controller) {
  const error = new Error('새 full-frame control 🦭');
  streamObservation = capture(error);
  controller.error(error);
} }, { highWaterMark: 0 });
const response = new Response(stream);
for (let turn = 0; turn < 4; turn += 1) await Promise.resolve();
const reader = response.body.getReader();
try { await reader.read(); } catch { /* The newly owned host error is retained above. */ }
finally { reader.releaseLock(); }
const symbol = Symbol('ownResearchSymbol');
class OwnReceiver {
  [symbol]() { return capture(new Error('새 own symbol receiver control')); }
  named() { return capture(new Error('새 own named receiver control')); }
}
const receiver = new OwnReceiver();
const ownSymbolObservation = receiver[symbol]();
const ownNamedObservation = receiver.named();
const result = { schema: 'krds/unrecorded-full-v8-frame-flag-controls@1', actual_Node_version: process.version,
  actual_V8_version: process.versions.v8, streamObservation, ownSymbolObservation, ownNamedObservation,
  restored_prepareStackTrace: Error.prepareStackTrace === previous,
  upstream_or_native_callbacks_executed: false, oracle_contract_or_corpus_or_expected_stacks_read: false,
  canonical_source_cache_or_index_writes: false, host_research_only: true };
const data = Buffer.from(JSON.stringify(result, null, 2) + '\n');
const filename = path.join(here, '05c-unrecorded-full-frame-flags.json');
fs.writeFileSync(filename, data, { flag: 'wx', mode: 0o644 });
fs.chmodSync(filename, 0o644);
process.stdout.write(JSON.stringify({ report: { path: path.relative(root, filename), bytes: data.length,
  sha256: sha(data), mode: fs.lstatSync(filename).mode & 0o7777 },
  actual_kPull: streamObservation.frames.find((frame) => frame.function_name === '[kPull]'),
  own_symbol: ownSymbolObservation.frames[0], own_named: ownNamedObservation.frames[0] }) + '\n');
