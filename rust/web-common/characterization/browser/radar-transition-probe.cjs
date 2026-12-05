// Diagnostic only: observe the unchanged native chart's visibility animation.
const fs = require('node:fs'), path = require('node:path'), cp = require('node:child_process');
const directory = __dirname, fixture = process.env.COMMON_FIXTURE_URL || 'http://127.0.0.1:8437';
const cli = '/Users/7457948/.claude/skills/gstack/browse/dist/browse';
const env = {...process.env, BROWSE_PORT: '54321', BROWSE_STATE_FILE: path.join(directory, 'browse.json')};
const output = path.join(directory, 'original', 'radar-transition-probe.json');
function browser(...args) {
  const result = cp.spawnSync(cli, args, {env, encoding: 'utf8', timeout: 45000, maxBuffer: 4 * 1024 * 1024});
  if (result.status !== 0) throw Error(result.stderr || result.stdout);
  return result.stdout;
}
(async () => {
  if (fs.existsSync(output)) { console.log('REUSED=' + output); return; }
  const data = JSON.parse(fs.readFileSync(path.join(directory, '../../assets/agency-graph-data.json')));
  for (const key of ['jeongbu24', 'hometax', 'efamily']) for (const axis of Object.keys(data.behavior[key].radar)) data.behavior[key].radar[axis] = 7;
  await fetch(fixture + '/_fixture/config', {method: 'POST', body: JSON.stringify({mode: 'original', graphSource: true, graphLayoutSeed: true, graphData: data})});
  browser('viewport', '1280x800'); browser('goto', 'about:blank'); browser('goto', fixture + '/fixture/term-graph.html');
  const layout = JSON.parse(fs.readFileSync(path.join(directory, 'original/radar-layout.json')));
  const point = {x: layout.scale.x, y: layout.scale.y - 7 * (layout.scale.radius / 10)};
  const legend = layout.legend.hitBoxes[1];
  const source = `(async()=>{
    const sleep=ms=>new Promise(resolve=>setTimeout(resolve,ms));
    await sleep(1800);document.querySelectorAll('.vtab')[2].click();await sleep(1200);
    const c=document.getElementById('radarChart'),r=c.getBoundingClientRect();
    c.dispatchEvent(new MouseEvent('mousemove',{clientX:r.left+${point.x},clientY:r.top+${point.y},bubbles:true}));await sleep(850);
    const state=()=>({visible:radarChart.getDatasetMeta(1).visible,hidden:radarChart.getDatasetMeta(1).hidden,isVisible:radarChart.isDatasetVisible(1),active:radarChart._active.map(p=>[p.datasetIndex,p.index]),points:radarChart.getDatasetMeta(1).data.map(p=>({active:p.active,color:p.options.backgroundColor,border:p.options.borderColor,width:p.options.borderWidth})),line:{color:radarChart.getDatasetMeta(1).dataset.options.backgroundColor,border:radarChart.getDatasetMeta(1).dataset.options.borderColor},animation:Object.fromEntries(Object.entries(radarChart.getDatasetMeta(1).$animations||{}).map(([k,a])=>[k,{from:a._from,to:a._to,duration:a._duration,start:a._start,active:a._active,fn:String(a._fn)}]))});
    const result={before:state(),defaults:Chart.defaults.transitions.hide,hide:[],show:[],errors:window.__errors};
    for(const phase of ['hide','show']){const start=performance.now();c.dispatchEvent(new MouseEvent('click',{clientX:r.left+${legend.left+5},clientY:r.top+${legend.top+5},bubbles:true}));for(const at of [0,16,100,400,850,1100,1400]){await sleep(Math.max(0,at-(performance.now()-start)));result[phase].push({at,elapsed:performance.now()-start,state:state()});}}
    return result;
  })()`;
  const script = path.join(directory, 'radar-transition-current.js'); fs.writeFileSync(script, source);
  const result = JSON.parse(browser('eval', script));
  fs.writeFileSync(output, JSON.stringify(result, null, 2) + '\n');
  console.log('SAVED=' + output); console.log('CONSOLE_ERRORS=' + JSON.stringify(result.errors)); console.log('GSTACK_STEP_OK');
})().catch(error => {console.error(error); process.exitCode = 1;});
