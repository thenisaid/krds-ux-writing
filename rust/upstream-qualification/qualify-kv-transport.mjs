// Gate infrastructure: run the unchanged callback twice over a bounded local KV sink.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';

const options = {};
for (let i = 2; i < process.argv.length; i += 2) {
  assert.ok(['--root', '--out'].includes(process.argv[i]) && !(process.argv[i] in options) && process.argv[i + 1]);
  options[process.argv[i]] = process.argv[i + 1];
}
assert.ok(options['--root'] && options['--out']);
assert.equal(process.version, 'v22.23.5');
const root = path.resolve(options['--root']);
const out = path.resolve(options['--out']);
fs.mkdirSync(out);
const reference = path.join(root, 'rust/upstream-reference/fd64901');
const sha = raw => createHash('sha256').update(raw).digest('hex');
function seal(file) {
  const before = fs.lstatSync(file, { bigint: true });
  assert.ok(before.isFile() && before.nlink === 1n);
  const raw = fs.readFileSync(file);
  const after = fs.lstatSync(file, { bigint: true });
  assert.deepEqual([before.ino, before.mode, before.size, before.mtimeNs], [after.ino, after.mode, after.size, after.mtimeNs]);
  return { path: file, bytes: raw.length, sha256: sha(raw), mode: Number(after.mode & 0o7777n) };
}
function save(name, raw) {
  const file = path.join(out, name);
  fs.writeFileSync(file, raw, { flag: 'wx', mode: 0o644 });
  return seal(file);
}
const saveJSON = (name, value) => save(name, JSON.stringify(value, null, 2) + '\n');
const manifestPath = path.join(reference, 'source-manifest.json');
const contractPath = path.join(reference, 'oracle-contract.json');
assert.equal(seal(manifestPath).sha256, '90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696');
assert.equal(seal(contractPath).sha256, '12bcffb7024b9f535e39c1b61d8fd8c9b8a449b7f984ea430a93b70ba7c7c1cc');
const manifest = JSON.parse(fs.readFileSync(manifestPath));
const contract = JSON.parse(fs.readFileSync(contractPath));
function originals() {
  const entries = Object.entries(manifest.all_upstream_tracked_files);
  assert.equal(entries.length, 232);
  return Object.fromEntries(entries.map(([relative, expected]) => {
    const actual = seal(path.join(reference, 'source', relative));
    for (const key of ['bytes', 'sha256', 'mode']) assert.equal(actual[key], expected[key], relative);
    return [relative, actual];
  }));
}
const before = originals();
const recorder = seal(path.join(root, 'rust/upstream-qualification/record-kv-transport.mjs'));
const node = seal(process.execPath);
const scenarios = contract.scenarios.filter(scenario => scenario.steps.some(step => step.service_env.KV_REST_API_URL));
assert.equal(scenarios.length, 8);
assert.equal(scenarios.reduce((sum, scenario) => sum + scenario.steps.length, 0), 48);
const literal = value => {
  const raw = Buffer.from(value.base64, 'base64');
  assert.equal(raw.length, value.bytes); assert.equal(sha(raw), value.sha256);
  assert.equal(raw.toString('base64'), value.base64); return raw;
};
function wire(raw) {
  const end = raw.indexOf('\r\n\r\n'); assert.ok(end >= 0);
  const lines = raw.subarray(0, end).toString('latin1').split('\r\n');
  return { first: lines.shift(), fields: lines.map(line => {
    const separator = line.indexOf(':'); assert.ok(separator > 0);
    return [line.slice(0, separator).toLowerCase(), line.slice(separator + 1).trimStart()];
  }), body: raw.subarray(end + 4) };
}
const records = [], repeat_pairs = [];
let steps = 0, actual_wire_requests = 0;
for (const scenario of scenarios) {
  const observations = [];
  for (const trial of [1, 2]) {
    const input = { protocol: 'krds/actual-upstream-kv-transport-input@1', id: scenario.id,
      handler: 'vercel', initial_clock_ms: contract.clock.initial_ms, steps: scenario.steps };
    const prefix = scenario.id + '-vercel-trial-' + trial;
    const stdin = save(prefix + '.stdin.asset', JSON.stringify(input) + '\n');
    const environment = { PATH: path.dirname(process.execPath), LANG: 'C.UTF-8', TZ: 'UTC' };
    const command = [process.execPath, recorder.path, root];
    const started = new Date().toISOString();
    const execution = spawnSync(command[0], command.slice(1), { cwd: root, env: environment,
      input: fs.readFileSync(stdin.path), timeout: 20000, maxBuffer: 32 * 1024 * 1024 });
    const stdout = save(prefix + '.stdout.asset', execution.stdout ?? Buffer.alloc(0));
    const stderr = save(prefix + '.stderr.asset', execution.stderr ?? Buffer.alloc(0));
    const receipt = saveJSON(prefix + '.command.json', { command, cwd: root, started_utc: started,
      complete_environment: environment, exit_code: execution.status, timed_out: execution.error?.code === 'ETIMEDOUT',
      error: execution.error?.message ?? null, stdin, stdout, stderr, script: recorder, actual_Node: node });
    records.push({ case_id: scenario.id, handler: 'vercel', trial, command: receipt,
      input: stdin, stdout, stderr, passed: false, refusal: null });
    assert.equal(execution.status, 0, fs.readFileSync(stderr.path, 'utf8')); assert.equal(execution.error, undefined);
    const observed = JSON.parse(fs.readFileSync(stdout.path));
    assert.equal(observed.schema, 'krds/actual-original-upstream-kv-transport-observation@1');
    assert.equal(observed.upstream, contract.upstream); assert.equal(observed.handler, 'vercel');
    assert.deepEqual(observed.input, input); assert.equal(observed.actual_Node_version, process.version);
    assert.equal(observed.external_or_charged_API_network_called, false); assert.equal(observed.original_callback_changed, false);
    assert.deepEqual(observed.source_before, observed.source_after);
    for (const [relative, expected] of Object.entries(manifest.all_upstream_tracked_files)) {
      assert.deepEqual(observed.source_before[relative], { bytes: expected.bytes, sha256: expected.sha256, mode: expected.mode });
    }
    assert.equal(observed.observations.length, scenario.steps.length);
    for (const [index, item] of observed.observations.entries()) {
      steps += 1;
      const step = scenario.steps[index];
      assert.equal(item.actual_logical_KV_requests.length, item.actual_original_KV_loopback_wire.length);
      for (const [i, physical] of item.actual_original_KV_loopback_wire.entries()) {
        actual_wire_requests += 1;
        const declared = item.actual_logical_KV_requests[i];
        assert.equal(declared.route, physical.route);
        assert.equal(declared.request.literal_target, 'http://127.0.0.1:18081' + physical.target);
        assert.equal(declared.request.method, 'POST'); assert.equal(declared.request.body, null);
        const request = wire(literal(physical.request));
        assert.equal(request.first, 'POST ' + physical.target + ' HTTP/1.1');
        assert.deepEqual(request.fields, physical.all_wire_header_fields);
        assert.equal(request.body.length, 0); assert.equal(literal(physical.body).length, 0);
        for (const header of declared.request.normalized_header_fields) {
          assert.equal(request.fields.filter(field => field[0] === header[0] && field[1] === header[1]).length, 1);
        }
        const refused = step.mock.kv[physical.route === 'kv-incr' ? 'incr_throw' : 'expire_throw'] ?? false;
        assert.equal(typeof refused, 'boolean'); assert.equal(physical.transport_refused, refused);
        if (refused) { assert.equal(physical.response, null); assert.equal(physical.response_body, null); }
        else {
          assert.equal(physical.actual_write_completed, true);
          const response = wire(literal(physical.response));
          assert.equal(response.first, 'HTTP/1.1 200 OK'); assert.deepEqual(response.body, literal(physical.response_body));
          assert.equal(Number(Object.fromEntries(response.fields)['content-length']), response.body.length);
        }
      }
      for (const response of item.actual_original_KV_response_properties) {
        assert.equal(response.status, 200); assert.equal(response.body_used, response.route === 'kv-incr');
        assert.equal(response.body_locked, response.route === 'kv-incr');
      }
      assert.deepEqual(literal(item.response.body), Buffer.concat(item.response.body_chunks.map(literal)));
    }
    records.at(-1).passed = true;
    observations.push(observed);
  }
  assert.deepEqual(observations[0], observations[1]);
  repeat_pairs.push({ case_id: scenario.id, complete: true, equal: true });
}
assert.equal(steps, 96); assert.deepEqual(originals(), before);
assert.deepEqual(seal(recorder.path), recorder); assert.deepEqual(seal(process.execPath), node);
const report = { schema: 'krds/actual-original-upstream-kv-transport-supplement@1',
  upstream: contract.upstream, source_manifest: seal(manifestPath), oracle_contract: seal(contractPath),
  recorder, actual_Node: node, steps, records, repeat_pairs, actual_wire_requests,
  original_inputs_before: before, original_inputs_after: originals(), passed: true,
  physical_transport: 'actual pinned Node Fetch HTTP/1.1 on 127.0.0.1:18081 only',
  external_or_charged_network_called: false, expected_oracle_callback_outputs_or_native_results_consumed: false };
console.log(JSON.stringify({ report: saveJSON('actual-original-kv-transport-supplement.json', report), passed: true }));
