// Test infrastructure: execute the pinned outer builder without project linking.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { lstat, mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';

const require = createRequire(import.meta.url);
const { FileFsRef } = require('@vercel/build-utils');
const { build } = require('@vercel/static-build');
assert.equal(require('@vercel/static-build/package.json').version, '2.12.8');
assert.equal(require('@vercel/build-utils/package.json').version, '14.2.0');
const [sourceArgument, outputArgument, reportArgument] = process.argv.slice(2);
assert.ok(sourceArgument && outputArgument && reportArgument);
const source = resolve(sourceArgument);
const workPath = resolve(outputArgument);
const reportPath = resolve(reportArgument);
const entrypoint = 'rust/default-build/package.json';
const configuration = JSON.parse(await readFile(join(source, 'vercel.json'), 'utf8'));
assert.equal(configuration.builds.length, 1);
const selected = configuration.builds[0];
assert.equal(selected.src, entrypoint);
assert.equal(selected.use, '@vercel/static-build@2.12.8');
assert.equal(selected.config?.zeroConfig, true);
assert.equal(selected.config?.installCommand, 'npm ci --prefix ../research/platform-runner --no-audit --no-fund');
const files = {};
const inputs = [];
const excludedDirectories = new Set(['.git', 'node_modules', 'target', '.tools', '.windows-tools', 'graft']);
async function collect(directory, prefix = '') {
  for (const name of (await readdir(directory)).sort()) {
    const path = prefix + name;
    const absolute = join(directory, name);
    const metadata = await lstat(absolute);
    if (metadata.isDirectory()) {
      if (!excludedDirectories.has(name) && path !== 'rust/build' && path !== 'rust/desktop/build') {
        await collect(absolute, path + '/');
      }
    } else if (metadata.isFile() && name !== '.env' && !name.startsWith('.env.')) {
      files[path] = new FileFsRef({ fsPath: absolute, mode: metadata.mode });
      const bytes = await readFile(absolute);
      inputs.push({ path, bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') });
    }
  }
}
await collect(source);
assert.ok(files[entrypoint]);
await mkdir(workPath, { recursive: false });
const result = await build({ files, entrypoint, workPath, repoRootPath: workPath, config: selected.config, meta: { isDev: false } });
assert.equal(result.buildOutputVersion, 3);
const expectedOutput = join(workPath, 'rust/default-build/.vercel/output');
assert.equal(result.buildOutputPath, expectedOutput);
const config = JSON.parse(await readFile(join(expectedOutput, 'config.json'), 'utf8'));
assert.equal(config.version, 3);
const functions = await readdir(join(expectedOutput, 'functions/api'));
assert.deepEqual(functions, ['generate.func']);
const functionRoot = join(expectedOutput, 'functions/api/generate.func');
const runtime = JSON.parse(await readFile(join(functionRoot, '.vc-config.json'), 'utf8'));
assert.equal(runtime.runtime, 'executable');
assert.equal(runtime.runtimeLanguage, 'rust');
assert.equal(runtime.supportsResponseStreaming, true);
const executable = await readFile(join(functionRoot, runtime.handler));
assert.equal(executable.subarray(0, 4).toString('hex'), '7f454c46');
assert.equal(executable[4], 2);
assert.equal(executable.readUInt16LE(18), 62);
// The unchanged runtime verifier consumes the inner builder's metadata beside
// .vercel/output. Reconstruct that test view with the exact production bytes;
// the outer builder only publishes .vercel/output and does not copy this file.
const runsRoot = join(workPath, 'rust/build/default-vercel/runs');
const runs = await readdir(runsRoot);
assert.equal(runs.length, 1, 'Fresh outer build must have exactly one owned inner build');
const buildInfoPath = join(runsRoot, runs[0], 'vercel-output/build-info.json');
const buildInfoBytes = await readFile(buildInfoPath);
const buildInfo = JSON.parse(buildInfoBytes);
assert.equal(buildInfo.deployable, true);
assert.equal(buildInfo.sha256, createHash('sha256').update(executable).digest('hex'));
await writeFile(join(workPath, 'rust/default-build/build-info.json'), buildInfoBytes, { flag: 'wx' });
const report = {
  schema: 'krds/default-vercel-outer-build@1', passed: true,
  builder: '@vercel/static-build@2.12.8', fileReferences: '@vercel/build-utils@14.2.0',
  entrypoint, production: true, result, sourceInputs: inputs,
  executable: { bytes: executable.length, sha256: createHash('sha256').update(executable).digest('hex'), runtime },
  buildInfo: { path: buildInfoPath, bytes: buildInfoBytes.length, sha256: createHash('sha256').update(buildInfoBytes).digest('hex'), exactInnerBuilderBytes: true },
  qualification: 'real nested outer builder plus inner production Rust builder; no project linking or deployment',
};
await mkdir(dirname(reportPath), { recursive: true });
await writeFile(reportPath, JSON.stringify(report, null, 2) + '\n');
process.stdout.write(JSON.stringify({ ...report, sourceInputs: inputs.length }) + '\n');
