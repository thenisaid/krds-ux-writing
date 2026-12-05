// Verification only: collect current gates, exact browser comparisons and consumed input hashes.
const fs = require('node:fs'), path = require('node:path'), crypto = require('node:crypto'), assert = require('node:assert/strict');
const {compare} = require('./browser/pixel-diff.cjs');
const directory = __dirname, browser = path.join(directory, 'browser');
const read = file => JSON.parse(fs.readFileSync(file));
const hash = file => crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
const evidence = [];
function artifact(file) {
  evidence.push({file: path.relative(directory, file), sha256: hash(file)});
  return file;
}
const proofs = [];
for (const [unit, expected] of [['functional', 322], ['utf16', 33], ['native', 657], ['graph-boundary', 46]]) {
  const file = path.join(directory, unit + '-gate-handoff.json'), gate = read(file);
  const cases = path.join(directory, '../tooling', unit + '-rs', 'cases.jsonl');
  const count = fs.readFileSync(cases, 'utf8').trim().split('\n').length;
  assert.equal(gate.passed, true); assert.equal(count, expected);
  assert.equal(gate.checks.find(check => check.name === 'behavior').detail, expected + '/' + expected + ' recorded cases match');
  proofs.push({unit, cases: count, passed: true, casesSha256: hash(cases), gateSha256: hash(file)});
}
const radar = [];
for (const [name, expected, snapshots, picture] of [
  ['radar-interactions-diff.json', 5, 'radar-interactions', 'radar-'],
  ['radar-pointer-boundaries-diff.json', 42, 'radar-pointer-boundaries', 'radar-pointer-'],
  ['radar-pointer-coalesced-diff.json', 7, 'radar-pointer-coalesced', 'radar-pointer-coalesced-'],
]) {
  const states = read(path.join(browser, name)); assert.equal(states.length, expected);
  const original = read(artifact(path.join(browser, 'original', snapshots + '.json')));
  const rust = read(artifact(path.join(browser, 'rust', snapshots + '.json')));
  assert.equal(original.length, expected); assert.equal(rust.length, expected);
  for (const [index, state] of states.entries()) {
    assert.equal(JSON.stringify(original[index]), JSON.stringify(rust[index]));
    assert.equal(state.name, original[index].name);
    const pixels = compare(
      artifact(path.join(browser, 'screenshots', 'original-' + picture + state.name + '.png')),
      artifact(path.join(browser, 'screenshots', 'rust-' + picture + state.name + '.png')),
    );
    assert.deepEqual(pixels, state.pixels);
  }
  assert(states.every(state => state.statePassed && state.pixels.passed && state.pixels.changed === 0));
  radar.push({file: name, states: states.length, pixels: states.reduce((total, state) => total + state.pixels.pixels, 0), changed: 0, passed: true});
}
const graph = read(path.join(browser, 'pixel-diff-final.json'));
for (const [name, state] of Object.entries(graph)) {
  assert.deepEqual(state.full, compare(
    artifact(path.join(browser, 'screenshots', 'original-' + name + '.png')),
    artifact(path.join(browser, 'screenshots', 'rust-' + name + '.png')),
  ));
}
assert(Object.values(graph).every(state => state.full.passed && state.full.changed === 0));
const shadow = read(path.join(directory, 'shadow-replay-completion.json'));
assert(shadow.every(unit => unit.passed && unit.mismatches === 0));
const source = read(path.join(directory, 'source-check-handoff.json')); assert(source.passed);
for (const file of source.runtime) {
  assert.equal(hash(path.resolve(directory, '../../..', file.file)), file.sha256);
}
const direct = fs.readFileSync(path.join(browser, 'rust-direct-completion.log'), 'utf8').split('\n').flatMap(line => {
  try {const result = JSON.parse(line); return result.name && typeof result.passed === 'boolean' ? [result] : [];} catch {return [];}
});
assert.equal(direct.length, 33);
for (const state of direct) {
  const original = read(artifact(path.join(browser, 'original', state.name + '.json')));
  const rust = read(artifact(path.join(browser, 'rust', state.name + '.json')));
  assert.equal(original.length, state.states); assert.equal(rust.length, state.states);
  assert.equal(JSON.stringify(original) === JSON.stringify(rust), state.passed);
}
const qualification = read(path.join(browser, 'index-scroll-timing-qualification.json'));
assert(qualification.settledPassed && qualification.scrollHandlerPassed);
const timing = [
  ['original', '1'], ['original', '2'], ['rust', '1'],
].map(([mode, round]) => read(artifact(path.join(browser, mode, 'index-scroll-timing-' + round + '.json'))));
assert.deepEqual(qualification.original30ms, timing.slice(0, 2).map(value => value.states[2]));
assert.deepEqual(qualification.rust30ms, timing[2].states[2]);
for (const [index, value] of timing.entries()) {
  const {scrollY, gnb, focus, status, inputTop} = value.states[3];
  assert.deepEqual(qualification.settled[index], {scrollY, gnb, focus, status, inputTop});
  assert.deepEqual(qualification.settled[index], qualification.settled[0]);
  assert.deepEqual(value.errors, []);
}
const binaries = ['wasm-harness/target/wasm32-unknown-unknown/release/common_dom_characterization.wasm', 'wasm-harness/target/wasm32-unknown-unknown/release/krds_web_common.wasm', 'wasm-harness/pkg/common_dom_characterization.js', 'wasm-harness/pkg/common_dom_characterization_bg.wasm'].map(file => ({file, sha256: hash(path.join(directory, file))}));
const report = {
  proofs,
  proofCases: proofs.reduce((total, unit) => total + unit.cases, 0),
  shadow,
  radar,
  radarStates: radar.reduce((total, unit) => total + unit.states, 0),
  radarPixels: radar.reduce((total, unit) => total + unit.pixels, 0),
  graph,
  strictDirectSweep: {scenarios: direct.length, passed: direct.filter(state => state.passed).length, states: direct.reduce((total, state) => total + state.states, 0), failures: direct.filter(state => !state.passed)},
  qualification,
  sourceCheckSha256: hash(path.join(directory, 'source-check-handoff.json')),
  binaries,
  evidence,
  gatedProofsPassed: true,
  deterministicPixelComparisonsPassed: true,
  status: 'completed with the retained native smooth-scroll timing qualification',
};
const output = path.join(directory, 'verification-handoff.json'); fs.writeFileSync(output, JSON.stringify(report, null, 2) + '\n');
console.log(JSON.stringify({output, proofCases: report.proofCases, radarStates: report.radarStates, radarPixels: report.radarPixels, strictDirectSweep: report.strictDirectSweep, status: report.status}));
