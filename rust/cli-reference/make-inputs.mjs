import fs from 'node:fs';
const recording=JSON.parse(fs.readFileSync(new URL('../cli/fixtures/cli-cases.json',import.meta.url),'utf8'));
fs.writeFileSync(new URL('inputs.jsonl',import.meta.url),recording.cases.map(({args,cwd,stdinBase64})=>JSON.stringify({fn:'runCli',args:[{args,cwd,stdinBase64}]})).join('\n')+'\n');
console.log(recording.cases.length+' original process adapter inputs');
