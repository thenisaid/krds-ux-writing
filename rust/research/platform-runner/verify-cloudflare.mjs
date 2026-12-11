// Local verification only. Original executable sources never enter the upload project.
import assert from 'node:assert/strict';
import { readFile, readdir, mkdir, writeFile } from 'node:fs/promises';
import { resolve, dirname, join } from 'node:path';
import { Miniflare, convertV4MiniflareOptions, Log, LogLevel } from 'miniflare';
import { build } from 'esbuild';
import { workerdJSONControls } from './workerd-json-controls.mjs';
import {
  recordedInputs, requestFor, fixtureEligibility, settings, sinkServer,
  snapshot, compareResponse, compareEffects, responseEvidence, sha,
  staticRoutes, assertSecurity, additionalFixtures,
  nativeFetch,
} from './runtime-fixtures.mjs';
import {
  upstreamInputs, nativeDeploymentInputs, upstreamOriginFixtures, manifestRoutes,
  upstreamCommit, upstreamPrefix, upstreamResponseEvidence, compareUpstreamResponse, generatorRoutes,
} from './upstream-runtime-fixtures.mjs';

const here = import.meta.dirname;
const root = resolve(here, '../../..');
const project = resolve(process.argv[2] || join(root, 'rust/cloudflare/dist/project'));
const reportPath = resolve(process.argv[3] || join(root, 'rust/cloudflare/evidence/workerd-runtime.json'));
const timeouts = process.argv.includes('--timeouts');
const smokeOnly = process.argv.includes('--smoke');
const routesOnly = process.argv.includes('--routes-only');
const idsFlag = process.argv.find(arg => arg.startsWith('--ids='));
const onlyIds = idsFlag?.slice(6).split(',');
// Accept Wrangler's final output separately from the source/public asset root.
// Both the SDK loader and Wrangler's hashed-module loader must execute the
// actual WebAssembly import named by that build, without substituting a loader.
const workerRootFlag = process.argv.find(arg => arg.startsWith('--worker-root='));
const workerRoot = resolve(workerRootFlag?.slice('--worker-root='.length) || join(project, 'build'));
const workerScript = join(workerRoot, 'index.js');
const wasmFiles = (await readdir(workerRoot)).filter(path => path.endsWith('.wasm'));
assert.equal(wasmFiles.length, 1, 'Expected exactly one built Worker WASM module');
const workerWasm = join(workerRoot, wasmFiles[0]);
const loaderBytes = await readFile(workerScript);
const wasmBytes = await readFile(workerWasm);
const referencePath = join(here, 'build/cloudflare-original.mjs');
await mkdir(dirname(referencePath), { recursive: true });
const referenceSource = await readFile(join(root, 'rust/reference-cloudflare/source.mjs'), 'utf8');
const marker = referenceSource.indexOf('// Reference-only mocked Web Fetch facade');
assert.ok(marker > 0, 'Expected the original-only reference marker');
// This dispatch is only the Pages Functions host boundary: POST/OPTIONS call
// their original private exports; other methods are served by official ASSETS.
const reference = await build({
  stdin: {
    contents: referenceSource.slice(0, marker) + `\nexport default { fetch(request, env) {
      const path = new URL(request.url).pathname;
      if (path !== '/api/generate' && path !== '/krds-ux-writing/api/generate') return env.ASSETS.fetch(request);
      if (request.method === 'OPTIONS') return onRequestOptions({ request, env });
      if (request.method === 'POST') return onRequestPost({ request, env });
      return env.ASSETS.fetch(request);
    } };\n`,
    resolveDir: join(root, 'rust/reference-cloudflare'), sourcefile: 'original-pages-reference.mjs', loader: 'js',
  },
  bundle: true, write: false, format: 'esm', platform: 'browser', target: 'es2022',
});
await writeFile(referencePath, reference.outputFiles[0].contents);

function options(name, scriptPath, bindings = {}, wasmPath = null) {
  const modules = [{ type: 'ESModule', path: scriptPath }];
  if (wasmPath) modules.push({ type: 'CompiledWasm', path: wasmPath });
  return {
    name, modules, modulesRoot: dirname(scriptPath), compatibilityDate: '2026-12-05',
    bindings,
    // Miniflare's RPC getWorker() proxy rejects non-local Origin headers before
    // invoking user code. Real loopback HTTP sockets exercise the handler's
    // original origin policy without changing any supplied request headers.
    unsafeDirectSockets: [{ host: '127.0.0.1', port: 0, proxy: false }],
    // Every actual upstream request is restricted to the local sink address.
    outboundService: 'local-sink-guard',
    assets: {
      directory: join(project, 'public'), binding: 'ASSETS', run_worker_first: true,
      routerConfig: { has_user_worker: true },
      assetConfig: { html_handling: 'none', not_found_handling: 'none' },
    },
  };
}

async function wireFetch(base, request) {
  const url = new URL(request.url);
  const init = { method: request.method, headers: request.headers, redirect: 'manual' };
  if (request.body !== null) init.body = Buffer.from(await request.arrayBuffer());
  return nativeFetch(new URL(url.pathname + url.search, base), init);
}

function miniflare(workers) {
  return new Miniflare(convertV4MiniflareOptions({ log: new Log(LogLevel.ERROR), workers: [...workers, {
    name: 'local-sink-guard', modules: true, compatibilityDate: '2026-12-05',
    // A verification-only workerd service keeps Fetch byte/stream behavior in
    // workerd itself while denying every non-loopback destination.
    script: `export default { fetch(request) {
      const url = new URL(request.url);
      if (url.protocol !== 'http:' || url.hostname !== '127.0.0.1') throw new Error('Non-local test request denied');
      return fetch(request);
    } };`,
  }] }));
}

const records = await recordedInputs(join(root, 'rust/functions-rs/cases.jsonl'));
const report = {
  runtime: 'workerd via Miniflare (real WASM module and official ASSETS binding)',
  nodeVersion: process.version, compatibilityDate: '2026-12-05',
  records: { path: 'rust/functions-rs/cases.jsonl', sha256: records.sha256, total: records.cases.length },
  loader: { path: workerScript, bytes: loaderBytes.length, sha256: sha(loaderBytes) },
  wasm: { path: workerWasm, bytes: wasmBytes.length, sha256: sha(wasmBytes) },
  reference: { sourceSha256: sha(referenceSource), bundleSha256: sha(reference.outputFiles[0].contents), productionIncluded: false },
  cases: [], skipped: [], routes: [], failures: [],
  upstream_cases: [], manifest_routes: [], rewrite_routes: [],
};
const started = Date.now();
const fixtures = (routesOnly ? [] : [...(smokeOnly ? [] : records.cases), ...additionalFixtures({ timeouts })])
  .filter(fixture => !onlyIds || onlyIds.includes(String(fixture.id)));

try {
  for (const { id, input } of fixtures) {
    const skip = fixtureEligibility(input);
    if (skip) { report.skipped.push({ id, reason: skip }); continue; }
    const sink = await sinkServer(input.upstream || {});
    const env = settings(input, sink.url);
    const mf = miniflare([
      options('original', referencePath, env),
      options('rust', workerScript, env, workerWasm),
    ]);
    let detail;
    try {
      const original = await mf.unsafeGetDirectURL('original');
      const rust = await mf.unsafeGetDirectURL('rust');
      const expected = [];
      const actual = [];
      for (const desc of input.requests || [input.request || {}]) expected.push(await snapshot(await wireFetch(original, requestFor(desc))));
      const originalEffects = structuredClone(sink.effects);
      sink.reset();
      for (const desc of input.requests || [input.request || {}]) actual.push(await snapshot(await wireFetch(rust, requestFor(desc))));
      detail = { expected: expected.map(r => ({ ...responseEvidence(r), body: r.body.toString('utf8') })), actual: actual.map(r => ({ ...responseEvidence(r), body: r.body.toString('utf8') })), originalOutboundRequests: originalEffects.length, actualOutboundRequests: sink.effects.length };
      expected.forEach((response, index) => compareResponse(response, actual[index]));
      compareEffects(originalEffects, sink.effects);
      actual.forEach(response => assertSecurity(new Headers(response.headers)));
      report.cases.push({ id, requests: actual.length, responses: actual.map(responseEvidence), outboundRequests: sink.effects.length });
    } catch (error) {
      report.failures.push({ id, error: error.stack, detail });
      process.stderr.write(`Cloudflare fixture ${id} failed: ${error.message}\n`);
    } finally { await mf.dispose(); await sink.close(); }
    if (report.cases.length % 25 === 0 && report.cases.length) process.stdout.write(`Cloudflare compared ${report.cases.length} fixtures\n`);
  }

  try {
    report.workerd_json_controls = await workerdJSONControls();
    const sourceBefore = await upstreamInputs(root);
    const nativeBefore = await nativeDeploymentInputs(root);
    const source = await readFile(join(root, 'rust/upstream-reference/fd64901/source/functions/api/generate.js'), 'utf8');
    const referenceFile = join(here, 'build/cloudflare-upstream-fd64901.mjs');
    const bundle = await build({ stdin: {
      contents: source + `\nexport default { fetch(request, env) {
        const path = new URL(request.url).pathname;
        if (path !== '/api/generate' && path !== '/krds-ux-writing/api/generate') return env.ASSETS.fetch(request);
        if (request.method === 'OPTIONS') return onRequestOptions({ request, env });
        if (request.method === 'POST') return onRequestPost({ request, env });
        return env.ASSETS.fetch(request);
      } };\n`,
      resolveDir: join(root, 'rust/upstream-reference/fd64901/source/functions/api'),
      sourcefile: 'actual-fd64901-pages-functions.js', loader: 'js',
    }, bundle: true, write: false, format: 'esm', platform: 'browser', target: 'es2022' });
    await writeFile(referenceFile, bundle.outputFiles[0].contents);
    const plan = upstreamOriginFixtures();
    for (const { id, input } of plan) {
      assert.equal(fixtureEligibility(input), null, 'Every upstream provider requirement must execute');
      const sink = await sinkServer(input.upstream || {});
      const env = settings(input, sink.url);
      const mf = miniflare([options('original-upstream', referenceFile, env), options('rust-upstream', workerScript, env, workerWasm)]);
      let detail;
      try {
        const original = await mf.unsafeGetDirectURL('original-upstream');
        const rust = await mf.unsafeGetDirectURL('rust-upstream');
        const expected = [], actual = [];
        for (const desc of input.requests || [input.request || {}]) expected.push(await snapshot(await wireFetch(original, requestFor(desc))));
        const originalEffects = structuredClone(sink.effects); sink.reset();
        for (const desc of input.requests || [input.request || {}]) actual.push(await snapshot(await wireFetch(rust, requestFor(desc))));
        detail = { expected: expected.map(upstreamResponseEvidence),
          actual: actual.map(upstreamResponseEvidence), originalEffects, actualEffects: structuredClone(sink.effects) };
        expected.forEach((response, index) => compareUpstreamResponse(response, actual[index]));
        compareEffects(originalEffects, sink.effects);
        actual.forEach(response => assertSecurity(new Headers(response.headers)));
        report.upstream_cases.push({ id, upstream: upstreamCommit, input, input_sha256: sha(JSON.stringify(input)),
          requests: actual.length, responses: actual.map(responseEvidence), detail, all_channels_exact: true,
          wrong_method_expectation: 'actual Pages dispatch to ASSETS; separate from direct callback observations' });
      } catch (error) {
        report.failures.push({ id, upstream: upstreamCommit, error: error.stack, detail });
        process.stderr.write(`Cloudflare immutable upstream ${id} failed: ${error.message}\n`);
      } finally { await mf.dispose(); await sink.close(); }
    }
    const sourceAfter = await upstreamInputs(root);
    const nativeAfter = await nativeDeploymentInputs(root);
    assert.deepEqual(sourceAfter, sourceBefore); assert.deepEqual(nativeAfter, nativeBefore);
    report.upstream = { source_before: sourceBefore, source_after: sourceAfter,
      native_before: nativeBefore, native_after: nativeAfter, planned_fixtures: plan.length,
      planned_requests: plan.reduce((count, fixture) => count + (fixture.input.requests || [fixture.input.request]).length, 0),
      planned_ids: plan.map(fixture => fixture.id), direct_callback_oracle_is_separate: true,
      actual_original_bundle_sha256: sha(bundle.outputFiles[0].contents), production_network_calls: 0 };
    assert.equal(report.upstream_cases.length, 70, 'Every required upstream fixture passed');
    assert.equal(report.upstream_cases.reduce((count, fixture) => count + fixture.requests, 0), 106);
    assert.ok(report.upstream_cases.every(fixture => fixture.id.startsWith(upstreamPrefix)));
  } catch (error) { report.failures.push({ id: 'immutable-upstream-provider-qualification', error: error.stack }); }

  const mf = miniflare([options('rust-static', workerScript, {}, workerWasm)]);
  try {
    const direct = await mf.unsafeGetDirectURL('rust-static');
    let canonicalBody;
    for (const path of ['/api/generate', '/krds-ux-writing/api/generate']) {
      const post = await snapshot(await wireFetch(direct, requestFor({ path, method: 'POST', body: {} })));
      assert.equal(post.status, 400, path);
      assertSecurity(new Headers(post.headers));
      if (canonicalBody) assert.deepEqual(post.body, canonicalBody, 'Prefix API response body');
      else canonicalBody = post.body;
      report.routes.push({ path, method: 'POST', ...responseEvidence(post) });
      const preflight = await snapshot(await wireFetch(direct, requestFor({ path, method: 'OPTIONS' })));
      assert.equal(preflight.status, 204, path + ' OPTIONS');
      assert.equal(preflight.body.length, 0);
      assert.equal(preflight.headers['access-control-allow-origin'], 'http://localhost:8300');
      assert.equal(preflight.headers['access-control-allow-methods'], 'POST, OPTIONS');
      assertSecurity(new Headers(preflight.headers));
      report.routes.push({ path, method: 'OPTIONS', ...responseEvidence(preflight) });
    }
    for (const [path, asset] of staticRoutes) {
      const response = await mf.dispatchFetch('http://localhost:8300' + path);
      if (response.status !== 200) throw new Error(`Static ${path}: ${response.status}: ${await response.text()}`);
      assert.equal(response.status, 200, path);
      assertSecurity(response.headers);
      const actual = Buffer.from(await response.arrayBuffer());
      const expected = await readFile(join(project, 'public', asset));
      assert.deepEqual(actual, expected, path);
      if (asset.endsWith('.wasm')) assert.equal(response.headers.get('content-type'), 'application/wasm');
      if (asset.endsWith('.html')) assert.match(actual.toString(), /Content-Security-Policy/);
      report.routes.push({ path, asset, status: response.status, contentType: response.headers.get('content-type'), bytes: actual.length, sha256: sha(actual) });
      const head = await mf.dispatchFetch('http://localhost:8300' + path, { method: 'HEAD' });
      assert.equal(head.status, 200, path + ' HEAD');
      assert.equal((await head.arrayBuffer()).byteLength, 0);
    }
    for (const path of ['/server.js', '/api/shared/generate-shared.js', '/package.json', '/.env', '/missing/', '/krds-ux-writing/server.js']) {
      const response = await mf.dispatchFetch('http://localhost:8300' + path);
      assert.equal(response.status, 404, path);
      assertSecurity(response.headers);
      report.routes.push({ path, status: response.status });
    }
    const inventory = await manifestRoutes(join(project, 'public'));
    report.manifest_inventory = { manifest_sha256: inventory.manifest_sha256,
      manifest_raw_base64: inventory.manifest_raw_base64, assets: inventory.assets,
      planned_routes: inventory.rows.length, routes_per_asset: 2 };
    for (const [path, asset] of inventory.rows) {
      const response = await mf.dispatchFetch('http://localhost:8300' + path);
      assert.equal(response.status, 200, path); assertSecurity(response.headers);
      const actual = Buffer.from(await response.arrayBuffer());
      assert.deepEqual(actual, await readFile(join(project, 'public', asset)), path);
      const head = await mf.dispatchFetch('http://localhost:8300' + path, { method: 'HEAD' });
      assert.equal(head.status, 200, path + ' HEAD'); assertSecurity(head.headers);
      assert.equal((await head.arrayBuffer()).byteLength, 0, path + ' HEAD body');
      report.manifest_routes.push({ path, asset, status: response.status, head_status: head.status,
        bytes: actual.length, sha256: sha(actual), headers: Object.fromEntries(response.headers),
        head_headers: Object.fromEntries(head.headers), head_body_bytes: 0 });
    }
    assert.equal(report.manifest_routes.length, inventory.rows.length);
    assert.deepEqual(await manifestRoutes(join(project, 'public')), inventory,
      'Complete static bytes and modes changed during route execution');
    for (const path of generatorRoutes) {
      const response = await mf.dispatchFetch('http://localhost:8300' + path);
      assert.equal(response.status, 200, path); assertSecurity(response.headers);
      const actual = Buffer.from(await response.arrayBuffer());
      assert.deepEqual(actual, await readFile(join(project, 'public/generator/index.html')), path);
      const head = await mf.dispatchFetch('http://localhost:8300' + path, { method: 'HEAD' });
      assert.equal(head.status, 200, path); assertSecurity(head.headers);
      assert.equal((await head.arrayBuffer()).byteLength, 0, path);
      report.rewrite_routes.push({ path, asset: 'generator/index.html', status: 200, head_status: 200,
        bytes: actual.length, sha256: sha(actual), headers: Object.fromEntries(response.headers),
        head_headers: Object.fromEntries(head.headers), head_body_bytes: 0 });
    }
  } catch (error) { report.failures.push({ id: 'static-routing', error: error.stack }); }
  finally { await mf.dispose(); }
} finally {
  assert.equal((await recordedInputs(join(root, 'rust/functions-rs/cases.jsonl'))).sha256, records.sha256, 'Recordings changed during verification');
  report.elapsedMs = Date.now() - started;
  report.passed = report.failures.length === 0;
  await mkdir(dirname(reportPath), { recursive: true });
  await writeFile(reportPath, JSON.stringify(report, null, 2) + '\n');
}
process.stdout.write(JSON.stringify({ passed: report.passed, fixtures: report.cases.length, requests: report.cases.reduce((n, c) => n + c.requests, 0), skipped: report.skipped.length, routes: report.routes.length, failures: report.failures.length, reportPath }) + '\n');
if (!report.passed) process.exitCode = 1;
