const fs=require('node:fs'),path=require('node:path');
const values=['\ud800','\udc00','\ud800\ud800','한국😀\ud800�','/krds-ux-writing//한국\udc00/index.HTML?q=\ud800#😀','한국\u00a0İK😀'];
const rows=[];for(const value of values)for(const fn of ['normalizePath','pathForFile','basePaths','normalizeDictionary'])rows.push({fn:'utf16Api',args:[JSON.stringify({fn,value,context:{scriptSrc:'/preview/shared/base-path.js',href:'https://example.test/preview/index.html'}})]});
for(const value of values)rows.push({fn:'utf16Api',args:[JSON.stringify({fn:'fullRows',value:{entries:[{banned:value,alt:'�\ud800😀',context:'한국\udc00',cat:'외래어'}]}})]});
fs.writeFileSync(path.join(__dirname,'utf16-inputs.jsonl'),rows.map(r=>JSON.stringify(r)).join('\n')+'\n');
console.log(rows.length);
