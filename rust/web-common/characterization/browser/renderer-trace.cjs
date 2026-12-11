// Verification only: immutable original canvas operations, with no product logic.
const fs = require('node:fs'), path = require('node:path'), cp = require('node:child_process');
const mode = process.argv[2] || 'original', dir = __dirname;
const target = path.join(dir, mode, 'renderer-operations.json');
const cli = '/Users/7457948/.claude/skills/gstack/browse/dist/browse';
const env = {...process.env, BROWSE_PORT:'54321', BROWSE_STATE_FILE:path.join(dir,'browse.json')};
function browser(...args) {
  const result = cp.spawnSync(cli, args, {env, encoding:'utf8', timeout:45000, maxBuffer:16*1024*1024});
  if (result.status !== 0) throw new Error(result.stderr || result.stdout || String(result.error));
  return result.stdout;
}
(async () => {
  if (mode === 'original' && fs.existsSync(target)) {console.log('REUSED=' + target); return;}
  await fetch('http://127.0.0.1:8437/_fixture/config', {method:'POST', body:JSON.stringify({mode,graphSource:true,graphLayoutSeed:true})});
  browser('viewport','1280x800'); browser('goto','http://127.0.0.1:8437/fixture/term-graph.html');
  const file = path.join(dir,'renderer-current.js');
  fs.writeFileSync(file, `(async () => {
    for (let i=0;${mode === 'rust' ? '!window.__fixtureRustReady' : 'false'} && i<100;i++) await new Promise(r=>setTimeout(r,30));
    await new Promise(r=>setTimeout(r,1800));
    document.querySelectorAll('.vtab')[2].click(); await new Promise(r=>setTimeout(r,1200));
    const output = {};
    const methods=['clearRect','beginPath','moveTo','lineTo','quadraticCurveTo','arc','rect','closePath','stroke','fill','strokeText','fillText','setTransform','translate','scale','save','restore','clip'];
    for (const canvas of document.querySelectorAll('canvas')) {
      const ctx=canvas.getContext('2d'), key=canvas.id||'graph', operations=[];
      output[key]=operations;
      for (const name of methods) {
        const native=ctx[name].bind(ctx);
        ctx[name]=function(...args) {
          if (name==='clearRect') operations.length=0;
          const op={name,args};
          if (['stroke','fill','strokeText','fillText'].includes(name)) Object.assign(op,{
            stroke:ctx.strokeStyle,fill:ctx.fillStyle,width:ctx.lineWidth,cap:ctx.lineCap,join:ctx.lineJoin,
            alpha:ctx.globalAlpha,font:ctx.font,baseline:ctx.textBaseline,align:ctx.textAlign,dash:ctx.getLineDash(),
            transform:[ctx.getTransform().a,ctx.getTransform().b,ctx.getTransform().c,ctx.getTransform().d,ctx.getTransform().e,ctx.getTransform().f]});
          operations.push(op); return native(...args);
        };
      }
    }
    network.selectNodes([]);
    ${mode === 'original' ? 'radarChart.draw();' : 'window.dispatchEvent(new Event("resize"));'}
    await new Promise(r=>setTimeout(r,180));
    const initial=JSON.parse(JSON.stringify(output));
    network.focus('term:113:가산세',{scale:2,animation:false}); network.selectNodes(['term:113:가산세']);
    await new Promise(r=>setTimeout(r,180));
    return {initial,selected:output,errors:window.__errors,
      native:${mode === 'original' ? `{edges:Object.fromEntries(Object.entries(network.body.edges).slice(0,3).map(([id,e])=>{const f=e.getFormattingValues();return [id,{color:f.color,opacity:f.opacity,width:f.width,inheritsColor:f.inheritsColor}]})),points:[0,1,2].map(i=>radarChart.getDatasetMeta(i).data.map(p=>({radius:p.options.radius,borderColor:p.options.borderColor,borderWidth:p.options.borderWidth,backgroundColor:p.options.backgroundColor})))}` : 'null'}};
  })()`);
  browser('eval',file,'--out',target,'--raw');
  console.log('SAVED='+target); console.log('GSTACK_STEP_OK');
})().catch(error=>{console.error(error);process.exitCode=1;});
