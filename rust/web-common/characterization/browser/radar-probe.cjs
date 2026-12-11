// Verification only: original chart layout and real native legend/hover interactions.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const mode=process.argv[2]||'original',dir=__dirname,cli='/Users/7457948/.claude/skills/gstack/browse/dist/browse';
const env={...process.env,BROWSE_PORT:'54321',BROWSE_STATE_FILE:path.join(dir,'browse.json')};
function browser(...args){const p=cp.spawnSync(cli,args,{env,encoding:'utf8',timeout:45000,maxBuffer:10*1024*1024});if(p.status!==0)throw new Error(p.stderr||p.stdout||String(p.error));return p.stdout;}
(async()=>{
 const target=path.join(dir,mode,'radar-layout.json');if(mode==='original'&&fs.existsSync(target))throw new Error('Original radar layout is immutable');
 await fetch('http://127.0.0.1:8437/_fixture/config',{method:'POST',headers:{connection:'close'},body:JSON.stringify({mode,graphSource:true})});
 browser('viewport','1280x800');browser('goto','http://127.0.0.1:8437/fixture/term-graph.html');
 const script=path.join(dir,'radar-current.js');fs.writeFileSync(script,`(async()=>{for(let i=0;${mode==='rust'?'!window.__fixtureRustReady':'false'}&&i<100;i++)await new Promise(r=>setTimeout(r,30));await new Promise(r=>setTimeout(r,1800));document.querySelectorAll('.vtab')[2].click();await new Promise(r=>setTimeout(r,1200));return true;})()`);browser('eval',script);
 fs.writeFileSync(script,`(()=>{const chart=radarChart,c=document.getElementById('radarChart'),r=chart.scales.r;return {width:chart.width,height:chart.height,area:chart.chartArea,legend:{height:chart.legend.height,items:chart.legend.legendItems,hitBoxes:chart.legend.legendHitBoxes},scale:{x:r.xCenter,y:r.yCenter,radius:r.drawingArea,top:r.top,bottom:r.bottom,left:r.left,right:r.right,padding:r._padding,labels:r._pointLabels,items:r._pointLabelItems},datasets:chart.data.datasets,points:[0,1,2].map(i=>chart.getDatasetMeta(i).data.map(p=>({x:p.x,y:p.y}))),parent:{width:c.parentElement.clientWidth,height:c.parentElement.clientHeight,rect:c.parentElement.getBoundingClientRect().toJSON()},canvas:Object.fromEntries([...c.attributes].map(a=>[a.name,a.value])),errors:window.__errors};})()`);browser('eval',script,'--out',target,'--raw');
 console.log('RADAR_LAYOUT='+target);console.log('GSTACK_STEP_OK');
})().catch(error=>{console.error(error);process.exitCode=1;});
