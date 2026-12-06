// Reference recording only, excluded from every Rust product bundle.
import { createRequire } from 'node:module';
import { writeFile } from 'node:fs/promises';
const require = createRequire(import.meta.url);
const lint = require('../../../krds-lint.js');
const ui = require('./lint/reference.cjs');
const offline = require('./offline/reference.cjs');
const codeUnits = text => Array.from({ length: text.length }, (_, index) => text.charCodeAt(index));
const texts = [
  String.fromCharCode(0xD800) + '😀귀하의 신청이 반려되었습니다.' + String.fromCharCode(0xDC00),
  String.fromCharCode(0xD800) + '가'.repeat(79) + '😀귀하' + String.fromCharCode(0xDFFF),
];
const records = [];
for (const text of texts) {
  const result = lint.lint(text);
  for (const fn of ['renderHighlight', 'renderImproved']) {
    const output = JSON.parse(ui.characterize(JSON.stringify({ fn, args: [text, result.issues] })));
    records.push({ original: 'lint-ui.js', fn, textUnits: codeUnits(text), issues: result.issues, output });
  }
  records.push({ original: 'offline-app/app.js', fn: 'renderResult', textUnits: codeUnits(text), output: JSON.parse(offline.characterize(JSON.stringify({ fn: 'renderResult', args: [result] }))) });
  records.push({ original: 'krds-lint.js', fn: 'formatCLI', textUnits: codeUnits(text), output: lint.formatCLI(result) });
}
await writeFile(new URL('../evidence/utf16-original.json', import.meta.url), JSON.stringify(records, null, 2) + '\n');
console.log(`Original UTF-16 characterization: ${records.length} records`);
