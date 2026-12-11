// Characterization-only facades for the original packaging scripts.
import fs from 'node:fs';
import path from 'node:path';
const base = 'rust/web-product/tooling/characterization';
for (const unit of ['offline', 'release', 'build']) {
  fs.mkdirSync(base + '/' + unit, { recursive: true });
  fs.writeFileSync(base + '/' + unit + '/index.ts', "import original from './reference.cjs';\nexport function characterize(input: string): string { return original.characterize(input); }\n");
}
for (const [unit, script] of [['offline','verify-offline-app-bundle.js'], ['release','verify-release-manifest.js']]) {
  fs.writeFileSync(base + '/' + unit + '/reference.cjs',
    "const original = require('../../../../../scripts/" + script + "');\n" +
    "exports.characterize = function characterize(input) {\n" +
    "  const a = JSON.parse(input);\n" +
    "  if (a.fn === 'verify') {\n" +
    "    const opts = a.args[0];\n" +
    "    return JSON.stringify(original.verify({ ...opts, listDir: () => opts.actualPaths.slice(), dirExists: () => opts.exists !== false, packNpm: () => { if(opts.packError) throw new Error(opts.packError); return opts.packedPaths; } }));\n" +
    "  }\n" +
    "  return JSON.stringify(original[a.fn](...a.args));\n" +
    "};\n");
}
const build = fs.readFileSync('scripts/build-offline-app.js', 'utf8');
fs.writeFileSync(base + '/build/reference.cjs',
  "const vm = require('node:vm'), path = require('node:path');\nconst source = " + JSON.stringify(build) + ";\n" +
  "exports.characterize = function characterize(input) {\n" +
  " const a = JSON.parse(input), operations = [], logs = []; const root = a.root || '/fixture';\n" +
  " const fakeFs = { mkdirSync(p,opts) { operations.push({op:'mkdir',path:p,recursive:opts.recursive}); }, copyFileSync(src,dest) { if((a.missing||[]).includes(path.basename(src))) throw new Error(\"ENOENT: no such file or directory, copyfile '\"+src+\"' -> '\"+dest+\"'\"); operations.push({op:'copy',src,dest}); } };\n" +
  " let error = null; try { vm.runInNewContext(source, { require(n) { return n==='fs' ? fakeFs : path; }, __dirname: path.join(root,'scripts'), console:{ log(s) { logs.push(s); } } }); } catch(e) { error = e.name + ': ' + e.message; }\n" +
  " return JSON.stringify({operations,stdout:logs.map(s=>s+'\\n').join(''),error});\n};\n");

const cases = { offline: [], release: [], build: [] };
function add(unit, fn, args) { cases[unit].push({ fn: 'characterize', args: [JSON.stringify({ fn, args })] }); }
const paths = ['app.js','dist/krds-lint.js','MANIFEST.md','기관😀.txt','__proto__','.env.local','node_modules/a.js','dist/','😀.txt','\uffff.txt'];
for (const actual of [[], paths, paths.slice(0,3), ['a','a','b']]) {
  for (const release of [[], ['app.js'], paths.slice(0,2), ['a','a','missing😀']]) {
    add('offline','computeBundleClassificationViolations',[actual,release,['MANIFEST.md','app.js']]);
    add('offline','computeManifestDriftViolations',[actual,['app.js','MANIFEST.md','dist/','기관😀.txt','missing😀','missing😀']]);
    add('release','computeNpmViolations',[actual,release,['.env','node_modules/','dist/']]);
    add('release','computeBundleViolations',[actual,release,'offline-app',['.env','node_modules/']]);
  }
}
const fence = String.fromCharCode(96);
for (const markdown of [
  '', '# 파일 목록\n| ' + fence + 'a' + fence + ' | x |',
  '## 파일 목록\n| 경로 | 설명 |\n| ' + fence + 'app.js' + fence + ' | 앱 |\n| ' + fence + '기관😀/' + fence + ' | 자료 |\n## 다음\n| ' + fence + '숨김' + fence + ' |',
  '## 파일 목록\n  | ' + fence + '공백' + fence + ' | x |\n|\u00a0' + fence + '__proto__' + fence + '\u3000| x |\n| ' + fence + 'a|b' + fence + ' | x |',
  '## 파일 목록\n| ' + fence + 'a' + fence + ' | x |\n| ' + fence + 'a' + fence + ' | x |\n### 하위\n| ' + fence + 'b' + fence + ' | x |',
]) { add('offline','parseManifestTable',[markdown]); }
for (const p of paths.concat(['README.md','package.json','LICENSE','LICENSE.txt','LICENCE','LICENSE.md','a/b','ab','a','a\\b'])) {
  for (const prefixes of [[],['.env','node_modules/','dist/'],['a/','ab',''],['기관','😀','.']]) {
    add('release','matchesForbidden',[p,prefixes]);
    add('release','matchesNpmAllowlist',[p,prefixes]);
  }
}
for (const packedPaths of [[], ['package.json','README.md','LICENSE','app.js'], paths]) {
  for (const actualPaths of [[], ['MANIFEST.md','app.js'], ['😀.txt','\uffff.txt']]) {
    const manifest = { forbidden:{prefixes:['.env','node_modules/']}, bundles:{offlineApp:{root:'offline-app',releaseFiles:['app.js'],repoOnlyFiles:['MANIFEST.md'],excludeDirs:['electron/node_modules']}} };
    add('release','verify',[{rootDir:'/기록😀',manifest,pkg:{files:['app.js']},packedPaths,actualPaths}]);
    add('offline','verify',[{offlineAppRoot:'/기록😀/offline-app',manifestMarkdown:'## 파일 목록\n| ' + fence + 'app.js' + fence + ' | x |\n| ' + fence + 'MANIFEST.md' + fence + ' | x |',releaseFiles:['app.js'],repoOnlyFiles:['MANIFEST.md'],actualPaths}]);
  }
}
for (const opts of [
 {rootDir:'/fixture',manifest:{},pkg:{},actualPaths:[],packedPaths:[]},
 {rootDir:'/fixture',manifest:{},pkg:{files:['app.js']},actualPaths:[],packedPaths:[],packError:'요청😀 실패'},
 {rootDir:'/fixture',manifest:{bundles:{offlineApp:{root:'없는😀',releaseFiles:[],repoOnlyFiles:[]}}},pkg:{files:['app.js']},exists:false,actualPaths:[],packedPaths:['app.js']},
]) add('release','verify',[opts]);
for (const root of ['/fixture','/기관😀 자료','/fixture/../data','/']) {
  for (const missing of [[], ['krds-lint.js'], ['jargon-dictionary.js'], ['rulepack-schema.js'], ['rulepack-validator.js']]) {
    cases.build.push({fn:'characterize',args:[JSON.stringify({root,missing})]});
  }
}
for (const [unit, inputs] of Object.entries(cases)) {
  fs.writeFileSync(base + '/' + unit + '/inputs.jsonl', inputs.map(v=>JSON.stringify(v)).join('\n') + '\n');
  console.log(unit + ': ' + inputs.length + ' original cases');
}
