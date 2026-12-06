import fs from 'node:fs';
import crypto from 'node:crypto';
import assert from 'node:assert/strict';
import {runOriginal,program} from './reference.mjs';
fs.mkdirSync('rust/ci-shell-reference/original',{recursive:true});
const hashes={};
for(const name of ['krds-lint.yml','ux-lint.yml']) {
  const source=fs.readFileSync(`.github/workflows/${name}`);
  fs.writeFileSync(`rust/ci-shell-reference/original/${name}`,source);
  hashes[name]=crypto.createHash('sha256').update(source).digest('hex');
}
fs.writeFileSync('rust/ci-shell-reference/collect-step.sh',program('collect'));
const inputs=[];
for(const git_stdout of ['', 'a.md\nb.txt\nc.html\nx.rs\n', './TRD.md\nDESIGN.md\ndesign-guide.md\n./a.md\n', 'node_modules/a.md\nnode_modules-note.md\nfile.MD\n', '한국어 😀.md\nfile name.html\n---.txt\n', 'a.md\r\na.txt\n', 'no-newline.md']) {
  for(const git_status of [0,1]) inputs.push({tool:'collect',env:{GITHUB_EVENT_NAME:'pull_request',GITHUB_BASE_REF:'main'},git_stdout,git_status});
}
for(const target of ['a.md','./TRD.md','DESIGN.md','design-guide.md','././TRD.md','missing.html','한국어 😀.txt','file name.md','a.md\nb.html','--option.md']) {
  inputs.push({tool:'collect',env:{GITHUB_EVENT_NAME:'workflow_dispatch',TARGET_FILE:target}});
}
for(const find_stdout of ['', './a.md\n./sub/b.txt\n./c.html\n', './node_modules/a.md\n./.git/a.txt\n./x.git.md\n', './TRD.md\n./DESIGN.md\n./design-guide.md\n', './a.md\n\n./한국어 😀.html', './directory.md\n']) {
  for(const find_status of [0,1]) inputs.push({tool:'collect',env:{GITHUB_EVENT_NAME:'workflow_dispatch'},find_stdout,find_status});
}
for(const report of ['', '한국어 😀\n두 번째 줄', '-n','-e','-ne','-E','-n hi','\\t literal', '  preserved  ']) {
  for(const tool of ['summary','summary-manual']) inputs.push({tool,env:{LINT_MODE:'delta',LINT_REPORT:report,OUT_changed_files_file_count:'3',OUT_lint_new_errors:'2',OUT_lint_existing_errors:'4',OUT_lint_total_errors:'6',OUT_lint_total_warnings:'5',OUT_lint_fail_count:'1',OUT_lint_issue_files:'2'}});
}
inputs.push({tool:'summary',env:{}},{tool:'summary-manual',env:{}},{tool:'unknown'},null);
const records=[];
for(const input of inputs) {
  let record;
  try { const value=runOriginal(input); assert.deepEqual(value,runOriginal(input)); record={input,ok:true,value}; }
  catch(error) { assert.throws(()=>runOriginal(input),{name:error.name,message:error.message});record={input,ok:false,name:error.name,message:error.message}; }
  records.push(record);
}
fs.writeFileSync('rust/ci-shell-reference/original-cases.jsonl',records.map(value=>JSON.stringify(value)).join('\n')+'\n');
fs.writeFileSync('rust/ci-shell-reference/inputs.jsonl',inputs.map(input=>JSON.stringify({fn:'scenario',args:[input]})).join('\n')+'\n');
fs.writeFileSync('rust/ci-shell-reference/original.json',JSON.stringify({hashes,total:records.length,selfReplay:records.length,normalization:'none'},null,2)+'\n');
console.log(`Original workflow self-replay: ${records.length}/${records.length}`);
