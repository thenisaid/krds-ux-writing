// Verification only: record fresh direct-action originals, preserving every prior snapshot.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const scenarios=require('./scenarios.cjs'),mode=process.argv[2]||'original';
const selected=scenarios.filter(s=>s.directActions&&!['graph-direct','base-path-utf16-direct'].includes(s.name));
fs.writeFileSync(path.join(__dirname,'direct-scenarios.json'),JSON.stringify(selected.map(({name,file,steps})=>({name,file,actions:steps.length})),null,2)+'\n');
const result=cp.spawnSync(process.execPath,[path.join(__dirname,'run.cjs'),mode,...selected.map(s=>s.name)],{stdio:'inherit'});
process.exitCode=result.status??1;
