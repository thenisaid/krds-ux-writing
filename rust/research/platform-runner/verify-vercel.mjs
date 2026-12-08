// Local verification only: official runtime executable plus Build Output routes.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { Readable } from 'node:stream';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, dirname, join } from 'node:path';
import { createRequire } from 'node:module';
import {
  recordedInputs, requestFor, fixtureEligibility, settings, sinkServer,
  snapshot, compareResponse, compareEffects, responseEvidence, sha, delay,
  staticRoutes, assertSecurity, additionalFixtures, nativeFetch, localFetch,
} from './runtime-fixtures.mjs';
import {
  upstreamInputs, nativeDeploymentInputs, upstreamOriginFixtures, manifestRoutes,
  upstreamCommit, upstreamPrefix, upstreamResponseEvidence, compareUpstreamResponse, generatorRoutes,
} from './upstream-runtime-fixtures.mjs';

const require = createRequire(import.meta.url);
const { normalizeRoutes } = require('@vercel/routing-utils');
const here = import.meta.dirname;
const root = resolve(here, '../../..');
const output = resolve(process.argv[2] || join(root, 'rust/vercel/dist/dev-build-output'));
const reportPath = resolve(process.argv[3] || join(root, 'rust/vercel/evidence/local-runtime.json'));
const executable = join(output, '.vercel/output/functions/api/generate.func/executable');
const timeouts = process.argv.includes('--timeouts');
const smokeOnly = process.argv.includes('--smoke');
const idsFlag = process.argv.find(arg => arg.startsWith('--ids='));
const onlyIds = idsFlag?.slice(6).split(',');

async function freePort() {
  const server = createServer();
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const port = server.address().port;
  await new Promise(resolve => server.close(resolve));
  return port;
}

async function startRuntime(env = {}) {
  const port = await freePort();
  // The child receives only local fake settings, never inherited API credentials.
  const child = spawn(executable, [], {
    cwd: dirname(executable), env: { PATH: process.env.PATH, LANG: 'en_US.UTF-8', ...env, VERCEL_DEV_PORT: String(port) },
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  let log = '';
  child.stdout.on('data', chunk => { log += chunk.toString(); });
  child.stderr.on('data', chunk => { log += chunk.toString(); });
  const url = `http://127.0.0.1:${port}`;
  const started = Date.now();
  while (true) {
    try { await nativeFetch(url + '/not-a-function-route'); break; }
    catch (error) {
      if (child.exitCode !== null || Date.now() - started > 10_000) throw new Error('Official executable did not start: ' + log, { cause: error });
      await delay(50);
    }
  }
  return {
    url,
    async fetch(request) {
      const original = new URL(request.url);
      const init = { method: request.method, headers: request.headers, redirect: 'manual' };
      if (request.body !== null) init.body = Buffer.from(await request.arrayBuffer());
      return nativeFetch(url + original.pathname + original.search, init);
    },
    async close() {
      if (child.exitCode === null) {
        const closed = new Promise(resolve => child.once('close', resolve));
        child.kill('SIGTERM');
        await Promise.race([closed, delay(2000).then(() => { if (child.exitCode === null) child.kill('SIGKILL'); })]);
      }
    },
  };
}

async function startReference(original) {
  const sockets = new Set();
  const server = createServer(async (req, res) => {
    try {
      const chunks = []; for await (const chunk of req) chunks.push(chunk);
      const init = { method: req.method, headers: req.headers };
      if (req.method !== 'GET' && req.method !== 'HEAD') init.body = Buffer.concat(chunks);
      const response = await original(new Request(`http://127.0.0.1:${server.address().port}${req.url}`, init));
      res.writeHead(response.status, Object.fromEntries(response.headers));
      if (response.body === null) res.end();
      else { const body = Readable.fromWeb(response.body); body.on('error', error => res.destroy(error)); body.pipe(res); }
    } catch (error) { res.destroy(error); }
  });
  server.on('connection', socket => { sockets.add(socket); socket.on('close', () => sockets.delete(socket)); });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const url = `http://127.0.0.1:${server.address().port}`;
  return {
    async fetch(request) {
      const original = new URL(request.url);
      const init = { method: request.method, headers: request.headers, redirect: 'manual' };
      if (request.body !== null) init.body = Buffer.from(await request.arrayBuffer());
      return nativeFetch(url + original.pathname + original.search, init);
    },
    async close() { for (const socket of sockets) socket.destroy(); await new Promise(resolve => server.close(resolve)); },
  };
}

// This harness executes the validated config's rules against actual static
// files/function bytes. It is not a claim that Vercel's hosted CDN was run.
async function routeResponse(request, config, runtime) {
  const path = new URL(request.url).pathname;
  const headers = {};
  for (const route of config.routes) {
    const match = new RegExp(route.src).exec(path);
    if (!match) continue;
    Object.assign(headers, route.headers || {});
    if (route.continue) continue;
    assert.ok(route.dest, 'Unhandled route shape');
    const dest = route.dest.replace(/\$(\d+)/g, (_, index) => match[Number(index)] || '');
    if (dest === '/api/generate') {
      const transformed = route.transforms?.find(t => t.type === 'request.path');
      assert.deepEqual(transformed, { type: 'request.path', op: 'set', args: '/api/generate' });
      const url = new URL(request.url); url.pathname = transformed.args;
      const response = await runtime.fetch(new Request(url, request));
      const combined = new Headers(response.headers);
      for (const [name, value] of Object.entries(headers)) combined.set(name, value);
      return new Response(response.body, { status: response.status, headers: combined });
    }
    const relative = dest.slice(1);
    assert.ok(relative.startsWith('public/') && !relative.split('/').includes('..'), 'Static route escaped public output');
    let bytes;
    try { bytes = await readFile(join(output, '.vercel/output/static', relative)); }
    catch (error) { if (error.code !== 'ENOENT' && error.code !== 'ENOTDIR') throw error; return new Response(null, { status: 404, headers }); }
    const extension = relative.slice(relative.lastIndexOf('.'));
    headers['content-type'] = config.overrides?.[relative]?.contentType || ({ '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8', '.json': 'application/json', '.svg': 'image/svg+xml' }[extension] || 'application/octet-stream');
    return new Response(request.method === 'HEAD' ? null : bytes, { status: 200, headers });
  }
  return new Response(null, { status: 404, headers });
}

const records = await recordedInputs(join(root, 'rust/api-rs/cases.jsonl'));
const config = JSON.parse(await readFile(join(output, '.vercel/output/config.json'), 'utf8'));
assert.equal(config.version, 3);
const normalized = normalizeRoutes(config.routes);
assert.equal(normalized.error, null, 'Official route validation');
const report = {
  runtime: 'actual official @vercel/rust executable, vercel_runtime 2.4.1 local server',
  routingRuntime: 'local executor of official routing-utils validated Build Output API config; hosted Vercel CDN untested',
  nodeVersion: process.version, artifact: JSON.parse(await readFile(join(output, 'build-info.json'), 'utf8')),
  records: { path: 'rust/api-rs/cases.jsonl', sha256: records.sha256, total: records.cases.length },
  cases: [], skipped: [], routes: [], failures: [],
  upstream_cases: [], manifest_routes: [], rewrite_routes: [],
};
const started = Date.now();
const fixtures = [...(smokeOnly ? [] : records.cases), ...additionalFixtures({ timeouts })]
  .filter(fixture => !onlyIds || onlyIds.includes(String(fixture.id)));
try {
  for (const { id, input } of fixtures) {
    const skip = fixtureEligibility(input);
    if (skip) { report.skipped.push({ id, reason: skip }); continue; }
    const sink = await sinkServer(input.upstream || {});
    const env = settings(input, sink.url);
    const savedEnv = Object.fromEntries(Object.keys(env).map(name => [name, process.env[name]]));
    const savedFetch = globalThis.fetch;
    let runtime;
    let referenceRuntime;
    let detail;
    try {
      Object.assign(process.env, env);
      globalThis.fetch = localFetch;
      const { default: original } = await import(new URL(`../../reference-edge/source.mjs?fixture=${encodeURIComponent(id)}-${started}`, import.meta.url));
      referenceRuntime = await startReference(original);
      const expected = [];
      for (const desc of input.requests || [input.request || {}]) expected.push(await snapshot(await referenceRuntime.fetch(requestFor(desc))));
      const originalEffects = structuredClone(sink.effects);
      sink.reset();
      runtime = await startRuntime(env);
      const actual = [];
      for (const desc of input.requests || [input.request || {}]) actual.push(await snapshot(await runtime.fetch(requestFor(desc))));
      detail = { expected: expected.map(r => ({ ...responseEvidence(r), body: r.body.toString('utf8') })), actual: actual.map(r => ({ ...responseEvidence(r), body: r.body.toString('utf8') })), originalOutboundRequests: originalEffects.length, actualOutboundRequests: sink.effects.length };
      expected.forEach((response, index) => compareResponse(response, actual[index]));
      compareEffects(originalEffects, sink.effects);
      report.cases.push({ id, requests: actual.length, responses: actual.map(responseEvidence), outboundRequests: sink.effects.length });
    } catch (error) {
      report.failures.push({ id, error: error.stack, detail });
      process.stderr.write(`Vercel fixture ${id} failed: ${error.message}\n`);
    } finally {
      globalThis.fetch = savedFetch;
      for (const [name, value] of Object.entries(savedEnv)) { if (value === undefined) delete process.env[name]; else process.env[name] = value; }
      if (runtime) await runtime.close();
      if (referenceRuntime) await referenceRuntime.close();
      await sink.close();
    }
    if (report.cases.length % 25 === 0 && report.cases.length) process.stdout.write(`Vercel compared ${report.cases.length} fixtures\n`);
  }

  try {
    const sourceBefore = await upstreamInputs(root);
    const nativeBefore = await nativeDeploymentInputs(root);
    const plan = upstreamOriginFixtures();
    for (const { id, input } of plan) {
      assert.equal(fixtureEligibility(input), null, 'Every upstream provider requirement must execute');
      const sink = await sinkServer(input.upstream || {});
      const env = settings(input, sink.url);
      const savedEnv = Object.fromEntries(Object.keys(env).map(name => [name, process.env[name]]));
      const savedFetch = globalThis.fetch;
      let runtime;
      let originalRuntime;
      let detail;
      try {
        Object.assign(process.env, env); globalThis.fetch = localFetch;
        const { default: original } = await import(new URL(`../../upstream-reference/fd64901/source/api/generate.js?fixture=${encodeURIComponent(id)}-${started}`, import.meta.url));
        originalRuntime = await startReference(original);
        const expected = [];
        for (const desc of input.requests || [input.request || {}]) expected.push(await snapshot(await originalRuntime.fetch(requestFor(desc))));
        const originalEffects = structuredClone(sink.effects); sink.reset();
        runtime = await startRuntime(env);
        const actual = [];
        for (const desc of input.requests || [input.request || {}]) actual.push(await snapshot(await runtime.fetch(requestFor(desc))));
        detail = { expected: expected.map(upstreamResponseEvidence),
          actual: actual.map(upstreamResponseEvidence), originalEffects, actualEffects: structuredClone(sink.effects) };
        expected.forEach((response, index) => compareUpstreamResponse(response, actual[index]));
        compareEffects(originalEffects, sink.effects);
        report.upstream_cases.push({ id, upstream: upstreamCommit, input, input_sha256: sha(JSON.stringify(input)),
          requests: actual.length, responses: actual.map(responseEvidence), detail, all_channels_exact: true });
      } catch (error) {
        report.failures.push({ id, upstream: upstreamCommit, error: error.stack, detail });
        process.stderr.write(`Vercel immutable upstream ${id} failed: ${error.message}\n`);
      } finally {
        globalThis.fetch = savedFetch;
        for (const [name, value] of Object.entries(savedEnv)) { if (value === undefined) delete process.env[name]; else process.env[name] = value; }
        if (runtime) await runtime.close(); if (originalRuntime) await originalRuntime.close(); await sink.close();
      }
    }
    const sourceAfter = await upstreamInputs(root);
    const nativeAfter = await nativeDeploymentInputs(root);
    assert.deepEqual(sourceAfter, sourceBefore); assert.deepEqual(nativeAfter, nativeBefore);
    report.upstream = { source_before: sourceBefore, source_after: sourceAfter,
      native_before: nativeBefore, native_after: nativeAfter, planned_fixtures: plan.length,
      planned_requests: plan.reduce((count, fixture) => count + (fixture.input.requests || [fixture.input.request]).length, 0),
      planned_ids: plan.map(fixture => fixture.id), direct_callback_oracle_is_separate: true,
      production_network_calls: 0 };
    assert.equal(report.upstream_cases.length, 70, 'Every required upstream fixture passed');
    assert.equal(report.upstream_cases.reduce((count, fixture) => count + fixture.requests, 0), 106);
    assert.ok(report.upstream_cases.every(fixture => fixture.id.startsWith(upstreamPrefix)));
  } catch (error) { report.failures.push({ id: 'immutable-upstream-provider-qualification', error: error.stack }); }

  const runtime = await startRuntime(settings({ env: { ANTHROPIC_API_KEY: '' } }, 'http://127.0.0.1:1'));
  try {
    for (const [path, asset] of staticRoutes) {
      const response = await routeResponse(new Request('http://localhost:8300' + path), config, runtime);
      assert.equal(response.status, 200, path);
      assertSecurity(response.headers);
      const actual = Buffer.from(await response.arrayBuffer());
      assert.deepEqual(actual, await readFile(join(output, '.vercel/output/static/public', asset)), path);
      if (asset.endsWith('.wasm')) assert.equal(response.headers.get('content-type'), 'application/wasm');
      if (asset.endsWith('.html')) assert.match(actual.toString(), /Content-Security-Policy/);
      report.routes.push({ path, asset, status: response.status, contentType: response.headers.get('content-type'), bytes: actual.length, sha256: sha(actual) });
      const head = await routeResponse(new Request('http://localhost:8300' + path, { method: 'HEAD' }), config, runtime);
      assert.equal(head.status, 200); assert.equal((await head.arrayBuffer()).byteLength, 0);
    }
    for (const path of ['/api/generate', '/api/generate.rs', '/krds-ux-writing/api/generate', '/krds-ux-writing/api/generate.rs']) {
      const response = await routeResponse(requestFor({ path, method: 'POST', body: {} }), config, runtime);
      assert.equal(response.status, 400, path); assertSecurity(response.headers);
      report.routes.push({ path, method: 'POST', status: response.status, ...responseEvidence(await snapshot(response)) });
      const options = await routeResponse(requestFor({ path, method: 'OPTIONS' }), config, runtime);
      assert.equal(options.status, 204, path); assertSecurity(options.headers);
    }
    for (const path of ['/', '/generator/', '/server.js', '/.env']) {
      const response = await runtime.fetch(requestFor({ path, method: 'GET' }));
      assert.equal(response.status, 404, 'Function intercepted static path: ' + path);
      report.routes.push({ path, rawFunctionStatus: response.status });
    }
    for (const path of ['/server.js', '/package.json', '/.env', '/api/shared/generate-shared.js']) {
      const response = await routeResponse(requestFor({ path, method: 'GET' }), config, runtime);
      assert.equal(response.status, 404, path); assertSecurity(response.headers);
      report.routes.push({ path, status: response.status });
    }
    const inventory = await manifestRoutes(join(output, '.vercel/output/static/public'));
    report.manifest_inventory = { manifest_sha256: inventory.manifest_sha256,
      manifest_raw_base64: inventory.manifest_raw_base64, assets: inventory.assets,
      planned_routes: inventory.rows.length, routes_per_asset: 2 };
    for (const [path, asset] of inventory.rows) {
      const response = await routeResponse(new Request('http://localhost:8300' + path), config, runtime);
      assert.equal(response.status, 200, path); assertSecurity(response.headers);
      const actual = Buffer.from(await response.arrayBuffer());
      assert.deepEqual(actual, await readFile(join(output, '.vercel/output/static/public', asset)), path);
      const head = await routeResponse(new Request('http://localhost:8300' + path, { method: 'HEAD' }), config, runtime);
      assert.equal(head.status, 200, path + ' HEAD'); assertSecurity(head.headers);
      assert.equal((await head.arrayBuffer()).byteLength, 0, path + ' HEAD body');
      report.manifest_routes.push({ path, asset, status: response.status, head_status: head.status,
        bytes: actual.length, sha256: sha(actual), headers: Object.fromEntries(response.headers),
        head_headers: Object.fromEntries(head.headers), head_body_bytes: 0 });
    }
    assert.equal(report.manifest_routes.length, inventory.rows.length);
    assert.deepEqual(await manifestRoutes(join(output, '.vercel/output/static/public')), inventory,
      'Complete static bytes and modes changed during route execution');
    for (const path of generatorRoutes) {
      const response = await routeResponse(new Request('http://localhost:8300' + path), config, runtime);
      assert.equal(response.status, 200, path); assertSecurity(response.headers);
      const actual = Buffer.from(await response.arrayBuffer());
      assert.deepEqual(actual, await readFile(join(output, '.vercel/output/static/public/generator/index.html')), path);
      const head = await routeResponse(new Request('http://localhost:8300' + path, { method: 'HEAD' }), config, runtime);
      assert.equal(head.status, 200, path); assertSecurity(head.headers);
      assert.equal((await head.arrayBuffer()).byteLength, 0, path);
      report.rewrite_routes.push({ path, asset: 'generator/index.html', status: 200, head_status: 200,
        bytes: actual.length, sha256: sha(actual), headers: Object.fromEntries(response.headers),
        head_headers: Object.fromEntries(head.headers), head_body_bytes: 0 });
    }
  } catch (error) { report.failures.push({ id: 'static-routing', error: error.stack }); }
  finally { await runtime.close(); }
} finally {
  assert.equal((await recordedInputs(join(root, 'rust/api-rs/cases.jsonl'))).sha256, records.sha256, 'Recordings changed during verification');
  report.elapsedMs = Date.now() - started;
  report.passed = report.failures.length === 0;
  await mkdir(dirname(reportPath), { recursive: true });
  await writeFile(reportPath, JSON.stringify(report, null, 2) + '\n');
}
process.stdout.write(JSON.stringify({ passed: report.passed, fixtures: report.cases.length, requests: report.cases.reduce((n, c) => n + c.requests, 0), skipped: report.skipped.length, routes: report.routes.length, failures: report.failures.length, reportPath }) + '\n');
if (!report.passed) process.exitCode = 1;
