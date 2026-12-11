// Verification only: inspect native Canvas operations, without changing originals.
const fs = require('node:fs'), path = require('node:path'), cp = require('node:child_process');
const directory = __dirname, mode = process.argv[2] || 'original', value = Number(process.argv[3] || 7);
const paths = process.argv[4] === 'paths';
const env = {...process.env, BROWSE_PORT: process.env.COMMON_BROWSE_PORT || '54331', BROWSE_STATE_FILE: process.env.COMMON_BROWSE_STATE_FILE || path.join(directory, 'final-browse.json')};
const cli = '/Users/7457948/.claude/skills/gstack/browse/dist/browse', fixture = process.env.COMMON_FIXTURE_URL || 'http://127.0.0.1:8439';
const script = path.join(directory, 'radar-draw-current.js');
const output = path.join(directory, mode, `radar-${paths ? 'paths' : 'draw'}-${value}.json`);
function browser(...args) {const p = cp.spawnSync(cli, args, {env, encoding: 'utf8', timeout: 45000, maxBuffer: 4 * 1024 * 1024}); if (p.status) throw Error(p.stderr || p.stdout); return p.stdout;}
function evaluate(code) {fs.writeFileSync(script, code); return JSON.parse(browser('eval', script));}
(async () => {
  if (mode === 'original' && fs.existsSync(output)) {console.log('REUSED=' + output); return;}
  const data = JSON.parse(fs.readFileSync(path.join(directory, '../../assets/agency-graph-data.json')));
  for (const agency of ['jeongbu24', 'hometax', 'efamily']) for (const key of Object.keys(data.behavior[agency].radar)) data.behavior[agency].radar[key] = value;
  await fetch(fixture + '/_fixture/config', {method: 'POST', body: JSON.stringify({mode, graphSource: true, graphLayoutSeed: true, graphData: data})});
  browser('viewport', '1280x800'); browser('goto', 'about:blank'); browser('goto', fixture + '/fixture/term-graph.html');
  evaluate(`(async()=>{for(let i=0;${mode === 'rust' ? '!window.__fixtureRustReady' : 'false'}&&i<100;i++)await new Promise(r=>setTimeout(r,30));if(window.__fixtureConfig.mode!==${JSON.stringify(mode)}||(${mode === 'rust'}&&!window.__fixtureRustReady))throw Error('Implementation did not initialize');await new Promise(r=>setTimeout(r,1800));document.querySelectorAll('.vtab')[2].click();await new Promise(r=>setTimeout(r,1200));window.__drawCalls=[];for(const name of ${JSON.stringify(paths ? ['beginPath', 'moveTo', 'lineTo', 'arc', 'closePath', 'stroke', 'fill'] : ['arc', 'closePath', 'stroke', 'fill'])}){const native=CanvasRenderingContext2D.prototype[name];CanvasRenderingContext2D.prototype[name]=function(...args){if(this.canvas.id==='radarChart')window.__drawCalls.push({name,args,fill:this.fillStyle,stroke:this.strokeStyle,width:this.lineWidth});return native.apply(this,args);};} ${paths ? "for(const name of ['moveTo','lineTo','closePath']){const native=Path2D.prototype[name];Path2D.prototype[name]=function(...args){window.__drawCalls.push({name:'path.'+name,args});return native.apply(this,args)}}" : ''}return true})()`);
  const layout = JSON.parse(fs.readFileSync(path.join(directory, 'original/radar-layout.json')));
  const x = layout.scale.x, y = layout.scale.y - layout.scale.radius * value / 10, legend = layout.legend.hitBoxes[1];
  const results = [];
  for (const [name, action] of [['initial', ''], ['hover', `const c=document.getElementById('radarChart'),r=c.getBoundingClientRect();c.dispatchEvent(new MouseEvent('mousemove',{clientX:r.left+${x},clientY:r.top+${y},bubbles:true}));`], ['hidden', `const c=document.getElementById('radarChart'),r=c.getBoundingClientRect();c.dispatchEvent(new MouseEvent('click',{clientX:r.left+${legend.left + 5},clientY:r.top+${legend.top + 5},bubbles:true}));`]]) {
    const result = evaluate(`(async()=>{{${action}}await new Promise(r=>setTimeout(r,850));window.__drawCalls=[];${mode === 'original' ? (paths ? 'for(const i of [0,1,2])radarChart.getDatasetMeta(i).dataset._path=undefined;radarChart.draw();' : 'radarChart.draw();') : "window.dispatchEvent(new Event('resize'));"}return {calls:window.__drawCalls,errors:window.__errors${mode === 'original' ? ",points:[0,1,2].map(i=>({visible:radarChart.getDatasetMeta(i).visible,points:radarChart.getDatasetMeta(i).data.map(p=>({x:p.x,y:p.y,active:p.active,radius:p.options.radius,borderWidth:p.options.borderWidth,backgroundColor:p.options.backgroundColor,borderColor:p.options.borderColor}))}))" : ''}}})()`);
    results.push({name, ...result});
  }
  fs.writeFileSync(output, JSON.stringify(results, null, 2) + '\n');
  console.log('SAVED=' + output); console.log('GSTACK_STEP_OK');
})().catch(error => {console.error(error); process.exitCode = 1;});
