const vm = require('node:vm'), path = require('node:path');
const source = "#!/usr/bin/env node\n/**\n * offline-app/dist/ 를 생성한다.\n * 루트의 krds-lint.js / jargon-dictionary.js 를 그대로 복사해\n * 오프라인 앱이 별도 사본을 직접 관리하지 않고 단일 소스 오브 트루스를 유지하게 한다.\n */\nconst fs = require('fs');\nconst path = require('path');\n\nconst ROOT = path.join(__dirname, '..');\nconst DIST_DIR = path.join(ROOT, 'offline-app', 'dist');\nconst FILES = ['krds-lint.js', 'jargon-dictionary.js', 'rulepack-schema.js', 'rulepack-validator.js'];\n\nfs.mkdirSync(DIST_DIR, { recursive: true });\n\nFILES.forEach((file) => {\n  const src = path.join(ROOT, file);\n  const dest = path.join(DIST_DIR, file);\n  fs.copyFileSync(src, dest);\n  console.log('copied ' + file + ' -> offline-app/dist/' + file);\n});\n";
exports.characterize = function characterize(input) {
 const a = JSON.parse(input), operations = [], logs = []; const root = a.root || '/fixture';
 const fakeFs = { mkdirSync(p,opts) { operations.push({op:'mkdir',path:p,recursive:opts.recursive}); }, copyFileSync(src,dest) { if((a.missing||[]).includes(path.basename(src))) throw new Error("ENOENT: no such file or directory, copyfile '"+src+"' -> '"+dest+"'"); operations.push({op:'copy',src,dest}); } };
 let error = null; try { vm.runInNewContext(source, { require(n) { return n==='fs' ? fakeFs : path; }, __dirname: path.join(root,'scripts'), console:{ log(s) { logs.push(s); } } }); } catch(e) { error = e.name + ': ' + e.message; }
 return JSON.stringify({operations,stdout:logs.map(s=>s+'\n').join(''),error});
};
