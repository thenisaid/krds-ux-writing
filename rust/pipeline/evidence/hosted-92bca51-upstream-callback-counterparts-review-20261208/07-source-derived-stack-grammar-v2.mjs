import fs from 'node:fs';
import { createHash } from 'node:crypto';

// Source-ready research grammar. Its only data dependency is compiler-derived
// source metadata. It never opens an oracle, corpus, recorded stack or handler.
const metadataURL = new URL('./06-source-derived-stack-sites-host-flags-v2.json', import.meta.url);
const metadataBytes = fs.readFileSync(metadataURL);
const metadataStat = fs.lstatSync(metadataURL);
const digest = (data) => createHash('sha256').update(data).digest('hex');
export const metadataIdentity = Object.freeze({ bytes: 93943,
  sha256: '42e78c3f4ded80666d39e8176b8b350627f7db793322009c8970438f47ce3942', mode: 0o644 });
if (!metadataStat.isFile() || metadataStat.nlink !== 1 || (metadataStat.mode & 0o7777) !== metadataIdentity.mode
    || metadataBytes.length !== metadataIdentity.bytes || digest(metadataBytes) !== metadataIdentity.sha256) {
  throw new Error('source-derived stack metadata bytes/mode differ');
}
const metadata = JSON.parse(metadataBytes);
if (metadata.schema !== 'krds/source-derived-callback-stack-site-metadata@1'
    || metadata.expected_oracle_stacks_contract_or_corpus_read !== false
    || metadata.host.stack_trace_limit !== 10 || metadata.host.source_maps_enabled !== false) {
  throw new Error('unsupported source/host stack metadata');
}
export const sourceHost = Object.freeze({ ...metadata.host });
export const faultSites = Object.freeze(['mock-api-throw', 'mock-api-stream-error',
  'mock-kv-incr-throw', 'mock-kv-expire-throw']);
export const pullTriggers = Object.freeze(['reader-empty-queue', 'reader-queued-chunk',
  'controller-start-fulfilled', 'controller-pull-again-fulfilled']);

function keys(value, expected, description) {
  if (!value || typeof value !== 'object' || Array.isArray(value)
      || Object.keys(value).sort().join('\0') !== [...expected].sort().join('\0')) {
    throw new Error('missing or additional ' + description + ' fields');
  }
}
function text(value) {
  if (typeof value === 'string') return value;
  keys(value, ['utf16_units'], 'logical error text');
  if (!Array.isArray(value.utf16_units)
      || !value.utf16_units.every((unit) => Number.isInteger(unit) && unit >= 0 && unit <= 0xffff)) {
    throw new Error('error text requires exact UTF16 code units');
  }
  let result = '';
  for (let offset = 0; offset < value.utf16_units.length; offset += 4096) {
    result += String.fromCharCode(...value.utf16_units.slice(offset, offset + 4096));
  }
  return result;
}
export function formatErrorHeader(nameValue, messageValue) {
  const name = text(nameValue);
  const message = text(messageValue);
  return name === '' ? message : message === '' ? name : name + ': ' + message;
}

// Only the V8 CallSite shapes proved by the independent host controls are
// supported. Alias/eval/native-only shapes require an additional counterpart.
export function formatHostFrame(fields) {
  const { function_name: fn, method_name: method, type_name: type, file, line, column,
    is_async: asyncFrame, is_constructor: constructorFrame, is_native: nativeFrame } = fields;
  if (![fn, method, type].every((part) => part === null || typeof part === 'string')
      || typeof file !== 'string' || !Number.isInteger(line) || line < 1
      || !Number.isInteger(column) || column < 1
      || typeof asyncFrame !== 'boolean' || typeof constructorFrame !== 'boolean'
      || typeof nativeFrame !== 'boolean' || nativeFrame || fields.is_eval === true
      || fields.is_promise_all === true || (constructorFrame && asyncFrame)) {
    throw new Error('unproved host CallSite shape');
  }
  if (fn && method && fn !== method && !fn.endsWith('.' + method)) {
    throw new Error('unproved V8 method alias frame');
  }
  const location = file + ':' + line + ':' + column;
  let name;
  if (constructorFrame) name = 'new ' + (fn || '<anonymous>');
  else if (fn && fn.startsWith('[') && fn.endsWith(']') && method === null) name = fn;
  else if (type) {
    const member = fn || method || '<anonymous>';
    name = member.startsWith(type + '.') ? member : type + '.' + member;
  } else name = fn || method;
  const rendered = name ? name + ' (' + location + ')' : location;
  return (asyncFrame ? 'async ' : '') + rendered;
}
export function formatStackFromHostFields(name, message, frames) {
  if (!Array.isArray(frames) || frames.length > metadata.host.stack_trace_limit) {
    throw new Error('missing frames or unproved stack-trace limit');
  }
  const header = formatErrorHeader(name, message);
  return frames.length ? header + '\n    at ' + frames.map(formatHostFrame).join('\n    at ') : header;
}
function sourceFrame(siteId, asyncFrame = false, afterClear = false) {
  const site = metadata.source_sites[siteId];
  if (!site) throw new Error('no frozen source counterpart for site ' + siteId);
  const fields = { ...site.display, file: site.location.source_url, line: site.location.line,
    column: site.location.column, is_async: asyncFrame, is_native: false };
  if (afterClear) {
    if (siteId !== 'host.stream.pull-algorithm') throw new Error('receiver-clear phase at wrong source site');
    fields.method_name = null;
  }
  return { site_id: siteId, fields, rendered: formatHostFrame(fields) };
}

export function renderReachedFault(value) {
  keys(value, ['schema', 'fault_site_id', 'platform', 'constructor', 'phase'], 'reached fault witness');
  if (value.schema !== 'krds/reached-native-callback-fault-trace@1'
      || !['vercel', 'cloudflare'].includes(value.platform) || !faultSites.includes(value.fault_site_id)) {
    throw new Error('no source-bound fault/platform counterpart');
  }
  keys(value.constructor, ['kind', 'name', 'message'], 'constructor');
  const name = text(value.constructor.name);
  const message = text(value.constructor.message);
  const kind = value.constructor.kind;
  if (!['Error', 'DOMException'].includes(kind)
      || (kind === 'Error' && name !== 'Error') || (kind === 'DOMException' && name === 'Error')) {
    throw new Error('constructor disagrees with real recorder source path');
  }
  const platform = value.platform;
  const frames = [];
  const add = (id, asyncFrame = false, afterClear = false) => frames.push(sourceFrame(id, asyncFrame, afterClear));
  if (value.fault_site_id === 'mock-api-throw') {
    if (value.phase !== 'handler-resumed-background-fetch-before-await') {
      throw new Error('missing API synchronous/background/async-parent phase counterpart');
    }
    if (kind === 'DOMException') add('host.domexception.error-construction');
    add(kind === 'Error' ? 'mock.api.error' : 'mock.api.domexception');
    add(platform + '.api.call');
    add(platform + '.background.call');
    add(platform + '.root.await', true);
  } else if (value.fault_site_id === 'mock-kv-incr-throw' || value.fault_site_id === 'mock-kv-expire-throw') {
    const route = value.fault_site_id === 'mock-kv-incr-throw' ? 'increment' : 'expiry';
    const phase = route === 'increment' ? 'kv-fetch-before-handler-first-await' : 'kv-fetch-after-increment-json-await';
    if (platform !== 'vercel' || kind !== 'Error' || value.phase !== phase) {
      throw new Error('no actual KV callback/platform/phase counterpart');
    }
    if (message !== metadata.source_sites['mock.kv.' + route + '.error'].constructor_message_literal) {
      throw new Error('KV constructor message differs from its frozen source literal');
    }
    add('mock.kv.' + route + '.error');
    add('vercel.kv.' + route + '.call');
    add('vercel.kv.parent.' + (route === 'increment' ? 'call' : 'await'), route === 'expiry');
    add('vercel.root.' + (route === 'increment' ? 'call' : 'await'), route === 'expiry');
  } else {
    keys(value.phase, ['pull_trigger', 'stack_format_timing'], 'pull/format phase');
    if (kind !== 'Error' || !pullTriggers.includes(value.phase.pull_trigger)
        || !['before-controller-clear', 'after-controller-clear'].includes(value.phase.stack_format_timing)) {
      throw new Error('missing actual stream pull or lazy-format counterpart');
    }
    add('mock.stream.error');
    add('host.stream.invoke-callback');
    add('host.stream.pull-algorithm', false, value.phase.stack_format_timing === 'after-controller-clear');
    add('host.stream.call-pull');
    if (value.phase.pull_trigger.startsWith('reader-')) {
      add('host.stream.pull-steps.' + (value.phase.pull_trigger === 'reader-empty-queue' ? 'empty' : 'queued'));
      add('host.stream.kpull');
      add('host.stream.reader-read');
      add('host.stream.public-read');
      add(platform + '.reader.call');
    } else add('host.stream.fulfilled.' + (value.phase.pull_trigger === 'controller-start-fulfilled' ? 'start' : 'again'));
  }
  const stack = formatStackFromHostFields(name, message, frames.map((frame) => frame.fields));
  return { schema: 'krds/source-derived-callback-compatibility-stack@1',
    recorded_error: { $error: true, name, message, stack },
    stack_UTF16_units: Array.from({ length: stack.length }, (_, index) => stack.charCodeAt(index)),
    stack_UTF8_encoding: { bytes: Buffer.byteLength(stack), sha256: digest(Buffer.from(stack)),
      base64: Buffer.from(stack).toString('base64') },
    frames, metadata_identity: metadataIdentity,
    compatibility_rendering_is_not_a_physical_Rust_backtrace: true,
    this_module_does_not_attest_the_reached_native_fault_witness: true,
    native_callback_or_vendor_runtime_qualification: false };
}
