// Original CLI process characterization; never imported by the Rust runtime.
import fs from 'node:fs';
import path from 'node:path';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {fileURLToPath} from 'node:url';
const here=path.dirname(fileURLToPath(import.meta.url));
const root=path.resolve(here,'../../..');
const fixtures=path.resolve(here,'../fixtures');
const inputRoot=path.join(fixtures,'input');
fs.mkdirSync(inputRoot,{recursive:true});
const write=(name,text)=>{const target=path.join(inputRoot,name);fs.mkdirSync(path.dirname(target),{recursive:true});fs.writeFileSync(target,text);};
write('one.txt','😀귀하의 신청이 접수되었습니다.\r\n');
write('clean.txt','신청이 접수되었습니다.\n');
write('warning.txt','※ 안내\n');write('empty.txt','');write('-q','귀하');write('--named.txt','귀하');
write('tree/가.txt','귀하\n');write('tree/나.md','※ 안내\n');write('tree/nested/읽기.md','오류가 발생했습니다.\n');
write('tree/alpha.txt','신청이 접수되었습니다.\n');write('tree/β.txt','COMING SOON\n');write('tree/😀.txt','😀귀하');
write('tree/.hidden','귀하');write('tree/invalid.txt',Buffer.from([0xe2,0x28,0xa1,0xf0,0x9f]));
write('tree/image.bin',Buffer.from([1,2,0,3]));write('tree/.git/ignored.txt','귀하');write('tree/node_modules/ignored.txt','귀하');
write('binary-only/a.bin',Buffer.alloc(16));
write('sample-1023.bin',Buffer.concat([Buffer.alloc(1023,0x61),Buffer.from([0]),Buffer.from('귀하')]));
write('sample-1024.bin',Buffer.concat([Buffer.alloc(1024,0x61),Buffer.from([0]),Buffer.from('귀하')]));
fs.mkdirSync(path.join(inputRoot,'empty-dir'),{recursive:true});
for(const [name,target] of [['tree/linked.txt','../clean.txt'],['tree/linked-dir','nested'],['tree/modules-link','node_modules']]) {
  const link=path.join(inputRoot,name);try{fs.lstatSync(link);}catch{fs.symlinkSync(target,link);}
}
const commands=[];
const add=(name,args=[],stdin='',isTTY=false)=>commands.push({name,args,stdinBase64:Buffer.from(stdin).toString('base64'),isTTY});
add('help',['--help']);add('short-help',['-h']);add('help-precedence',['--help','missing.txt']);
add('version-ignored',['--version'],'신청이 접수되었습니다.');add('version-empty',['--version']);
add('unknown-long-ignored',['--unknown'],'귀하');add('json-equals-ignored',['--json=true'],'귀하');
add('unknown-short-path',['-v']);add('short-named-file',['-q']);add('double-dash-file-filtered',['--','--named.txt'],'깨끗한 문구');
add('stdin-clean',[],'신청이 접수되었습니다.');add('stdin-issues',[],'😀귀하\r\n※ 안내 오류가 발생했습니다.');
add('stdin-json',['--json'],'😀귀하\r\n※ 안내 오류가 발생했습니다.');add('stdin-empty');add('stdin-blank',[],'  \r\n\t\uFEFF');
add('stdin-zero-width',[],'\u200B');add('stdin-invalid-utf8',[],Buffer.from([0xe2,0x28,0xa1,0xf0,0x9f]));
add('single-text',['one.txt']);add('single-json',['--json','one.txt']);add('single-clean',['clean.txt']);
add('single-warning',['warning.txt']);add('single-empty',['empty.txt']);add('single-invalid',['tree/invalid.txt']);
add('single-binary',['binary-only/a.bin']);add('binary-boundary-1023',['sample-1023.bin']);add('binary-boundary-1024',['--json','sample-1024.bin']);
add('multiple-text',['one.txt','clean.txt']);add('multiple-json',['--json','one.txt','clean.txt']);add('duplicate-input-shape',['--json','one.txt','one.txt']);
add('directory-text',['tree']);add('directory-json',['--json','tree']);add('directory-dedup',['--json','tree','tree/가.txt','tree']);
add('explicit-skipped-directory',['--json','tree/.git']);add('explicit-node-modules',['--json','tree/node_modules']);
add('empty-directory',['empty-dir']);add('binary-directory',['binary-only']);add('missing-file',['missing.txt']);
add('missing-after-valid',['one.txt','missing.txt']);add('missing-before-valid',['missing.txt','one.txt']);
add('dot-segments',['--json','tree/../one.txt']);add('absolute-path',['--json',path.join(inputRoot,'one.txt')]);
add('json-double',['--json','--json'],'귀하');
const snapshot=()=> {
  const output=[];
  const visit=dir=>{for(const entry of fs.readdirSync(dir,{withFileTypes:true}).sort((a,b)=>a.name.localeCompare(b.name))) {
    const file=path.join(dir,entry.name);const relative=path.relative(inputRoot,file);
    if(entry.isSymbolicLink())output.push([relative,'symlink',fs.readlinkSync(file)]);
    else if(entry.isDirectory()){output.push([relative,'directory']);visit(file);}
    else output.push([relative,'file',createHash('sha256').update(fs.readFileSync(file)).digest('hex')]);
  }};visit(inputRoot);return output;
};
const before=snapshot();
const results=[];
for(const item of commands) {
  const run=()=>spawnSync(process.execPath,[path.join(root,'bin/krds-lint'),...item.args],{cwd:inputRoot,input:Buffer.from(item.stdinBase64,'base64'),encoding:null,maxBuffer:32*1024*1024});
  const first=run(),second=run();
  if(first.error)throw first.error;if(second.error)throw second.error;
  if(first.status!==second.status||!first.stdout.equals(second.stdout)||!first.stderr.equals(second.stderr))throw new Error('Unstable original: '+item.name);
  results.push({...item,cwd:inputRoot,stdout:first.stdout.toString('utf8'),stderr:first.stderr.toString('utf8'),exitCode:first.status});
}
const after=snapshot();if(JSON.stringify(before)!==JSON.stringify(after))throw new Error('Original changed fixture files');
fs.writeFileSync(path.join(fixtures,'cli-cases.json'),JSON.stringify({schema:'krds-cli-characterization/1',original:'bin/krds-lint',originalSHA256:createHash('sha256').update(fs.readFileSync(path.join(root,'bin/krds-lint'))).digest('hex'),filesBefore:before,filesAfter:after,cases:results},null,2)+'\n');
console.log(results.length+' original CLI cases stable across two runs; no files changed');
