import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { pathToFileURL, fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../..');
const baseline = JSON.parse(fs.readFileSync(path.join(here, '00-research-inputs-ready.json')));
const hash = (data) => createHash('sha256').update(data).digest('hex');
const seals = [];
function save(name, data) {
  const filename = path.join(here, name);
  fs.mkdirSync(path.dirname(filename), { recursive: true });
  fs.writeFileSync(filename, data, { flag: 'wx', mode: 0o644 });
  fs.chmodSync(filename, 0o644);
  const info = fs.lstatSync(filename);
  const seal = { path: path.relative(root, filename), bytes: data.length, sha256: hash(data), mode: info.mode & 0o7777 };
  seals.push(seal);
  return seal;
}
const nativeSources = process.binding('natives');
const parserKey = 'internal/deps/acorn/acorn/dist/acorn';
if (typeof nativeSources[parserKey] !== 'string') throw new Error('the actual Node host did not expose its bundled source parser');
// Only Node's own bundled parser code is loaded. Recorder/handler source is
// parsed as data and is never imported, evaluated or called.
const parserModule = { exports: {} };
new Function('exports', 'module', nativeSources[parserKey])(parserModule.exports, parserModule);
const acorn = parserModule.exports;
const parserSource = save('node-source-snapshots/' + parserKey.replaceAll('/', '~') + '.js.asset', Buffer.from(nativeSources[parserKey]));
const trees = new Map();
const sourceMap = {};
function walk(node, visit, ancestors = []) {
  if (!node || typeof node !== 'object') return;
  if (typeof node.type === 'string') visit(node, ancestors);
  const next = typeof node.type === 'string' ? [...ancestors, node] : ancestors;
  for (const [key, value] of Object.entries(node)) {
    if (['loc', 'start', 'end', 'range'].includes(key)) continue;
    if (Array.isArray(value)) for (const child of value) walk(child, visit, next);
    else if (value && typeof value === 'object') walk(value, visit, next);
  }
}
function syntaxName(node) {
  if (!node) return null;
  if (node.type === 'Identifier') return node.name;
  if (node.type === 'Literal') return typeof node.value === 'string' ? node.value : String(node.value);
  if (node.type === 'MemberExpression') return syntaxName(node.object) + (node.computed ? '[' + syntaxName(node.property) + ']' : '.' + syntaxName(node.property));
  return node.type;
}
function add(key, code, url, binding) {
  const tokens = [];
  const tree = acorn.parse(code, { ecmaVersion: 'latest', sourceType: key.startsWith('node:') ? 'script' : 'module',
    locations: true, ranges: true, onToken: tokens, allowReturnOutsideFunction: true });
  trees.set(key, { code, url, tree, tokens });
  const calls = [];
  const functions = [];
  walk(tree, (node, ancestors) => {
    if (['CallExpression', 'NewExpression', 'AwaitExpression'].includes(node.type)) {
      const called = node.type === 'AwaitExpression' ? node.argument : node;
      const fn = [...ancestors].reverse().find((parent) => /Function/.test(parent.type));
      const method = [...ancestors].reverse().find((parent) => ['MethodDefinition', 'Property'].includes(parent.type));
      calls.push({ type: node.type, callee: syntaxName(called.callee), loc: node.loc, start: node.start, end: node.end,
        function_name: fn?.id?.name ?? syntaxName(method?.key), source: code.slice(node.start, node.end).slice(0, 280) });
    }
    if (['FunctionDeclaration', 'ClassDeclaration', 'MethodDefinition'].includes(node.type)) functions.push({ type: node.type,
      name: node.id?.name ?? syntaxName(node.key), loc: node.loc, start: node.start, end: node.end });
  });
  sourceMap[key] = { source_url: url, source: binding, calls, functions };
}
for (const [name, row] of Object.entries(baseline.source_snapshots)) {
  if (!name.endsWith('.js') && !name.endsWith('.mjs')) continue;
  const code = fs.readFileSync(path.join(root, row.snapshot.path), 'utf8');
  add(name, code, pathToFileURL(path.join(root, row.original.path)).href, row.snapshot);
}
const wanted = ['internal/per_context/domexception', 'internal/webstreams/util', 'internal/webstreams/readablestream', 'internal/abort_controller'];
const unavailable = [];
for (const name of wanted) {
  const code = nativeSources[name];
  if (typeof code !== 'string') { unavailable.push(name); continue; }
  const seal = save('node-source-snapshots/' + name.replaceAll('/', '~') + '.js.asset', Buffer.from(code));
  add('node:' + name, code, 'node:' + name, seal);
}
function select(key, predicate) {
  const matches = [];
  const source = trees.get(key);
  if (!source) return null;
  walk(source.tree, (node, ancestors) => { if (predicate(node, ancestors)) matches.push(node); });
  if (matches.length !== 1) throw new Error('source-derived site must be unique: ' + key + ' (' + matches.length + ')');
  return { node: matches[0], source };
}
function point(selected, mode = 'node-start') {
  if (!selected) return null;
  const { node, source } = selected;
  let loc;
  if (mode === 'named-call') loc = node.callee.loc.start;
  else if (mode === 'call-open-paren') {
    const token = source.tokens.find((token) => token.start >= node.callee.end && token.end <= node.end && token.type.label === '(');
    if (!token) throw new Error('source-derived call parenthesis unavailable');
    loc = token.loc.start;
  } else loc = node.loc.start;
  return { source_url: source.url, line: loc.line, column: loc.column + 1, column_units: 'UTF-16',
    derivation: mode, syntax: source.code.slice(node.start, node.end).slice(0, 240) };
}
const recorder = 'rust/upstream-reference/fd64901/recorder/record-callback.mjs';
const member = (node, field) => node?.type === 'MemberExpression' && syntaxName(node.property) === field;
const sites = {};
sites.api_error_constructor = point(select(recorder, (node) => node.type === 'NewExpression' && syntaxName(node.callee) === 'Error' && member(node.arguments[0], 'message')));
sites.api_domexception_constructor = point(select(recorder, (node) => node.type === 'NewExpression' && syntaxName(node.callee) === 'DOMException'));
sites.stream_error_constructor = point(select(recorder, (node) => node.type === 'NewExpression' && syntaxName(node.callee) === 'Error' && member(node.arguments[0], 'read_error_message')));
for (const route of ['incr', 'expire']) {
  sites['kv_' + route + '_constructor'] = point(select(recorder, (node, ancestors) => node.type === 'NewExpression' && syntaxName(node.callee) === 'Error'
    && ancestors.some((parent) => parent.type === 'IfStatement' && member(parent.test, route + '_throw'))));
}
for (const [handler, relative, exported] of [['vercel', 'api/generate.js', 'handler'], ['cloudflare', 'functions/api/generate.js', 'onRequestPost']]) {
  const key = 'rust/upstream-reference/fd64901/source/' + relative;
  const apiFetch = select(key, (node, ancestors) => node.type === 'CallExpression' && syntaxName(node.callee) === 'fetch'
    && ancestors.some((parent) => parent.type === 'ArrowFunctionExpression' && parent.async));
  sites[handler + '_api_fetch'] = point(apiFetch, 'named-call');
  sites[handler + '_background_call'] = point(select(key, (node) => node.type === 'CallExpression' && node.callee.type === 'ArrowFunctionExpression' && node.callee.async), 'call-open-paren');
  sites[handler + '_reader_read'] = point(select(key, (node) => node.type === 'CallExpression' && syntaxName(node.callee) === 'reader.read'), 'call-open-paren');
  const rootCall = select(recorder, (node) => node.type === 'CallExpression' && syntaxName(node.callee) === (handler === 'vercel' ? 'module.default' : 'module[callbackName]'));
  sites[handler + '_root_call_sync'] = point(rootCall, 'call-open-paren');
  sites[handler + '_root_call_async'] = point(select(recorder, (node) => node.type === 'AwaitExpression' && syntaxName(node.argument.callee) === (handler === 'vercel' ? 'module.default' : 'module[callbackName]')));
  sites[handler + '_export_name'] = select(key, (node) => node.type === 'FunctionDeclaration' && node.id?.name === exported).node.id.name;
}
const vercel = 'rust/upstream-reference/fd64901/source/api/generate.js';
sites.kv_handler_sync = point(select(vercel, (node) => node.type === 'CallExpression' && syntaxName(node.callee) === 'checkRateLimitKV'), 'named-call');
sites.kv_handler_async = point(select(vercel, (node) => node.type === 'AwaitExpression' && syntaxName(node.argument.callee) === 'checkRateLimitKV'));
for (const route of ['incr', 'expire']) {
  sites['kv_' + route + '_fetch'] = point(select(vercel, (node) => node.type === 'CallExpression' && syntaxName(node.callee) === 'fetch'
    && node.arguments[0]?.type === 'TemplateLiteral' && node.arguments[0].quasis.some((part) => part.value.raw.includes('/' + route + '/'))), 'named-call');
}
const metadata = { schema: 'krds/actual-node-source-position-research@1', upstream: baseline.upstream,
  actual_Node_version: process.version, actual_Node_executable: { path: process.execPath, ...(() => { const data = fs.readFileSync(process.execPath);
    return { bytes: data.length, sha256: hash(data), mode: fs.lstatSync(process.execPath).mode & 0o7777 }; })() },
  actual_exec_args: process.execArgv, parser_version: acorn.version, bundled_parser_source: parserSource,
  actual_Error_stackTraceLimit: Error.stackTraceLimit, actual_Error_prepareStackTrace_defined: Error.prepareStackTrace !== undefined,
  actual_DOMException_name: DOMException.name,
  actual_reader_constructor: ReadableStreamDefaultReader.name,
  actual_controller_symbol_methods: Object.getOwnPropertySymbols(ReadableStreamDefaultController.prototype).map((symbol) => ({ symbol: symbol.description,
    function_name: Object.getOwnPropertyDescriptor(ReadableStreamDefaultController.prototype, symbol)?.value?.name ?? null })),
  unavailable_host_sources: unavailable, source_maps: sourceMap, source_derived_sites: sites,
  recorded_expected_stack_values_read: false, upstream_callbacks_imported_evaluated_or_executed: false,
  canonical_or_private_implementation_or_cache_writes: false, created_source_snapshot_seals: seals };
const result = save('01-actual-node-source-positions.json', Buffer.from(JSON.stringify(metadata, null, 2) + '\n'));
process.stdout.write(JSON.stringify({ result, source_files: Object.keys(sourceMap).length, sites, unavailable_host_sources: unavailable }) + '\n');
