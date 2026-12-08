// Required qualification infrastructure. No original source enters a product.
import assert from 'node:assert/strict';
import { readFile, lstat } from 'node:fs/promises';
import { join } from 'node:path';
import { validBody, sha, compareResponse, responseEvidence } from './runtime-fixtures.mjs';

export const upstreamCommit = 'fd6490132f27a103f29da14e9f5c610231de6669';
const sourceManifestSha = '90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696';
const selectedBootstrapSha = '3e7bc92314724778c9587aa209d8beaf9d5aacb7d9994ec7fe547d707324beae';
export const upstreamPrefix = 'upstream-fd64901-';
export const productionInputs = [
  'rust/generation-core/src/lib.rs', 'rust/server-rs/src/port.rs',
  'rust/server-rs/src/shared.rs', 'rust/server-rs/src/generation-data.json',
  'rust/server-rs/src/js.rs', 'rust/http-host/src/lib.rs',
  'rust/http-host/src/port.rs', 'rust/http-host/src/settings.rs',
  'rust/vercel/api/generate.rs', 'rust/vercel/src/lib.rs',
  'rust/cloudflare/src/lib.rs', 'rust/cloudflare/src/assets.rs',
  'rust/research/platform-runner/src/lib.rs',
];
export const verificationInputs = ['verify-vercel.mjs', 'verify-cloudflare.mjs',
  'upstream-runtime-fixtures.mjs', 'runtime-fixtures.mjs', 'workerd-json-controls.mjs'];
export const generatorRoutes = ['/generator', '/generator/',
  '/krds-ux-writing/generator', '/krds-ux-writing/generator/'];

async function seal(path) {
  const before = await lstat(path);
  assert.ok(before.isFile() && !before.isSymbolicLink() && before.nlink === 1, path);
  const raw = await readFile(path);
  const after = await lstat(path);
  assert.deepEqual([before.dev, before.ino, before.size, before.mtimeMs, before.mode],
    [after.dev, after.ino, after.size, after.mtimeMs, after.mode], 'Input changed while reading: ' + path);
  return { bytes: raw.length, sha256: sha(raw), mode: after.mode & 0o7777 };
}

export async function upstreamInputs(root) {
  const declaration = join(root, 'rust/upstream-reference/fd64901/source-manifest.json');
  const raw = await readFile(declaration);
  assert.equal(sha(raw), sourceManifestSha, 'Reviewed immutable upstream source manifest');
  const manifest = JSON.parse(raw);
  assert.equal(manifest.upstream, upstreamCommit);
  assert.equal(Object.keys(manifest.all_upstream_tracked_files).length, 232);
  const bindings = {};
  for (const [relative, expected] of Object.entries(manifest.all_upstream_tracked_files)) {
    assert.ok(relative && !relative.startsWith('/') && relative.split('/').every(part => part && part !== '.' && part !== '..'));
    const actual = await seal(join(root, 'rust/upstream-reference/fd64901/source', relative));
    assert.deepEqual(actual, { bytes: expected.bytes, sha256: expected.sha256, mode: expected.mode }, relative);
    bindings[relative] = actual;
  }
  return { upstream: upstreamCommit, source_manifest_sha256: sourceManifestSha, bindings };
}

export async function nativeDeploymentInputs(root) {
  const packageRaw = await readFile(join(root, 'package.json'));
  const pkg = JSON.parse(packageRaw);
  assert.ok(!Object.hasOwn(pkg, 'main'), 'Native package must not expose a backend main');
  assert.deepEqual(pkg.bin, { 'krds-lint': 'rust/build/npm-cli/krds-lint.exe' });
  assert.equal(pkg.scripts['start:reference'], 'node tools/local-server.js');
  for (const directory of ['', 'src']) {
    for (const name of ['app', 'index', 'server', 'main']) {
      for (const extension of ['.js', '.cjs', '.mjs', '.ts', '.cts', '.mts']) {
        const path = join(root, directory, name + extension);
        let found = false;
        try { await lstat(path); found = true; }
        catch (error) { if (error.code !== 'ENOENT' && error.code !== 'ENOTDIR') throw error; }
        assert.equal(found, false, 'Backend entry candidate: ' + path);
      }
    }
  }
  const vercelRaw = await readFile(join(root, 'vercel.json'));
  assert.equal(sha(vercelRaw), '38531a84249e653db4d3bb6d22c90af845685995015e9f10ee666b00ee4bcec3', 'Approved fixed native builder contract');
  const vercel = JSON.parse(vercelRaw);
  assert.equal(vercel.builds.length, 1);
  assert.equal(vercel.builds[0].src, 'rust/default-build/package.json');
  assert.equal(vercel.builds[0].use, '@vercel/static-build@2.12.8');
  const bootstrapPath = join(root, 'rust/default-build/bootstrap/bootstrap-manifest.json');
  const bootstrapRaw = await readFile(bootstrapPath);
  assert.equal(sha(bootstrapRaw), selectedBootstrapSha, 'Exact reviewed package input version');
  const bootstrap = JSON.parse(bootstrapRaw);
  assert.equal(bootstrap.inputs['package.json'].sha256, sha(packageRaw));
  assert.equal(bootstrap.inputs['package.json'].bytes, packageRaw.length);
  const upstreamManifest = JSON.parse(await readFile(join(root, 'rust/upstream-reference/fd64901/source-manifest.json')));
  const local = await seal(join(root, 'tools/local-server.js'));
  const expected = upstreamManifest.all_upstream_tracked_files['tools/local-server.js'];
  assert.deepEqual(local, { bytes: expected.bytes, sha256: expected.sha256, mode: expected.mode });
  const productionBindings = {};
  for (const relative of productionInputs) productionBindings[relative] = await seal(join(root, relative));
  const verificationBindings = {};
  for (const name of verificationInputs) {
    const relative = 'rust/research/platform-runner/' + name;
    verificationBindings[relative] = await seal(join(root, relative));
  }
  return { package: await seal(join(root, 'package.json')), vercel: await seal(join(root, 'vercel.json')),
    bootstrap: await seal(bootstrapPath), local_reference_server: local,
    production_bindings: productionBindings, verification_bindings: verificationBindings,
    no_backend_entry_candidate: true, no_package_main: true, native_bin_declared: true,
    exact_existing_fixed_native_builder: true, native_installation_remains_a_separate_required_gate: true };
}

export function upstreamResponseEvidence(response) {
  return { ...responseEvidence(response), body: response.body.toString('utf8'),
    body_base64: response.body.toString('base64') };
}

export function compareUpstreamResponse(expected, actual) {
  compareResponse(expected, actual);
  // The original's absence of CORS headers is observable too. Check every
  // supplied Access-Control header, including unexpected native additions.
  const names = new Set([...Object.keys(expected.headers), ...Object.keys(actual.headers)]);
  for (const name of names) {
    if (name.startsWith('access-control-')) assert.equal(actual.headers[name], expected.headers[name], name);
  }
}

export function upstreamOriginFixtures() {
  const allowed = ['https://krds-ux-writing.vercel.app', 'https://thenisaid.github.io',
    'http://localhost:3000', 'http://127.0.0.1:3000', 'http://localhost:8300', 'http://127.0.0.1:8300'];
  const fixtures = [];
  const add = (id, input) => fixtures.push({ id: upstreamPrefix + id, input });
  for (const [index, origin] of allowed.entries()) {
    const headers = { Origin: origin, 'x-forwarded-for': '198.51.100.' + (index + 20), 'cf-connecting-ip': '198.51.100.' + (index + 20) };
    const request = { headers, body: validBody };
    const prefix = 'origin-' + (index + 1) + '-';
    add(prefix + 'success', { request });
    add(prefix + 'preflight', { request: { ...request, method: 'OPTIONS' } });
    add(prefix + 'malformed-json', { request: { ...request, body: '{bad json' } });
    add(prefix + 'validation', { request: { ...request, body: {} } });
    add(prefix + 'rate-limit', { requests: Array.from({ length: 7 }, () => ({ ...request })) });
  }
  const request = { headers: { Origin: allowed[0], 'x-forwarded-for': '198.51.100.90', 'cf-connecting-ip': '198.51.100.90' }, body: validBody };
  add('production-unconfigured-service', { env: { ANTHROPIC_API_KEY: '' }, request });
  add('production-upstream-http-error', { request, upstream: { status: 429, chunks: ['local mock refusal'] } });
  add('production-fetch-error', { request, upstream: { fetchError: true } });
  add('production-empty-stream', { request, upstream: { chunks: [] } });
  add('production-null-stream-event', { request, upstream: { chunks: ['data: null\n'] } });
  add('production-stream-error', { request, upstream: { streamError: true, streamErrorAfter: 1,
    chunks: ['data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"한글 😀"}}\n', 'data: {"type":"message_stop"}\n'] } });
  const denied = ['https://evil.example', 'https://krds-ux-writing.vercel.app/',
    'https://krds-ux-writing.vercel.app.evil.example', 'http://krds-ux-writing.vercel.app',
    'http://192.0.2.20:3000', 'null', '', undefined];
  for (const [index, origin] of denied.entries()) {
    const headers = origin === undefined ? {} : { Origin: origin };
    add('denied-' + index + '-post', { request: { headers, body: validBody } });
    add('denied-' + index + '-preflight', { request: { headers, method: 'OPTIONS' } });
    add('denied-' + index + '-malformed-before-parse', { request: { headers, body: '{bad json' } });
  }
  for (const method of ['GET', 'HEAD', 'PUT', 'PATCH', 'DELETE']) {
    for (const [index, origin] of [allowed[0], 'https://evil.example'].entries()) {
      add('method-' + method + '-origin-' + index, { request: { method, headers: { Origin: origin }, body: validBody } });
    }
  }
  assert.equal(fixtures.length, 70);
  return fixtures;
}

export async function manifestRoutes(directory) {
  const raw = await readFile(join(directory, 'rust-assets.json'));
  const manifest = JSON.parse(raw);
  assert.equal(manifest.schema, 'krds/rust-assets@1');
  assert.equal(manifest.original_runtime_fallbacks, 0);
  assert.equal(manifest.authored_product_javascript, 0);
  const assets = [];
  const names = new Set(['rust-assets.json']);
  for (const asset of manifest.assets) {
    assert.ok(asset.path && !asset.path.startsWith('/') && asset.path.split('/').every(part => part && part !== '.' && part !== '..'));
    assert.ok(!names.has(asset.path), 'Duplicate manifest asset'); names.add(asset.path);
    const bytes = await readFile(join(directory, asset.path));
    assert.equal(bytes.length, asset.bytes, asset.path); assert.equal(sha(bytes), asset.sha256, asset.path);
    const observed = await seal(join(directory, asset.path));
    assets.push({ path: asset.path, ...observed });
  }
  const rows = [];
  for (const asset of ['rust-assets.json', ...assets.map(asset => asset.path)]) {
    rows.push(['/' + asset, asset], ['/krds-ux-writing/' + asset, asset]);
  }
  return { manifest_sha256: sha(raw), manifest_raw_base64: raw.toString('base64'), assets, rows };
}
