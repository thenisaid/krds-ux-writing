// Exact nested render function extraction for reference-only characterization.
import fs from 'node:fs';
const original = fs.readFileSync('krds-extension/content.js','utf8');
const escape = original.slice(original.indexOf('  function escapeHtml('), original.indexOf('  function computeLineOffsets('));
const offsets = original.slice(original.indexOf('  function computeLineOffsets('), original.indexOf('  function attach('));
const render = original.slice(original.indexOf('    function render(text, issues)'), original.indexOf('    function createPopover()'));
const dir = 'rust/extension/characterization/content'; fs.mkdirSync(dir,{recursive:true});
fs.writeFileSync(dir + '/reference.cjs',
  'const MAX_MARKS_PER_LINE=2;\n' + escape + offsets + render +
  "\nlet marks=[], highlightsLayer={innerHTML:''};\nexports.characterize = function characterize(input) {const a=JSON.parse(input);marks=[];highlightsLayer.innerHTML=''; if(a.fn==='offsets')return JSON.stringify(computeLineOffsets(a.args[0]));render(...a.args);return JSON.stringify({marks,html:highlightsLayer.innerHTML});};\n");
fs.writeFileSync(dir + '/index.ts',"import original from './reference.cjs';\nexport function characterize(input: string): string {return original.characterize(input);}\n");
const inputs=[];const add=(fn,args)=>inputs.push({fn:'characterize',args:[JSON.stringify({fn,args})]});
for(const lines of [[],[''],['😀귀하','한글',''],['\r','\n','😀'],['a'.repeat(1000),'\u3000']])add('offsets',[lines]);
const issue=(line,col,match,severity='error',category='행정어')=>({line,col,match,severity,category,applyable:true,applyText:'준비할 서류',message:'문구😀',suggestion:'→ 준비할 서류'});
for(const text of ['', '😀귀하 구비서류 한글\n구비서류', '<b>&😀귀하</b>\r\n귀하','가'.repeat(40)]) {
  for(const issues of [
    [],[issue(1,3,'귀하'),issue(1,6,'구비서류'),issue(1,11,'한글'),issue(2,1,'구비서류')],
    [issue(1,3,'귀하'),issue(1,4,'하'),issue(1,7,'구비서류','warning'),issue(1,5,'하','info')],
    [issue(9,3,'구비서류'),issue(0,0,'x'),issue(1,2,''),issue(1,999,'끝')],
    [issue(1,3,'귀하','error','"\u003e😀')].concat([issue(1,3,'귀하','warning')]),
  ]) add('render',[text,issues]);
}
fs.writeFileSync(dir+'/inputs.jsonl',inputs.map(v=>JSON.stringify(v)).join('\n')+'\n');
console.log('content: '+inputs.length+' original cases');
