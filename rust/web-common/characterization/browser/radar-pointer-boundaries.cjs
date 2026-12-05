// Verification only: characterize pointer/touch/tied radar points before changing Rust.
const fs = require('node:fs');
const path = require('node:path');
const cp = require('node:child_process');
const {compare} = require('./pixel-diff.cjs');
const directory = __dirname;
const mode = process.argv[2] || 'original';
const coalesced = process.argv[3] === 'coalesced';
const basename = 'radar-pointer-' + (coalesced ? 'coalesced' : 'boundaries');
const picture = coalesced ? 'radar-pointer-coalesced-' : 'radar-pointer-';
const cli = '/Users/7457948/.claude/skills/gstack/browse/dist/browse';
const env = {...process.env, BROWSE_PORT: process.env.COMMON_BROWSE_PORT || '54321', BROWSE_STATE_FILE: process.env.COMMON_BROWSE_STATE_FILE || path.join(directory, 'browse.json')};
const fixture = process.env.COMMON_FIXTURE_URL || 'http://127.0.0.1:8437';
const script = path.join(directory, 'radar-pointer-current.js');
const layout = JSON.parse(fs.readFileSync(path.join(directory, 'original/radar-layout.json')));
const output = path.join(directory, mode, basename + '.json');
const observations = [];
const results = [];
function browser(...args) {
  const result = cp.spawnSync(cli, args, {env, encoding: 'utf8', timeout: 45000, maxBuffer: 4 * 1024 * 1024});
  if (result.status !== 0) throw Error(result.stderr || result.stdout);
  return result.stdout;
}
function evaluate(source) {
  fs.writeFileSync(script, source);
  return JSON.parse(browser('eval', script));
}
function state(name, action) {
  const result = evaluate(`(async()=>{{${action || ''}};await new Promise(r=>setTimeout(r,850));const c=document.getElementById('radarChart');return {errors:window.__errors,canvas:Object.fromEntries([...c.attributes].map(a=>[a.name,a.value])),focus:document.activeElement?.id||document.activeElement?.tagName,image:c.toDataURL()${mode === 'original' ? ',observation:{active:radarChart.getActiveElements().map(p=>({datasetIndex:p.datasetIndex,index:p.index})),tooltipActive:radarChart.tooltip.getActiveElements().map(p=>({datasetIndex:p.datasetIndex,index:p.index})),title:radarChart.tooltip.title,body:radarChart.tooltip.body,area:radarChart.chartArea,minPadding:radarChart._minPadding}' : ''}}})()`);
  const file = path.join(directory, 'screenshots', `${mode}-${picture}${name}.png`);
  fs.writeFileSync(file, Buffer.from(result.image.split(',')[1], 'base64'));
  delete result.image;
  if (result.observation) {observations.push({name, ...result.observation}); delete result.observation;}
  results.push({name, ...result});
  console.log('SAVED=' + file);
  console.log('CONSOLE_ERRORS=' + JSON.stringify(result.errors));
}
function mouse(type, x, y, extra = '') {
  return `const c=document.getElementById('radarChart'),r=c.getBoundingClientRect(),event=new MouseEvent(${JSON.stringify(type)},{clientX:r.left+${x},clientY:r.top+${y},bubbles:true});${extra}c.dispatchEvent(event);`;
}
function touch(type, x, y, empty = false) {
  return `const c=document.getElementById('radarChart'),r=c.getBoundingClientRect(),touch=new Touch({identifier:7,target:c,clientX:r.left+${x},clientY:r.top+${y}});c.dispatchEvent(new TouchEvent(${JSON.stringify(type)},{touches:${empty ? '[]' : '[touch]'},bubbles:true}));`;
}
async function load(value) {
  await fetch(fixture + '/_fixture/config', {method: 'POST', body: JSON.stringify({mode, graphSource: true, graphLayoutSeed: true, ...value})});
  browser('viewport', '1280x800');
  browser('goto', 'about:blank');
  browser('goto', fixture + '/fixture/term-graph.html');
  evaluate(`(async()=>{for(let i=0;${mode === 'rust' ? '!window.__fixtureRustReady' : 'false'}&&i<100;i++)await new Promise(r=>setTimeout(r,30));if(window.__fixtureConfig?.mode!==${JSON.stringify(mode)}||(${mode === 'rust'}&&!window.__fixtureRustReady))throw new Error('The requested browser implementation did not initialize');await new Promise(r=>setTimeout(r,1800));document.querySelectorAll('.vtab')[2].click();await new Promise(r=>setTimeout(r,1200));return true})()`);
}
async function run() {
  if (mode === 'original' && fs.existsSync(output)) {console.log('REUSED=' + output); return;}
  await load({});
  state('initial');
  if (coalesced) {
    const first = layout.points[0][0], second = layout.points[2][0];
    const batch = (...actions) => actions.map(action => `{${action}}`).join('');
    state('before', mouse('mousemove', first.x, first.y));
    state('same-type-last-outside', batch(mouse('mousemove', second.x, second.y), mouse('mousemove', 110, 40)));
    state('same-type-last-point', batch(mouse('mousemove', second.x, second.y), mouse('mousemove', first.x, first.y)));
    state('touch-type-last-outside', batch(touch('touchmove', second.x, second.y), touch('touchmove', 110, 40)));
    state('cross-type-order', batch(mouse('mousemove', second.x, second.y), mouse('mouseout', 0, 0), mouse('mousemove', first.x, first.y)));
    state('after', mouse('mousemove', first.x, first.y));
    return finish();
  }
  for (let agency = 0; agency < 3; agency++) {
    for (let axis = 0; axis < 5; axis++) {
      const point = layout.points[agency][axis];
      state(`point-${agency}-${axis}`, mouse('mousemove', point.x, point.y));
    }
  }
  const point = layout.points[0][0];
  state('rounded-inside', mouse('mousemove', point.x + 4.49, point.y));
  state('rounded-outside', mouse('mousemove', point.x + 4.51, point.y));
  state('point-before-outside', mouse('mousemove', point.x, point.y));
  state('outside-chart-area', mouse('mousemove', 110, 40));
  state('outside-canvas', mouse('mousemove', -12, -12));
  state('return-to-chart', mouse('mousemove', point.x, point.y));
  state('touch-start', touch('touchstart', layout.points[2][0].x, layout.points[2][0].y));
  state('touch-move', touch('touchmove', layout.points[2][1].x, layout.points[2][1].y));
  state('touch-empty', touch('touchmove', 0, 0, true));
  state('touch-end', touch('touchend', 0, 0, true));
  state('point-click', mouse('click', point.x, point.y));
  state('explicit-offset', mouse('mousemove', 0, 0, `Object.defineProperties(event,{offsetX:{value:${layout.points[2][4].x}},offsetY:{value:${layout.points[2][4].y}}});`));
  state('native-property', mouse('mousemove', 0, 0, `Object.defineProperties(event,{native:{value:false},x:{value:${point.x}},y:{value:${point.y}}});`));
  state('mouseout', mouse('mouseout', 0, 0));
  const data = JSON.parse(fs.readFileSync(path.join(directory, '../../assets/agency-graph-data.json')));
  for (const value of [7, 0]) {
    const tied = structuredClone(data);
    for (const agency of ['jeongbu24', 'hometax', 'efamily']) {
      for (const key of Object.keys(tied.behavior[agency].radar)) tied.behavior[agency].radar[key] = value;
    }
    await load({graphData: tied});
    const x = layout.scale.x, y = layout.scale.y - layout.scale.radius * value / 10;
    state(`tie-${value}-initial`);
    state(`tie-${value}-hover`, mouse('mousemove', x, y));
    state(`tie-${value}-touch`, touch('touchstart', x, y));
    const legend = layout.legend.hitBoxes[1];
    state(`tie-${value}-hidden`, mouse('click', legend.left + 5, legend.top + 5));
    state(`tie-${value}-visible-hover`, mouse('mousemove', x, y));
    state(`tie-${value}-out`, mouse('mouseout', 0, 0));
  }
  finish();
}
function finish() {
  fs.writeFileSync(output, JSON.stringify(results, null, 2) + '\n');
  if (mode === 'original') fs.writeFileSync(path.join(directory, 'original', coalesced ? 'radar-pointer-coalesced-observations.json' : 'radar-pointer-observations.json'), JSON.stringify(observations, null, 2) + '\n');
  console.log('GSTACK_STEP_OK');
  if (mode === 'rust') {
    const original = JSON.parse(fs.readFileSync(path.join(directory, 'original', basename + '.json')));
    const report = results.map((result, index) => ({name: result.name, statePassed: JSON.stringify(original[index]) === JSON.stringify(result), pixels: compare(path.join(directory, 'screenshots', `original-${picture}${result.name}.png`), path.join(directory, 'screenshots', `rust-${picture}${result.name}.png`))}));
    fs.writeFileSync(path.join(directory, basename + '-diff.json'), JSON.stringify(report, null, 2) + '\n');
    console.log(JSON.stringify(report));
    if (report.some(result => !result.statePassed || !result.pixels.passed)) process.exitCode = 1;
  }
}
run().catch(error => {console.error(error); process.exitCode = 1;});
