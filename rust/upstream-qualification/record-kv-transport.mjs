// Verification-only supplement: the unchanged upstream callback makes real
// Fetch KV requests to one bounded local sink. API requests remain local mocks.
import fs from 'node:fs';
import path from 'node:path';
import net from 'node:net';
import { createHash } from 'node:crypto';
import { pathToFileURL, fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const root = path.resolve(process.argv[2]);
const reference = path.join(root, 'rust/upstream-reference/fd64901');
const input = JSON.parse(fs.readFileSync(0));
assert.equal(input.protocol, 'krds/actual-upstream-kv-transport-input@1');
assert.equal(input.handler, 'vercel');
assert.ok(Array.isArray(input.steps) && input.steps.length);
const hash = data => createHash('sha256').update(data).digest('hex');
const bytes = value => {
  const raw = Buffer.from(value);
  return { bytes: raw.length, sha256: hash(raw), base64: raw.toString('base64') };
};
const fromBytes = value => {
  const raw = Buffer.from(value.base64, 'base64');
  assert.equal(raw.length, value.bytes);
  assert.equal(hash(raw), value.sha256);
  assert.equal(raw.toString('base64'), value.base64);
  return raw;
};
function seal(file) {
  const before = fs.lstatSync(file, { bigint: true });
  assert.ok(before.isFile() && before.nlink === 1n);
  const raw = fs.readFileSync(file);
  const after = fs.lstatSync(file, { bigint: true });
  assert.deepEqual([before.dev, before.ino, before.mode, before.mtimeNs, before.size],
    [after.dev, after.ino, after.mode, after.mtimeNs, after.size]);
  return { bytes: raw.length, sha256: hash(raw), mode: Number(after.mode & 0o7777n) };
}
const manifestRaw = fs.readFileSync(path.join(reference, 'source-manifest.json'));
assert.equal(hash(manifestRaw), '90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696');
const manifest = JSON.parse(manifestRaw);
assert.equal(Object.keys(manifest.all_upstream_tracked_files).length, 232);
function sources() {
  const result = {};
  for (const [relative, expected] of Object.entries(manifest.all_upstream_tracked_files)) {
    const actual = seal(path.join(reference, 'source', relative));
    assert.deepEqual(actual, { bytes: expected.bytes, sha256: expected.sha256, mode: expected.mode }, relative);
    result[relative] = actual;
  }
  return result;
}
const sourceBefore = sources();
const script = seal(fileURLToPath(import.meta.url));
const realFetch = globalThis.fetch;
const realDateNow = Date.now;
let clock = input.initial_clock_ms;
Date.now = () => clock;
let active;
const sockets = new Set();
const failures = [];
const sink = net.createServer(socket => {
  sockets.add(socket);
  socket.on('close', () => sockets.delete(socket));
  let raw = Buffer.alloc(0);
  let finished = false;
  socket.on('error', error => failures.push({ name: error.name, message: error.message }));
  socket.on('data', chunk => {
    if (finished) { failures.push({ message: 'extra data after a bounded KV request' }); return; }
    raw = Buffer.concat([raw, chunk]);
    const end = raw.indexOf('\r\n\r\n');
    if (end < 0) { assert.ok(raw.length <= 65536); return; }
    const lines = raw.subarray(0, end).toString('latin1').split('\r\n');
    const [method, target, version] = lines.shift().split(' ');
    const headers = lines.map(line => {
      const offset = line.indexOf(':'); assert.ok(offset > 0);
      return [line.slice(0, offset).toLowerCase(), line.slice(offset + 1).trimStart()];
    });
    const size = Number(headers.find(([name]) => name === 'content-length')?.[1] ?? 0);
    assert.ok(Number.isSafeInteger(size) && size >= 0 && size <= 65536);
    if (raw.length < end + 4 + size) return;
    assert.equal(raw.length, end + 4 + size);
    assert.equal(method, 'POST'); assert.equal(version, 'HTTP/1.1'); assert.equal(size, 0);
    const route = target.startsWith('/kv/incr/rl:') ? 'kv-incr'
      : target.startsWith('/kv/expire/rl:') ? 'kv-expire' : null;
    assert.ok(route);
    finished = true;
    const record = { request: bytes(raw), method, target, all_wire_header_fields: headers,
      body: bytes(raw.subarray(end + 4)), route, loopback_only: true,
      response: null, response_body: null, actual_write_completed: false, transport_refused: false };
    active.wire.push(record);
    const mock = active.step.mock.kv;
    if (mock[route === 'kv-incr' ? 'incr_throw' : 'expire_throw']) {
      record.transport_refused = true;
      socket.destroy();
      return;
    }
    const body = Buffer.from(JSON.stringify({ result: route === 'kv-incr' ? mock.incr_result : 1 }));
    const response = Buffer.concat([Buffer.from('HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: '
      + body.length + '\r\nConnection: close\r\n\r\n'), body]);
    record.response = bytes(response); record.response_body = bytes(body);
    socket.end(response, () => { record.actual_write_completed = true; });
  });
});
await new Promise((resolve, reject) => {
  sink.once('error', reject);
  sink.listen(18081, '127.0.0.1', resolve);
});
globalThis.fetch = async (target, init = {}) => {
  const literal = String(target);
  const request = { literal_target: literal, method: init.method ?? 'GET',
    original_header_fields: Object.entries(init.headers ?? {}),
    normalized_header_fields: [...new Headers(init.headers).entries()],
    body: init.body === undefined ? null : bytes(Buffer.from(init.body)) };
  if (literal.startsWith('http://127.0.0.1:18081/kv/')) {
    const url = new URL(literal);
    assert.equal(url.origin, 'http://127.0.0.1:18081');
    assert.equal(request.method, 'POST'); assert.equal(request.body, null);
    const route = url.pathname.startsWith('/kv/incr/') ? 'kv-incr' : 'kv-expire';
    active.requests.push({ route, request });
    try {
      const response = await realFetch(target, init);
      active.responses.push({ route, response });
      return response;
    } catch (error) {
      active.transport_errors.push({ route, name: error.name, message: error.message, stack: error.stack });
      throw error;
    }
  }
  // No other URL reaches an actual network entry point.
  active.api_requests.push(request);
  const reply = active.step.mock.api;
  if (reply.kind === 'throw') throw reply.name === 'Error'
    ? new Error(reply.message) : new DOMException(reply.message, reply.name);
  let response;
  if (reply.kind === 'http-error') response = new Response(fromBytes(reply.body), { status: reply.status });
  else if (reply.kind === 'no-body') response = new Response(null, { status: reply.status });
  else if (reply.kind === 'sse') {
    const chunks = reply.chunks.map(fromBytes);
    let index = 0;
    const readable = new ReadableStream({ pull(controller) {
      if (reply.read_error_after === index) { controller.error(new Error(reply.read_error_message)); return; }
      if (index === chunks.length) { controller.close(); return; }
      controller.enqueue(chunks[index++]);
    } }, { highWaterMark: 0 });
    response = new Response(readable, { status: reply.status, headers: { 'Content-Type': 'text/event-stream' } });
  } else throw new Error('undeclared local API reply');
  active.responses.push({ route: 'api', response });
  return response;
};
const observations = [];
try {
  const env = input.steps[0].service_env;
  for (const key of ['ANTHROPIC_API_KEY', 'ANTHROPIC_BASE_URL', 'KV_REST_API_URL', 'KV_REST_API_TOKEN']) delete process.env[key];
  assert.equal(env.KV_REST_API_URL, 'http://127.0.0.1:18081/kv');
  Object.assign(process.env, env);
  const module = await import(pathToFileURL(path.join(reference, 'source/api/generate.js')).href + '?physical-kv=vercel');
  for (const [index, step] of input.steps.entries()) {
    assert.deepEqual(step.service_env, env);
    clock += step.advance_fixed_clock_ms;
    active = { step, wire: [], requests: [], responses: [], transport_errors: [], api_requests: [] };
    const init = { method: step.request.method, headers: step.request.header_fields };
    if (step.request.body !== null) init.body = fromBytes(step.request.body);
    const request = new Request(step.request.url, init);
    const response = await module.default(request);
    const chunks = [];
    if (response.body) {
      const reader = response.body.getReader();
      try { for (;;) { const result = await reader.read(); if (result.done) break; chunks.push(Buffer.from(result.value)); } }
      finally { reader.releaseLock(); }
    }
    for (let wait = 0; active.wire.some(wire => !wire.transport_refused && !wire.actual_write_completed); wait += 1) {
      assert.ok(wait < 1000, 'actual local response write must finish');
      await new Promise(resolve => setImmediate(resolve));
    }
    assert.equal(active.requests.length, active.wire.length);
    observations.push({ step: index + 1, request_body_used_after: request.bodyUsed,
      actual_logical_KV_requests: active.requests, actual_original_KV_loopback_wire: active.wire,
      actual_original_KV_transport_errors: active.transport_errors,
      actual_original_KV_response_properties: active.responses.filter(value => value.route.startsWith('kv-')).map(({ route, response }) => ({
        route, status: response.status, body_used: response.bodyUsed, body_locked: response.body?.locked ?? null })),
      api_requests: active.api_requests, response: { status: response.status, headers: [...response.headers.entries()],
        body: bytes(Buffer.concat(chunks)), body_chunks: chunks.map(bytes) } });
  }
  assert.deepEqual(sources(), sourceBefore);
  assert.deepEqual(seal(fileURLToPath(import.meta.url)), script);
  assert.equal(failures.length, 0);
  process.stdout.write(JSON.stringify({ schema: 'krds/actual-original-upstream-kv-transport-observation@1',
    upstream: manifest.upstream, scenario_id: input.id, handler: 'vercel', input,
    actual_Node_version: process.version, actual_Node_executable: seal(process.execPath),
    source_before: sourceBefore, source_after: sources(), script, observations,
    physical_transport: 'actual pinned Node Fetch over HTTP/1.1 to 127.0.0.1:18081 only',
    external_or_charged_API_network_called: false, original_callback_changed: false,
    native_callback_or_expected_oracle_outputs_consumed: false, comparison_qualification_claimed: false }) + '\n');
} finally {
  globalThis.fetch = realFetch; Date.now = realDateNow;
  for (const socket of sockets) socket.destroy();
  await new Promise(resolve => sink.close(resolve));
}
