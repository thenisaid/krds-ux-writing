// Verification only: immutable color interpolation cases from the original Chart.js dependency.
const fs = require('node:fs'), path = require('node:path'), cp = require('node:child_process');
const directory = __dirname, output = path.join(directory, 'original', 'radar-color-cases.json');
const cli = '/Users/7457948/.claude/skills/gstack/browse/dist/browse';
const env = {...process.env, BROWSE_PORT: '54321', BROWSE_STATE_FILE: path.join(directory, 'browse.json')};
function browser(...args) {const p=cp.spawnSync(cli,args,{env,encoding:'utf8',timeout:45000,maxBuffer:4*1024*1024});if(p.status!==0)throw Error(p.stderr||p.stdout);return p.stdout;}
(async()=>{
  if(fs.existsSync(output)){console.log('REUSED='+output);return;}
  const fixture='http://127.0.0.1:8437';
  await fetch(fixture+'/_fixture/config',{method:'POST',body:JSON.stringify({mode:'original',graphSource:true,graphLayoutSeed:true})});
  browser('goto','about:blank');browser('goto',fixture+'/fixture/term-graph.html');
  const script=path.join(directory,'radar-color-current.js');
  fs.writeFileSync(script,`(()=>{const cases=[],color=Chart.helpers.color,rgba=c=>{const v=c._rgb;return [v.r,v.g,v.b,v.a]};for(const base of ['#3b82f6','#f59e0b','#10b981'])for(const alpha of ['', '25'])for(const show of [false,true])for(const factor of [0,0.001,0.016,0.1,0.5,0.85,0.9995,1]){const a=color(show?'transparent':base+alpha),b=color(show?base+alpha:'transparent'),from=rgba(a),to=rgba(b),result=rgba(b.mix(a,factor));cases.push({from,to,factor,result});}return cases})()`);
  const result=JSON.parse(browser('eval',script));fs.writeFileSync(output,JSON.stringify(result,null,2)+'\n');
  console.log('SAVED='+output);console.log('CASES='+result.length);console.log('GSTACK_STEP_OK');
})().catch(error=>{console.error(error);process.exitCode=1});
