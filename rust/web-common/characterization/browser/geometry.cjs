// Verification only: inspect the real graph renderer with a fixed clock and random seed.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const dir=__dirname,mode=process.argv[2]||'original',variant=process.argv[3]||'seeded';
const env={...process.env,BROWSE_PORT:'54321',BROWSE_STATE_FILE:path.join(dir,'browse.json')};
const cli='/Users/7457948/.claude/skills/gstack/browse/dist/browse';
function browser(...args){const p=cp.spawnSync(cli,args,{env,encoding:'utf8',timeout:45000,maxBuffer:12*1024*1024});if(p.status!==0)throw Error(p.stderr||p.stdout);return p.stdout;}
(async()=>{
 const target=path.join(dir,mode+'-geometry-'+variant+'.json');
 if(mode==='original'&&fs.existsSync(target)){console.log('REUSED='+target);return;}
 await fetch('http://127.0.0.1:8437/_fixture/config',{method:'POST',body:JSON.stringify({mode,graphSource:true,graphSeed:variant==='seeded',graphLayoutSeed:variant!=='seeded'})});
 browser('viewport','1280x800');browser('goto','http://127.0.0.1:8437/fixture/term-graph.html');
 const script=path.join(dir,'geometry-current.js');
 fs.writeFileSync(script,`(async()=>{for(let i=0;${mode==='rust'?'!window.__fixtureRustReady':'false'}&&i<100;i++)await new Promise(r=>setTimeout(r,30));await new Promise(r=>setTimeout(r,1700));document.querySelectorAll('.vtab')[2].click();await new Promise(r=>setTimeout(r,1100));const n=network;return {positions:n.getPositions(),scale:n.getScale(),view:n.getViewPosition(),errors:window.__errors,canvases:[...document.querySelectorAll('canvas')].map(c=>({id:c.id,attrs:Object.fromEntries([...c.attributes].map(a=>[a.name,a.value])),bounds:{width:c.clientWidth,height:c.clientHeight}})),original:${mode==='original'?`{fitTrace:window.__fitTrace,seed:n.getSeed(),iterations:n.physics.stabilizationIterations,timestep:n.physics.timestep,radii:Object.fromEntries(n.body.nodeIndices.map(id=>[id,n.body.nodes[id].shape.radius])),raw:Object.fromEntries(n.body.nodeIndices.map(id=>[id,{x:n.body.nodes[id].x,y:n.body.nodes[id].y}])),chart:radarChart?{width:radarChart.width,height:radarChart.height,chartArea:radarChart.chartArea,legend:radarChart.legend.legendHitBoxes,radar:{x:radarChart.scales.r.xCenter,y:radarChart.scales.r.yCenter,radius:radarChart.scales.r.drawingArea,top:radarChart.scales.r.top,bottom:radarChart.scales.r.bottom,left:radarChart.scales.r.left,right:radarChart.scales.r.right,labels:radarChart.scales.r._pointLabelItems}}:null}`:'null'}}})()`);
 browser('eval',script,'--out',target,'--raw');browser('screenshot','--viewport',path.join(dir,'screenshots',mode+'-graph-'+variant+'.png'));
 console.log('SAVED='+target);console.log('GSTACK_STEP_OK');
})().catch(e=>{console.error(e);process.exitCode=1});
