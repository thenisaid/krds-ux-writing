// Verification only: record the exact source/build inputs consumed by the common UI checks.
const fs = require('node:fs'), path = require('node:path'), cp = require('node:child_process'), crypto = require('node:crypto');
const root = path.resolve(__dirname, '../../..'), directory = path.resolve(__dirname, '..');
const base = 'ba286e065f7cb1f27019db3e1518466ac60fe2b0';
const external = ['shared/nav.js', 'shared/base-path.js', 'shared/nav-definition.js', 'shared/drawer.js', 'shared/prompt-copy.js', 'script.js', 'archive.js', 'dictionary/dict.js', 'dictionary/full.js'];
const native = ['scripts/sync-site-nav.js', 'scripts/sync-prompts.js'];
const html = ['index.html', 'archive.html', 'before-after.html', 'prompt-library.html', 'demo-slides.html', 'sema_p1.html', 'sema_p2.html', 'sema_p3.html', 'sema_p4.html', 'krds-guide-intro.html', 'term-graph.html', 'ontology-query.html', 'dictionary/index.html', 'dictionary/full.html'];
const sha = bytes => crypto.createHash('sha256').update(bytes).digest('hex');
function command(file, args) { return cp.execFileSync(file, args, {cwd: root, encoding: 'utf8', maxBuffer: 8 * 1024 * 1024}).trim(); }
function files(where, predicate) {
  const result = [];
  for (const item of fs.readdirSync(where, {withFileTypes: true})) {
    const target = path.join(where, item.name);
    if (item.isDirectory()) result.push(...files(target, predicate));
    else if (predicate(target)) result.push(target);
  }
  return result.sort();
}
const original = [...external, ...native, ...html].map(file => {
  const bytes = fs.readFileSync(path.join(root, file));
  const original = cp.execFileSync('git', ['show', base + ':' + file], {cwd: root, maxBuffer: 8 * 1024 * 1024});
  return {file, sha256: sha(bytes), baseSha256: sha(original), passed: bytes.equals(original)};
});
const trackedDom = command('git', ['ls-files', '--', '*.html', '*.css']).split('\n').filter(file => file && !file.startsWith('rust/'));
const changedDom = command('git', ['diff', '--name-only', base, '--', ...trackedDom]).split('\n').filter(Boolean);
const runtime = [...files(path.join(directory, 'src'), file => file.endsWith('.rs')), ...files(path.join(directory, 'assets'), file => /\.(json|txt)$/.test(file)), ...files(path.join(directory, 'tooling/native/src'), file => file.endsWith('.rs')), path.join(directory, 'Cargo.toml'), path.join(directory, 'Cargo.lock')];
const forbidden = /(?:\beval\s*\(|Function::new|new_with_args|inline_js\s*=|#\[wasm_bindgen\(start\)\]|\b(?:todo|unimplemented|panic)!)/;
const violations = runtime.filter(file => file.endsWith('.rs')).flatMap(file => fs.readFileSync(file, 'utf8').split('\n').flatMap((line, index) => forbidden.test(line) ? [{file: path.relative(root, file), line: index + 1, source: line}] : []));
const immutablePointer = JSON.parse(fs.readFileSync(path.join(directory, 'characterization/browser/radar-pointer-original-sha256.json')));
const pointerSnapshots = Object.entries(immutablePointer).map(([file, expected]) => {
  const actual = sha(fs.readFileSync(path.join(directory, 'characterization/browser', file)));
  return {file, expected, actual, passed: actual === expected};
});
const report = {
  base,
  original,
  trackedHtmlCss: trackedDom.length,
  changedHtmlCss: changedDom,
  runtime: runtime.map(file => ({file: path.relative(root, file), bytes: fs.statSync(file).size, sha256: sha(fs.readFileSync(file))})),
  violations,
  toolchain: command('cargo', ['+1.99.1', '--version']),
  wasmBindgen: command('wasm-bindgen', ['--version']),
  rustAnything: command('rust-anything', ['--version']),
  pointerSnapshots,
  passed: original.every(item => item.passed) && changedDom.length === 0 && violations.length === 0 && pointerSnapshots.every(item => item.passed),
};
const output = path.join(__dirname, 'source-check-handoff.json');
fs.writeFileSync(output, JSON.stringify(report, null, 2) + '\n');
console.log(JSON.stringify({output, passed: report.passed, original: original.length, trackedHtmlCss: trackedDom.length, changedHtmlCss: changedDom, violations}));
if (!report.passed) process.exitCode = 1;
