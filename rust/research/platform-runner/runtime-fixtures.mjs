// Reference/verification tooling only, excluded from every deployable source root.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createServer, validateHeaderValue } from 'node:http';
import { readFile } from 'node:fs/promises';

export const sha = bytes => createHash('sha256').update(bytes).digest('hex');
export const nativeFetch = globalThis.fetch.bind(globalThis);
export const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
export const validBody = { agencyName: '서울😀시', agencyType: '지방자치단체', samples: ['귀하의 신청서가 제출되었습니다.'] };
export const defaultStream = 'data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"한글 😀"}}\n\ndata: {"type":"message_stop"}\n';
export const security = {
  'x-frame-options': 'DENY', 'x-content-type-options': 'nosniff',
  'referrer-policy': 'strict-origin-when-cross-origin',
  'permissions-policy': 'geolocation=(), microphone=(), camera=()',
};

export function decode(value) {
  if (Array.isArray(value)) return value.map(decode);
  if (value && typeof value === 'object') {
    const keys = Object.keys(value);
    if (keys.length === 1 && keys[0] === '$utf16') return String.fromCharCode(...value.$utf16);
    if (keys.length === 1 && keys[0] === '$undefined') return undefined;
    if (keys.length === 1 && keys[0] === '$num') return { NaN, Infinity, '-Infinity': -Infinity, '-0': -0 }[value.$num];
    if (keys.length === 1 && keys[0] === '$object16') return Object.fromEntries(value.$object16.map(([k, v]) => [decode(k), decode(v)]));
    return Object.fromEntries(keys.map(k => [k, decode(value[k])]));
  }
  return value;
}

export async function recordedInputs(file) {
  const bytes = await readFile(file);
  return { sha256: sha(bytes), cases: bytes.toString('utf8').trim().split('\n').map((line, id) => ({ id, recorded: JSON.parse(line), input: decode(JSON.parse(line).args[0]) })) };
}

export function requestFor(desc = {}) {
  const method = desc.method || 'POST';
  const init = { method, headers: desc.headers || { Origin: 'http://localhost:8300' } };
  if (method !== 'GET' && method !== 'HEAD') {
    init.body = desc.bodyBytes !== undefined ? new Uint8Array(desc.bodyBytes) : desc.body === undefined ? '{}' : typeof desc.body === 'string' ? desc.body : JSON.stringify(desc.body);
  }
  return new Request('http://localhost:8300' + (desc.path || '/api/generate'), init);
}

export function settings(input, sink) {
  const source = input.env || {};
  const key = source.ANTHROPIC_API_KEY === undefined ? 'recording-only' : String(source.ANTHROPIC_API_KEY);
  // An empty key on the official default URL fails before any outbound request.
  const base = key === '' && source.ANTHROPIC_BASE_URL === undefined ? 'https://api.anthropic.com/v1' : sink + '/v1';
  return {
    ANTHROPIC_API_KEY: key, ANTHROPIC_BASE_URL: base,
    KV_REST_API_URL: source.KV_REST_API_URL ? sink + '/kv' : '',
    KV_REST_API_TOKEN: source.KV_REST_API_TOKEN ? String(source.KV_REST_API_TOKEN) : '',
    OLLAMA_URL: '', ALLOW_INSECURE_TLS: '',
  };
}

export function fixtureEligibility(input) {
  if (!input || typeof input !== 'object' || Array.isArray(input)) return 'unit facade rejects a non-object before a wire request';
  if (input.env?.ANTHROPIC_BASE_URL !== undefined) return 'fixture has a custom/nonlocal upstream base; shared-engine records cover it';
  try { for (const desc of input.requests || [input.request || {}]) requestFor(desc); }
  catch (error) { return 'Web Request construction fails before the application: ' + error.name; }
  try {
    for (const desc of input.requests || [input.request || {}]) {
      for (const [name, value] of requestFor(desc).headers) validateHeaderValue(name, value);
    }
  } catch (error) { return 'Actual Fetch HTTP serialization rejects the header before the application: ' + error.code; }
  return null;
}

export function streamChunks(mock) {
  if (mock.byteChunks) return mock.byteChunks.map(bytes => Buffer.from(bytes));
  const texts = mock.chunks || [defaultStream];
  let chunks = texts.map(s => Buffer.from(s, 'utf8'));
  if (mock.chunkSizes) {
    const all = Buffer.concat(chunks); let at = 0; chunks = [];
    for (const size of mock.chunkSizes) { chunks.push(all.subarray(at, at + size)); at += size; }
    if (at < all.length) chunks.push(all.subarray(at));
  }
  return chunks;
}

export async function sinkServer(mock = {}) {
  const effects = [];
  let kvIndex = 0;
  const sockets = new Set();
  const server = createServer(async (req, res) => {
    const chunks = []; for await (const chunk of req) chunks.push(chunk);
    const body = Buffer.concat(chunks);
    effects.push({ path: req.url, method: req.method, headers: req.headers, body: body.toString('utf8') });
    if (req.url.startsWith('/kv/')) {
      if (mock.kvError) { req.socket.destroy(); return; }
      const count = mock.kvCounts && kvIndex < mock.kvCounts.length ? mock.kvCounts[kvIndex++] : 1;
      res.writeHead(mock.kvStatus || 200, { 'content-type': 'application/json' });
      res.end(JSON.stringify(req.url.includes('/incr/') ? { result: count } : {}));
      return;
    }
    if (mock.fetchError || mock.timeout) { req.socket.destroy(); return; }
    if (mock.hangBeforeHeaders) return;
    res.writeHead(mock.status || 200, { 'content-type': 'text/event-stream' }); res.flushHeaders();
    if (mock.hangAfterHeaders) return;
    const upstream = streamChunks(mock);
    for (let index = 0; index < upstream.length; index++) {
      if (mock.streamError && index >= (mock.streamErrorAfter || 0)) { req.socket.destroy(); return; }
      if (res.destroyed) return;
      res.write(upstream[index]);
      await delay(3); // retain real byte boundaries, including split Korean/emoji UTF-8
    }
    if (mock.streamError && upstream.length >= (mock.streamErrorAfter || 0)) { req.socket.destroy(); return; }
    res.end();
  });
  server.on('connection', socket => { sockets.add(socket); socket.on('close', () => sockets.delete(socket)); });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  return {
    url: `http://127.0.0.1:${server.address().port}`, effects,
    reset() { effects.length = 0; kvIndex = 0; },
    async close() { for (const socket of sockets) socket.destroy(); await new Promise(resolve => server.close(resolve)); },
  };
}

export async function localFetch(input, init) {
  const url = new URL(typeof input === 'string' || input instanceof URL ? input : input.url);
  assert.ok(url.hostname === '127.0.0.1' || url.hostname === 'localhost' || url.hostname === '[::1]', 'Only local sink requests are allowed');
  return nativeFetch(input, init);
}

export async function snapshot(response) {
  return { status: response.status, headers: Object.fromEntries(response.headers), body: Buffer.from(await response.arrayBuffer()) };
}

export function compareResponse(expected, actual) {
  assert.equal(actual.status, expected.status);
  assert.ok(actual.body.equals(expected.body), `Response body bytes differ: expected ${expected.body.toString('utf8')}, actual ${actual.body.toString('utf8')}`);
  for (const [key, value] of Object.entries(expected.headers)) {
    if (!['date', 'connection', 'keep-alive', 'content-length', 'transfer-encoding'].includes(key)) {
      assert.equal(actual.headers[key], value, `Response header ${key}`);
    }
  }
}

export function compareEffects(expected, actual) {
  assert.equal(actual.length, expected.length, 'Outbound request count');
  for (let index = 0; index < expected.length; index++) {
    const e = expected[index], a = actual[index];
    assert.equal(a.path, e.path, 'Outbound URL path');
    assert.equal(a.method, e.method);
    assert.ok(a.body === e.body, `Outbound JSON bytes differ: ${sha(e.body)} != ${sha(a.body)}`);
    for (const key of ['content-type', 'x-api-key', 'anthropic-version', 'authorization']) {
      assert.equal(a.headers[key], e.headers[key], `Outbound header bytes ${key}`);
    }
  }
}

export function responseEvidence(response) {
  return { status: response.status, bytes: response.body.length, sha256: sha(response.body), headers: response.headers };
}

export const staticRoutes = [
  ['/', 'index.html'], ['/generator', 'generator/index.html'], ['/generator/', 'generator/index.html'],
  ['/principles/structure', 'principles/structure/index.html'], ['/principles/structure/', 'principles/structure/index.html'],
  ['/dictionary/full.html', 'dictionary/full.html'], ['/krds-ux-writing', 'index.html'], ['/krds-ux-writing/', 'index.html'],
  ['/krds-ux-writing/generator', 'generator/index.html'], ['/krds-ux-writing/generator/', 'generator/index.html'],
  ['/krds-ux-writing/principles/structure/', 'principles/structure/index.html'],
  ['/wasm/krds_web_bg.wasm', 'wasm/krds_web_bg.wasm'], ['/krds-ux-writing/wasm/krds_web_bg.wasm', 'wasm/krds_web_bg.wasm'],
  ['/wasm/boot.js', 'wasm/boot.js'], ['/krds-ux-writing/wasm/krds_web.js', 'wasm/krds_web.js'],
];

export function assertSecurity(headers) {
  for (const [key, value] of Object.entries(security)) assert.equal(headers.get(key), value, key);
}

export function additionalFixtures({ timeouts = false } = {}) {
  const valid = JSON.stringify(validBody);
  const fixtures = [
    { name: 'prefix-api-korean-emoji', input: { request: { path: '/krds-ux-writing/api/generate?x=%EC%84%9C%EC%9A%B8', body: validBody } } },
    { name: 'one-json-bom', input: { request: { body: '\ufeff' + valid } } },
    { name: 'two-json-boms', input: { request: { body: '\ufeff\ufeff' + valid } } },
    { name: 'three-json-boms', input: { request: { body: '\ufeff\ufeff\ufeff' + valid } } },
    { name: 'escaped-lone-surrogate', input: { request: { body: valid.replace('서울😀시', '서울\\ud800시') } } },
    { name: 'invalid-utf8-body', input: { request: { bodyBytes: [0x7b, 0x22, 0x78, 0x22, 0x3a, 0x22, 0xff, 0x22, 0x7d] } } },
    { name: 'latin1-api-header', input: { env: { ANTHROPIC_API_KEY: 'recording-é' }, request: { body: validBody } } },
    { name: 'non-bytestring-api-header', input: { env: { ANTHROPIC_API_KEY: '가' }, request: { body: validBody } } },
    { name: 'lone-api-header', input: { env: { ANTHROPIC_API_KEY: '\ud800' }, request: { body: validBody } } },
    { name: 'stream-one-byte-unicode', input: { request: { body: validBody }, upstream: { chunkSizes: Array(160).fill(1) } } },
    { name: 'stream-invalid-utf8', input: { request: { body: validBody }, upstream: { byteChunks: [[...Buffer.from('data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"'), 0xff, ...Buffer.from('"}}\n')]] } } },
    { name: 'stream-bom', input: { request: { body: validBody }, upstream: { chunks: ['\ufeff' + defaultStream] } } },
    { name: 'status-redirect', input: { request: { body: validBody }, upstream: { status: 302 } } },
    { name: 'status-no-content', input: { request: { body: validBody }, upstream: { status: 204, chunks: [] } } },
    { name: 'status-reset-content', input: { request: { body: validBody }, upstream: { status: 205, chunks: [] } } },
    { name: 'latin1-forwarded-ips', input: { requests: Array.from({ length: 8 }, (_, index) => ({ body: validBody, headers: { Origin: 'http://localhost:8300', 'x-forwarded-for': index % 2 ? 'é' : 'unknown' } })) } },
    { name: 'latin1-kv-authorization', input: { env: { KV_REST_API_URL: 'http://kv.test', KV_REST_API_TOKEN: 'recording-é' }, upstream: { kvCounts: [1, 2, 3, 4, 5, 6, 7, 8] }, requests: Array.from({ length: 8 }, () => ({ body: validBody })) } },
    { name: 'non-bytestring-kv-authorization', input: { env: { KV_REST_API_URL: 'http://kv.test', KV_REST_API_TOKEN: '기록' }, requests: Array.from({ length: 8 }, () => ({ body: validBody })) } },
  ];
  // These exercise the real 30-second abort budget, separately from the
  // original facade's immediate simulated timeout record.
  if (timeouts) fixtures.push(
    { name: '30s-before-headers', input: { request: { body: validBody }, upstream: { hangBeforeHeaders: true } } },
    { name: '30s-after-headers', input: { request: { body: validBody }, upstream: { hangAfterHeaders: true } } },
  );
  return fixtures.map(({ name, input }) => ({ id: name, input }));
}
