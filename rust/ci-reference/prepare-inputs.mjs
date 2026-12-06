// Characterization inputs only. Every output comes from the unchanged CI code.
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const dir = path.dirname(fileURLToPath(import.meta.url));
const inputs = [];
const add = (input) => inputs.push({fn:'scenario',args:[input]});
const good = {issues:[],summary:{errors:0,warnings:0,total:0},score:100};
for (const env of [
  {}, {LINT_TOTAL_WARNINGS:'5',LINT_FILE_COUNT:'12'},
  {LINT_NEW_ERRORS:'3',LINT_EXISTING_ERRORS:'8',LINT_TOTAL_WARNINGS:'2',LINT_FAIL_COUNT:'1',LINT_FILE_COUNT:'4',LINT_REPORT:'한국어 😀\n | 파일 |'},
  {LINT_OUTCOME:'failure'}, {LINT_OUTCOME:'failure',LINT_NEW_ERRORS:'2'},
  {LINT_NEW_ERRORS:'NaN',LINT_EXISTING_ERRORS:'12px',LINT_FILE_COUNT:'-0'},
  {LINT_NEW_ERRORS:'0x10',LINT_TOTAL_WARNINGS:'  +3px',LINT_FILE_COUNT:'-9'},
  {LINT_NEW_ERRORS:'-1',LINT_FAIL_COUNT:'-1',LINT_REPORT:' \r\n '},
  {LINT_NEW_ERRORS:'1e22',LINT_EXISTING_ERRORS:'9'.repeat(400)},
  {LINT_NEW_ERRORS:null,LINT_TOTAL_WARNINGS:2},
  {LINT_REPORT:'a'.repeat(49999)+'😀x'},
  {LINT_REPORT:'a'.repeat(50000)},
  {LINT_REPORT:'가'.repeat(50001)},
  {LINT_REPORT:1},
]) add({tool:'comment',env});
for (const comments of [
  [],
  [{id:7,user:{type:'Bot'},body:'<!-- krds-lint-comment --> previous'}],
  [{id:1,user:{type:'User'},body:'<!-- krds-lint-comment -->'}, {id:2,user:{type:'Bot'},body:'unrelated'}, {id:3,user:{type:'Bot'},body:'<!-- krds-lint-comment -->'}, {id:4,user:{type:'Bot'},body:'<!-- krds-lint-comment -->'}],
  [{id:1,body:'no user'}],
  [{id:1,user:{type:'Bot'}}],
  [{id:1,user:{type:'Bot'},body:null}],
  {find:0},
]) add({tool:'comment',comments,context:{repo:{owner:'한국어',repo:'krds'},issue:{number:42}},env:{LINT_REPORT:'😀\n내용'}});
add({tool:'comment',context:{}});
for (const files of [
  {}, {'a.md':'안녕하세요.'}, {'a.md':'😀귀하.'},
  {'b.html':'<p>귀하</p>\r\n<p>제출하십시오</p>', 'a.txt':'체납액을 납부하십시오.'},
  {'node_modules/a.md':'귀하', '.git/a.md':'귀하', 'lint.html':'귀하', 'has-node_modules.md':'귀하', 'a.MD':'귀하', 'normal/a.md':'귀하'},
  {'가/😀.txt':'귀하.', 'z.md':'귀하.', 'a.md':'귀하.'},
  {'a.txt':{$bytes:Buffer.from([0xff,0,0xed,0xa0,0x80]).toString('base64')}},
  {'a.html':'<broken\n귀하'}, {'a.md':'귀하. '.repeat(11)},
  {'a.md':'귀하. '.repeat(51)},
]) add({tool:'manual',files,env:{GITHUB_OUTPUT:'outputs.txt'}});
for (const target of ['missing.md','dir','dir/a.md',' ./a.md ','','\u00a0a.md\ufeff']) {
  add({tool:'manual',files:{'a.md':'귀하.', 'dir/a.md':'귀하.'},env:{TARGET_FILE:target,GITHUB_OUTPUT:'out'}});
}
for (const input of [
  {list:null}, {list:''}, {list:'\n'}, {list:'a.md'}, {list:'a.md\n'},
  {list:'missing.md\n'}, {list:'a.md\n\nmissing.md\ndir\n',files:{'a.md':'귀하.','dir/a.md':'귀하.'}},
  {list:'a.md\n',files:{'a.md':'안녕하세요.'}},
  {list:'a.md\n',files:{'a.md':'귀하.'}},
  {list:'a.md\n',files:{'a.md':'귀하.'},baseRef:'origin/main',baseFiles:{'a.md':'귀하.'}},
  {list:'a.md\n',files:{'a.md':'귀하. 귀하.'},baseRef:'origin/main',baseFiles:{'a.md':'귀하.'}},
  {list:'new.md\n',files:{'new.md':'귀하.'},baseRef:'origin/main',baseFiles:{'old.md':'귀하.'},renames:{'new.md':'old.md'}},
  {list:'a.md\n',files:{'a.md':'귀하.'},baseRef:'origin/main',baseValid:false},
  {list:'a.md\n',files:{'a.md':'귀하.'},baseRef:'origin/main',baseFiles:{'a.md':'귀하.'},gitShowError:true},
  {list:'a.md\n',files:{'a.md':'귀하.'},prMocks:{'a.md':{stdout:JSON.stringify(good),code:1}}},
  {list:'a.md\n',files:{'a.md':'귀하.'},prMocks:{'a.md':{stdout:'',stderr:'fixture stderr\n',code:2}}},
  {list:'a.md\n',files:{'a.md':'귀하.'},prMocks:{'a.md':{stdout:'{\r\n"😀":1,}',code:0}}},
  {list:'a.md\n',files:{'a.md':'귀하.'},baseRef:'main',baseFiles:{'a.md':'귀하.'},baseMock:{stdout:JSON.stringify(good),code:2}},
  {list:'a.txt\n',files:{'a.txt':{$bytes:Buffer.from([0,0xff,0xed]).toString('base64')}}},
  {list:'한글😀.md\n',files:{'한글😀.md':'귀하.'}},
  {list:'a.md\r\n',files:{'a.md':'귀하.'}},
]) add({tool:'run',random:0,...input});
const strange = 'pipe|tick'+String.fromCharCode(96)+'.md';
add({tool:'run',random:0,list:strange+'\n',files:{[strange]:'귀하.'}});
for (const count of [30,31,100,101]) {
  const files = Object.fromEntries(Array.from({length:count},(_,n)=>['f'+n+'.md','귀하.']));
  add({tool:'run',random:0,list:Object.keys(files).join('\n')+'\n',files});
}
add(null); add([]); add({tool:'unknown'});
fs.writeFileSync(path.join(dir,'inputs.jsonl'),inputs.map(JSON.stringify).join('\n')+'\n');
console.log(inputs.length+' explicit CI behavior inputs');
