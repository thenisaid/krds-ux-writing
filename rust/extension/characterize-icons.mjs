// Characterization only; executing the original generator's file writes is excluded.
import fs from 'node:fs';
const dir='rust/extension/characterization/icons';fs.mkdirSync(dir,{recursive:true});
const original=fs.readFileSync('krds-extension/generate-icons.js','utf8').split('const outDir =')[0];
fs.writeFileSync(dir+'/reference.cjs',original+'\nexports.characterize = function characterize(input) { const a=JSON.parse(input); return JSON.stringify(createPNG(a.size).toString("base64")); };\n');
fs.writeFileSync(dir+'/index.ts',"import original from './reference.cjs';\nexport function characterize(input: string): string { return original.characterize(input); }\n");
fs.writeFileSync(dir+'/inputs.jsonl',[0,1,2,3,16,48,128].map(size=>JSON.stringify({fn:'characterize',args:[JSON.stringify({size})]})).join('\n')+'\n');
