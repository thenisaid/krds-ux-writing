// Test infrastructure only: retained CA products, original literal inputs, bounded calls.
import assert from 'node:assert/strict';
import {spawn, execFileSync} from 'node:child_process';
import {createServer} from 'node:http';
import {createRequire} from 'node:module';
import {readFile, writeFile, mkdir, readdir, stat} from 'node:fs/promises';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {work, evidence, sha, save, blob, literalSettings, nativeFetch, loopbacks,
  snapshot, compareResponse, compareEffects, errorEvidence, own, delay, closeOwned} from './additional-wire-common.mjs';
import {decode, requestFor} from './runtime-fixtures.mjs';

const binding = JSON.parse(await readFile(new URL('./additional-wire-bindings.json', import.meta.url)));
await mkdir(evidence, {recursive: true});
const failures = [], linux = [], external = [], lifecycles = [];
const custody = {schema: 'krds/additional-actual-wire-custody@1', baseline: binding.source_head,
  current_head: execFileSync('git', ['rev-parse', 'HEAD'], {encoding: 'utf8'}).trim(),
  runner: {platform: process.platform, arch: process.arch, node: process.version},
  historical_runs_reexecuted: false, original_records_modified: false};

async function binaryIdentity(path) {
  const bytes = await readFile(path), info = await stat(path);
  return {path, bytes: bytes.length, sha256: sha(bytes), mode: info.mode & 0o7777};
}

async function checkSources() {
  const rows = [];
  for (const expected of binding.source_rows) {
    const bytes = await readFile(join(work, expected.path)), info = await stat(join(work, expected.path));
    const actual = {path: expected.path, bytes: bytes.length, sha256: sha(bytes), mode: info.mode & 0o7777};
    assert.equal(actual.bytes, expected.bytes, expected.path);
    assert.equal(actual.sha256, expected.sha256, expected.path);
    assert.equal(actual.mode, expected.git_mode === '100755' ? 0o755 : 0o644, expected.path);
    rows.push(actual);
  }
  const locks = execFileSync('git', ['ls-files', '--', 'rust/**/Cargo.lock'], {encoding: 'utf8'})
    .trim().split('\n').filter(Boolean).sort();
  assert.deepEqual(locks, binding.all_69_inherited_locks);
  assert.equal(locks.length, 69);
  return rows;
}
async function findArtifact(root, suffix) {
  const files = await readdir(root, {recursive: true});
  const selected = files.filter(path => path.replaceAll('\\', '/').endsWith(suffix));
  assert.equal(selected.length, 1, 'Unique retained artifact: ' + suffix);
  return join(root, selected[0]);
}
async function retainedProduct(root) {
  const run = JSON.parse(await readFile(join(root, 'retained-run.json')));
  const merge = JSON.parse(await readFile(join(root, 'retained-merge.json')));
  assert.equal(run.id, binding.retained_run);
  assert.equal(run.conclusion, 'success');
  assert.equal(merge.sha, binding.retained_merge_commit);
  assert.equal(merge.tree.sha, binding.source_tree);
  const sourceTree = execFileSync('git', ['rev-parse', binding.source_head + '^{tree}'], {encoding: 'utf8'}).trim();
  assert.equal(sourceTree, binding.source_tree);
  const vercelArchive = await findArtifact(root, binding.vercel_archive.suffix);
  const vercelBytes = await readFile(vercelArchive);
  assert.equal(vercelBytes.length, binding.vercel_archive.bytes);
  assert.equal(sha(vercelBytes), binding.vercel_archive.sha256);
  const cloudflareArchive = await findArtifact(root, binding.cloudflare_archive.suffix);
  const folder = join(evidence, 'retained-product');
  await mkdir(folder, {recursive: true});
  execFileSync('tar', ['-xzf', vercelArchive, '-C', folder, binding.executable.member]);
  execFileSync('tar', ['-xzf', cloudflareArchive, '-C', folder, binding.loader.member, binding.wasm.member]);
  const products = {};
  for (const name of ['executable', 'loader', 'wasm']) {
    const expected = binding[name], path = join(folder, expected.member), bytes = await readFile(path);
    assert.equal(bytes.length, expected.bytes, name);
    assert.equal(sha(bytes), expected.sha256, name);
    products[name] = {path, bytes: bytes.length, sha256: sha(bytes), mode: (await stat(path)).mode & 0o7777};
    if (name === 'executable') {
      assert.equal(products[name].mode, expected.mode);
      assert.equal(bytes.subarray(0, 4).toString('hex'), '7f454c46');
      assert.equal(bytes.readUInt16LE(18), 62, 'Actual Linux x86_64 ELF');
    }
  }
  const manifest = await readFile(join(work, 'rust/default-build/bootstrap/bootstrap-manifest.json'));
  assert.equal(sha(manifest), binding.bootstrap_manifest_sha256);
  custody.retained_artifact = {run: run.id, run_url: run.html_url, job: binding.retained_job,
    merge_commit: merge.sha, exact_CA_tree: merge.tree.sha,
    vercel_archive: {path: vercelArchive, bytes: vercelBytes.length, sha256: sha(vercelBytes)},
    cloudflare_archive: {path: cloudflareArchive, sha256: sha(await readFile(cloudflareArchive))},
    products, bootstrap_manifest_sha256: sha(manifest), product_rebuilt: false};
  return products;
}
async function inputFor(provider, id) {
  const path = binding.original_corpora[provider], bytes = await readFile(join(work, path));
  const raw = bytes.toString('utf8').trim().split('\n')[id], record = JSON.parse(raw);
  return {original_id: id, corpus: path, line: id + 1, line_sha256: sha(Buffer.from(raw)),
    corpus_sha256: sha(bytes), encoded_input: record.args[0]};
}
async function freePort() {
  const server = createServer();
  await new Promise((ok, no) => {server.once('error', no); server.listen(0, '127.0.0.1', ok);});
  const port = server.address().port;
  await new Promise(ok => server.close(ok));
  return port;
}
async function startRust(executable, settings) {
  const port = await freePort();
  const env = {PATH: process.env.PATH, LANG: 'C', TZ: 'UTC', ...settings, VERCEL_DEV_PORT: String(port)};
  const child = spawn(executable.path, [], {cwd: evidence, env, stdio: ['ignore', 'pipe', 'pipe']});
  const stdout = [], stderr = [];
  child.stdout.on('data', bytes => stdout.push(Buffer.from(bytes)));
  child.stderr.on('data', bytes => stderr.push(Buffer.from(bytes)));
  let spawnError = null; child.on('error', error => {spawnError = error;});
  const close = async () => {
    if (child.exitCode === null && child.signalCode === null) {
      const ended = new Promise(ok => child.once('close', ok)); child.kill('SIGTERM');
      await Promise.race([ended, delay(2000).then(() => {
        if (child.exitCode === null && child.signalCode === null) child.kill('SIGKILL');
      })]); await ended;
    }
    lifecycles.push({pid: child.pid, executable, literal_env: settings, exit_code: child.exitCode,
      signal: child.signalCode, stdout: await blob(Buffer.concat(stdout)), stderr: await blob(Buffer.concat(stderr)),
      owned_child_terminated: true}); unown();
  };
  const unown = own(close), started = Date.now(), url = 'http://127.0.0.1:' + port;
  try {
    for (;;) {
      if (spawnError) throw spawnError;
      if (child.exitCode !== null || child.signalCode !== null) throw new Error('Retained ELF exited before readiness');
      try {const response = await nativeFetch(url + '/bounded-readiness-not-an-api');
        await response.arrayBuffer(); if (response.status === 404) break;} catch {}
      if (Date.now() - started > 10000) throw new Error('Retained ELF readiness exceeded bound');
      await delay(20);
    }
  } catch (error) {await close(); throw error;}
  return {url, pid: child.pid, close};
}
let originalSerial = 0;
async function startOriginal(settings) {
  const imported = await import(pathToFileURL(join(work, 'rust/reference-edge/source.mjs')).href + '?wire=' + originalSerial++);
  const sockets = new Set(); let calls = null;
  const server = createServer(async (req, res) => {
    const row = {method: req.method, path: req.url, raw_headers: req.rawHeaders,
      handler_invoked: false, handler_returned: false}; calls.push(row);
    const oldFetch = globalThis.fetch;
    for (const [name, value] of Object.entries(settings)) process.env[name] = value;
    globalThis.fetch = async (input, options) => {
      const request = input instanceof Request ? input : new Request(input, options), u = new URL(request.url);
      assert.ok(u.protocol === 'http:' && ['localhost', '127.0.0.1', '[::1]'].includes(u.hostname) && u.port === '8200');
      row.outbound_request = {url: request.url, method: request.method, headers: [...request.headers],
        body: await blob(Buffer.from(await request.clone().arrayBuffer()))};
      return nativeFetch(input, options);
    };
    try {
      const chunks = []; for await (const bytes of req) chunks.push(Buffer.from(bytes));
      const init = {method: req.method, headers: req.headers};
      if (req.method !== 'GET' && req.method !== 'HEAD') init.body = Buffer.concat(chunks);
      const request = new Request('http://localhost:8300' + req.url, init);
      row.handler_invoked = true; const response = await imported.default(request); row.handler_returned = true;
      row.body_used_after = request.bodyUsed; row.handler_status = response.status;
      res.writeHead(response.status, Object.fromEntries(response.headers));
      if (response.body) {const reader = response.body.getReader();
        try {for (;;) {const step = await reader.read(); if (step.done) break; res.write(Buffer.from(step.value));}}
        finally {reader.releaseLock();}}
      res.end();
    } catch (error) {row.error = errorEvidence(error); res.destroy(error);}
    finally {globalThis.fetch = oldFetch;}
  });
  server.on('connection', socket => {sockets.add(socket); socket.on('close', () => sockets.delete(socket));});
  await new Promise((ok, no) => {server.once('error', no); server.listen(0, '127.0.0.1', ok);});
  const close = async () => {for (const socket of sockets) socket.destroy();
    await new Promise(ok => server.close(ok)); unown();};
  const unown = own(close);
  return {url: 'http://127.0.0.1:' + server.address().port, begin() {calls = []; return calls;}, close};
}
async function send(base, request) {
  const u = new URL(request.url), init = {method: request.method, headers: request.headers, redirect: 'manual'};
  if (request.body !== null) init.body = Buffer.from(await request.clone().arrayBuffer());
  return nativeFetch(new URL(u.pathname + u.search, base), init);
}
async function linuxCases(products) {
  const cleanups = [];
  for (const id of [69, 71]) {
    // Keep the original localhost literal; absence of an IPv6 receiver proves
    // actual IPv4 fallback. ID71 retains its literal and actual ::1 receiver.
    const sink = await loopbacks(id === 69 ? ['127.0.0.1'] : ['::1']);
    try {
      const item = await inputFor('vercel', id), input = decode(item.encoded_input), settings = literalSettings(input);
      for (const mode of ['normal', 'status-503', 'stream-disconnect']) {
        let original, rust;
        try {
          original = await startOriginal(settings); rust = await startRust(products.executable, settings);
          for (let repeat = 0; repeat < 2; repeat++) {
            const sides = [];
            for (const side of ['original', 'rust']) {
              const calls = side === 'original' ? original.begin() : null;
              const row = {...item, side, repeat, response_mode: mode, literal_env: settings,
                execution_host: side === 'original' ? 'Node original handler over HTTP' : 'retained official CA Linux ELF',
                request_constructed: false, response: null, error: null};
              await sink.begin({id, side, mode, repeat}, mode);
              try {
                const request = requestFor(input.request || {}); row.request_constructed = true;
                row.constructed_request = {url: request.url, method: request.method, headers: [...request.headers]};
                row.response = await snapshot(await send(side === 'original' ? original.url : rust.url, request));
                row.handler_response_received = true;
              } catch (error) {row.error = errorEvidence(error); row.handler_response_received = false;}
              row.original_handler_calls = calls; row.actual_transport = await sink.end(); sides.push(row);
            }
            const [a, b] = sides, response = compareResponse(a.response, b.response);
            const transport = compareEffects(a.actual_transport.requests, b.actual_transport.requests);
            const passed = response.response_status_body_source_headers_match && transport.source_controlled_equal
              && a.original_handler_calls.length === 1 && a.original_handler_calls[0].handler_returned
              && (id !== 69 || [...a.actual_transport.requests, ...b.actual_transport.requests]
                .every(row => row.socket.local_address === '127.0.0.1' && row.socket.remote_family === 'IPv4'))
              && (id !== 71 || transport.rows.every(row => row.physical_ipv6_original && row.physical_ipv6_rust));
            linux.push({id, repeat, mode, original: a, rust: b, response, transport, passed: Boolean(passed)});
            if (!passed) failures.push({phase: 'Linux literal comparison', id, mode, repeat});
            await save('linux-comparisons.json', {partial: true, comparisons: linux});
          }
        } finally {if (original) await original.close(); if (rust) await rust.close();}
        process.stdout.write(JSON.stringify({phase: 'Linux', id, mode, completed_pairs: linux.length}) + '\n');
      }
    } finally {cleanups.push({id, localhost_resolution: sink.localhost_resolution, ...(await sink.close())});}
  }
  custody.loopback_cleanup = cleanups;
  assert.equal(linux.length, 12);
  assert.ok(cleanups.every(row => row.listeners_closed && row.remaining_owned_sockets === 0));
  await save('linux-comparisons.json', {partial: false, comparisons: linux, cleanup: cleanups});
}

async function externalCases(products) {
  const require = createRequire(join(work, 'rust/research/platform-runner/package.json'));
  const {Miniflare, convertV4MiniflareOptions, Log, LogLevel} = require('miniflare'), {build} = require('esbuild');
  const workerdExecutable = require('workerd').default;
  custody.actual_workerd_binary_before = await binaryIdentity(workerdExecutable);
  custody.actual_workerd_version = execFileSync(workerdExecutable, ['--version'], {encoding: 'utf8'}).trim();
  const folder = join(evidence, 'retained-product/dry-run-output');
  const full = await readFile(join(work, 'rust/reference-cloudflare/source.mjs'), 'utf8');
  const marker = full.indexOf('// Reference-only mocked Web Fetch facade'); assert.ok(marker >= 0);
  const prefix = full.slice(0, marker);
  const dispatch = '\nexport default {fetch(request,env){if(request.method!=="POST")throw new Error("Outside bounded POST");return onRequestPost({request,env});}};\n';
  const original = await build({stdin: {contents: prefix + dispatch, resolveDir: join(work, 'rust/reference-cloudflare'),
    sourcefile: 'additional-original.mjs', loader: 'js'}, bundle: true, write: false, format: 'esm', platform: 'browser', target: 'es2022', metafile: true});
  await writeFile(join(folder, 'original.mjs'), original.outputFiles[0].contents);
  const builder = await readFile(join(work, 'rust/research/platform-runner/runtime-fixtures.mjs'), 'utf8');
  const decodeSource = builder.slice(builder.indexOf('export function decode('), builder.indexOf('export async function recordedInputs('));
  const requestSource = builder.slice(builder.indexOf('export function requestFor('), builder.indexOf('export function settings('));
  await writeFile(join(folder, 'request.mjs'), decodeSource + '\n' + requestSource);
  const entry = `import Product from './index.js'; import Original from './original.mjs'; import {decode,requestFor} from './request.mjs';
const error=e=>({name:e.name,message:e.message,stack:e.stack??null,code:e.code??null});
export default {async fetch(control,env,ctx){const command=await control.json(),input=decode(command.encoded_input);
const row={side:command.side,original_id:command.original_id,request_construction_attempted:true,request_constructed:false,handler_invoked:false,handler_returned:false};
let request;try{request=requestFor(input.request||{});row.request_constructed=true;row.constructed_request={url:request.url,method:request.method,headers:[...request.headers]};}
catch(e){row.error=error(e);row.phase='Web Request construction rejected';return Response.json(row);}
try{row.handler_invoked=true;let response;if(command.side==='original')response=await Original.fetch(request,env,ctx);
else{const product=new Product(ctx,env);row.product_instance_constructed=true;response=await product.fetch(request);}
row.handler_returned=true;row.body_used_after=request.bodyUsed;const chunks=[];let read_error=null;
if(response.body){const reader=response.body.getReader();try{for(;;){const x=await reader.read();if(x.done)break;chunks.push(Array.from(x.value));}}
catch(e){read_error=error(e);}finally{reader.releaseLock();}}
row.response={status:response.status,headers:[...response.headers],body_chunks:chunks,read_error};row.phase='actual handler response';
}catch(e){row.error=error(e);row.phase='actual handler error';}return Response.json(row);}};`;
  await writeFile(join(folder, 'entry.mjs'), entry);
  custody.workerd_glue = {original_source_sha256: sha(Buffer.from(full)), original_prefix_sha256: sha(Buffer.from(prefix)),
    only_added_dispatch: dispatch, original_bundle_sha256: sha(original.outputFiles[0].contents),
    original_esbuild_inputs: original.metafile.inputs, request_builder_sha256: sha(Buffer.from(decodeSource + '\n' + requestSource)),
    entry_sha256: sha(Buffer.from(entry)), unchanged_product_loader: products.loader, unchanged_product_WASM: products.wasm};
  for (const id of [70, 237, 238, 239, 240, 241, 244, 253]) {
    const item = await inputFor('cloudflare', id), settings = literalSettings(decode(item.encoded_input));
    assert.equal(settings.ANTHROPIC_API_KEY, 'recording-only');
    assert.equal(settings.KV_REST_API_URL, ''); assert.equal(settings.KV_REST_API_TOKEN, '');
    const events = [], worker = {name: 'counterpart', modulesRoot: folder, modules: [
      ...['entry.mjs', 'index.js', 'original.mjs', 'request.mjs'].map(name => ({type: 'ESModule', path: join(folder, name)})),
      {type: 'CompiledWasm', path: products.wasm.path}], compatibilityDate: '2026-12-05', bindings: settings,
      unsafeDirectSockets: [{host: '127.0.0.1', port: 0, proxy: false}], outboundService: 'bounded-vendor-observer'};
    const serviceScript = `export default {async fetch(request,env){const allowed=request.url==='https://api.anthropic.com/v1/messages'&&request.method==='POST'&&request.headers.get('x-api-key')==='recording-only';
const before={phase:'before_actual_network_fetch',url:request.url,method:request.method,headers:[...request.headers],body_bytes:Array.from(new Uint8Array(await request.clone().arrayBuffer())),allowed};
await env.CUSTODY.fetch('http://owned-custody/event',{method:'POST',body:JSON.stringify(before)});if(!allowed)throw new Error('Outside authorized literal vendor request');
try{const response=await fetch(request);const copy=response.clone();let bytes=[],read_error=null;try{bytes=Array.from(new Uint8Array(await copy.arrayBuffer()));}catch(e){read_error={name:e.name,message:e.message,stack:e.stack??null};}
await env.CUSTODY.fetch('http://owned-custody/event',{method:'POST',body:JSON.stringify({phase:'actual_network_response',status:response.status,headers:[...response.headers],body_bytes:bytes,read_error})});return response;
}catch(e){await env.CUSTODY.fetch('http://owned-custody/event',{method:'POST',body:JSON.stringify({phase:'actual_network_error',error:{name:e.name,message:e.message,stack:e.stack??null,code:e.code??null}})});throw e;}}};`;
    const observer = {name: 'bounded-vendor-observer', modules: true, compatibilityDate: '2026-12-05', script: serviceScript,
      serviceBindings: {CUSTODY: async request => {events.push(await request.json()); return new Response('recorded');}}};
    let mf, unown;
    try {
      mf = new Miniflare(convertV4MiniflareOptions({log: new Log(LogLevel.ERROR), workers: [worker, observer]}));
      unown = own(() => mf.dispose()); const base = await mf.unsafeGetDirectURL('counterpart'), sides = [];
      for (const side of ['original', 'rust']) {
        events.length = 0;
        const response = await nativeFetch(new URL('/bounded-external-comparison', base), {method: 'POST',
          headers: {'content-type': 'application/json'}, body: JSON.stringify({side, original_id: id, encoded_input: item.encoded_input})});
        const row = {...item, ...(await response.json()), execution_host: 'actual Linux workerd and retained final CA WASM', literal_env: settings};
        if (row.response) {
          const r = row.response, chunks = r.body_chunks.map(bytes => Buffer.from(bytes));
          row.response = {status: r.status, headers: r.headers, body: await blob(Buffer.concat(chunks)),
            body_text: Buffer.concat(chunks).toString('utf8'), read_chunks: await Promise.all(chunks.map(blob)), read_error: r.read_error};
        }
        row.outbound_events = [];
        for (const event of events) {
          const kept = {...event}; if (event.body_bytes) {kept.body = await blob(Buffer.from(event.body_bytes)); delete kept.body_bytes;}
          row.outbound_events.push(kept);
        }
        const attempts = events.filter(event => event.phase === 'before_actual_network_fetch');
        assert.ok(attempts.length <= 1, 'Minimum one actual call per side');
        row.actual_network_fetch_attempted = attempts.length === 1 && attempts[0].allowed;
        row.provider_response_received = events.some(event => event.phase === 'actual_network_response');
        row.provider_response_status = events.find(event => event.phase === 'actual_network_response')?.status ?? null;
        row.normal_model_generation_qualified = false;
        sides.push(row);
      }
      const [a, b] = sides, response = compareResponse(a.response, b.response);
      const before = row => row.outbound_events.filter(event => event.phase === 'before_actual_network_fetch');
      const aa = before(a), bb = before(b), headerDifferences = [];
      let requestEqual = aa.length === 1 && bb.length === 1;
      if (requestEqual) {
        const ah = Object.fromEntries(aa[0].headers), bh = Object.fromEntries(bb[0].headers);
        for (const name of new Set([...Object.keys(ah), ...Object.keys(bh)])) {
          if (ah[name] !== bh[name]) headerDifferences.push({name, original: ah[name] ?? null, rust: bh[name] ?? null});
        }
        requestEqual = aa[0].url === bb[0].url && aa[0].method === bb[0].method && aa[0].body.sha256 === bb[0].body.sha256
          && ['content-type', 'x-api-key', 'anthropic-version', 'authorization'].every(name => ah[name] === bh[name]);
      }
      const passed = a.request_constructed && b.request_constructed && a.handler_invoked && b.handler_invoked
        && a.actual_network_fetch_attempted && b.actual_network_fetch_attempted && requestEqual && response.response_status_body_source_headers_match;
      external.push({id, original: a, rust: b, response, source_controlled_outbound_request_equal: requestEqual,
        all_outbound_header_differences: headerDifferences, provider_status_equal: a.provider_response_status === b.provider_response_status,
        passed: Boolean(passed), normal_model_generation_qualified: false, full_raw_header_or_stack_identity_claimed: false});
      if (!passed) failures.push({phase: 'External literal comparison', id});
      await save('external-comparisons.json', {partial: true, comparisons: external});
    } finally {if (mf) await mf.dispose(); if (unown) unown();}
    process.stdout.write(JSON.stringify({phase: 'external', id, completed_pairs: external.length,
      provider_status: external.at(-1)?.original.provider_response_status}) + '\n');
  }
  assert.equal(external.length, 8);
  custody.actual_workerd_binary_after = await binaryIdentity(workerdExecutable);
  assert.deepEqual(custody.actual_workerd_binary_after, custody.actual_workerd_binary_before);
  await save('external-comparisons.json', {partial: false, comparisons: external, actual_model_generation_qualified: false});
}

try {
  assert.equal(process.platform, 'linux'); assert.equal(process.arch, 'x64');
  custody.actual_Node_binary_before = await binaryIdentity(process.execPath);
  custody.sources_before = await checkSources();
  const root = resolve(process.argv[2] || 'rust/research/platform-runner/target/retained-CA');
  const products = await retainedProduct(root);
  await save('source-and-product-custody.json', custody);
  await linuxCases(products);
  await externalCases(products);
} catch (error) {failures.push({phase: 'harness or environment', error: errorEvidence(error)});}
finally {
  await closeOwned();
  custody.actual_Node_binary_after = await binaryIdentity(process.execPath);
  if (JSON.stringify(custody.actual_Node_binary_before) !== JSON.stringify(custody.actual_Node_binary_after)) {
    failures.push({phase: 'actual Node binary changed'});
  }
  try {custody.sources_after = await checkSources(); custody.protected_inputs_unchanged = true;}
  catch (error) {failures.push({phase: 'final input preservation', error: errorEvidence(error)});}
  custody.lifecycles = lifecycles;
  await save('source-and-product-custody.json', custody);
  await save('final-report.json', {schema: 'krds/additional-Linux-external-wire-result@1', current_head: custody.current_head,
    baseline: binding.source_head, linux_pairs: linux.length, linux_passed: linux.filter(row => row.passed).length,
    external_pairs: external.length, external_passed: external.filter(row => row.passed).length,
    provider_responses: external.map(row => ({id: row.id, original: row.original.provider_response_status, rust: row.rust.provider_response_status})),
    normal_model_generation_qualified: false, failures, passed: failures.length === 0 && linux.length === 12 && external.length === 8});
}
process.stdout.write(JSON.stringify({linux_pairs: linux.length, external_pairs: external.length, failures: failures.length}) + '\n');
if (failures.length) process.exitCode = 2;
