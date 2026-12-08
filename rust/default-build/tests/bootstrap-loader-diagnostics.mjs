import assert from 'node:assert/strict';
import * as crypto from 'node:crypto';
import * as fs from 'node:fs';
import * as path from 'node:path';
import * as url from 'node:url';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import { SourceTextModule, SyntheticModule, createContext } from 'node:vm';

const root = path.resolve(import.meta.dirname, '../../..');
const loader = 'rust/default-build/bootstrap-loader.mjs';
const manifestPath = 'rust/default-build/bootstrap/bootstrap-manifest.json';
const source = fs.readFileSync(path.join(root, loader), 'utf8');
const originalConfig = fs.readFileSync(path.join(root, 'vercel.json'));
const manifestBytes = fs.readFileSync(path.join(root, manifestPath));
const manifest = JSON.parse(manifestBytes);
const hash = bytes => crypto.createHash('sha256').update(bytes).digest('hex');
const secret = 'private-test-token-must-never-appear';
const prefix = 'Vercel bootstrap input diagnostic: ';

function write(root, relative, bytes) {
  const filename = path.join(root, relative);
  fs.mkdirSync(path.dirname(filename), { recursive: true });
  fs.writeFileSync(filename, bytes, { flag: 'wx' });
}

async function observe({ config = originalConfig, bundle = manifestBytes, platform = 'linux', status = 37 } = {}) {
  const fixture = fs.mkdtempSync(path.join(tmpdir(), 'krds-bootstrap-diagnostic-'));
  let stdout = '', stderr = '', exit;
  const calls = [];
  try {
    if (config !== null) write(fixture, 'vercel.json', config);
    write(fixture, manifestPath, bundle);
    write(fixture, 'rust/pipeline/src/bootstrap.rs', fs.readFileSync(path.join(root, 'rust/pipeline/src/bootstrap.rs')));
    write(fixture, loader, source);
    const process = {
      argv: ['node', path.join(fixture, loader), fixture, '--isolated', '--out', 'owned-output'],
      platform, arch: 'x64',
      stdout: { write: bytes => { stdout += bytes; } },
      stderr: { write: bytes => { stderr += bytes; } },
      exit: value => { exit = value; },
    };
    Object.defineProperty(process, 'env', { get() { throw new Error(secret); } });
    const context = createContext({ process, Buffer, URL });
    const modules = {
      'node:crypto': crypto, 'node:fs': fs, 'node:path': path, 'node:url': url,
      'node:child_process': { spawnSync: (program, args, options) => {
        calls.push({ program, args: Array.from(args), stdio: options.stdio });
        return { status };
      } },
    };
    const module = new SourceTextModule(source, {
      context, identifier: url.pathToFileURL(path.join(fixture, loader)).href,
      initializeImportMeta(meta) { meta.url = url.pathToFileURL(path.join(fixture, loader)).href; },
    });
    await module.link(specifier => {
      const exports = modules[specifier];
      assert.ok(exports, specifier);
      return new SyntheticModule(Object.keys(exports), function () {
        for (const [name, value] of Object.entries(exports)) this.setExport(name, value);
      }, { context });
    });
    await module.evaluate();
    assert.equal(calls.length, 1, 'diagnostics must still call the original producer');
    assert.equal(calls[0].stdio, 'inherit');
    assert.equal(exit, status ?? 1);
    assert.equal(stderr, '');
    assert.ok(stdout.startsWith(prefix));
    assert.ok(!stdout.includes(secret) && !stdout.includes(Buffer.from(secret).toString('base64')));
    return { report: JSON.parse(stdout.slice(prefix.length)), call: calls[0], fixture };
  } finally {
    fs.rmSync(fixture, { recursive: true });
  }
}

test('public bytes and independent manifest identity are retained before the unchanged Linux invocation', async () => {
  const { report, call, fixture } = await observe();
  assert.equal(report.config.rawBase64, originalConfig.toString('base64'));
  assert.equal(report.config.sha256, hash(originalConfig));
  assert.equal(report.manifest.sha256, hash(manifestBytes));
  assert.equal(report.expectedManifest.sha256, hash(manifestBytes));
  assert.deepEqual(report.manifest.declaredConfigSeal, manifest.inputs['vercel.json']);
  assert.equal(call.program, path.join(fixture, manifest.binary.path));
  assert.deepEqual(call.args, ['--source', fixture, '--isolated', '--out', 'owned-output']);
});

test('changed public whitespace is disclosed without replacing the original producer or exit code', async () => {
  const bytes = Buffer.concat([originalConfig, Buffer.from('\n')]);
  const { report } = await observe({ config: bytes, status: 19 });
  assert.equal(report.config.rawBase64, bytes.toString('base64'));
  assert.equal(report.config.bytes, originalConfig.length + 1);
  assert.equal(report.manifest.declaredConfigSeal.sha256, hash(originalConfig));
  assert.notEqual(report.config.sha256, report.manifest.declaredConfigSeal.sha256);
});

test('private config properties and commands are withheld while complete byte identities remain observable', async () => {
  for (const config of [
    { ...JSON.parse(originalConfig), env: { API_TOKEN: secret } },
    { builds: [{ src: 'rust/default-build/package.json', config: { installCommand: secret } }] },
  ]) {
    const bytes = Buffer.from(JSON.stringify(config));
    const { report } = await observe({ config: bytes });
    assert.equal(report.config.rawBase64, null);
    assert.equal(report.config.rawDisclosure, 'withheld');
    assert.equal(report.config.sha256, hash(bytes));
  }
});

test('a shadowed duplicate property cannot hide a secret in disclosed raw bytes', async () => {
  const bytes = Buffer.from('{"$schema":"' + secret + '",' + originalConfig.toString('utf8').trim().slice(1));
  const { report } = await observe({ config: bytes });
  assert.equal(report.config.rawBase64, null);
});

test('shadowed numeric properties are withheld before the unchanged native invocation', async () => {
  const numericSecret = '867530900123';
  for (const bytes of [
    '{"builds":' + numericSecret + ',"builds":[]}',
    '{"builds":[{"config":{"zeroConfig":' + numericSecret + ',"zeroConfig":true}}]}',
  ]) {
    const { report } = await observe({ config: Buffer.from(bytes) });
    assert.equal(report.config.rawBase64, null);
    assert.ok(!JSON.stringify(report).includes(numericSecret));
  }
});

test('invalid JSON does not disclose parser excerpts or interfere with native execution', async () => {
  const { report } = await observe({ config: Buffer.from('{"private":"' + secret), bundle: Buffer.from('{"private":"' + secret) });
  assert.equal(report.config.rawBase64, null);
  assert.equal(report.manifest.parseError, 'INVALID_MANIFEST_JSON');
});

test('manifest extensions and malformed seals never disclose their private values', async () => {
  const bundle = { ...manifest, private: secret, inputs: { ...manifest.inputs, 'vercel.json': { bytes: 327, sha256: secret } } };
  const { report } = await observe({ bundle: Buffer.from(JSON.stringify(bundle)) });
  assert.equal(report.manifest.declaredConfigSeal, null);
});

test('missing public input remains a diagnostic failure before the original producer is called', async () => {
  const { report } = await observe({ config: null });
  assert.equal(report.config.error, 'ENOENT');
});

test('the original non-Linux Cargo invocation and null-status exit handling are preserved', async () => {
  const { call, fixture } = await observe({ platform: 'darwin', status: null });
  assert.equal(call.program, 'cargo');
  assert.deepEqual(call.args, [
    '+1.99.1', 'run', '--locked', '--release', '--manifest-path',
    path.join(fixture, 'rust/default-build/Cargo.toml'), '--bin', 'krds-default-build',
    '--', 'build', 'vercel', '--source', fixture,
  ]);
});

test('actual shipped Linux ELF rejects changed config after diagnostics without preparing tools', {
  skip: process.platform !== 'linux' || process.arch !== 'x64',
}, () => {
  const proofRoot = path.join(root, 'rust/default-build/target/bootstrap-diagnostics');
  fs.mkdirSync(proofRoot, { recursive: true });
  const fixture = fs.mkdtempSync(path.join(proofRoot, 'native-config-'));
  for (const [relative, seal] of Object.entries(manifest.inputs)) {
    const bytes = fs.readFileSync(path.join(root, relative));
    assert.equal(bytes.length, seal.bytes);
    assert.equal(hash(bytes), seal.sha256);
    write(fixture, relative, bytes);
  }
  write(fixture, manifestPath, manifestBytes);
  write(fixture, 'rust/pipeline/src/bootstrap.rs', fs.readFileSync(path.join(root, 'rust/pipeline/src/bootstrap.rs')));
  const binary = fs.readFileSync(path.join(root, manifest.binary.path));
  assert.equal(binary.length, manifest.binary.bytes);
  assert.equal(hash(binary), manifest.binary.sha256);
  write(fixture, manifest.binary.path, binary);
  fs.chmodSync(path.join(fixture, manifest.binary.path), 0o755);
  fs.appendFileSync(path.join(fixture, 'vercel.json'), '\n');
  const command = [path.join(fixture, loader), fixture];
  const result = spawnSync(process.execPath, command, { encoding: 'utf8', timeout: 15000 });
  const files = Object.fromEntries([...Object.keys(manifest.inputs), manifestPath, manifest.binary.path, 'rust/pipeline/src/bootstrap.rs'].map(relative => {
    const bytes = fs.readFileSync(path.join(fixture, relative));
    return [relative, { bytes: bytes.length, sha256: hash(bytes), mode: fs.statSync(path.join(fixture, relative)).mode & 0o777 }];
  }));
  write(fixture, 'native-config-mutation-proof.json', JSON.stringify({
    schema: 'krds/actual-bootstrap-diagnostic-mutation-refusal@1', node: process.version,
    command: [process.execPath, ...command], status: result.status, signal: result.signal,
    stdout: result.stdout, stderr: result.stderr, files,
    actualShippedNativeELF: true, productionToolsPrepared: false,
  }, null, 2) + '\n');
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1);
  const report = JSON.parse(result.stdout.slice(prefix.length));
  assert.equal(report.config.rawBase64, Buffer.concat([originalConfig, Buffer.from('\n')]).toString('base64'));
  assert.equal(report.expectedManifest.sha256, hash(manifestBytes));
  assert.ok(result.stderr.includes('Bootstrap byte seal changed: ' + path.join(fixture, 'vercel.json')));
  assert.ok(!fs.existsSync(path.join(fixture, 'rust/build/default-vercel-bootstrap')));
});
