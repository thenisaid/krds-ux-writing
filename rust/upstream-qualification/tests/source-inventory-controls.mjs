// Tamper private copies of the last source entry; reject before invoking Rust.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';

const options = {};
for (let i = 2; i < process.argv.length; i += 2) {
  assert.ok(['--root', '--native', '--binding', '--out'].includes(process.argv[i]) && !(process.argv[i] in options) && process.argv[i + 1]);
  options[process.argv[i]] = path.resolve(process.argv[i + 1]);
}
assert.equal(Object.keys(options).length, 4);
const root = options['--root'], out = options['--out'];
const reference = path.join(root, 'rust/upstream-reference/fd64901');
fs.mkdirSync(out);
const metadata = ['source-manifest.json', 'oracle-contract.json', 'oracle-corpus.jsonl',
  'oracle-repeat-comparison.json', 'recorder/record-callback.mjs', 'reference.json'];
const manifest = JSON.parse(fs.readFileSync(path.join(reference, metadata[0])));
const originals = Object.entries(manifest.all_upstream_tracked_files);
assert.equal(originals.length, 232);
const last = originals.at(-1)[0];
const hash = raw => createHash('sha256').update(raw).digest('hex');
const before = Object.fromEntries(originals.map(([relative, expected]) => {
  const file = path.join(reference, 'source', relative), raw = fs.readFileSync(file);
  const actual = { bytes: raw.length, sha256: hash(raw), mode: fs.statSync(file).mode & 0o777 };
  assert.deepEqual(actual, { bytes: expected.bytes, sha256: expected.sha256, mode: expected.mode });
  return [relative, actual];
}));
const results = [];
for (const kind of ['bytes', 'mode', 'missing-build-inputs']) {
  let selectedReference = reference, binding = options['--binding'];
  if (kind === 'missing-build-inputs') {
    const value = JSON.parse(fs.readFileSync(binding));
    const command = JSON.parse(fs.readFileSync(value.build_command_receipt.path));
    delete command.input_before;
    const commandFile = path.join(out, 'missing-build-inputs-command.json');
    const raw = Buffer.from(JSON.stringify(command) + '\n'); fs.writeFileSync(commandFile, raw, { flag: 'wx' });
    value.build_command_receipt = { path: commandFile, bytes: raw.length, sha256: hash(raw), mode: fs.statSync(commandFile).mode & 0o777 };
    binding = path.join(out, 'missing-build-inputs-binding.json');
    fs.writeFileSync(binding, JSON.stringify(value) + '\n', { flag: 'wx' });
  } else {
    selectedReference = path.join(out, 'reference-' + kind);
    for (const relative of [...metadata, ...originals.map(([name]) => 'source/' + name)]) {
      const destination = path.join(selectedReference, relative);
      fs.mkdirSync(path.dirname(destination), { recursive: true });
      fs.copyFileSync(path.join(reference, relative), destination, fs.constants.COPYFILE_EXCL);
      fs.chmodSync(destination, fs.statSync(path.join(reference, relative)).mode & 0o777);
    }
    const file = path.join(selectedReference, 'source', last);
    if (kind === 'bytes') fs.appendFileSync(file, 'private source inventory byte mutation\n');
    else fs.chmodSync(file, before[last].mode ^ 0o200);
  }
  const destination = path.join(out, 'refused-' + kind);
  const command = [process.execPath, path.join(root, 'rust/upstream-qualification/verify-native-callbacks.mjs'),
    '--root', root, '--reference', selectedReference, '--native', options['--native'],
    '--binding', binding, '--out', destination];
  const run = spawnSync(command[0], command.slice(1), { cwd: root, timeout: 20000, maxBuffer: 8 * 1024 * 1024 });
  fs.writeFileSync(path.join(out, kind + '.stdout'), run.stdout ?? Buffer.alloc(0), { flag: 'wx' });
  fs.writeFileSync(path.join(out, kind + '.stderr'), run.stderr ?? Buffer.alloc(0), { flag: 'wx' });
  assert.equal(run.status, 1); assert.equal(run.error, undefined);
  const error = run.stderr.toString('utf8');
  assert.ok(kind === 'missing-build-inputs' ? error.includes('stable-source build') : error.includes(last), error);
  const refusal = JSON.parse(fs.readFileSync(path.join(destination, 'native-callback-audit-refusal.json')));
  assert.deepEqual(refusal.records_retained, []);
  results.push({ kind, changed_source: kind === 'missing-build-inputs' ? null : last,
    command, exit_code: run.status, timed_out: false, native_records_compared: 0, passed: true });
}
for (const [relative, expected] of Object.entries(before)) {
  const file = path.join(reference, 'source', relative), raw = fs.readFileSync(file);
  assert.deepEqual({ bytes: raw.length, sha256: hash(raw), mode: fs.statSync(file).mode & 0o777 }, expected);
}
const report = { schema: 'krds/complete-upstream-inventory-and-build-drift-controls@1',
  immutable_source_files: 232, last_source_entry: last, controls: results,
  canonical_inputs_unchanged: true, native_callbacks_executed: 0, passed: true };
fs.writeFileSync(path.join(out, 'source-inventory-controls.json'), JSON.stringify(report, null, 2) + '\n', { flag: 'wx' });
console.log(JSON.stringify(report));
