// Build tooling only. Neither this file nor node_modules enters either runtime.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdir, readFile, writeFile, copyFile, chmod, readdir, stat } from 'node:fs/promises';
import { dirname, resolve, join, relative } from 'node:path';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const rustBuilder = require('@vercel/rust');
const { glob } = require('@vercel/build-utils');
const { normalizeRoutes } = require('@vercel/routing-utils');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');

export async function buildVercel(project, outputRoot, { dev = false } = {}) {
  project = resolve(project);
  outputRoot = resolve(outputRoot);
  // In development mode official download() retains the original FileFsRefs.
  // Its compile cwd must therefore be the assembled project, not an empty dir.
  const workPath = dev ? project : join(outputRoot, 'build-work');
  const output = join(outputRoot, '.vercel/output');
  const sourceConfig = JSON.parse(await readFile(join(project, 'vercel.json'), 'utf8'));
  const provenance = JSON.parse(await readFile(join(project, 'platform-inputs.json'), 'utf8'));
  assert.equal(provenance.platform, 'vercel');
  assert.equal(require('@vercel/rust/package.json').version, '24.0.0');
  assert.equal(require('@vercel/build-utils/package.json').version, '15.1.0');
  assert.equal(require('@vercel/routing-utils/package.json').version, '6.6.0');
  const normalized = normalizeRoutes(sourceConfig.routes);
  assert.equal(normalized.error, null, JSON.stringify(normalized.error));
  await mkdir(workPath, { recursive: true });
  process.env.RUSTUP_TOOLCHAIN = '1.99.1';
  process.env.CARGO_TARGET_DIR = dev ? join(outputRoot, 'build-target') : join(workPath, 'target');
  process.env.CARGO_ZIGBUILD_CACHE_DIR = join(outputRoot, 'zig-cache');
  // cargo-zigbuild can otherwise auto-discover a Python package. A pinned native
  // Zig binary keeps Python out of both the build command and application.
  const zig = process.env.KRDS_ZIG_BINARY;
  if (zig) process.env.CARGO_ZIGBUILD_ZIG_COMMAND = resolve(zig);
  const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--locked', '--format-version', '1'], { cwd: project, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 }));
  for (const pkg of metadata.packages) {
    if (!pkg.source) assert.ok(pkg.manifest_path.startsWith(project + '/'), `External path dependency: ${pkg.manifest_path}`);
  }
  const originalLock = sha(await readFile(join(project, 'Cargo.lock')));
  const files = await glob('**/*', project);
  for (const path of Object.keys(files)) {
    assert.ok(!/^(?:node_modules|target|build|\.git)\//.test(path), `Unwanted builder input: ${path}`);
  }
  const built = await rustBuilder.build({ files, entrypoint: 'api/generate.rs', workPath, config: {}, meta: { isDev: dev } });
  assert.equal(built.resultVersion, 3);
  const lambda = built.result.output;
  assert.equal(lambda.runtime, 'executable');
  assert.equal(lambda.runtimeLanguage, 'rust');
  assert.equal(lambda.supportsResponseStreaming, true);
  assert.deepEqual(Object.keys(lambda.files), ['executable']);
  assert.equal(sha(await readFile(join(workPath, 'Cargo.lock'))), originalLock, 'Official builder changed Cargo.lock');
  const functionRoot = join(output, 'functions/api/generate.func');
  await mkdir(functionRoot, { recursive: true });
  const executable = join(functionRoot, lambda.handler);
  await copyFile(lambda.files.executable.fsPath, executable);
  await chmod(executable, 0o755);
  const functionConfig = {
    runtime: lambda.runtime,
    handler: lambda.handler,
    architecture: lambda.architecture,
    runtimeLanguage: lambda.runtimeLanguage,
    supportsResponseStreaming: lambda.supportsResponseStreaming,
  };
  await writeFile(join(functionRoot, '.vc-config.json'), JSON.stringify(functionConfig, null, 2) + '\n');
  const overrides = {};
  const inventory = [];
  async function copyAssets(directory, prefix = '') {
    const entries = (await readdir(directory)).sort();
    for (const name of entries) {
      const source = join(directory, name);
      const path = prefix + name;
      if ((await stat(source)).isDirectory()) await copyAssets(source, path + '/');
      else {
        const dest = join(output, 'static/public', path);
        await mkdir(dirname(dest), { recursive: true });
        await copyFile(source, dest);
        const bytes = await readFile(dest);
        if (path.endsWith('.wasm')) overrides['public/' + path] = { contentType: 'application/wasm' };
        if (path.endsWith('.js')) inventory.push({ path: 'static/public/' + path, bytes: bytes.length, sha256: sha(bytes), reason: provenance.generatedJavascript.includes(path) ? 'generated wasm-bindgen Web API imports' : 'Rust WASM initialization host glue' });
      }
    }
  }
  await copyAssets(join(project, 'public'));
  const config = { version: 3, routes: normalized.routes, overrides };
  await writeFile(join(output, 'config.json'), JSON.stringify(config, null, 2) + '\n');
  const binaryBytes = await readFile(executable);
  const fileType = execFileSync('file', ['-b', executable], { encoding: 'utf8' }).trim();
  if (dev) assert.match(fileType, /Mach-O|ELF|PE32/);
  else assert.match(fileType, /ELF 64-bit.*x86-64/);
  const report = {
    officialBuilder: '@vercel/rust@24.0.0', runtime: 'vercel_runtime=2.4.1',
    mode: dev ? 'official builder host-development artifact' : 'official builder Linux production artifact',
    deployable: !dev, resultVersion: built.resultVersion, functionConfig,
    executable: relative(outputRoot, executable), bytes: binaryBytes.length,
    sha256: sha(binaryBytes), fileType, lockfileSha256: originalLock,
    functionFiles: Object.keys(lambda.files), generatedJavascript: inventory,
    originalRuntimeFallbacks: 0, config: relative(outputRoot, join(output, 'config.json')),
  };
  const zip = lambda.zipBuffer ?? await lambda.createZip();
  await writeFile(join(outputRoot, 'official-function.zip'), zip);
  report.officialFunctionZip = { bytes: zip.length, sha256: sha(zip) };
  await writeFile(join(outputRoot, 'build-info.json'), JSON.stringify(report, null, 2) + '\n');
  return report;
}

if (process.argv[1] === new URL(import.meta.url).pathname) {
  const [project, outputRoot, flag] = process.argv.slice(2);
  if (!project || !outputRoot || (flag !== undefined && flag !== '--dev')) {
    throw new Error('Usage: node build-vercel.mjs <assembled source project> <build output root> [--dev]');
  }
  const report = await buildVercel(project, outputRoot, { dev: flag === '--dev' });
  process.stdout.write(JSON.stringify(report, null, 2) + '\n');
}
