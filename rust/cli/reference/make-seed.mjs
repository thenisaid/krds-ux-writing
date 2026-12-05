import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const fixtures=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../fixtures');
const root=path.join(fixtures,'input');
const recording=JSON.parse(fs.readFileSync(path.join(fixtures,'cli-cases.json'),'utf8'));
const seed=recording.filesBefore.map(([name,kind,target])=>kind==='file'?[name,kind,fs.readFileSync(path.join(root,name)).toString('base64')]:[name,kind,...(kind==='symlink'?[target]:[])]);
fs.writeFileSync(path.join(fixtures,'seed.json'),JSON.stringify(seed,null,2)+'\n');
