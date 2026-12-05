// Execute byte-identical original programs and the native adapters against the
// same owned paths. Compare bytes, exits and every file; no normalization.
import fs from 'node:fs';
import path from 'node:path';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
const repo = path.resolve(import.meta.dirname, '../../..');
const owned = path.resolve(import.meta.dirname, '../fixtures/real');
const root = path.join(owned, 'root');
const mode = process.argv[2] || 'record';
const casesPath = path.join(owned, 'process-cases.json');
const sourceCases = fs.readFileSync(path.join(repo, 'rust/tools-rs/cases.jsonl'), 'utf8').trim().split('\n').map(JSON.parse);
const initial = sourceCases.filter(c => c.args[0]?.tool && !c.args[0].fn).map((c, i) => ({name: `recorded-${i}`, input: c.args[0]}));
const csv = '단어_용어,이표기_오표기,대안어(안)\n귀하,,당신\n금일,,오늘\n';
const dictionary = JSON.stringify({entries: [{banned: '귀하'}]});
const lint = JSON.stringify({issues: [{severity: 'error', category: 'A', match: '귀하', line: 1, col: 1, suggestion: '당신'}], summary: {errors: 1, warnings: 0}, score: 90});
const extra = [
  {name: 'fetch-write-directory', input: {tool: 'fetch-mcst-terms', argv: ['--refresh'], download: {body: csv}, files: {'jargon-dictionary.json': dictionary}, dirs: ['research/raw/mcst-easy-terms.csv']}},
  {name: 'fetch-invalid-dictionary', input: {tool: 'fetch-mcst-terms', files: {'jargon-dictionary.json': '{', 'research/raw/mcst-easy-terms.csv': csv}}},
  {name: 'fetch-json-write-directory', input: {tool: 'fetch-mcst-terms', files: {'jargon-dictionary.json': dictionary, 'research/raw/mcst-easy-terms.csv': csv}, dirs: ['research/mcst-terms-candidates.json']}},
  {name: 'fetch-markdown-write-directory', input: {tool: 'fetch-mcst-terms', files: {'jargon-dictionary.json': dictionary, 'research/raw/mcst-easy-terms.csv': csv}, dirs: ['research/mcst-terms-candidates.md']}},
  {name: 'score-invalid-json', input: {tool: 'score-mcst-candidates', files: {'research/mcst-terms-candidates.json': '{'}}},
  {name: 'score-read-directory', input: {tool: 'score-mcst-candidates', dirs: ['research/mcst-terms-candidates.json']}},
  {name: 'lint-detail-parent-missing', input: {tool: 'lint-delta', argv: ['--pr', 'pr.json', '--new-file', '--md-out', 'missing/detail.md'], files: {'pr.json': lint}}},
  {name: 'lint-detail-append-binary', input: {tool: 'lint-delta', argv: ['--pr', 'pr.json', '--new-file', '--md-out', 'detail.md'], files: {'pr.json': lint, 'detail.md': {$bytes: Buffer.from([0xff, 0, 13, 10]).toString('base64')}}}},
];
function prepare(input) {
  fs.rmSync(root, {recursive: true, force: true});
  fs.mkdirSync(path.join(root, 'scripts'), {recursive: true});
  for (const name of ['lint-delta', 'fetch-mcst-terms', 'score-mcst-candidates', 'apply-mcst-approved']) {
    fs.copyFileSync(path.join(repo, 'scripts', `${name}.js`), path.join(root, 'scripts', `${name}.js`));
  }
  for (const name of input.dirs || []) fs.mkdirSync(path.join(root, name), {recursive: true});
  for (const [name, value] of Object.entries(input.files || {})) {
    assert.ok(!path.isAbsolute(name) && !name.split('/').includes('..'));
    const target = path.join(root, name);
    fs.mkdirSync(path.dirname(target), {recursive: true});
    fs.writeFileSync(target, value?.$bytes ? Buffer.from(value.$bytes, 'base64') : value);
  }
  fs.writeFileSync(path.join(owned, 'input.json'), JSON.stringify(input));
}
function files() {
  const result = {};
  const directories = [];
  function visit(folder) {
    for (const name of fs.readdirSync(folder).sort()) {
      const full = path.join(folder, name), relative = path.relative(root, full);
      if (relative === 'scripts') continue;
      if (fs.statSync(full).isDirectory()) { directories.push(relative); visit(full); }
      else result[relative] = fs.readFileSync(full).toString('base64');
    }
  }
  visit(root);
  return {files: result, directories};
}
function execute(item, native = false) {
  prepare(item.input);
  const result = native
    ? spawnSync(path.join(repo, 'rust/tools-core/target/debug/krds-tools-proof'), [], {cwd: root, input: JSON.stringify({...item.input, root}), timeout: 30000})
    : spawnSync(process.execPath, ['--require', path.join(import.meta.dirname, 'preload.cjs'), path.join(root, 'scripts', `${item.input.tool}.js`), ...(item.input.argv || [])], {cwd: root, env: {...process.env, KRDS_CHARACTERIZATION_INPUT: path.join(owned, 'input.json')}, timeout: 30000});
  assert.ifError(result.error);
  return {stdout: result.stdout.toString('base64'), stderr: result.stderr.toString('base64'), code: result.status, ...files()};
}
fs.mkdirSync(owned, {recursive: true});
if (mode === 'record') {
  const cases = [...initial, ...extra].map(item => {
    const expected = execute(item);
    assert.deepEqual(execute(item), expected, `${item.name}: original self replay`);
    return {...item, root, expected};
  });
  fs.writeFileSync(casesPath, JSON.stringify(cases, null, 2) + '\n');
  const hashes = Object.fromEntries(['lint-delta', 'fetch-mcst-terms', 'score-mcst-candidates', 'apply-mcst-approved'].map(name => [`scripts/${name}.js`, createHash('sha256').update(fs.readFileSync(path.join(repo, 'scripts', `${name}.js`))).digest('hex')]));
  fs.writeFileSync(path.join(owned, 'original-sha256.json'), JSON.stringify(hashes, null, 2) + '\n');
  console.log(JSON.stringify({recorded: cases.length, originalReplay: cases.length}));
} else {
  const cases = JSON.parse(fs.readFileSync(casesPath, 'utf8'));
  const failures = [];
  for (const item of cases) {
    const actual = execute(item, true);
    try { assert.deepEqual(actual, item.expected); }
    catch { failures.push({name: item.name, expected: item.expected, actual}); }
  }
  const report = {total: cases.length, passed: cases.length - failures.length, failed: failures.length, failures};
  fs.writeFileSync(path.join(owned, 'native-process-diff.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify({total: report.total, passed: report.passed, failed: report.failed, failures: failures.map(x => ({name: x.name, expected: Buffer.from(x.expected.stderr, 'base64').toString(), actual: Buffer.from(x.actual.stderr, 'base64').toString(), code: [x.expected.code, x.actual.code], filesEqual: JSON.stringify(x.expected.files) === JSON.stringify(x.actual.files)}))}, null, 2));
  process.exitCode = failures.length ? 1 : 0;
}
