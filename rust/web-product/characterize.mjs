// Reference-only characterization. Never packaged with the Rust application.
import fs from 'node:fs';
import path from 'node:path';
const root = process.cwd();
const units = {
  generator: ['generator/app.js', ['escapeHtml', 'getOutputHeading', 'getModeSamples', 'extractReviewText', 'countLongSentences', 'evaluateQualityGates', 'getFallbackMarkdown', 'getSseDataPayload', 'buildStandaloneHtml', 'MODE_CONFIG', 'TYPE_SAMPLES']],
  lint: ['lint-ui.js', ['escapeHtml', 'escapeAttr', 'pickPrimarySuggestion', 'correctParticleForReplacement', 'readTrailingParticle', 'renderImproved', 'renderHighlight', 'buildCliFallback', 'buildEffectiveResult', 'readHistory']],
  offline: ['offline-app/app.js', ['renderResult', 'renderEmpty', 'clearAll', 'buildExceptionMap', 'renderRulePackStatus']],
  popup: ['krds-extension/popup.js', ['escapeHtml', 'highlight', 'SECTION_ROUTES', 'searchData']],
};
const mock = String.raw`
const fs = require('node:fs'), vm = require('node:vm');
function element() {
  const classes = new Set(), attributes = new Map(), children = [];
  const el = {value:'',textContent:'',innerHTML:'',style:{},dataset:{},disabled:false,hidden:false,
    classList:{add(...v){v.forEach(x=>classes.add(x))},remove(...v){v.forEach(x=>classes.delete(x))},contains(v){return classes.has(v)},toggle(v,on){if(on)classes.add(v);else classes.delete(v)}},
    addEventListener(){},setAttribute(n,v){attributes.set(n,String(v))},getAttribute(n){return attributes.get(n)||null},
    focus(){},blur(){},select(){},querySelector(){return null},querySelectorAll(){return []},closest(){return null},
    appendChild(v){children.push(v);return v},removeChild(v){children.splice(children.indexOf(v),1);return v},
    get firstChild(){return children[0]||null},children}; return el;
}
function context(source) {
  const elements = new Map(), storage = new Map();
  const get = id => {if(!elements.has(id))elements.set(id,element());return elements.get(id)};
  const doc = {body:element(),documentElement:element(),getElementById:get,
    querySelector(){return null},querySelectorAll(){return []},createElement:element,addEventListener(){},execCommand(){return false}};
  const ctx = {document:doc,window:{scrollTo(){},location:{search:'',href:'https://example.test/lint.html'},matchMedia(){return {matches:false}}},navigator:{},
    localStorage:{getItem:k=>storage.get(k)||null,setItem:(k,v)=>storage.set(k,String(v)),removeItem:k=>storage.delete(k)},
    URL,URLSearchParams,Blob,TextDecoder,AbortController,console,Date,setTimeout(){return 1},clearTimeout(){}};
  ctx.globalThis=ctx; vm.runInNewContext(source,ctx);return {ctx,elements,storage};
}
function snapshot(el) {
  return {className:el.className||'',text:el.textContent||'',html:el.innerHTML||'',children:el.children.map(snapshot)};
}
`;
for (const [name, [file, symbols]] of Object.entries(units)) {
  const dir = path.join(root, 'rust', name === 'popup' ? 'extension' : 'web-product', 'characterization', name);
  fs.mkdirSync(dir, {recursive:true});
  const original = fs.readFileSync(path.join(root,file),'utf8');
  const extra = name === 'offline' ? ', setExceptions: function(entries) { ruleExceptions = buildExceptionMap(entries); }' : '';
  const source = original.replace(/\}\)\(\);\s*$/, `globalThis.__reference = {${symbols.join(',')}${extra}};\n})();`);
  const reference = mock + '\nconst source = ' + JSON.stringify(source) + `;
exports.characterize = function characterize(input) {
  const a=JSON.parse(input), {ctx,elements,storage}=context(source), f=ctx.__reference;
  if(a.exceptions && f.setExceptions)f.setExceptions(a.exceptions);
  if(a.date)ctx.Date=class {toLocaleDateString(){return a.date}};
  if(a.fn==='renderImproved') {f.renderImproved(...a.args);return JSON.stringify({text:elements.get('improvedText').textContent,display:elements.get('improvedCard').style.display})}
  if(a.fn==='renderHighlight') {f.renderHighlight(...a.args);return JSON.stringify({html:elements.get('highlightedText').innerHTML,display:elements.get('highlightCard').style.display})}
  if(a.fn==='readHistory') {storage.set('krds-lint-history',JSON.stringify(a.args[0]));ctx.Date={now:()=>a.args[1]};return JSON.stringify(f.readHistory())}
  if(a.fn==='renderResult') {f.renderResult(...a.args);return JSON.stringify(snapshot(elements.get('result-panel')))}
  if(a.fn==='renderEmpty') {f.renderEmpty(...a.args);return JSON.stringify(snapshot(elements.get('result-panel')))}
  if(a.fn==='renderRulePackStatus') {f.renderRulePackStatus(...a.args);return JSON.stringify(snapshot(elements.get('rulepack-status')))}
  if(a.fn==='routes')return JSON.stringify(f.SECTION_ROUTES);
  if(a.fn==='search') {const q=a.args[0].trim().toLowerCase();return JSON.stringify(f.searchData.filter(d=>d.tag.toLowerCase().includes(q)||d.preview.toLowerCase().includes(q)||(d.keywords||[]).some(k=>k.toLowerCase().includes(q))))}
  if(a.fn==='modes')return JSON.stringify(f.MODE_CONFIG);
  if(a.fn==='types')return JSON.stringify(f.TYPE_SAMPLES);
  return JSON.stringify(f[a.fn](...a.args));
};
`;
  fs.writeFileSync(path.join(dir,'reference.cjs'), reference);
  fs.writeFileSync(path.join(dir,'index.ts'), `// Reference-only typed API for the original IIFE.\nimport original from './reference.cjs';\nexport function characterize(input: string): string { return original.characterize(input); }\n`);
}
const gen = await import('./characterization/generator/reference.cjs');
fs.mkdirSync('rust/web-product/assets',{recursive:true});
for(const [action,file] of [['modes','modes.json'],['types','agency-samples.json']]) {
  fs.writeFileSync('rust/web-product/assets/'+file, gen.characterize(JSON.stringify({fn:action,args:[]}))+'\n');
}
const popup = await import('../extension/characterization/popup/reference.cjs');
fs.mkdirSync('rust/extension/assets',{recursive:true});
fs.writeFileSync('rust/extension/assets/routes.json',popup.characterize('{"fn":"routes","args":[]}')+'\n');
fs.writeFileSync('rust/extension/assets/search.json',popup.characterize('{"fn":"search","args":[""]}')+'\n');
const standalone = JSON.parse(gen.characterize(JSON.stringify({fn:'buildStandaloneHtml',args:[{agencyName:'__AGENCY__',mode:'guide-draft'},'__KRDS_CONTENT__'],date:'__DATE__'})))
  .replace('__AGENCY__ UX Writing 가이드라인','__TITLE__')
  .replace('<pre style="white-space:pre-wrap;word-break:break-word;">__KRDS_CONTENT__</pre>','__CONTENT__');
fs.writeFileSync('rust/web-product/assets/standalone.html',standalone+'\n');
console.log('Created reference-only wrappers and immutable mode/search assets.');
