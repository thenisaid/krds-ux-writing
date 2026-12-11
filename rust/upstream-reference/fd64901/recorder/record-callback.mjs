import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { syncBuiltinESMExports } from 'node:module';
import http from 'node:http';
import https from 'node:https';
import net from 'node:net';
import tls from 'node:tls';
import dns from 'node:dns';
import { setImmediate as turn } from 'node:timers/promises';

const versionRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const workspaceRoot = path.resolve(versionRoot, '../../..');
const sourceRoot = path.join(versionRoot, 'source');
const contractPath = path.resolve(process.argv[2]);
const scenarioId = process.argv[3];
const handlerName = process.argv[4];
const hash = (bytes) => createHash('sha256').update(bytes).digest('hex');
const bytes = (value) => {
  const buffer = Buffer.from(value);
  return { bytes: buffer.length, sha256: hash(buffer), base64: buffer.toString('base64') };
};
const errorValue = (value) => value instanceof Error || value instanceof DOMException
  ? { name: value.name, message: value.message, stack: value.stack ?? null }
  : { name: typeof value, value: value === undefined ? null : value };
const nativeIdentity = (info) => [info.dev, info.ino, info.size, info.mtimeNs, info.mode, info.nlink].map(String).join(':');
const seal = (filename) => {
  const before = fs.lstatSync(filename, { bigint: true });
  if (!before.isFile() || before.nlink !== 1n) throw new Error('nonordinary frozen input: ' + filename);
  const data = fs.readFileSync(filename);
  const after = fs.lstatSync(filename, { bigint: true });
  if (nativeIdentity(before) !== nativeIdentity(after) || BigInt(data.length) !== after.size) {
    throw new Error('input changed while reading: ' + filename);
  }
  return { path: path.relative(workspaceRoot, filename), bytes: data.length, sha256: hash(data), mode: Number(after.mode & 0o7777n) };
};
const same = (actual, expected) => ['bytes', 'sha256', 'mode'].every((key) => actual[key] === expected[key]);
const fromBytes = (value) => {
  const buffer = Buffer.from(value.base64, 'base64');
  if (buffer.length !== value.bytes || hash(buffer) !== value.sha256) throw new Error('contract byte seal mismatch');
  return buffer;
};
const contract = JSON.parse(fs.readFileSync(contractPath, 'utf8'));
const scenario = contract.scenarios.find((value) => value.id === scenarioId);
if (!scenario || !['vercel', 'cloudflare'].includes(handlerName)) throw new Error('unknown immutable oracle case');
const contractSeal = seal(contractPath);
const recorderSeal = seal(fileURLToPath(import.meta.url));
if (!same(recorderSeal, contract.recorder)) throw new Error('recorder source differs from frozen contract');
const sourceBindings = () => Object.fromEntries(Object.entries(contract.explicit_execution_closure).map(([relative, expected]) => {
  const actual = seal(path.join(sourceRoot, relative));
  if (!same(actual, expected)) throw new Error('upstream source seal differs: ' + relative);
  return [relative, actual];
}));
const before = sourceBindings();
const networkAttempts = [];
const refuse = (entrypoint) => function (...args) {
  networkAttempts.push({ entrypoint, argument_types: args.map((value) => typeof value) });
  throw new Error('native network disabled by immutable local recorder: ' + entrypoint);
};
for (const [label, target, names] of [
  ['http', http, ['request', 'get']], ['https', https, ['request', 'get']],
  ['net', net, ['connect', 'createConnection']], ['tls', tls, ['connect']],
  ['dns', dns, ['lookup', 'lookupService', 'resolve', 'resolve4', 'resolve6', 'resolveAny', 'resolveCname',
    'resolveMx', 'resolveNaptr', 'resolveNs', 'resolvePtr', 'resolveSoa', 'resolveSrv', 'resolveTxt', 'reverse']],
  ['dns.promises', dns.promises, ['lookup', 'lookupService', 'resolve', 'resolve4', 'resolve6', 'resolveAny',
    'resolveCname', 'resolveMx', 'resolveNaptr', 'resolveNs', 'resolvePtr', 'resolveSoa', 'resolveSrv', 'resolveTxt', 'reverse']],
]) {
  for (const name of names) if (typeof target[name] === 'function') target[name] = refuse(label + '.' + name);
}
net.Socket.prototype.connect = refuse('net.Socket.connect');
net.Server.prototype.listen = refuse('net.Server.listen');
if (typeof globalThis.WebSocket === 'function') globalThis.WebSocket = refuse('WebSocket');
if (typeof globalThis.EventSource === 'function') globalThis.EventSource = refuse('EventSource');
syncBuiltinESMExports();

let now = contract.clock.initial_ms;
Date.now = () => now;
let active = null;
const timeoutBySignal = new WeakMap();
const nativeTimeout = AbortSignal.timeout.bind(AbortSignal);
AbortSignal.timeout = (milliseconds) => {
  const signal = nativeTimeout(milliseconds);
  timeoutBySignal.set(signal, milliseconds);
  active?.timeouts.push({ milliseconds, native_signal: true, aborted_at_creation: signal.aborted });
  return signal;
};

const headerObservation = (headers) => {
  const fields = [...headers.entries()];
  return {
    fields,
    field_bytes: fields.map(([name, value]) => ({ name: bytes(Buffer.from(name, 'utf8')), value: bytes(Buffer.from(value, 'utf8')) })),
    mock_serialized_block: bytes(Buffer.from(fields.map(([name, value]) => name + ': ' + value + '\r\n').join('') + '\r\n', 'utf8')),
    serialization_is_provider_wire: false,
  };
};

globalThis.fetch = async (input, init = {}) => {
  if (!active) throw new Error('fetch attempted outside a declared local mock step');
  const literalTarget = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
  const rawHeaderFields = init.headers instanceof Headers ? [...init.headers.entries()]
    : Array.isArray(init.headers) ? init.headers : Object.entries(init.headers ?? {});
  const request = {
    literal_target: literalTarget,
    target_bytes: bytes(Buffer.from(literalTarget, 'utf8')),
    method: init.method ?? 'GET',
    original_header_fields: rawHeaderFields,
    original_header_field_bytes: rawHeaderFields.map(([name, value]) => ({
      name: bytes(Buffer.from(String(name), 'utf8')), value: bytes(Buffer.from(String(value), 'utf8')),
    })),
    normalized_headers: headerObservation(new Headers(init.headers)),
    body: init.body === undefined ? null : bytes(Buffer.from(init.body)),
    signal: init.signal ? { native_abort_signal: init.signal instanceof AbortSignal,
      timeout_ms: timeoutBySignal.get(init.signal) ?? null, aborted: init.signal.aborted } : null,
  };
  const kvUrl = active.input.service_env.KV_REST_API_URL;
  if (kvUrl && literalTarget.startsWith(kvUrl + '/incr/rl:')) {
    active.effects.push({ kind: 'mock-kv-incr-fetch', request });
    if (active.input.mock.kv.incr_throw) {
      const error = new Error('deterministic local KV increment refusal');
      active.effects.push({ kind: 'mock-kv-incr-throw', error: errorValue(error) });
      throw error;
    }
    const response = new Response(JSON.stringify({ result: active.input.mock.kv.incr_result }), {
      status: 200, headers: { 'Content-Type': 'application/json' },
    });
    active.mockResponses.push({ route: 'kv-incr', response });
    return response;
  }
  if (kvUrl && literalTarget.startsWith(kvUrl + '/expire/rl:')) {
    active.effects.push({ kind: 'mock-kv-expire-fetch', request });
    if (active.input.mock.kv.expire_throw) {
      const error = new Error('deterministic local KV expiry refusal');
      active.effects.push({ kind: 'mock-kv-expire-throw', error: errorValue(error) });
      throw error;
    }
    const response = new Response('{"result":1}', { status: 200, headers: { 'Content-Type': 'application/json' } });
    active.mockResponses.push({ route: 'kv-expire', response });
    return response;
  }
  active.effects.push({ kind: 'mock-api-fetch', request });
  const reply = active.input.mock.api;
  if (reply.kind === 'throw') {
    const error = reply.name === 'Error' ? new Error(reply.message) : new DOMException(reply.message, reply.name);
    active.effects.push({ kind: 'mock-api-throw', error: errorValue(error), simulated_transport_error: true });
    throw error;
  }
  let response;
  if (reply.kind === 'http-error') {
    response = new Response(fromBytes(reply.body), { status: reply.status });
  } else if (reply.kind === 'no-body') {
    response = new Response(null, { status: reply.status });
  } else if (reply.kind === 'sse') {
    let index = 0;
    const owner = active;
    const chunks = reply.chunks.map(fromBytes);
    const readable = new ReadableStream({
      pull(controller) {
        owner.effects.push({ kind: 'mock-api-stream-pull', next_chunk: index });
        if (reply.read_error_after === index) {
          const error = new Error(reply.read_error_message);
          owner.effects.push({ kind: 'mock-api-stream-error', error: errorValue(error), delivered_chunks: index });
          controller.error(error);
          return;
        }
        if (index >= chunks.length) {
          owner.effects.push({ kind: 'mock-api-stream-end', delivered_chunks: index });
          controller.close();
          return;
        }
        const chunk = chunks[index++];
        owner.effects.push({ kind: 'mock-api-stream-chunk', index: index - 1, bytes: bytes(chunk) });
        controller.enqueue(chunk);
      },
      cancel(reason) {
        owner.effects.push({ kind: 'mock-api-stream-cancel', reason: errorValue(reason), delivered_chunks: index });
      },
    }, { highWaterMark: 0 });
    response = new Response(readable, { status: reply.status, headers: { 'Content-Type': 'text/event-stream' } });
  } else {
    throw new Error('unknown local mock reply kind');
  }
  active.mockResponses.push({ route: 'api', response });
  active.effects.push({ kind: 'mock-api-response', status: response.status, status_text: response.statusText,
    headers: headerObservation(response.headers), has_body: response.body !== null });
  return response;
};

process.on('uncaughtExceptionMonitor', (error, origin) => {
  process.stderr.write(JSON.stringify({ schema: 'krds/recorder-native-fatal-error@1', error: errorValue(error), origin }) + '\n');
});
const handlerSource = path.join(sourceRoot, contract.handlers[handlerName].source);
const module = await import(pathToFileURL(handlerSource).href);
const exports = Object.keys(module);
const observations = [];
for (let index = 0; index < scenario.steps.length; index += 1) {
  const input = scenario.steps[index];
  now += input.advance_fixed_clock_ms;
  active = { input, effects: [], timeouts: [], mockResponses: [] };
  for (const key of ['ANTHROPIC_API_KEY', 'ANTHROPIC_BASE_URL', 'KV_REST_API_URL', 'KV_REST_API_TOKEN']) delete process.env[key];
  if (handlerName === 'vercel') Object.assign(process.env, input.service_env);
  const init = { method: input.request.method, headers: input.request.header_fields };
  if (input.request.body !== null) init.body = fromBytes(input.request.body);
  const request = new Request(input.request.url, init);
  const requestMetadata = {
    url: request.url, method: request.method, headers: headerObservation(request.headers),
    literal_body: input.request.body, body_used_before: request.bodyUsed,
    service_env: input.service_env, fixed_clock_ms: now,
  };
  let responseMetadata = null;
  let handlerError = null;
  let bodyError = null;
  const chunks = [];
  const callbackName = handlerName === 'vercel' ? 'default'
    : request.method === 'OPTIONS' ? 'onRequestOptions' : 'onRequestPost';
  try {
    const response = handlerName === 'vercel' ? await module.default(request)
      : await module[callbackName]({ request, env: { ...input.service_env } });
    responseMetadata = {
      status: response.status, status_text: response.statusText, headers: headerObservation(response.headers),
      type: response.type, url: response.url, redirected: response.redirected,
      has_body: response.body !== null, body_used_before_drain: response.bodyUsed,
    };
    if (response.body) {
      const reader = response.body.getReader();
      try {
        while (true) {
          const item = await reader.read();
          if (item.done) break;
          chunks.push(Buffer.from(item.value));
        }
      } catch (error) {
        bodyError = errorValue(error);
      } finally {
        reader.releaseLock();
      }
    }
    responseMetadata.body_used_after_drain = response.bodyUsed;
  } catch (error) {
    handlerError = errorValue(error);
  }
  await turn();
  await turn();
  const body = Buffer.concat(chunks);
  if (responseMetadata) {
    responseMetadata.body = bytes(body);
    responseMetadata.body_chunks = chunks.map(bytes);
    responseMetadata.body_utf8 = body.toString('utf8');
  }
  observations.push({
    step: index + 1, actual_callback: callbackName, request: requestMetadata,
    request_body_used_after: request.bodyUsed, response: responseMetadata,
    handler_error: handlerError, body_read_error: bodyError,
    native_timeout_requests: active.timeouts, ordered_local_mock_effects: active.effects,
    mock_response_final_states: active.mockResponses.map(({ route, response }) => ({
      route, status: response.status, body_used: response.bodyUsed, body_locked: response.body?.locked ?? null,
    })),
  });
}
const after = sourceBindings();
if (!same(seal(contractPath), contractSeal) || !same(seal(fileURLToPath(import.meta.url)), recorderSeal)) {
  throw new Error('frozen contract or recorder changed during execution');
}
const result = {
  schema: 'krds/native-Node-immutable-upstream-callback-observation@1',
  upstream: contract.upstream, scenario_id: scenarioId, handler: handlerName,
  contract: contractSeal, recorder: recorderSeal,
  native_Node_version: process.version, native_Node_executable: seal(process.execPath),
  source_before: before, source_after: after,
  actual_module_exports: exports,
  actual_exported_config: module.config ?? null,
  provider_dispatch_simulated: false, real_network_performed: false,
  network_entrypoint_refusals: networkAttempts,
  observations,
};
process.stdout.write(JSON.stringify(result) + '\n');
if (networkAttempts.length || observations.some((item) => item.handler_error || item.body_read_error)) process.exitCode = 1;
