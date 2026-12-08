// Invalid private anchors must refuse before a native callback can execute.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';

const options = {};
const names = ['--root', '--native', '--binding', '--out', '--host-reference', '--host-reference-sha256'];
for (let index = 2; index < process.argv.length; index += 2) {
  const name = process.argv[index], value = process.argv[index + 1];
  assert.ok(names.includes(name) && !(name in options) && value);
  options[name] = name === '--host-reference-sha256' ? value : path.resolve(value);
}
assert.equal(Object.keys(options).length, names.length);
const root = fs.realpathSync(options['--root']), out = options['--out'];
assert.ok(out.startsWith(path.join(root, 'rust/pipeline/evidence') + path.sep));
fs.mkdirSync(out);
const hash = raw => createHash('sha256').update(raw).digest('hex');
function read(filename) {
  const info = fs.lstatSync(filename);
  assert.ok(info.isFile() && info.nlink === 1);
  const raw = fs.readFileSync(filename);
  return { raw, seal: { path: path.relative(root, filename), bytes: raw.length,
    sha256: hash(raw), mode: info.mode & 0o7777 } };
}
function copy(source, destination) {
  const before = read(source);
  fs.mkdirSync(path.dirname(destination), { recursive: true });
  fs.copyFileSync(source, destination, fs.constants.COPYFILE_EXCL);
  fs.chmodSync(destination, before.seal.mode);
  assert.deepEqual(read(source), before);
  return read(destination).seal;
}
const anchorBefore = read(options['--host-reference']);
assert.equal(anchorBefore.seal.sha256, options['--host-reference-sha256']);
const original = JSON.parse(anchorBefore.raw);
assert.equal(original.passed, true);
assert.equal(original.records, 1376);
assert.equal(original.pairs.length, 688);
const manifest = JSON.parse(fs.readFileSync(path.join(root, 'rust/upstream-reference/fd64901/source-manifest.json')));
assert.equal(Object.keys(manifest.all_upstream_tracked_files).length, 232);
const originals = Object.entries(original.source_files);
assert.equal(originals.length, 232);
const last = originals.at(-1)[0];
const before = Object.fromEntries(originals.map(([relative, seal]) => [relative, read(path.resolve(root, seal.path)).seal]));
const launcherBefore = read(path.resolve(root, original.archived_original_Node_executable.path));
const actualNodeBefore = read(path.resolve(root, original.actual_Node_snapshot.path));
const controls = [];
for (const kind of ['anchor-bytes', 'actual-node-snapshot-bytes', 'launcher-bytes', 'launcher-mode', 'resealed-launcher-mode',
  'last-source-bytes', 'last-source-mode', 'callback-source-position', 'source-layout', 'incomplete-pair']) {
  const folder = path.join(out, kind);
  fs.mkdirSync(folder);
  const changed = structuredClone(original);
  let expectedError;
  if (kind === 'actual-node-snapshot-bytes' || kind.startsWith('launcher-') || kind === 'resealed-launcher-mode') {
    const field = kind === 'actual-node-snapshot-bytes' ? 'actual_Node_snapshot' : 'archived_original_Node_executable';
    const filename = path.join(folder, kind === 'actual-node-snapshot-bytes' ? 'actual-node-executable.asset' : 'original-node-executable.asset');
    copy(path.resolve(root, original[field].path), filename);
    if (kind === 'launcher-bytes' || kind === 'actual-node-snapshot-bytes') {
      fs.chmodSync(filename, 0o755);
      fs.appendFileSync(filename, Buffer.from([0]));
      fs.chmodSync(filename, original[field].mode);
    } else fs.chmodSync(filename, 0o755);
    changed[field].path = path.relative(root, filename);
    if (kind === 'resealed-launcher-mode') changed.archived_original_Node_executable = read(filename).seal;
    expectedError = kind === 'resealed-launcher-mode' ? 'bytes or mode differ from its archived snapshot' : 'bound byte/mode identity differs';
  } else if (['last-source-bytes', 'last-source-mode', 'callback-source-position', 'source-layout'].includes(kind)) {
    const fresh = path.join(folder, 'fresh-reference');
    changed.source_manifest = copy(path.resolve(root, original.source_manifest.path), path.join(fresh, 'source-manifest.json'));
    for (const [relative, seal] of originals) {
      changed.source_files[relative] = copy(path.resolve(root, seal.path), path.join(fresh, 'source', relative));
    }
    const selected = kind === 'callback-source-position' ? 'api/generate.js' : last;
    assert.ok(selected in changed.source_files);
    const filename = path.resolve(root, changed.source_files[selected].path);
    if (kind === 'last-source-bytes') fs.appendFileSync(filename, 'private invalid source byte\n');
    else if (kind === 'last-source-mode') fs.chmodSync(filename, before[selected].mode ^ 0o200);
    else if (kind === 'callback-source-position') {
      fs.writeFileSync(filename, Buffer.concat([Buffer.from('\n'), fs.readFileSync(filename)]));
    }
    if (kind === 'source-layout') changed.source_files[selected] = original.source_files[selected];
    else changed.source_files[selected] = read(filename).seal;
    expectedError = 'host original source or mode differs: ' + selected;
  } else if (kind === 'incomplete-pair') {
    changed.pairs.at(-1).equal = false;
    expectedError = 'incomplete or unqualified actual host original reference';
  } else expectedError = 'host anchor changed after its before-producer freeze';
  const anchor = path.join(folder, 'invalid-host-reference-anchor.json');
  fs.writeFileSync(anchor, kind === 'anchor-bytes' ? Buffer.concat([anchorBefore.raw, Buffer.from('\n')])
    : Buffer.from(JSON.stringify(changed, null, 2) + '\n'), { flag: 'wx', mode: 0o644 });
  const digest = kind === 'anchor-bytes' ? anchorBefore.seal.sha256 : read(anchor).seal.sha256;
  const destination = path.join(folder, 'refused');
  const command = [process.execPath, path.join(root, 'rust/upstream-qualification/verify-native-callbacks.mjs'),
    '--root', root, '--reference', path.join(root, 'rust/upstream-reference/fd64901'),
    '--native', options['--native'], '--binding', options['--binding'], '--out', destination,
    '--host-reference', anchor, '--host-reference-sha256', digest];
  const child = spawnSync(command[0], command.slice(1), { cwd: root, timeout: 20000, maxBuffer: 8 * 1024 * 1024 });
  for (const channel of ['stdout', 'stderr']) fs.writeFileSync(path.join(folder, channel + '.asset'),
    child[channel] ?? Buffer.alloc(0), { flag: 'wx', mode: 0o644 });
  assert.equal(child.error, undefined);
  assert.equal(child.status, 1);
  const refusal = JSON.parse(fs.readFileSync(path.join(destination, 'native-callback-audit-refusal.json')));
  assert.ok(refusal.error.message.includes(expectedError), refusal.error.message);
  assert.deepEqual(refusal.records_retained, []);
  assert.equal(fs.existsSync(path.join(destination, 'native-command-streams')), false);
  controls.push({ kind, command, exit_code: child.status, timed_out: false,
    expected_error: expectedError, actual_error: refusal.error.message,
    invalid_anchor: read(anchor).seal, stdout: read(path.join(folder, 'stdout.asset')).seal,
    stderr: read(path.join(folder, 'stderr.asset')).seal, native_callbacks_executed: 0, passed: true });
}
assert.deepEqual(read(options['--host-reference']), anchorBefore);
assert.deepEqual(read(path.resolve(root, original.archived_original_Node_executable.path)), launcherBefore);
assert.deepEqual(read(path.resolve(root, original.actual_Node_snapshot.path)), actualNodeBefore);
for (const [relative, seal] of originals) assert.deepEqual(read(path.resolve(root, seal.path)).seal, before[relative]);
const report = { schema: 'krds/actual-host-reference-drift-refusal-controls@1', passed: true,
  original_anchor: anchorBefore.seal, immutable_source_files: 232, controls,
  original_anchor_sources_and_archived_runtime_unchanged: true, native_callbacks_executed: 0 };
fs.writeFileSync(path.join(out, 'host-reference-controls.json'), JSON.stringify(report, null, 2) + '\n', { flag: 'wx', mode: 0o644 });
console.log(JSON.stringify({ passed: true, controls: controls.length, native_callbacks_executed: 0,
  report: read(path.join(out, 'host-reference-controls.json')).seal }));
