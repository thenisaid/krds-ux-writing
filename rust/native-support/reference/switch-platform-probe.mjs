// Read-only original-source characterization in a private materialized view.
// It never replaces the immutable Mac recordings or supplies test expectations.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import { dirname, join, resolve, sep } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { fixtureRoot, installFiles, envSnapshot } from './common.js';

const reference = dirname(fileURLToPath(import.meta.url));
const workspace = resolve(reference, '../../..');
assert.ok(process.platform !== 'darwin' || workspace !== '/Users/7457948/orca/workspaces/KRDS/rust-service-migration', 'The live Mac workspace is never a process fixture');
const [nativeArgument, reportArgument] = process.argv.slice(2);
assert.ok(nativeArgument && reportArgument, 'native executable and new report path required');
const native = resolve(nativeArgument);
const reportPath = resolve(reportArgument);
assert.ok(!fs.existsSync(reportPath), 'existing evidence is never overwritten');
const recordsPath = join(reference, '../proof/switch-rs/cases.jsonl');
const originalPath = join(reference, 'original/scripts/switch-ai-mode.sh');
const inputPaths = [recordsPath, originalPath, join(reference, 'api-switch.js'), join(reference, 'common.js'), native];
const seal = path => ({ path, bytes: fs.statSync(path).size, sha256: createHash('sha256').update(fs.readFileSync(path)).digest('hex') });
const before = inputPaths.map(seal);
const records = fs.readFileSync(recordsPath, 'utf8').trimEnd().split('\n').map(line => JSON.parse(line));

function differences(expected, actual, path = '') {
  if (Object.is(expected, actual)) return [];
  if (!expected || !actual || typeof expected !== 'object' || typeof actual !== 'object' || Array.isArray(expected) !== Array.isArray(actual)) return [{ path, expected, actual }];
  const keys = [...new Set([...Object.keys(expected), ...Object.keys(actual)])];
  return keys.flatMap(key => differences(expected[key], actual[key], `${path}/${key.replaceAll('~', '~0').replaceAll('/', '~1')}`));
}

function execute(input, program) {
  const root = fixtureRoot(input);
  for (const [name, entry] of Object.entries(input.files || {})) {
    assert.ok(resolve(root, name).startsWith(root + sep), 'file stays in the private fixture');
    if (entry.type === 'symlink') assert.ok(resolve(dirname(join(root, name)), entry.target).startsWith(root + sep), 'symlink stays in the private fixture');
  }
  installFiles(root, input.files);
  const script = join(root, 'scripts/switch-ai-mode.sh');
  fs.copyFileSync(originalPath, script);
  const steps = [];
  for (const args of input.steps) {
    const command = program === 'original' ? 'bash' : native;
    const argv = program === 'original' ? [script, ...args] : ['--root', root, 'switch-ai-mode', ...args];
    const result = spawnSync(command, argv, { cwd: root, maxBuffer: 16 * 1024 * 1024, timeout: 5000 });
    const files = envSnapshot(root);
    const raw = { stdoutBase64: result.stdout?.toString('base64') ?? null, stderrBase64: result.stderr?.toString('base64') ?? null,
      status: result.status, signal: result.signal,
      error: result.error ? { message: result.error.message, code: result.error.code, errno: result.error.errno, syscall: result.error.syscall } : null, files };
    assert.ok(!result.error || result.error.code === 'E2BIG', `unexpected process failure: ${result.error?.message}`);
    const wire = result.error ? { launchErrorCode: result.error.code, files } : { stdout: result.stdout.toString('utf8'), stderr: result.stderr.toString('utf8'), status: result.status, files };
    steps.push({ raw, wire });
  }
  return steps;
}

const cases = [];
for (const record of records) {
  const input = record.args[0];
  const original = execute(input, 'original');
  const repeated = execute(input, 'original');
  const rust = execute(input, 'rust');
  const originalDifferences = differences(original.map(step => step.wire), repeated.map(step => step.wire));
  const nativeDifferences = differences(original.map(step => step.wire), rust.map(step => step.wire));
  // Preserve raw byte channels independently of the original UTF-8 facade.
  const nativeByteDifferences = differences(original.map(step => [step.raw.stdoutBase64, step.raw.stderrBase64]), rust.map(step => [step.raw.stdoutBase64, step.raw.stderrBase64]));
  const historicalDifferences = record.error ? [] : differences(record.ok, original.map(step => step.wire));
  cases.push({ id: input.id, original, repeated, rust, originalDifferences, nativeDifferences, nativeByteDifferences, historicalDifferences, historicalError: record.error ?? null });
}
const after = inputPaths.map(seal);
assert.deepEqual(after, before, 'original, records, snapshot source and native executable remain unchanged');
const report = { schema: 'krds/original-switch-platform-characterization@1', complete: true, platform: process.platform,
  node: process.version, sourceInputs: before, sourceInputsAfter: after, inputsUnchanged: true, total: cases.length,
  originalRepeatMatches: cases.every(test => test.originalDifferences.length === 0),
  nativeMatches: cases.every(test => test.nativeDifferences.length === 0 && test.nativeByteDifferences.length === 0),
  historicalPlatformDifferences: cases.filter(test => test.historicalDifferences.length > 0).map(test => test.id), cases,
  qualification: 'Actual original Bash twice and actual native CLI at the same private cwd; raw streams and OS file modes retained. E2BIG is compared at its unchanged process-launch code boundary; full launcher-specific messages remain in raw observations. This is diagnostic evidence, never an edited expectation or a passing replacement gate.' };
fs.mkdirSync(dirname(reportPath), { recursive: true });
fs.writeFileSync(reportPath, JSON.stringify(report, null, 2) + '\n', { flag: 'wx' });
console.log(JSON.stringify({ complete: report.complete, platform: report.platform, total: report.total,
  originalRepeatMatches: report.originalRepeatMatches, nativeMatches: report.nativeMatches,
  historicalPlatformDifferences: report.historicalPlatformDifferences,
  nativeDifferenceCases: cases.filter(test => test.nativeDifferences.length || test.nativeByteDifferences.length).map(test => test.id) }));
