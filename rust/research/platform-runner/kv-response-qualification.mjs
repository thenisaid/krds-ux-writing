// Test infrastructure: immutable original handler and actual Vercel executable.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { once } from 'node:events';
import { readFile, stat, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { dirname, join, resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { pathToFileURL } from 'node:url';
import { gzipSync } from 'node:zlib';

const [originalRoot, executableArg, output, officialBuild] = process.argv.slice(2);
assert.ok(originalRoot && executableArg && output, 'Usage: node kv-response-qualification.mjs <original> <executable> <report> [build-info.json]');
const executable = resolve(executableArg);
const originalCommit = 'fd6490132f27a103f29da14e9f5c610231de6669';
const sources = {
  'api/generate.js': '4d11cecd8c5563dab974d03054b452e0651ab1705470ee32fc55ca445ba4dd8b',
  'api/shared/anthropic-edge.js': '987a2b137bf926fd3d52430435f7c39589b8e3e6ff2113826c992bf18b6ab4ce',
  'api/shared/generate-shared.js': '2d003a395be536be3a084988572a62fa6f6c04dcb501e4699accaf9916783079',
};
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
for (const [path, hash] of Object.entries(sources)) {
  assert.equal(sha(await readFile(join(originalRoot, path))), hash, path);
}
const execBytes = await readFile(executable);
const product = { path: executable, bytes: execBytes.length, sha256: sha(execBytes), mode: (await stat(executable)).mode & 0o777 };
if (officialBuild) {
  const builder = JSON.parse(await readFile(officialBuild, 'utf8'));
  assert.equal(process.platform, 'linux');
  assert.equal(process.arch, 'x64');
  assert.equal(execBytes.subarray(0, 4).toString('hex'), '7f454c46');
  assert.equal(execBytes.readUInt16LE(18), 62);
  assert.equal(builder.mode, 'official builder Linux production artifact');
  assert.equal(builder.sha256, product.sha256);
  assert.equal(builder.bytes, product.bytes);
  assert.equal(builder.originalRuntimeFallbacks, 0);
  product.official_build = builder;
}
const originalFile = resolve(originalRoot, 'api/generate.js');
const { default: original } = await import(pathToFileURL(originalFile));
const key = 'recording-only';
const kvToken = 'recording-only-kv-token';
const input = { agencyName: '서울😀시', agencyType: '지방자치단체', samples: ['신청 내용을 확인해 주세요.'] };
const ip = '198.51.100.20';
const incr = '/kv/incr/rl:' + ip;
const expire = '/kv/expire/rl:' + ip + '/3600';
const generation = '/v1/messages';
const sse = (value) => 'data: ' + JSON.stringify(value) + '\n\n';
const text = ['신청 내용을 ', '확인해 주세요. 😀'];
const vendorBody = Buffer.from(text.map(fragment => sse({
  type: 'content_block_delta', delta: { type: 'text_delta', text: fragment },
})).join('') + sse({ type: 'message_stop' }));
const expectedSse = text.map(fragment => sse({ type: 'chunk', text: fragment })).join('') + sse({ type: 'done' });
const refusal = '{"error":"요청 한도를 초과했습니다. 1시간 후 다시 시도해 주세요."}';
const six = Buffer.from('{"result":6}');
const fixtures = [
  { name: 'plain-limit', body: six, status: 429, paths: [incr] },
  { name: 'bom-limit', body: Buffer.concat([Buffer.from([0xef, 0xbb, 0xbf]), six]), status: 429, paths: [incr] },
  { name: 'gzip-limit', body: gzipSync(six), gzip: true, status: 429, paths: [incr] },
  { name: 'gzip-admitted-and-expired', body: gzipSync('{"result":1}'), gzip: true, status: 200, paths: [incr, expire, generation] },
  { name: 'invalid-gzip-memory-fallback', body: six, gzip: true, status: 200, paths: [incr, generation] },
];
const headers = {
  origin: 'http://localhost:8300', 'x-forwarded-for': ip, 'content-type': 'application/json',
};
const copies = [];
const streamFailures = [];
const sockets = new Set();
const nativeFetch = globalThis.fetch;
let fixture;
let effects;
let child;
let finish;
let childResult;
let error;

async function listen(server) {
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  return server.address().port;
}
const close = server => new Promise(resolveClose => server.close(resolveClose));

const mock = createServer(async (request, response) => {
  try {
    const chunks = [];
    for await (const chunk of request) chunks.push(chunk);
    effects.push({ path: request.url, method: request.method, headers: request.rawHeaders, body: Buffer.concat(chunks).toString('utf8') });
    assert.equal(request.method, 'POST');
    if (request.url === generation) {
      assert.equal(request.headers['x-api-key'], key);
      response.writeHead(200, { 'content-type': 'text/event-stream' });
      const split = vendorBody.indexOf(Buffer.from('신')) + 1;
      response.write(vendorBody.subarray(0, split));
      await delay(5);
      response.end(vendorBody.subarray(split));
    } else {
      assert.equal(request.headers.authorization, 'Bearer ' + kvToken);
      let payload = fixture.body;
      if (request.url === expire) payload = Buffer.from('{"result":1}');
      else assert.equal(request.url, incr);
      response.writeHead(200, {
        'content-type': 'application/json', 'content-length': payload.length,
        ...(request.url === incr && fixture.gzip && { 'content-encoding': 'gzip' }),
      });
      response.end(payload);
    }
  } catch (failure) {
    streamFailures.push(failure.message);
    response.destroy(failure);
  }
});
mock.on('connection', socket => {
  sockets.add(socket);
  socket.once('close', () => sockets.delete(socket));
});

function observedHeaders(pairs, name) {
  for (let i = 0; i < pairs.length; i += 2) {
    if (pairs[i].toLowerCase() === name) return pairs[i + 1];
  }
  return undefined;
}

try {
  const origin = 'http://127.0.0.1:' + await listen(mock);
  const free = createServer();
  const port = await listen(free);
  await close(free);
  const functionOrigin = 'http://127.0.0.1:' + port;
  const settings = {
    ANTHROPIC_BASE_URL: origin + '/v1', ANTHROPIC_API_KEY: key,
    KV_REST_API_URL: origin + '/kv', KV_REST_API_TOKEN: kvToken, OLLAMA_URL: '',
  };
  Object.assign(process.env, settings);
  globalThis.fetch = (url, options) => {
    assert.equal(new URL(url).origin, origin, 'Original upstream is the owned loopback fixture');
    return nativeFetch(url, options);
  };
  const logs = { stdout: '', stderr: '' };
  child = spawn(executable, [], {
    cwd: dirname(executable),
    env: { PATH: dirname(process.execPath), LANG: 'C', ...settings, VERCEL_DEV_PORT: String(port) },
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  child.stdout.on('data', chunk => { logs.stdout += chunk.toString(); });
  child.stderr.on('data', chunk => { logs.stderr += chunk.toString(); });
  finish = new Promise((resolveClose) => {
    child.on('error', (failure) => { error ??= failure; });
    child.once('close', (code, signal) => {
      childResult = { pid: child.pid, code, signal, ...logs };
      resolveClose();
    });
  });
  for (let i = 0; ; i++) {
    if (i === 250 || child.exitCode !== null || error) {
      throw error ?? new Error('Vercel function could not open the local listener');
    }
    try {
      const ready = await nativeFetch(functionOrigin + '/kv-fixture-readiness', { signal: AbortSignal.timeout(1000) });
      assert.equal(ready.status, 404);
      await ready.arrayBuffer();
      break;
    } catch {
      await delay(20);
    }
  }
  for (fixture of fixtures) {
    const pair = { name: fixture.name, expected_status: fixture.status,
      kv_fixture_body_base64: fixture.body.toString('base64'), content_encoding: fixture.gzip ? 'gzip' : null };
    copies.push(pair);
    for (const side of ['original', 'rust']) {
      effects = [];
      const opts = { method: 'POST', headers, body: JSON.stringify(input) };
      const call = side === 'original'
        ? original(new Request(functionOrigin + '/api/generate', opts))
        : nativeFetch(functionOrigin + '/api/generate', { ...opts, signal: AbortSignal.timeout(10000) });
      const response = await call;
      const body = await response.text();
      pair[side] = { status: response.status, headers: Object.fromEntries(response.headers), body, effects };
      assert.equal(response.status, fixture.status, side + ' ' + fixture.name);
      assert.equal(body, fixture.status === 429 ? refusal : expectedSse);
      assert.deepEqual(effects.map(row => row.path), fixture.paths);
      assert.equal(response.headers.get('access-control-allow-origin'), headers.origin);
      if (fixture.status === 200) assert.equal(response.headers.get('content-type'), 'text/event-stream');
    }
    assert.equal(pair.rust.body, pair.original.body);
    const rustIncr = pair.rust.effects[0];
    assert.equal(observedHeaders(rustIncr.headers, 'accept-encoding'), 'gzip');
    if (fixture.status === 200) {
      const fromOriginal = pair.original.effects.at(-1);
      const fromRust = pair.rust.effects.at(-1);
      assert.equal(fromRust.body, fromOriginal.body);
      assert.equal(JSON.parse(fromRust.body).model, 'claude-sonnet-4-6');
      assert.equal(observedHeaders(fromRust.headers, 'accept-encoding'), undefined,
        'Only the KV transport negotiates gzip on the Rust product');
    }
    assert.deepEqual(streamFailures, []);
  }
} catch (failure) {
  error ??= failure;
} finally {
  globalThis.fetch = nativeFetch;
  if (child && child.exitCode === null && child.signalCode === null) {
    child.kill('SIGTERM');
    const kill = setTimeout(() => child.kill('SIGKILL'), 2000);
    try { await finish; } finally { clearTimeout(kill); }
  } else if (finish) {
    await finish;
  }
  for (const socket of sockets) socket.destroy();
  if (mock.listening) await close(mock);
  const node = await readFile(process.execPath);
  await writeFile(output, JSON.stringify({
    schema: 'krds/vercel-kv-response-qualification@1', originalCommit, sources, product,
    platform: process.platform, architecture: process.arch, nodeVersion: process.version,
    nodeExecutable: { path: process.execPath, bytes: node.length, sha256: sha(node) },
    cases: copies, local_mock_transport: 'IPv4 HTTP/1.1', external_vendor_calls: 0,
    listener_closed: !mock.listening, child: childResult, passed: !error, error: error?.stack ?? null,
  }, null, 2) + '\n', { flag: 'wx' });
  if (error) throw error;
}
console.log(JSON.stringify({ passed: true, cases: copies.length, sha256: product.sha256, local: true }));
