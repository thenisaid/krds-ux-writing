// Verification input generation only; all expectations come from original Python.
import fs from 'node:fs';
const contents = [
  '', '한글😀', '# 제목\n\n본문\n', '---\n---', '---\n---\n---\n',
  '---\n ---\n\t---\u3000\n', '# 제목\n# 제목', '# 제목\n## 제목\n#  제목  ',
  '| 제목 | 값 |\n|---|:---:|\n| 한글😀 | |',
  '| 제목 | 값 |\n| 1 |\n| 2 | 3 | 4 |',
  '|a||\n|:--:||\n|b|c|', '|a|b|\n| | |\n|c|',
  '###  \n###  \n# \n# \n##### 제목\n##### 제목',
  '\ufeff# 제목\n# 제목\n# 제목', '# \u00a0제목\u3000\n# 제목',
  '#\u001c제목\n# 제목', '| a | b |\ntext\n| c |\n| d | e |',
  '\n\n', '---\u0085---', '|가|나|\u2028|다|라|마|',
];
for (const newline of ['\n','\r','\r\n','\v','\f','\u001c','\u001d','\u001e','\u0085','\u2028','\u2029']) {
  contents.push(['# 제목', '# 제목', '---', '---', '|a|b|', '|c|'].join(newline));
}
let random = 1423453;
function next(n) {random = (Math.imul(random,1664525)+1013904223)>>>0;return random%n;}
const lines = ['','# a','#  a ','## a','###  ','#\u3000제목','# a\t','#### 😀','##### a','---',' --- ','|a|b|','|:--:||','|a|','|a|b|c|','| | |','본문','\u001f---'];
for (let i=0;i<96;i++) contents.push(Array.from({length:1+next(24)},()=>lines[next(lines.length)]).join(['\n','\r\n','\u2028'][next(3)]));
const records=[];
for (const mode of ['lint','deploy']) {
  for (const content of contents) records.push({fn:'scenario',args:[{mode,content}]});
  for (const kind of ['missing','directory']) records.push({fn:'scenario',args:[{mode,kind}]});
  for (const bytes of [[255],[0xc2],[0xe1,0x80],[0xe1,0x80,0x20],[0xc0,0x80],[0xed,0xa0,0x80],[0x61,0x80],[0x61,0xf4,0x90,0x80,0x80]]) {
    records.push({fn:'scenario',args:[{mode,bytes:Buffer.from(bytes).toString('base64')}]});
  }
}
fs.writeFileSync(new URL('inputs.jsonl',import.meta.url),records.map(r=>JSON.stringify(r)+'\n').join(''));
console.log(`Generated ${records.length} original process inputs.`);
