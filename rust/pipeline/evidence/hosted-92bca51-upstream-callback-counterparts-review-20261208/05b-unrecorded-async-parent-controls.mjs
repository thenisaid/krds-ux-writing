import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { createHash } from 'node:crypto';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../..');
const sha = (data) => createHash('sha256').update(data).digest('hex');
function save(name, data) {
  const filename = path.join(here, name);
  fs.writeFileSync(filename, data, { flag: 'wx', mode: 0o644 });
  fs.chmodSync(filename, 0o644);
  return { path: path.relative(root, filename), bytes: data.length, sha256: sha(data),
    mode: fs.lstatSync(filename).mode & 0o7777 };
}
const previous = Error.prepareStackTrace;
function capture(error) {
  let frames;
  Error.prepareStackTrace = (value, sites) => {
    frames = sites.map((site) => ({ function_name: site.getFunctionName(),
      method_name: site.getMethodName(), type_name: site.getTypeName(),
      file: site.getFileName(), line: site.getLineNumber(), column: site.getColumnNumber(),
      is_async: site.isAsync(), is_constructor: site.isConstructor(), is_native: site.isNative(),
      rendered: String(site) }));
    return previous(value, sites);
  };
  let stack;
  try { stack = error.stack; } finally { Error.prepareStackTrace = previous; }
  return { name: error.name, message: error.message, stack, frames,
    stack_UTF16_units: Array.from({ length: stack.length }, (_, i) => stack.charCodeAt(i)),
    stack_UTF8_encoding: { bytes: Buffer.byteLength(stack), sha256: sha(Buffer.from(stack)),
      base64: Buffer.from(stack).toString('base64') } };
}
const source = [
  'export default async function researchParent(phase, collect, events) {',
  "  events.push('parent-enter');",
  "  if (phase === 'callee-before-await' || phase === 'callee-after-await') {",
  '    await researchCallee(phase, collect, events);',
  '    return;',
  '  }',
  '  await Promise.resolve();',
  "  events.push('parent-resumed');",
  '  (async () => {',
  "    if (phase === 'background-after-await') await Promise.resolve();",
  "    events.push('background-error-create');",
  "    collect(new Error('새 source phase 🦭\\nnext'));",
  '  })();',
  "  events.push('parent-return');",
  '}',
  'async function researchCallee(phase, collect, events) {',
  "  events.push('callee-enter');",
  "  if (phase === 'callee-after-await') await Promise.resolve();",
  "  events.push('callee-error-create');",
  "  collect(new Error('새 callee phase 🦭\\nnext'));",
  '}',
  '',
].join('\n');
const moduleSource = save('05b-unrecorded-async-parent-module.mjs.asset', Buffer.from(source));
const own = new vm.SourceTextModule(source, { identifier: pathToFileURL(path.join(root, moduleSource.path)).href });
await own.link(() => { throw new Error('own unrecorded host control has no imports'); });
await own.evaluate();
const controls = [];
for (const phase of ['callee-before-await', 'callee-after-await', 'background-before-await', 'background-after-await']) {
  const events = [];
  let observed;
  await own.namespace.default(phase, (error) => { observed = capture(error); }, events);
  if (!observed) throw new Error('unrecorded host control failed to reach its declared own error path');
  controls.push({ phase, events, observed });
}
const report = { schema: 'krds/unrecorded-host-async-parent-controls@1', actual_Node_version: process.version,
  actual_V8_version: process.versions.v8, module_source: moduleSource, controls,
  restored_prepareStackTrace: Error.prepareStackTrace === previous,
  upstream_or_native_callbacks_executed: false, oracle_contract_or_corpus_read: false,
  expected_upstream_stacks_read: false, canonical_source_cache_corpus_or_index_writes: false,
  these_are_unrecorded_host_semantic_controls_and_not_runtime_qualification: true };
process.stdout.write(JSON.stringify({ report: save('05b-unrecorded-async-parent-controls.json',
  Buffer.from(JSON.stringify(report, null, 2) + '\n')), controls: controls.length }) + '\n');
