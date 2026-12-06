// Verification only: inspect original native hover styling, never edit a baseline.
const fs = require('node:fs'), path = require('node:path'), cp = require('node:child_process');
const directory = __dirname, mode = process.argv[2] || 'original';
const cli = '/Users/7457948/.claude/skills/gstack/browse/dist/browse';
const env = {...process.env, BROWSE_PORT: '54321', BROWSE_STATE_FILE: path.join(directory, 'browse.json')};
const script = path.join(directory, 'radar-hover-current.js');
function browser(...args) {
  const result = cp.spawnSync(cli, args, {env, encoding: 'utf8', timeout: 45000, maxBuffer: 4 * 1024 * 1024});
  if (result.status !== 0) throw Error(result.stderr || result.stdout);
  return result.stdout;
}
function evaluate(code) { fs.writeFileSync(script, code); return browser('eval', script); }
(async () => {
  const target = path.join(directory, mode, 'radar-hover-options.json');
  if (mode === 'original' && fs.existsSync(target)) { console.log('REUSED=' + target); return; }
  await fetch('http://127.0.0.1:8437/_fixture/config', {method: 'POST', body: JSON.stringify({mode, graphSource: true, graphLayoutSeed: true})});
  browser('viewport', '1280x800'); browser('goto', 'about:blank'); browser('goto', 'http://127.0.0.1:8437/fixture/term-graph.html');
  evaluate(`(async()=>{for(let i=0;${mode === 'rust' ? '!window.__fixtureRustReady' : 'false'}&&i<100;i++)await new Promise(r=>setTimeout(r,30));await new Promise(r=>setTimeout(r,1800));document.querySelectorAll('.vtab')[2].click();await new Promise(r=>setTimeout(r,1200));return true})()`);
  const point = JSON.parse(fs.readFileSync(path.join(directory, 'original/radar-layout.json'))).points[0][0];
  evaluate(`(async()=>{const c=document.getElementById('radarChart'),r=c.getBoundingClientRect();c.dispatchEvent(new MouseEvent('mousemove',{clientX:r.left+${point.x},clientY:r.top+${point.y},bubbles:true}));await new Promise(r=>setTimeout(r,850));return true})()`);
  if (mode === 'original') {
    fs.writeFileSync(script, `(()=>({tooltip:{x:radarChart.tooltip.x,y:radarChart.tooltip.y,width:radarChart.tooltip.width,height:radarChart.tooltip.height,caretX:radarChart.tooltip.caretX,caretY:radarChart.tooltip.caretY,xAlign:radarChart.tooltip.xAlign,yAlign:radarChart.tooltip.yAlign,title:radarChart.tooltip.title,body:radarChart.tooltip.body,labelColors:radarChart.tooltip.labelColors},points:[0,1,2].map(i=>radarChart.getDatasetMeta(i).data.map(p=>({x:p.x,y:p.y,active:p.active,options:Object.fromEntries(['radius','hitRadius','borderWidth','backgroundColor','borderColor','hoverBackgroundColor','hoverBorderColor'].map(k=>[k,p.options[k]]))}))),errors:window.__errors}))()`);
    browser('eval', script, '--out', target, '--raw');
  } else {
    fs.writeFileSync(script, `(()=>{const c=document.getElementById('radarChart'),trace=[];for(const name of ['width','height']){const d=Object.getOwnPropertyDescriptor(HTMLCanvasElement.prototype,name);Object.defineProperty(HTMLCanvasElement.prototype,name,{...d,set(value){if(this===c)trace.push({name,value,before:Object.fromEntries([...this.attributes].map(a=>[a.name,a.value]))});return d.set.call(this,value)}})}c.removeAttribute('width');c.removeAttribute('style');window.dispatchEvent(new Event('resize'));return {trace,canvas:Object.fromEntries([...c.attributes].map(a=>[a.name,a.value])),errors:window.__errors}})()`);
    browser('eval', script, '--out', target, '--raw');
  }
  console.log('SAVED=' + target); console.log('GSTACK_STEP_OK');
})().catch(error => { console.error(error); process.exitCode = 1; });
