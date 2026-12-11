import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { isDeepStrictEqual } from 'node:util';
import { renderFaultCounterpart } from './compatibility/callback-faults.mjs';
import { loadHostReference } from './host-reference.mjs';

// This verifier constructs only declared host/mock inputs. Immutable upstream
// callback observations are read by the comparison side and never sent to Rust.
const upstream = 'fd6490132f27a103f29da14e9f5c610231de6669';
const protocol = 'krds/native-callback-probe@1';
const identities = {
  'source-manifest.json': [59752, '90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696'],
  'oracle-contract.json': [1159790, '12bcffb7024b9f535e39c1b61d8fd8c9b8a449b7f984ea430a93b70ba7c7c1cc'],
  'oracle-corpus.jsonl': [32203796, '9b282ae026a084458c72ac4218875d4e680477a24e399ac37c886d36e03e4886'],
  'oracle-repeat-comparison.json': [1052780, 'e0a4c4034c9a090b3b3f5f17d365aa85d3cb8caad6c1805fc3bd0f647e69a195'],
  'recorder/record-callback.mjs': [14146, '07dbcb9c0a4f04ed6a641103202d73e29254dfd7ff053bd1f5a1845889520c81'],
  'reference.json': [8441, '0e5ec574921efade2a85a8e8182810a8caf4bff34aac5907dc8f1eea0521a10e'],
};
const options = {};
for (let index = 2; index < process.argv.length; index += 2) {
  const name = process.argv[index];
  if (!['--root', '--reference', '--native', '--binding', '--out', '--case', '--json-bom-count', '--host-controls', '--kv-transport'].includes(name)
      && !['--host-reference', '--host-reference-sha256'].includes(name)
      || name in options || process.argv[index + 1] === undefined) throw new Error('invalid verifier argument: ' + name);
  options[name] = process.argv[index + 1];
}
for (const name of ['--root', '--reference', '--native', '--binding', '--out']) {
  if (!(name in options)) throw new Error('required verifier argument: ' + name);
}
const root = path.resolve(options['--root']);
const reference = path.resolve(options['--reference']);
const native = path.resolve(options['--native']);
const bindingPath = path.resolve(options['--binding']);
const out = path.resolve(options['--out']);
const bomCount = Number(options['--json-bom-count'] ?? 2);
if (![1, 2].includes(bomCount)) throw new Error('JSON BOM host metadata must be exactly one or two');
const hash = (data) => createHash('sha256').update(data).digest('hex');
const bytes = (input) => {
  const data = Buffer.from(input);
  return { bytes: data.length, sha256: hash(data), base64: data.toString('base64') };
};
const relative = (name) => path.relative(root, name);
const state = (info) => [info.dev, info.ino, info.size, info.mtimeNs, info.mode, info.nlink].map(String).join(':');
const consumed = new Map();
function read(name) {
  const before = fs.lstatSync(name, { bigint: true });
  if (!before.isFile() || before.nlink !== 1n) throw new Error('nonordinary verifier input: ' + name);
  const data = fs.readFileSync(name);
  const after = fs.lstatSync(name, { bigint: true });
  if (state(before) !== state(after) || BigInt(data.length) !== after.size) throw new Error('input changed during read: ' + name);
  const seal = { path: relative(name), bytes: data.length, sha256: hash(data), mode: Number(after.mode & 0o7777n) };
  consumed.set(name, seal);
  return { data, seal };
}
const sameSeal = (actual, expected) => ['bytes', 'sha256', 'mode'].every((key) => actual[key] === expected[key]);
function bound(expected) {
  const name = path.isAbsolute(expected.path) ? expected.path : path.resolve(root, expected.path);
  const actual = read(name);
  if (!sameSeal(actual.seal, expected)) throw new Error('bound byte/mode identity differs: ' + expected.path);
  return actual;
}
function save(name, data) {
  const filename = path.join(out, name);
  fs.mkdirSync(path.dirname(filename), { recursive: true });
  fs.writeFileSync(filename, data, { flag: 'wx', mode: 0o644 });
  fs.chmodSync(filename, 0o644);
  return read(filename).seal;
}
const saveJSON = (name, value) => save(name, Buffer.from(JSON.stringify(value, null, 2) + '\n'));
function fromBytes(value) {
  if (!value || typeof value.base64 !== 'string') throw new Error('missing literal byte input');
  const data = Buffer.from(value.base64, 'base64');
  if (data.length !== value.bytes || data.toString('base64') !== value.base64
      || (value.sha256 !== undefined && hash(data) !== value.sha256)) throw new Error('literal bytes differ from their size/hash/canonical encoding');
  return data;
}
function completeBytes(value) {
  if (value && typeof value === 'object' && 'base64' in value) return bytes(fromBytes(value));
  if (Array.isArray(value)) return value.map(completeBytes);
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([key, child]) => [key, completeBytes(child)]));
  return value;
}
function headerObservation(headers) {
  const fields = [...headers.entries()];
  return { fields, field_bytes: fields.map(([name, value]) => ({ name: bytes(Buffer.from(name)), value: bytes(Buffer.from(value)) })),
    mock_serialized_block: bytes(Buffer.from(fields.map(([name, value]) => name + ': ' + value + '\r\n').join('') + '\r\n')),
    serialization_is_provider_wire: false };
}
function originalHeaderBytes(fields) {
  return fields.map(([name, value]) => ({ name: bytes(Buffer.from(String(name))), value: bytes(Buffer.from(String(value))) }));
}
function mockABI(step) {
  const reply = step.mock.api;
  let response = null;
  if (reply.kind === 'sse') response = new Response(new ReadableStream({}, { highWaterMark: 0 }),
    { status: reply.status, headers: { 'Content-Type': 'text/event-stream' } });
  else if (reply.kind === 'http-error') response = new Response(fromBytes(reply.body), { status: reply.status });
  else if (reply.kind === 'no-body') response = new Response(null, { status: reply.status });
  else if (reply.kind !== 'throw') throw new Error('undeclared API mock kind');
  return { response_headers: response ? [...response.headers.entries()] : [],
    api_error: { name: reply.name ?? 'Error', message: reply.message ?? '' },
    read_error: { name: 'Error', message: reply.read_error_message ?? '' },
    // These messages are the frozen recorder's local mock errors, never API answers.
    kv_errors: { incr: { name: 'Error', message: 'deterministic local KV increment refusal' },
      expire: { name: 'Error', message: 'deterministic local KV expiry refusal' } } };
}
function makeInput(contract, scenario, handler) {
  let now = contract.clock.initial_ms;
  const requestSnapshots = [];
  const steps = scenario.steps.map((step) => {
    now += step.advance_fixed_clock_ms;
    const init = { method: step.request.method, headers: step.request.header_fields };
    if (step.request.body !== null) init.body = fromBytes(step.request.body);
    const request = new Request(step.request.url, init);
    requestSnapshots.push({ url: request.url, method: request.method, headers: headerObservation(request.headers),
      literal_body: step.request.body, body_used_before: request.bodyUsed, service_env: step.service_env, fixed_clock_ms: now });
    return { request: { ...step.request, method: request.method, url: request.url,
      effective_headers: Object.fromEntries(request.headers.entries()) }, service_env: step.service_env,
      advance_fixed_clock_ms: step.advance_fixed_clock_ms, mock: step.mock, mock_abi: mockABI(step) };
  });
  return { input: { protocol, id: scenario.id, handler, initial_clock_ms: contract.clock.initial_ms,
    host: { request_json_bom_count: bomCount, provider_dispatch: false,
      abort_timeout_ms: contract.transport.native_AbortSignal_timeout_ms,
      runtime: 'explicit Node WHATWG mock ABI; no vendor dispatch or timer enforcement claim' }, steps }, requestSnapshots };
}
function gap(list, channel, reason) { list.push({ channel, reason }); }
function fetchProjection(raw, host, timeouts, gaps, channel, timers) {
  let signal = null;
  let timer = null;
  if (raw.uses_declared_host_api_deadline) {
    timer = timers?.[raw.actual_production_timer_index];
    if (!timer || timer.source !== 'production ApiDeadline' || timer.actual_tokio_sleep !== true
        || timer.milliseconds !== host.abort_timeout_ms || timer.absolute_edge_budget !== true
        || !Number.isSafeInteger(timer.actual_waits) || timer.actual_waits < 1
        || !Number.isSafeInteger(timer.actual_timer_polls) || timer.actual_timer_polls < timer.actual_waits
        || typeof timer.aborted_at_creation !== 'boolean' || typeof timer.expired !== 'boolean') {
      gap(gaps, channel + '.signal', 'an actual polled production deadline witness is missing');
    } else {
      // The ABI object reflects the witnessed Rust cancellation token. Its
      // timer is the actually polled production primitive, not a new JS timer.
      const controller = new AbortController();
      if (timer.expired) controller.abort();
      signal = controller.signal;
      timeouts.push({ milliseconds: timer.milliseconds, native_signal: signal instanceof AbortSignal,
        aborted_at_creation: timer.aborted_at_creation });
    }
  }
  return { literal_target: raw.literal_target, target_bytes: bytes(Buffer.from(raw.literal_target)), method: raw.method,
    original_header_fields: raw.original_header_fields, original_header_field_bytes: originalHeaderBytes(raw.original_header_fields),
    normalized_headers: headerObservation(new Headers(raw.original_header_fields)), body: raw.body === null ? null : bytes(fromBytes(raw.body)),
    signal: signal ? { native_abort_signal: signal instanceof AbortSignal, timeout_ms: timer.milliseconds,
      aborted: timer.aborted_at_creation } : null };
}

function verifyKVLifecycle(item, step, gaps, prefix) {
  const events = item.actual_native_KV_lifecycle;
  if (!Array.isArray(events)) {
    if (item.actual_native_KV_loopback_wire.length) gap(gaps, prefix + '.actual_native_KV_lifecycle', 'actual native KV lifecycle witnesses missing');
    return;
  }
  const declared = events.filter(event => event.kind === 'kv-request-declared');
  if (declared.length !== item.actual_native_KV_loopback_wire.length) throw new Error('KV declaration and actual wire counts differ');
  const ids = new Set();
  for (const [index, request] of declared.entries()) {
    if (!Number.isSafeInteger(request.request_id) || ids.has(request.request_id)) throw new Error('unstable or duplicate KV request identity');
    ids.add(request.request_id);
    const url = new URL(request.url);
    if (url.origin !== 'http://127.0.0.1:18081' || request.method !== 'POST' || request.body !== null)
      throw new Error('KV logical declaration crossed the bounded transport boundary');
    const wire = item.actual_native_KV_loopback_wire[index];
    const raw = fromBytes(wire.request);
    const boundary = raw.indexOf('\r\n\r\n');
    if (boundary < 0 || !raw.subarray(boundary + 4).equals(fromBytes(wire.body))) throw new Error('KV retained raw body differs');
    const lines = raw.subarray(0, boundary).toString('latin1').split('\r\n');
    const [method, target, version] = lines.shift().split(' ');
    if (method !== request.method || target !== url.pathname + url.search || version !== 'HTTP/1.1'
        || wire.method !== method || wire.target !== target || fromBytes(wire.body).length !== 0)
      throw new Error('actual KV method/target/body bytes differ from the reached source declaration');
    const headers = lines.map(line => {
      const separator = line.indexOf(':');
      if (separator < 0) throw new Error('malformed retained actual KV header');
      return [line.slice(0, separator).toLowerCase(), line.slice(separator + 1).trimStart()];
    });
    if (!isDeepStrictEqual(headers, wire.all_wire_header_fields)) throw new Error('KV parsed header fields differ from raw wire');
    for (const [name, value] of new Headers(request.header_fields)) {
      const actual = headers.filter(([key]) => key === name);
      if (actual.length !== 1 || actual[0][1] !== value) throw new Error('actual source-controlled KV header bytes differ');
    }
    const own = events.filter(event => event.request_id === request.request_id);
    const received = own.filter(event => event.kind === 'kv-response-received');
    const failed = own.filter(event => event.kind === 'kv-request-failed');
    const throws = step.mock.kv[request.route === 'kv-incr' ? 'incr_throw' : 'expire_throw'];
    if (throws) {
      if (received.length || failed.length !== 1 || failed[0].actual_transport_failure !== true)
        throw new Error('KV transport refusal lacks its actual production counterpart');
      continue;
    }
    if (received.length !== 1 || received[0].status !== 200 || failed.length) throw new Error('KV successful headers counterpart differs');
    const readers = own.filter(event => event.kind === 'kv-body-reader-acquired');
    const completed = own.filter(event => event.kind === 'kv-body-read-completed');
    const dropped = own.filter(event => event.kind === 'kv-response-dropped');
    if (dropped.length !== 1 || dropped[0].actual_native_response_ownership_released !== true)
      throw new Error('KV actual response-drop counterpart missing');
    if (request.route === 'kv-incr') {
      const expected = Buffer.from(JSON.stringify({ result: step.mock.kv.incr_result }));
      if (readers.length !== 1 || completed.length !== 1 || completed[0].body_read_succeeded !== true
          || completed[0].exclusive_body_reader !== true || completed[0].body_used !== true
          || !Buffer.from(completed[0].actual_response_bytes).equals(expected) || dropped[0].actual_body_read !== true)
        throw new Error('KV actual increment body read/bytes/ownership counterpart differs');
    } else if (request.route === 'kv-expire') {
      if (readers.length || completed.length || dropped[0].actual_body_read !== false)
        throw new Error('KV expiry body was consumed instead of left unread');
    } else throw new Error('unknown native KV route witness');
    const responseStates = item.mock_response_final_states.filter(value => value.route === request.route);
    if (responseStates.length !== 1 || responseStates[0].body_used !== (request.route === 'kv-incr')
        || responseStates[0].body_locked !== (request.route === 'kv-incr')) {
      throw new Error('KV JSON reader-lock retention or unconsumed expiry state differs');
    }
    if (!hostControls) gap(gaps, prefix + '.mock_response_final_states',
      'the actual pinned Node JSON reader-lock controls have not been consumed');
  }
}
const simpleEffects = new Set(['mock-api-throw', 'mock-kv-incr-throw', 'mock-kv-expire-throw', 'mock-api-stream-pull',
  'mock-api-stream-error', 'mock-api-stream-end', 'mock-api-stream-chunk', 'mock-api-stream-cancel']);
function verifyPhysicalKVTransport(item, original, gaps, prefix) {
  if (!item.actual_native_KV_loopback_wire.length) return null;
  if (!original) {
    gap(gaps, prefix + '.actual_native_KV_loopback_wire', 'the actual original Node Fetch transport supplement is missing');
    return null;
  }
  const nativeWire = item.actual_native_KV_loopback_wire;
  const originalWire = original.actual_original_KV_loopback_wire;
  const declarations = item.actual_native_KV_lifecycle.filter(event => event.kind === 'kv-request-declared');
  if (nativeWire.length !== originalWire.length || declarations.length !== original.actual_logical_KV_requests.length) {
    throw new Error('actual original/native KV request counts differ');
  }
  const requests = [];
  for (let index = 0; index < nativeWire.length; index += 1) {
    const nativeRequest = nativeWire[index];
    const originalRequest = originalWire[index];
    const declaration = declarations[index];
    const logical = original.actual_logical_KV_requests[index];
    if (nativeRequest.route !== originalRequest.route || nativeRequest.route !== declaration.route
        || logical.route !== declaration.route || nativeRequest.target !== originalRequest.target
        || nativeRequest.method !== originalRequest.method || nativeRequest.loopback_only !== true
        || originalRequest.loopback_only !== true || !fromBytes(nativeRequest.body).equals(fromBytes(originalRequest.body))) {
      throw new Error('actual original/native KV method, target, body or route bytes differ');
    }
    if (declaration.url !== logical.request.literal_target || declaration.method !== logical.request.method
        || declaration.body !== logical.request.body
        || !isDeepStrictEqual(declaration.header_fields, logical.request.original_header_fields)) {
      throw new Error('actual original/native source-controlled KV request fields differ');
    }
    const sourceHeaders = [...new Headers(declaration.header_fields)];
    for (const header of sourceHeaders) {
      if (originalRequest.all_wire_header_fields.filter(value => isDeepStrictEqual(value, header)).length !== 1
          || nativeRequest.all_wire_header_fields.filter(value => isDeepStrictEqual(value, header)).length !== 1) {
        throw new Error('actual original/native source-controlled KV header bytes differ');
      }
    }
    if (nativeRequest.transport_refused !== originalRequest.transport_refused) {
      throw new Error('actual original/native KV transport failure branches differ');
    }
    if (nativeRequest.transport_refused) {
      if (nativeRequest.response !== null || originalRequest.response !== null
          || nativeRequest.response_body !== null || originalRequest.response_body !== null) {
        throw new Error('KV refused transport fabricated a response');
      }
    } else if (nativeRequest.actual_write_completed !== true || originalRequest.actual_write_completed !== true
        || !fromBytes(nativeRequest.response).equals(fromBytes(originalRequest.response))
        || !fromBytes(nativeRequest.response_body).equals(fromBytes(originalRequest.response_body))) {
      throw new Error('actual original/native KV response wire/body bytes or write completion differ');
    }
    const names = new Set(sourceHeaders.map(([name]) => name));
    requests.push({ request_id: declaration.request_id, source_controlled_request: declaration,
      actual_original_request: originalRequest, actual_native_request: nativeRequest,
      original_transport_generated_headers: originalRequest.all_wire_header_fields.filter(([name]) => !names.has(name)),
      native_transport_generated_headers: nativeRequest.all_wire_header_fields.filter(([name]) => !names.has(name)),
      all_raw_request_bytes_identical: fromBytes(nativeRequest.request).equals(fromBytes(originalRequest.request)) });
  }
  const states = item.mock_response_final_states.filter(value => value.route.startsWith('kv-'))
    .map(value => ({ route: value.route, status: value.status, body_used: value.body_used, body_locked: value.body_locked }));
  if (!isDeepStrictEqual(states, original.actual_original_KV_response_properties)) {
    throw new Error('actual original KV reader states differ from the witnessed native compatibility states');
  }
  const response = item.response && { status: item.response.status, headers: [...new Headers(item.response.raw_headers)],
    body: bytes(fromBytes(item.response.body)), body_chunks: item.response.body_chunks.map(value => bytes(fromBytes(value))) };
  if (!isDeepStrictEqual(response, original.response) || item.request_body_used_after !== original.request_body_used_after) {
    throw new Error('actual original/native callback response or request consumption differs with physical KV transport');
  }
  return { requests, original_response_properties: original.actual_original_KV_response_properties,
    native_lifecycle: item.actual_native_KV_lifecycle, original_transport_errors: original.actual_original_KV_transport_errors,
    source_controlled_request_and_response_contract_equal: true,
    backend_generated_headers_and_actual_ownership_retained_separately: true };
}
async function project(raw, snapshots, input, sourceLayout = null) {
  const gaps = [];
  const faultCounterparts = [];
  const physicalCounterparts = [];
  if (bomCount !== 2) gap(gaps, 'host.request_json_bom_count', 'the immutable corpus is Node two-BOM; no actual workerd one-BOM callback corpus is available');
  const observations = [];
  if (!Array.isArray(raw.observations) || raw.observations.length !== snapshots.length) throw new Error('missing native step counterpart');
  for (let index = 0; index < raw.observations.length; index += 1) {
    const item = raw.observations[index];
    if (!isDeepStrictEqual(item.request, input.steps[index].request)) throw new Error('native request identity differs from explicit protocol input');
    const prefix = 'observations[' + index + ']';
    let response = null;
    if (item.response) {
      const data = item.response;
      const chunks = data.body_chunks.map(fromBytes);
      const body = Buffer.concat(chunks);
      if (!body.equals(fromBytes(data.body))) throw new Error('native concatenated response chunks differ from retained body bytes');
      const readable = data.has_body ? new ReadableStream({ start(controller) {
        for (const chunk of chunks) controller.enqueue(chunk);
        controller.close();
      } }, { highWaterMark: 0 }) : null;
      const hostResponse = new Response(readable, { status: data.status, headers: data.raw_headers });
      response = { status: hostResponse.status, status_text: hostResponse.statusText, headers: headerObservation(hostResponse.headers),
        type: hostResponse.type, url: hostResponse.url, redirected: hostResponse.redirected, has_body: hostResponse.body !== null,
        body_used_before_drain: hostResponse.bodyUsed };
      const drained = [];
      if (hostResponse.body) {
        const reader = hostResponse.body.getReader();
        try { while (true) { const result = await reader.read(); if (result.done) break; drained.push(Buffer.from(result.value)); } }
        finally { reader.releaseLock(); }
      }
      response.body_used_after_drain = hostResponse.bodyUsed;
      response.body = bytes(Buffer.concat(drained));
      response.body_chunks = drained.map(bytes);
      response.body_utf8 = Buffer.concat(drained).toString('utf8');
    }
    const timeouts = [];
    verifyKVLifecycle(item, input.steps[index], gaps, prefix);
    const effects = [];
    for (const [offset, effect] of item.ordered_local_mock_effects.entries()) {
      const channel = prefix + '.ordered_local_mock_effects[' + offset + ']';
      if (effect.kind.endsWith('-fetch')) {
        if (!['mock-api-fetch', 'mock-kv-incr-fetch', 'mock-kv-expire-fetch'].includes(effect.kind)) throw new Error('unmapped native fetch effect');
        effects.push({ kind: effect.kind, request: fetchProjection(effect.request, input.host, timeouts, gaps, channel + '.request', item.actual_production_timers) });
        continue;
      }
      if (effect.kind === 'mock-api-response') {
        effects.push({ kind: effect.kind, status: effect.status, status_text: effect.status_text,
          headers: headerObservation(new Headers(effect.raw_headers)), has_body: effect.has_body });
        continue;
      }
      if (!simpleEffects.has(effect.kind)) throw new Error('unmapped meaningful native effect: ' + effect.kind);
      const value = completeBytes(effect);
      if (effect.error?.stack === null) {
        try {
          const counterpart = await renderFaultCounterpart(effect, item, input.steps[index], raw.handler, sourceLayout);
          value.error = counterpart.error;
          faultCounterparts.push({ channel, ...counterpart.witness });
        } catch (error) {
          gap(gaps, channel + '.error.stack', 'reached fault counterpart refused: ' + error.message);
        }
      }
      effects.push(value);
    }
    const states = item.mock_response_final_states.map((value, offset) => {
      if (value.counterpart_missing) gap(gaps, prefix + '.mock_response_final_states[' + offset + ']', value.counterpart_missing);
      return { route: value.route, status: value.status, body_used: value.body_used, body_locked: value.body_locked };
    });
    const originalTransport = originalKVTransport.get(raw.id + ':' + raw.handler + ':' + currentTrial);
    const physical = verifyPhysicalKVTransport(item, originalTransport?.observations[index], gaps, prefix);
    if (physical) physicalCounterparts.push({ channel: prefix, ...physical });
    observations.push({ step: item.step, actual_callback: item.actual_callback, request: snapshots[index],
      request_body_used_after: item.request_body_used_after, response, handler_error: item.handler_error,
      body_read_error: item.body_read_error, native_timeout_requests: timeouts,
      ordered_local_mock_effects: effects, mock_response_final_states: states });
  }
  return { observations, gaps, source_derived_fault_counterparts: faultCounterparts,
    actual_original_and_native_KV_transport_counterparts: physicalCounterparts };
}
function diagnostic(value) {
  if (value === undefined) return { missing: true };
  if (typeof value === 'string' && value.length > 2048) return { exact_utf8: bytes(Buffer.from(value)), display_prefix: value.slice(0, 256) };
  return value;
}
function differences(expected, actual, location = '', result = []) {
  if (isDeepStrictEqual(expected, actual)) return result;
  if (expected && actual && typeof expected === 'object' && typeof actual === 'object'
      && Array.isArray(expected) === Array.isArray(actual)) {
    if ('base64' in expected || 'base64' in actual) {
      result.push({ channel: location, expected: diagnostic(expected), actual: diagnostic(actual), exact_byte_difference: true });
    } else {
      const keys = [...new Set([...Object.keys(expected), ...Object.keys(actual)])];
      for (const key of keys) differences(expected[key], actual[key], location + (Array.isArray(expected) ? '[' + key + ']' : '.' + key), result);
    }
  } else result.push({ channel: location, expected: diagnostic(expected), actual: diagnostic(actual) });
  return result;
}
function productionDifference(difference) {
  return /\.response\.(status|headers|body|body_chunks)/.test(difference.channel)
    || /\.request_body_used_after$/.test(difference.channel)
    || /\.ordered_local_mock_effects.*\.request\.(body|literal_target|method|original_header)/.test(difference.channel);
}

if (!relative(out).startsWith('rust/pipeline/evidence/') || relative(out).split(path.sep).includes('..')) throw new Error('output must be a new owned workspace evidence directory');
fs.mkdirSync(out, { recursive: false });
const started = new Date().toISOString();
const recordResults = [];
const pairs = new Map();
let firstProductionMismatch = null;
let firstRefusal = null;
let inputChecks = 0;
let baselineSeals = [];
let nativeSeal = null;
let bindingSeal = null;
let verifierSeal = null;
let hostControls = null;
let hostControlsSeal = null;
let transportSupplementSeal = null;
const originalKVTransport = new Map();
let currentTrial = null;
let currentHostReference = null;
try {
  const frozen = {};
  for (const [name, [size, digest]] of Object.entries(identities)) {
    const result = read(path.join(reference, name));
    if (!sameSeal(result.seal, { bytes: size, sha256: digest, mode: 0o644 })) throw new Error('immutable reference identity changed: ' + name);
    frozen[name] = result;
    inputChecks += 1;
  }
  const manifest = JSON.parse(frozen['source-manifest.json'].data);
  const contract = JSON.parse(frozen['oracle-contract.json'].data);
  if (manifest.upstream !== upstream || contract.upstream !== upstream || contract.scenarios.length !== 344) throw new Error('wrong immutable upstream contract');
  if (!manifest.all_upstream_tracked_files || Object.keys(manifest.all_upstream_tracked_files).length !== 232)
    throw new Error('all 232 actual immutable source files must be declared');
  for (const [name, expected] of Object.entries(manifest.all_upstream_tracked_files)) {
    const actual = read(path.join(reference, 'source', name));
    if (!sameSeal(actual.seal, expected)) throw new Error('immutable source file byte/mode differs: ' + name);
    inputChecks += 1;
  }
  for (const name of ['callback-faults.mjs', '07-source-derived-stack-grammar-v2.mjs',
    '06-source-derived-stack-sites-host-flags-v2.json', '08-source-grammar-unrecorded-control-review-2.json',
    '05d-unrecorded-body-lifecycle-controls.json']) {
    read(path.join(root, 'rust/upstream-qualification/compatibility', name));
    inputChecks += 1;
  }
  const grammarControls = JSON.parse(read(path.join(root,
    'rust/upstream-qualification/compatibility/08-source-grammar-unrecorded-control-review-2.json')).data);
  if (grammarControls.passed !== true || grammarControls.checks.length !== 192
      || grammarControls.checks.some(value => value.passed !== true)
      || grammarControls.oracle_contract_or_corpus_or_expected_upstream_stack_values_read !== false) {
    throw new Error('source-derived stack grammar lacks its unchanged unrecorded controls');
  }
  if (options['--host-controls']) {
    const actual = read(path.resolve(options['--host-controls']));
    hostControlsSeal = actual.seal;
    hostControls = JSON.parse(actual.data);
    if (hostControls.schema !== 'krds/actual-node-json-reader-lock-controls@1' || hostControls.passed !== true
        || hostControls.checks.length < 15 || hostControls.checks.some(value => value.passed !== true)
        || hostControls.actual_Node_version !== process.version || hostControls.actual_V8_version !== process.versions.v8
        || hostControls.original_or_native_callbacks_executed !== false || hostControls.network_called !== false) {
      throw new Error('unqualified or wrong actual Node JSON lifecycle controls');
    }
    bound(hostControls.producer_source);
    if (!sameSeal(read(process.execPath).seal, hostControls.actual_Node_executable)) {
      throw new Error('actual Node JSON lifecycle controls used a different executable');
    }
    for (const name of ['json-success', 'json-malformed']) {
      const observation = hostControls.observations.find(value => value.name === name);
      if (!observation?.settled.body_used || !observation.settled.body_locked) {
        throw new Error('actual Node JSON controls do not retain the reader lock');
      }
    }
  }
  if (options['--kv-transport']) {
    const actual = read(path.resolve(options['--kv-transport']));
    transportSupplementSeal = actual.seal;
    const supplement = JSON.parse(actual.data);
    if (supplement.schema !== 'krds/actual-original-upstream-kv-transport-supplement@1'
        || supplement.upstream !== upstream || supplement.passed !== true || supplement.records.length !== 16
        || supplement.steps !== 96 || supplement.repeat_pairs.length !== 8
        || supplement.repeat_pairs.some(value => !value.complete || !value.equal)
        || supplement.external_or_charged_network_called !== false
        || !sameSeal(supplement.oracle_contract, frozen['oracle-contract.json'].seal)
        || !sameSeal(supplement.source_manifest, frozen['source-manifest.json'].seal)) {
      throw new Error('unqualified or wrong immutable original KV transport supplement');
    }
    bound(supplement.recorder);
    for (const record of supplement.records) {
      const command = JSON.parse(bound(record.command).data);
      if (!record.passed || record.refusal || command.exit_code !== 0 || command.timed_out
          || !sameSeal(command.script, supplement.recorder)
          || !sameSeal(command.actual_Node, supplement.actual_Node)) {
        throw new Error('actual original KV transport command did not succeed on its bound source and host');
      }
      const observed = JSON.parse(bound(record.stdout).data);
      bound(record.stderr); bound(record.input);
      if (observed.scenario_id !== record.case_id || observed.handler !== record.handler
          || observed.actual_Node_version !== process.version || observed.external_or_charged_API_network_called !== false
          || observed.original_callback_changed !== false || observed.input.protocol !== 'krds/actual-upstream-kv-transport-input@1'
          || !sameSeal(observed.actual_Node_executable, read(process.execPath).seal)
          || !isDeepStrictEqual(observed.source_before, observed.source_after)) {
        throw new Error('actual original KV transport host, source or input differs');
      }
      const scenario = contract.scenarios.find(value => value.id === record.case_id);
      if (!scenario || !isDeepStrictEqual(observed.input.steps, scenario.steps)
          || observed.input.initial_clock_ms !== contract.clock.initial_ms) {
        throw new Error('actual original KV transport used a different frozen request/mock scenario');
      }
      for (const [name, expected] of Object.entries(manifest.all_upstream_tracked_files)) {
        if (!sameSeal(observed.source_before[name], expected)) throw new Error('original KV transport source drift: ' + name);
      }
      const key = record.case_id + ':' + record.handler + ':' + record.trial;
      if (originalKVTransport.has(key)) throw new Error('duplicate original KV transport trial');
      originalKVTransport.set(key, observed);
    }
  }
  const bindingResult = read(bindingPath);
  bindingSeal = bindingResult.seal;
  const binding = JSON.parse(bindingResult.data);
  if (binding.probe_protocol !== protocol || binding.upstream !== upstream || binding.passed !== true) throw new Error('unqualified or wrong private build source binding');
  const build = JSON.parse(bound(binding.build_command_receipt).data);
  if (build.exit_code !== 0 || build.timed_out || build.inputs_unchanged !== true
      || !build.input_before || typeof build.input_before !== 'object' || Array.isArray(build.input_before)
      || Object.keys(build.input_before).length === 0
      || !isDeepStrictEqual(build.input_before, build.input_after)) throw new Error('native binary lacks a successful stable-source build');
  currentHostReference = loadHostReference({ options, root, read, bound, sameSeal,
    manifest, contract, contractSeal: frozen['oracle-contract.json'].seal });
  if (currentHostReference) {
    const hostReport = JSON.parse(bound(currentHostReference.anchor).data);
    const producerStarted = build.producer_started_unix_ms ?? Date.parse(build.started_utc);
    if (!Number.isSafeInteger(producerStarted) || !Number.isFinite(Date.parse(hostReport.finished_utc))
        || Date.parse(hostReport.finished_utc) > producerStarted) {
      throw new Error('actual host original reference was not frozen before the native producer');
    }
  }
  nativeSeal = read(native).seal;
  if (!sameSeal(nativeSeal, binding.native_binary) || !(nativeSeal.mode & 0o111)) throw new Error('native binary differs from bound successful build output');
  for (const expected of binding.file_seals) { bound(expected); inputChecks += 1; }
  bound(binding.probe_source);
  verifierSeal = read(fileURLToPath(import.meta.url)).seal;
  const corpus = frozen['oracle-corpus.jsonl'].data.toString('utf8').trimEnd().split('\n').map((line) => JSON.parse(line));
  if (corpus.length !== 1376) throw new Error('missing immutable corpus record');
  const groups = new Map();
  const scenarioMap = new Map(contract.scenarios.map((value) => [value.id, value]));
  for (const record of corpus) {
    if (!scenarioMap.has(record.case_id) || !['vercel', 'cloudflare'].includes(record.handler) || ![1, 2].includes(record.trial)
        || record.exit_code !== 0 || record.timed_out || record.parse_error !== null) throw new Error('invalid or failed upstream trial');
    const stdout = bound(record.stdout);
    bound(record.stderr);
    bound(record.recorder_before); bound(record.recorder_after); bound(record.contract_before); bound(record.contract_after);
    const observed = JSON.parse(stdout.data);
    if (!isDeepStrictEqual(observed, record.actual_callback_observation)) throw new Error('actual upstream stdout differs from corpus observation');
    if (observed.provider_dispatch_simulated || observed.real_network_performed || observed.network_entrypoint_refusals.length) throw new Error('upstream record crossed the local callback boundary');
    if (observed.native_Node_version !== process.version) throw new Error('actual host ABI does not match immutable Node version');
    if (!sameSeal(currentHostReference?.originalNode ?? read(process.execPath).seal, observed.native_Node_executable)) throw new Error('Node executable differs from recorded callback ABI');
    for (const [name, expected] of Object.entries(contract.explicit_execution_closure)) {
      if (!sameSeal(observed.source_before[name], expected) || !sameSeal(observed.source_after[name], expected)) throw new Error('recorded upstream execution source drift');
    }
    const key = record.case_id + ':' + record.handler;
    const group = groups.get(key) ?? new Map();
    if (group.has(record.trial)) throw new Error('duplicate upstream trial');
    group.set(record.trial, record);
    groups.set(key, group);
    inputChecks += 7;
  }
  if (groups.size !== 688) throw new Error('missing upstream handler/scenario counterpart');
  for (const scenario of contract.scenarios) for (const handler of ['vercel', 'cloudflare']) {
    const group = groups.get(scenario.id + ':' + handler);
    if (!group || group.size !== 2 || !isDeepStrictEqual(group.get(1).actual_callback_observation, group.get(2).actual_callback_observation)) throw new Error('missing or unequal immutable trial pair');
  }
  const selected = options['--case'] ? corpus.filter((record) => record.case_id === options['--case']) : corpus;
  if (!selected.length) throw new Error('selected immutable case does not exist');
  baselineSeals = [...consumed.entries()].map(([name, seal]) => ({ name, seal }));
  const env = { PATH: '/usr/bin:/bin:/usr/sbin:/sbin', LANG: 'C.UTF-8', TZ: 'UTC', GIT_OPTIONAL_LOCKS: '0' };
  for (const record of selected) {
    currentTrial = record.trial;
    const scenario = scenarioMap.get(record.case_id);
    const { input, requestSnapshots } = makeInput(contract, scenario, record.handler);
    const prefix = 'native-command-streams/' + record.case_id + '-' + record.handler + '-trial-' + record.trial;
    const stdin = Buffer.from(JSON.stringify(input) + '\n');
    const stdinSeal = save(prefix + '.stdin.asset', stdin);
    const command = [native, ...binding.probe_args];
    const start = new Date().toISOString();
    const child = spawnSync(command[0], command.slice(1), { cwd: root, env, input: stdin, encoding: null,
      timeout: 20000, maxBuffer: 64 * 1024 * 1024 });
    const stdoutSeal = save(prefix + '.stdout.asset', child.stdout ?? Buffer.alloc(0));
    const stderrSeal = save(prefix + '.stderr.asset', child.stderr ?? Buffer.alloc(0));
    const timedOut = child.error?.code === 'ETIMEDOUT';
    const processError = child.error ? { name: child.error.name, message: child.error.message, code: child.error.code ?? null } : null;
    const nativeCommand = saveJSON(prefix + '.command.json', { command, complete_environment: env, cwd: relative(root),
      started_utc: start, finished_utc: new Date().toISOString(), exit_code: child.status, signal: child.signal, timed_out: timedOut,
      process_error: processError, comparator_process_deadline_ms: 20000, stdin: stdinSeal, stdout: stdoutSeal, stderr: stderrSeal,
      native_binary: nativeSeal, build_binding: bindingSeal, verifier: verifierSeal });
    let raw = null;
    let projected = null;
    let refusal = null;
    let diffs = [];
    try {
      if (child.status !== 0 || timedOut || processError) throw new Error('native counterpart process failed or timed out');
      raw = JSON.parse(child.stdout);
      if (raw.schema !== 'krds/native-callback-probe-observation@1' || raw.id !== record.case_id || raw.handler !== record.handler
          || raw.provider_dispatch !== false || raw.external_network_performed !== false) throw new Error('native protocol/callback source identity differs');
      if (raw.native_policy_accepts_Vercel_production_origin !== false) throw new Error('native local-server policy was harmonized with edge Origin policy');
      projected = await project(raw, requestSnapshots, input);
      diffs = differences(record.actual_callback_observation.observations, projected.observations, 'observations');
      if (currentHostReference) {
        const key = record.case_id + ':' + record.handler + ':' + record.trial;
        const actualHostOriginal = currentHostReference.records.get(key);
        if (!actualHostOriginal) throw new Error('actual host original counterpart is missing');
        const currentProjection = await project(raw, requestSnapshots, input, currentHostReference.sourceLayout);
        const currentDifferences = differences(actualHostOriginal.observations, currentProjection.observations, 'observations')
          .map(difference => ({ ...difference, reference_profile: 'actual-current-host' }));
        diffs.push(...currentDifferences);
        projected.gaps.push(...currentProjection.gaps.map(value => ({ ...value, reference_profile: 'actual-current-host' })));
        projected.actual_host_observations = currentProjection.observations;
        projected.actual_host_source_derived_fault_counterparts = currentProjection.source_derived_fault_counterparts;
      }
    } catch (error) {
      refusal = { name: error.name, message: error.message };
      if (!firstRefusal) firstRefusal = { case_id: record.case_id, handler: record.handler, trial: record.trial, refusal, command: nativeCommand };
    }
    const actualMismatch = diffs.find(productionDifference);
    const result = { case_id: record.case_id, handler: record.handler, trial: record.trial,
      native_command: nativeCommand, immutable_stdout: record.stdout, immutable_stderr: record.stderr,
      comparison_refusal: refusal, differences: diffs, missing_counterparts: projected?.gaps ?? [],
      exact_recorded_observation_equal: projected !== null && diffs.length === 0,
      passed: !refusal && diffs.length === 0 && projected.gaps.length === 0,
      direct_Cloudflare_method_callback: record.handler === 'cloudflare', provider_dispatch_qualified: false,
      projected_observation: projected?.observations ?? null };
    result.source_derived_fault_counterparts = projected?.source_derived_fault_counterparts ?? [];
    result.actual_host_projected_observation = projected?.actual_host_observations ?? null;
    result.actual_host_source_derived_fault_counterparts = projected?.actual_host_source_derived_fault_counterparts ?? [];
    result.actual_original_and_native_KV_transport_counterparts = projected?.actual_original_and_native_KV_transport_counterparts ?? [];
    const comparisonSeal = saveJSON(prefix + '.comparison.json', result);
    if (actualMismatch && !firstProductionMismatch) {
      firstProductionMismatch = { case_id: record.case_id, handler: record.handler, trial: record.trial,
        difference: actualMismatch, comparison: comparisonSeal, native_command: nativeCommand, immutable_stdout: record.stdout };
      process.stdout.write(JSON.stringify({ first_production_mismatch: firstProductionMismatch }) + '\n');
    }
    const key = record.case_id + ':' + record.handler;
    const trial = pairs.get(key) ?? new Map();
    trial.set(record.trial, { raw, projected, refusal });
    pairs.set(key, trial);
    recordResults.push({ case_id: record.case_id, handler: record.handler, trial: record.trial, passed: result.passed,
      exact_recorded_observation_equal: result.exact_recorded_observation_equal, difference_count: diffs.length,
      missing_counterpart_count: result.missing_counterparts.length, refused: refusal !== null, comparison: comparisonSeal });
    if (recordResults.length % 100 === 0) process.stdout.write(JSON.stringify({ records_compared: recordResults.length,
      exact_observation_equal: recordResults.filter((value) => value.exact_recorded_observation_equal).length }) + '\n');
  }
  for (const { name, seal } of baselineSeals) if (!sameSeal(read(name).seal, seal)) throw new Error('consumed source/evidence changed during native comparison: ' + relative(name));
  if (!sameSeal(read(fileURLToPath(import.meta.url)).seal, verifierSeal)) throw new Error('verifier changed during comparison');
  const repeat = [...pairs.entries()].map(([key, trials]) => ({ key, complete: trials.size === 2,
    equal: trials.size === 2 && isDeepStrictEqual(trials.get(1), trials.get(2)) }));
  const full = !options['--case'] && recordResults.length === 1376;
  const qualified = full && recordResults.every((value) => value.passed) && repeat.every((value) => value.complete && value.equal);
  const summary = { schema: 'krds/immutable-upstream-native-callback-comparison@1', upstream, protocol,
    started_utc: started, finished_utc: new Date().toISOString(), input_checks: inputChecks,
    upstream_scenarios: 344, upstream_records: 1376, upstream_complete_equal_trial_pairs: 688,
    native_records_compared: recordResults.length, full_corpus_run: full, exact_complete_callback_qualification_passed: qualified,
    native_observations_equal_to_original: recordResults.filter((value) => value.exact_recorded_observation_equal).length,
    native_records_fully_passed: recordResults.filter((value) => value.passed).length,
    native_process_or_protocol_refusals: recordResults.filter((value) => value.refused).length,
    missing_counterparts: recordResults.reduce((sum, value) => sum + value.missing_counterpart_count, 0),
    native_trial_pairs: repeat, first_production_mismatch: firstProductionMismatch, first_refusal: firstRefusal,
    immutable_inputs: Object.fromEntries(Object.entries(frozen).map(([name, value]) => [name, value.seal])),
    build_binding: bindingSeal, native_binary: nativeSeal, verifier: verifierSeal, actual_Node_executable: read(process.execPath).seal,
    actual_Node_version: process.version, declared_host_request_json_bom_count: bomCount,
    actual_Node_JSON_reader_lock_controls: hostControlsSeal,
    actual_original_KV_transport_supplement: transportSupplementSeal,
    actual_host_original_reference: currentHostReference?.anchor ?? null,
    native_also_matches_all_actual_host_original_callbacks: currentHostReference !== null && qualified,
    source_derived_error_stacks_are_compatibility_traces_from_reached_faults: true,
    expected_outputs_sent_to_native: false, API_network_or_charged_service_called: false,
    native_KV_transport: 'bounded exact 127.0.0.1:18081 local mock only; raw reqwest wire retained',
    headers: 'actual WHATWG host ABI conversion; raw native fields retained; block serialization is not vendor wire',
    direct_Cloudflare_wrong_method_callbacks_are_not_provider_method_dispatch: true,
    vendor_runtime_or_production_deadline_qualified: false, native_local_server_allowlist_changed: false,
    finer_request_consumption_events_not_present_in_oracle: 'exact recorded before/after body-used states and ordered effects compared; finer subscription timing remains outside this callback oracle',
    records: recordResults, consumed_input_before_after_seals: baselineSeals.map(({ seal }) => seal) };
  const summarySeal = saveJSON('native-callback-comparison.json', summary);
  process.stdout.write(JSON.stringify({ report: summarySeal, qualified, first_production_mismatch: firstProductionMismatch,
    records: recordResults.length, process_refusals: summary.native_process_or_protocol_refusals,
    exact_observation_equal: summary.native_observations_equal_to_original, missing_counterparts: summary.missing_counterparts }) + '\n');
  process.exitCode = qualified ? 0 : 1;
} catch (error) {
  const report = saveJSON('native-callback-audit-refusal.json', { schema: 'krds/native-callback-audit-refusal@1', upstream,
    started_utc: started, finished_utc: new Date().toISOString(), error: { name: error.name, message: error.message, stack: error.stack },
    first_production_mismatch: firstProductionMismatch, first_refusal: firstRefusal, records_retained: recordResults,
    consumed_inputs: [...consumed.values()], exact_complete_callback_qualification_passed: false });
  process.stderr.write(JSON.stringify({ refusal: report, error: error.message }) + '\n');
  process.exitCode = 1;
}
