// Record the unchanged callbacks on this exact host before any native producer.
import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { isDeepStrictEqual } from 'node:util';
import { fileURLToPath } from 'node:url';
import { sourceHost } from './compatibility/07-source-derived-stack-grammar-v2.mjs';

const args = process.argv.slice(2);
if (args.length !== 4 || args[0] !== '--root' || args[2] !== '--out') throw new Error('explicit root and new owned output required');
const root = fs.realpathSync(args[1]);
const out = path.resolve(args[3]);
if (!out.startsWith(path.join(root, 'rust/pipeline/evidence') + path.sep)) throw new Error('host reference output escaped its owner');
if (process.version !== 'v22.23.5' || process.versions.v8 !== sourceHost.V8_version
    || Error.stackTraceLimit !== sourceHost.stack_trace_limit || process.sourceMapsEnabled) throw new Error('unqualified Node/V8 host');
fs.mkdirSync(out, { recursive: false });
const digest = raw => createHash('sha256').update(raw).digest('hex');
const state = info => [info.dev, info.ino, info.size, info.mtimeNs, info.mode, info.nlink].map(String).join(':');
function read(filename) {
  const before = fs.lstatSync(filename, { bigint: true });
  if (!before.isFile() || before.nlink !== 1n) throw new Error('nonordinary host reference input: ' + filename);
  const raw = fs.readFileSync(filename);
  if (state(before) !== state(fs.lstatSync(filename, { bigint: true }))) throw new Error('host input changed while read');
  return { raw, seal: { path: path.relative(root, filename), bytes: raw.length,
    sha256: digest(raw), mode: Number(before.mode & 0o7777n) } };
}
const same = (a, b) => ['bytes', 'sha256', 'mode'].every(key => a[key] === b[key]);
function save(filename, raw, mode = 0o644) {
  fs.mkdirSync(path.dirname(filename), { recursive: true });
  fs.writeFileSync(filename, raw, { flag: 'wx', mode });
  fs.chmodSync(filename, mode);
  return read(filename).seal;
}
const json = (filename, value) => save(filename, Buffer.from(JSON.stringify(value, null, 2) + '\n'));
const reference = path.join(root, 'rust/upstream-reference/fd64901');
const manifestInput = read(path.join(reference, 'source-manifest.json'));
const contractInput = read(path.join(reference, 'oracle-contract.json'));
if (!same(manifestInput.seal, { bytes: 59752, sha256: '90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696', mode: 0o644 })
    || !same(contractInput.seal, { bytes: 1159790, sha256: '12bcffb7024b9f535e39c1b61d8fd8c9b8a449b7f984ea430a93b70ba7c7c1cc', mode: 0o644 })) {
  throw new Error('original source or request/mock contract changed');
}
const manifest = JSON.parse(manifestInput.raw);
const contract = JSON.parse(contractInput.raw);
if (manifest.upstream !== contract.upstream || manifest.files !== 232
    || Object.keys(manifest.all_upstream_tracked_files).length !== 232 || contract.scenarios.length !== 344) {
  throw new Error('complete original source and unchanged scenarios required');
}
const recorder = read(path.join(reference, 'recorder/record-callback.mjs'));
if (!same(recorder.seal, contract.recorder)) throw new Error('unchanged actual recorder required');
const launcher = read(path.join(reference, 'original-node-launcher.asset'));
if (!same(launcher.seal, { bytes: 67024, sha256: '722311ef9cea5bae78ad7583b102ba86e2c856893da383530cdc5e93d711442b', mode: 0o644 })) {
  throw new Error('archived original Node launcher changed');
}
const originalNode = save(path.join(out, 'original-node-executable.asset'), launcher.raw, 0o555);
const currentNodeInput = read(process.execPath);
const currentNode = currentNodeInput.seal;
const actualNodeSnapshot = save(path.join(out, 'actual-node-executable.asset'), currentNodeInput.raw, currentNode.mode);
const producer = read(fileURLToPath(import.meta.url)).seal;
const fresh = path.join(out, 'fresh-reference');
fs.mkdirSync(fresh);
save(path.join(fresh, 'source-manifest.json'), manifestInput.raw);
save(path.join(fresh, 'oracle-contract.json'), contractInput.raw);
save(path.join(fresh, 'recorder/record-callback.mjs'), recorder.raw);
const sourceSeals = {};
for (const [relative, expected] of Object.entries(manifest.all_upstream_tracked_files)) {
  if (relative.split('/').some(part => ['', '.', '..'].includes(part)) || relative.includes('\\')) throw new Error('unsafe original path');
  const input = read(path.join(reference, 'source', relative));
  if (!same(input.seal, expected)) throw new Error('original source changed: ' + relative);
  sourceSeals[relative] = save(path.join(fresh, 'source', relative), input.raw, expected.mode);
}
const records = [];
const pairs = [];
const started = new Date().toISOString();
let active = null;
try {
  for (const scenario of contract.scenarios) for (const handler of ['vercel', 'cloudflare']) {
    if (!/^[a-z0-9_-]+$/i.test(scenario.id)) throw new Error('unsafe scenario identifier');
    const group = [];
    for (const trial of [1, 2]) {
      active = { case_id: scenario.id, handler, trial };
      const prefix = path.join(out, 'command-streams', `${scenario.id}-${handler}-trial-${trial}`);
      const command = [process.execPath, path.join(fresh, 'recorder/record-callback.mjs'),
        path.join(fresh, 'oracle-contract.json'), scenario.id, handler];
      const beforeNode = read(process.execPath).seal;
      const beforeRecorder = read(command[1]).seal;
      const beforeContract = read(command[2]).seal;
      const childStarted = new Date().toISOString();
      const environment = { PATH: '/usr/bin:/bin', LANG: 'C.UTF-8', TZ: 'UTC', GIT_OPTIONAL_LOCKS: '0' };
      const child = spawnSync(command[0], command.slice(1), { cwd: root, env: environment,
        timeout: 20000, maxBuffer: 64 * 1024 * 1024, encoding: null });
      const stdout = save(prefix + '.stdout.asset', child.stdout ?? Buffer.alloc(0));
      const stderr = save(prefix + '.stderr.asset', child.stderr ?? Buffer.alloc(0));
      const afterNode = read(process.execPath).seal;
      const afterRecorder = read(command[1]).seal;
      const afterContract = read(command[2]).seal;
      let observed = null;
      let parseError = null;
      try { observed = JSON.parse(child.stdout); } catch (error) { parseError = error.message; }
      const record = { ...active, command, cwd: root, complete_child_environment: environment,
        started_utc: childStarted, finished_utc: new Date().toISOString(), exit_code: child.status,
        timed_out: child.error?.code === 'ETIMEDOUT', process_error: child.error?.message ?? null,
        recorder_before: beforeRecorder, recorder_after: afterRecorder,
        contract_before: beforeContract, contract_after: afterContract,
        actual_node_before: beforeNode, actual_node_after: afterNode, stdout, stderr,
        parse_error: parseError, actual_callback_observation: observed };
      json(prefix + '.command.json', record);
      records.push(record);
      if (record.exit_code !== 0 || record.timed_out || record.process_error || parseError
          || !isDeepStrictEqual(beforeNode, afterNode) || !same(beforeNode, currentNode)
          || !isDeepStrictEqual(beforeRecorder, afterRecorder) || !same(beforeRecorder, contract.recorder)
          || !isDeepStrictEqual(beforeContract, afterContract) || !same(beforeContract, contractInput.seal)
          || observed.scenario_id !== scenario.id || observed.handler !== handler
          || observed.native_Node_version !== process.version || !same(observed.native_Node_executable, currentNode)
          || observed.provider_dispatch_simulated !== false || observed.real_network_performed !== false
          || observed.network_entrypoint_refusals.length !== 0
          || !isDeepStrictEqual(observed.source_before, observed.source_after)) {
        throw new Error('actual host original callback refused or changed its source/host: ' + JSON.stringify(active));
      }
      for (const [relative, expected] of Object.entries(contract.explicit_execution_closure)) {
        if (!same(observed.source_before[relative], expected)) throw new Error('actual original execution closure changed');
      }
      group.push(record);
    }
    if (!isDeepStrictEqual(group[0].actual_callback_observation, group[1].actual_callback_observation)
        || group[0].stdout.sha256 !== group[1].stdout.sha256 || group[0].stdout.bytes !== group[1].stdout.bytes) {
      throw new Error('actual host original trials differ');
    }
    pairs.push({ case_id: scenario.id, handler, complete: true, equal: true,
      stdout_sha256: group[0].stdout.sha256 });
  }
  if (records.length !== 1376 || pairs.length !== 688) throw new Error('incomplete actual host original profile');
  for (const [relative, expected] of Object.entries(manifest.all_upstream_tracked_files)) {
    if (!same(read(path.join(reference, 'source', relative)).seal, expected)
        || !isDeepStrictEqual(read(path.join(fresh, 'source', relative)).seal, sourceSeals[relative])) {
      throw new Error('original source changed after actual host callbacks');
    }
  }
  if (!same(read(process.execPath).seal, currentNode)
      || !same(read(fileURLToPath(import.meta.url)).seal, producer)) throw new Error('producer or host drift');
  const corpus = save(path.join(fresh, 'oracle-corpus.jsonl'), Buffer.from(records.map(row => JSON.stringify(row)).join('\n') + '\n'));
  const report = { schema: 'krds/source-bound-actual-host-callback-reference@1', upstream: manifest.upstream,
    passed: true, started_utc: started, finished_utc: new Date().toISOString(),
    producer, actual_Node_version: process.version, actual_V8_version: process.versions.v8,
    actual_Node_executable: currentNode, actual_Node_snapshot: actualNodeSnapshot,
    archived_original_Node_executable: originalNode,
    source_manifest: read(path.join(fresh, 'source-manifest.json')).seal,
    oracle_contract: read(path.join(fresh, 'oracle-contract.json')).seal,
    recorder: read(path.join(fresh, 'recorder/record-callback.mjs')).seal,
    corpus, source_files: sourceSeals, records: records.length, pairs,
    original_sources_contract_recorder_and_old_corpus_unchanged: true,
    native_producer_started: false, original_callback_expected_outputs_injected: false,
    external_or_charged_network_called: false, foreign_original_runtime_executed: false };
  const anchor = json(path.join(out, 'host-reference-anchor.json'), report);
  process.stdout.write(JSON.stringify({ passed: true, anchor, records: records.length, pairs: pairs.length }) + '\n');
} catch (error) {
  json(path.join(out, 'first-host-reference-refusal.json'), { schema: 'krds/actual-host-original-refusal@1',
    passed: false, active, error: error.message, completed_records: records.length, pairs, producer, currentNode });
  throw error;
}
