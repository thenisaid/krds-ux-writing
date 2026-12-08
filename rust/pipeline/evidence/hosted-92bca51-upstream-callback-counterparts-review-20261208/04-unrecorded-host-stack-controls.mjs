import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { createHash } from 'node:crypto';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../..');
const hash = (data) => createHash('sha256').update(data).digest('hex');
function save(name, data) {
  const filename = path.join(here, name);
  fs.mkdirSync(path.dirname(filename), { recursive: true });
  fs.writeFileSync(filename, data, { flag: 'wx', mode: 0o644 });
  fs.chmodSync(filename, 0o644);
  return { path: path.relative(root, filename), bytes: data.length, sha256: hash(data), mode: fs.lstatSync(filename).mode & 0o7777 };
}
const nativeSources = process.binding('natives');
const hostSources = {};
for (const key of ['internal/errors', 'internal/source_map/prepare_stack_trace', 'internal/process/task_queues']) {
  if (typeof nativeSources[key] !== 'string') throw new Error('missing actual host formatting/async source: ' + key);
  hostSources[key] = save('node-source-snapshots/' + key.replaceAll('/', '~') + '.js.asset', Buffer.from(nativeSources[key]));
}
const previous = Error.prepareStackTrace;
const formatterSource = save('04-actual-Error-prepareStackTrace-source.asset', Buffer.from(String(previous)));
function capture(error) {
  let frames = null;
  Error.prepareStackTrace = (value, sites) => {
    frames = sites.map((site) => ({ function_name: site.getFunctionName(), method_name: site.getMethodName(),
      type_name: site.getTypeName(), file: site.getFileName(), line: site.getLineNumber(), column: site.getColumnNumber(),
      is_async: site.isAsync(), is_constructor: site.isConstructor(), is_native: site.isNative(), rendered: String(site) }));
    return previous(value, sites);
  };
  let stack;
  try { stack = error.stack; } finally { Error.prepareStackTrace = previous; }
  return { name: error.name, message: error.message, stack, frames,
    stack_UTF16_units: Array.from({ length: stack.length }, (_, index) => stack.charCodeAt(index)),
    stack_UTF8_encoding: { bytes: Buffer.byteLength(stack), sha256: hash(Buffer.from(stack)), base64: Buffer.from(stack).toString('base64') } };
}
const constructors = [];
for (const [kind, name] of [['Error', 'Error'], ['DOMException', 'ResearchDenied'], ['DOMException', ''], ['DOMException', 'TimeoutError']]) {
  for (const message of ['', '새 입력 🙂\nsecond line\r\t', String.fromCharCode(0xd800) + '\u0000']) {
    const error = kind === 'Error' ? new Error(message) : new DOMException(message, name);
    const observed = capture(error);
    constructors.push({ input: { kind, name, message }, observed,
      first_line_is_not_a_complete_header_when_message_contains_newline: message.includes('\n') });
  }
}
const moduleSource = 'export default async function researchHandler(raise, suspend) { if (suspend) await Promise.resolve(); raise(); }\n';
const moduleSeal = save('04-unrecorded-namespace-module-source.mjs.asset', Buffer.from(moduleSource));
const ownModule = new vm.SourceTextModule(moduleSource, { identifier: pathToFileURL(path.join(root, moduleSeal.path)).href });
await ownModule.link(() => { throw new Error('unrecorded own control has no imports'); });
await ownModule.evaluate();
const namespace = [];
for (const suspend of [false, true]) {
  const raise = () => { throw new Error('unrecorded namespace/await control'); };
  let observed;
  try { await ownModule.namespace.default(raise, suspend); } catch (error) { observed = capture(error); }
  namespace.push({ suspend, actual_namespace_tag: ownModule.namespace[Symbol.toStringTag], observed });
}
const streams = [];
for (const [highWaterMark, delivered] of [[0, 0], [0, 1], [0, 3], [1, 0]]) {
  let pulls = 0;
  const effects = [];
  const readable = new ReadableStream({ pull(controller) {
    effects.push({ phase: 'pull', index: pulls });
    if (pulls === delivered) {
      const error = new Error('unrecorded controlled reader fault ' + delivered);
      controller.error(error);
    } else { controller.enqueue(new Uint8Array([pulls])); pulls += 1; }
  } }, { highWaterMark });
  if (highWaterMark) await Promise.resolve();
  const reader = readable.getReader();
  let observed;
  try { while (true) { effects.push({ phase: 'reader.read' }); const result = await reader.read(); if (result.done) break; } }
  catch (error) { observed = capture(error); }
  finally { reader.releaseLock(); }
  streams.push({ highWaterMark, delivered, effects, observed,
    original_recorder_stream_profile: highWaterMark === 0 });
}
const result = { schema: 'krds/unrecorded-actual-host-stack-control-observations@1', actual_Node_version: process.version,
  exec_args: process.execArgv, stack_trace_limit: Error.stackTraceLimit, source_maps_enabled: process.sourceMapsEnabled ?? null,
  formatter_source: formatterSource, host_formatting_and_async_sources: hostSources,
  constructors, namespace, streams, restored_prepareStackTrace: Error.prepareStackTrace === previous,
  original_upstream_source_imported_or_callback_executed: false, native_Rust_callback_executed: false,
  these_are_host_semantic_research_controls_and_not_native_qualification: true,
  recorded_expected_stack_values_read: false, service_network_or_canonical_source_cache_index_write: false };
const seal = save('04-unrecorded-host-stack-controls.json', Buffer.from(JSON.stringify(result, null, 2) + '\n'));
process.stdout.write(JSON.stringify({ report: seal, constructors: constructors.length, namespace: namespace.length, streams: streams.length,
  restored_prepareStackTrace: result.restored_prepareStackTrace }) + '\n');
