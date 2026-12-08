// Provider host glue: select a native Rust producer and preserve its exit status.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { lstatSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const publicStrings = new Set([
  '$schema', 'builds', 'src', 'use', 'config', 'zeroConfig', 'installCommand',
  'https://openapi.vercel.sh/vercel.json', 'rust/default-build/package.json',
  '@vercel/static-build@2.12.8',
  'npm ci --prefix ../research/platform-runner --no-audit --no-fund',
]);

function publicConfig(bytes) {
  if (bytes.length > 16384) return false;
  const text = bytes.toString('utf8');
  if (!Buffer.from(text, 'utf8').equals(bytes)) return false;
  try {
    const config = JSON.parse(text);
    const frames = [];
    for (const match of text.matchAll(/"(?:[^"\\]|\\.)*"|[{}\[\],:]/gs)) {
      const token = match[0];
      const frame = frames.at(-1);
      if (token === '{') {
        frames.push({ object: true, keys: new Set(), expectsKey: true });
      } else if (token === '[') {
        frames.push({ object: false });
      } else if (token === '}' || token === ']') {
        frames.pop();
      } else if (token === ',' && frame?.object) {
        frame.expectsKey = true;
      } else if (token.startsWith('"') && frame?.object && frame.expectsKey) {
        const key = JSON.parse(token);
        if (frame.keys.has(key)) return false;
        frame.keys.add(key);
        frame.expectsKey = false;
      }
    }
    const objectWithKeys = (value, keys) => value !== null
      && typeof value === 'object' && !Array.isArray(value)
      && Object.keys(value).every(key => keys.includes(key));
    if (!objectWithKeys(config, ['$schema', 'builds'])) return false;
    if ('$schema' in config && config.$schema !== 'https://openapi.vercel.sh/vercel.json') return false;
    if ('builds' in config && (!Array.isArray(config.builds) || !config.builds.every(build => {
      if (!objectWithKeys(build, ['src', 'use', 'config'])) return false;
      if ('src' in build && build.src !== 'rust/default-build/package.json') return false;
      if ('use' in build && build.use !== '@vercel/static-build@2.12.8') return false;
      if ('config' in build) {
        if (!objectWithKeys(build.config, ['zeroConfig', 'installCommand'])) return false;
        if ('zeroConfig' in build.config && typeof build.config.zeroConfig !== 'boolean') return false;
        if ('installCommand' in build.config
            && build.config.installCommand !== 'npm ci --prefix ../research/platform-runner --no-audit --no-fund') return false;
      }
      return true;
    }))) return false;
    // Inspect every lexical string, including shadowed duplicate properties.
    // This allowlist controls log disclosure only; the native seal is unchanged.
    return [...text.matchAll(/"(?:[^"\\]|\\.)*"/gs)]
      .every(match => publicStrings.has(JSON.parse(match[0])));
  } catch {
    return false;
  }
}

function reportBootstrapInputs(source) {
  const root = resolve(source);
  const report = { schema: 'krds/vercel-bootstrap-input-diagnostic@1', root };
  const readInput = relative => {
    const path = resolve(root, relative);
    const metadata = lstatSync(path);
    if (!metadata.isFile() || metadata.isSymbolicLink()) {
      const error = new Error();
      error.code = 'NON_REGULAR_INPUT';
      throw error;
    }
    return { path, bytes: readFileSync(path) };
  };
  const errorCode = error => typeof error?.code === 'string'
    && /^[A-Z0-9_]+$/.test(error.code) ? error.code : 'INPUT_READ_FAILED';
  try {
    const input = readInput('vercel.json');
    const disclosed = publicConfig(input.bytes);
    report.config = {
      path: input.path, bytes: input.bytes.length, sha256: hash(input.bytes),
      rawBase64: disclosed ? input.bytes.toString('base64') : null,
      rawDisclosure: disclosed ? 'reviewed-public-values' : 'withheld',
    };
  } catch (error) {
    report.config = { path: resolve(root, 'vercel.json'), error: errorCode(error) };
  }
  try {
    const input = readInput('rust/default-build/bootstrap/bootstrap-manifest.json');
    report.manifest = { path: input.path, bytes: input.bytes.length, sha256: hash(input.bytes) };
    try {
      const manifest = JSON.parse(input.bytes.toString('utf8'));
      const seal = manifest?.inputs?.['vercel.json'];
      report.manifest.declaredConfigSeal = Number.isSafeInteger(seal?.bytes)
        && seal.bytes >= 0 && /^[a-f0-9]{64}$/.test(seal?.sha256)
        ? { bytes: seal.bytes, sha256: seal.sha256 } : null;
    } catch {
      report.manifest.parseError = 'INVALID_MANIFEST_JSON';
    }
  } catch (error) {
    report.manifest = { error: errorCode(error) };
  }
  try {
    // The independent qualification anchor is outside the manifest input list,
    // avoiding a self-referential manifest hash in the sealed loader or ELF.
    const input = readInput('rust/pipeline/src/bootstrap.rs');
    const expected = input.bytes.toString('utf8')
      .match(/\bpub const MANIFEST_SHA256:\s*&str\s*=\s*"([a-f0-9]{64})";/);
    report.expectedManifest = {
      source: input.path, sourceSha256: hash(input.bytes),
      sha256: expected?.[1] ?? null,
    };
  } catch (error) {
    report.expectedManifest = { error: errorCode(error) };
  }
  process.stdout.write('Vercel bootstrap input diagnostic: ' + JSON.stringify(report) + '\n');
}

const source = process.argv[2] || '.';
const isolated = process.argv.slice(3);
try {
  reportBootstrapInputs(source);
} catch {
  // Diagnostic failures must not replace the original native invocation.
  try { process.stderr.write('Vercel bootstrap input diagnostic unavailable\n'); } catch {}
}
const linux = process.platform === 'linux' && process.arch === 'x64';
const program = linux ? fileURLToPath(new URL('./bootstrap/krds-build-bootstrap-linux-x64', import.meta.url)) : 'cargo';
const args = linux ? ['--source', source, ...isolated] : ['+1.99.1', 'run', '--locked', '--release', '--manifest-path', fileURLToPath(new URL('./Cargo.toml', import.meta.url)), '--bin', 'krds-default-build', '--', 'build', 'vercel', '--source', source];
const result = spawnSync(program, args, { stdio: 'inherit' });
if (result.error) throw result.error;
process.exit(result.status ?? 1);
