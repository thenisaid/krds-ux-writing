// Read-only artifact verification; this tooling is excluded from runtime uploads.
import assert from 'node:assert/strict';
import { readFile, readdir, stat, writeFile } from 'node:fs/promises';
import { resolve, join, relative } from 'node:path';
import { execFileSync } from 'node:child_process';
import { sha } from './runtime-fixtures.mjs';

const root = resolve(import.meta.dirname, '../../..');
const report = { schema: 'krds/platform-artifacts@1', originalRuntimeFallbacks: 0, platforms: {} };

async function tree(directory, prefix = '') {
  const files = [];
  for (const name of (await readdir(directory)).sort()) {
    const path = join(directory, name);
    if ((await stat(path)).isDirectory()) files.push(...await tree(path, prefix + name + '/'));
    else { const bytes = await readFile(path); files.push({ path: prefix + name, bytes: bytes.length, sha256: sha(bytes) }); }
  }
  return files;
}

async function javascript(directory, expected) {
  const files = (await tree(directory)).filter(file => /\.(?:js|mjs|cjs)$/.test(file.path));
  assert.deepEqual(files.map(file => file.path), Object.keys(expected).sort(), 'Undeclared executable JavaScript in runtime');
  for (const file of files) {
    const source = await readFile(join(directory, file.path), 'utf8');
    assert.ok(!/\beval\s*\(|\bnew\s+Function\s*\(/.test(source), 'Dynamic code execution in runtime glue');
    file.reason = expected[file.path];
    file.imports = [...source.matchAll(/(?:import\s+(?:source\s+)?[^;]*?from\s*|import\s*)['"]([^'"]+)['"]/g)].map(match => match[1]);
  }
  return files;
}

async function htmlScripts(directory, files) {
  const scripts = [];
  const allowed = new Set(['wasm/boot.js', 'wasm/krds_web.js']);
  for (const file of files.filter(file => file.path.endsWith('.html'))) {
    const source = await readFile(join(directory, file.path), 'utf8');
    for (const match of source.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script\s*>/gi)) {
      const attribute = name => new RegExp('\\b' + name + '\\s*=\\s*(["\x27])(.*?)\\1', 'i').exec(match[1])?.[2];
      const type = (attribute('type') || 'javascript').toLowerCase();
      const src = attribute('src');
      if (src) {
        const url = new URL(src, 'https://assets.invalid/' + file.path);
        assert.equal(url.origin, 'https://assets.invalid', 'External script dependency: ' + file.path);
        const asset = url.pathname.replace(/^\/(?:krds-ux-writing\/)?/, '');
        assert.ok(allowed.has(asset), 'Undeclared HTML script dependency: ' + file.path + ' -> ' + src);
        assert.equal(match[2].trim(), '', 'Executable script body accompanying src: ' + file.path);
        scripts.push({ path: file.path, type, src, asset });
      } else {
        assert.ok(['application/json', 'application/ld+json'].includes(type), 'Executable inline script: ' + file.path);
        JSON.parse(match[2]);
        scripts.push({ path: file.path, type, dataOnly: true });
      }
    }
  }
  return { externalJavascriptDependencies: 0, executableInlineScripts: 0, scripts };
}

for (const platform of ['vercel', 'cloudflare']) {
  const project = join(root, `rust/${platform}/dist/project-final`);
  const repro = join(root, `rust/${platform}/dist/project-repro`);
  const provenance = JSON.parse(await readFile(join(project, 'platform-inputs.json'), 'utf8'));
  assert.equal(provenance.platform, platform);
  assert.equal(provenance.originalRuntimeFallbacks, 0);
  for (const input of provenance.inputs) {
    const bytes = await readFile(join(project, input.destination));
    assert.equal(sha(bytes), input.outputSha256 || input.sha256, input.destination);
    const sourceRoot = input.destination.startsWith('public/') ? join(root, 'rust/dist/site') : root;
    assert.equal(sha(await readFile(join(sourceRoot, input.source))), input.sha256, 'Shared input changed after assembly: ' + input.source);
  }
  const reproduced = await tree(repro);
  for (const file of reproduced) {
    const actual = await readFile(join(project, file.path));
    assert.equal(sha(actual), file.sha256, 'Assembly is not byte-reproducible: ' + file.path);
  }
  const metadata = JSON.parse(execFileSync('cargo', ['+1.99.1', 'metadata', '--locked', '--format-version', '1'], { cwd: project, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 }));
  const localCrates = metadata.packages.filter(pkg => !pkg.source).map(pkg => {
    assert.ok(pkg.manifest_path.startsWith(project + '/'), 'Path dependency outside source project');
    return { name: pkg.name, manifest: relative(project, pkg.manifest_path) };
  });
  const sourceJs = reproduced.filter(file => /\.(?:js|mjs|cjs)$/.test(file.path));
  assert.deepEqual(sourceJs.map(file => file.path), ['public/wasm/boot.js', 'public/wasm/krds_web.js']);
  assert.ok(reproduced.every(file => !/\.(?:py|ts|node)$/.test(file.path)), 'Original executable source in assembled project');
  const data = {
    project: relative(root, project), reproducedProject: relative(root, repro),
    sourceFiles: reproduced.length, sourceJavascriptFiles: sourceJs.length,
    provenanceSha256: sha(await readFile(join(project, 'platform-inputs.json'))),
    siteManifestSha256: provenance.siteManifestSha256,
    copiedInputs: provenance.inputs.length, localCrates, assemblyByteReproducible: true,
    htmlScriptInventory: await htmlScripts(join(project, 'public'), reproduced.filter(file => file.path.startsWith('public/')).map(file => ({ ...file, path: file.path.slice('public/'.length) }))),
  };
  if (platform === 'vercel') {
    const output = join(root, 'rust/vercel/dist/build-output-final/.vercel/output');
    data.build = JSON.parse(await readFile(join(root, 'rust/vercel/dist/build-output-final/build-info.json'), 'utf8'));
    data.runtimeJavascript = await javascript(output, {
      'static/public/wasm/boot.js': '125-byte ES module that initializes the Rust browser WASM',
      'static/public/wasm/krds_web.js': 'wasm-bindgen 0.2.130 generated browser Web API imports and memory/closure ABI',
    });
    data.outputConfig = { path: relative(root, join(output, 'config.json')), sha256: sha(await readFile(join(output, 'config.json'))) };
  } else {
    const bytes = await readFile(join(root, 'rust/cloudflare/dist/worker-upload.form'));
    const boundary = bytes.subarray(0, bytes.indexOf('\r\n')).toString().slice(2);
    const form = await new Response(bytes, { headers: { 'content-type': 'multipart/form-data; boundary=' + boundary } }).formData();
    const parts = [];
    let workerMetadata;
    for (const [name, value] of form) {
      const content = typeof value === 'string' ? Buffer.from(value) : Buffer.from(await value.arrayBuffer());
      parts.push({ name, bytes: content.length, sha256: sha(content), mime: typeof value === 'string' ? null : value.type });
      if (name === 'metadata') workerMetadata = JSON.parse(content);
      if (/\.(?:js|mjs)$/.test(name)) assert.ok(!/\beval\s*\(|\bnew\s+Function\s*\(/.test(content.toString()), 'Dynamic code execution in Worker upload');
    }
    assert.equal(workerMetadata.main_module, 'index.js');
    assert.equal(workerMetadata.compatibility_date, '2026-12-05');
    assert.ok(workerMetadata.bindings.some(binding => binding.name === 'ASSETS' && binding.type === 'assets'));
    assert.equal(parts.filter(part => part.mime === 'application/wasm').length, 1);
    assert.equal(parts.filter(part => /\.(?:js|mjs)$/.test(part.name)).length, 1);
    data.upload = { path: 'rust/cloudflare/dist/worker-upload.form', bytes: bytes.length, sha256: sha(bytes), metadata: workerMetadata, parts };
    data.runtimeJavascript = [
      ...await javascript(join(project, 'public'), {
        'wasm/boot.js': '125-byte ES module that initializes the Rust browser WASM',
        'wasm/krds_web.js': 'wasm-bindgen 0.2.130 generated browser Web API imports and memory/closure ABI',
      }),
      ...await javascript(join(root, 'rust/cloudflare/dist/dry-run-output'), {
        'index.js': 'official worker-build 0.9.0 and Wrangler generated WASM loader, worker-sys Fetch/Headers/streams ABI and WorkerEntrypoint lifecycle',
      }),
    ];
    const wasm = await readFile(join(project, 'build/index_bg.wasm'));
    data.wasm = { path: relative(root, join(project, 'build/index_bg.wasm')), bytes: wasm.length, sha256: sha(wasm), fileType: execFileSync('file', ['-b', join(project, 'build/index_bg.wasm')], { encoding: 'utf8' }).trim() };
  }
  report.platforms[platform] = data;
}
await writeFile(join(root, 'rust/research/platform-runner/evidence/artifact-audit.json'), JSON.stringify(report, null, 2) + '\n');
process.stdout.write(JSON.stringify({ sourceClosure: true, assemblyByteReproducible: true, vercel: report.platforms.vercel.build.fileType, cloudflare: report.platforms.cloudflare.wasm.fileType, javascriptFiles: { vercel: report.platforms.vercel.runtimeJavascript.length, cloudflare: report.platforms.cloudflare.runtimeJavascript.length }, originalRuntimeFallbacks: 0 }) + '\n');
