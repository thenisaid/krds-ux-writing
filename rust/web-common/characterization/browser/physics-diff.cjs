// Verification only: compare actual original solver ticks to the production Rust solver.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const dir=__dirname,env={...process.env,BROWSE_PORT:'54321',BROWSE_STATE_FILE:path.join(dir,'browse.json')};
const baseline=JSON.parse(fs.readFileSync(path.join(dir,'original-physics-trace.json')));
const graph=JSON.parse(fs.readFileSync(path.join(dir,'../../assets/agency-graph-data.json')));
const inputs=baseline.trace.map(t=>({nodes:baseline.before.nodes,edges:graph.edges,iterations:t.iterations}));
const script=path.join(dir,'physics-current.js');
fs.writeFileSync(script,`(async()=>{const mod=await import('/_fixture/pkg/common_dom_characterization.js');await mod.default();const inputs=${JSON.stringify(inputs)};return inputs.map(input=>JSON.parse(mod.physicsFixture(JSON.stringify(input))));})()`);
const actual=path.join(dir,'rust-physics-trace.json');
const reload=cp.spawnSync('/Users/7457948/.claude/skills/gstack/browse/dist/browse',['reload'],{env,encoding:'utf8',timeout:45000});
if(reload.status!==0)throw Error(reload.stderr||reload.stdout);
const result=cp.spawnSync('/Users/7457948/.claude/skills/gstack/browse/dist/browse',['eval',script,'--out',actual,'--raw'],{env,encoding:'utf8',timeout:45000,maxBuffer:2*1024*1024});
if(result.status!==0)throw Error(result.stderr||result.stdout);
const values=JSON.parse(fs.readFileSync(actual)),report=[];
for(let i=0;i<values.length;i++){
 const diffs=[];let max=0,matched=0,total=0;
 for(let j=0;j<values[i].length;j++)for(const key of ['id','x','y','vx','vy','radius']){
  const a=baseline.trace[i].nodes[j][key],b=values[i][j][key];total++;if(Object.is(a,b))matched++;else{if(typeof a==='number')max=Math.max(max,Math.abs(a-b));if(diffs.length<8)diffs.push({index:j,key,original:a,rust:b});}
 }
 const item={iterations:inputs[i].iterations,matched,total,passed:matched===total,maxAbsoluteDifference:max,differences:diffs};report.push(item);console.log(JSON.stringify(item));
}
fs.writeFileSync(path.join(dir,'physics-diff.json'),JSON.stringify(report,null,2)+'\n');
if(report.some(r=>!r.passed))process.exitCode=1;
