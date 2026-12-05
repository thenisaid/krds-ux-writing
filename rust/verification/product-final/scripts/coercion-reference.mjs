// Native ECMAScript oracle for test inputs only; never part of a release.
import { readFile, writeFile } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { createHash } from 'node:crypto';
const owner = resolve(import.meta.dirname, '..');
const units = text => Array.from({ length: text.length }, (_, index) => text.charCodeAt(index));
function transport(value) {
  if (value === undefined) return { $undefined: true };
  if (typeof value === 'string') {
    const all = units(value);
    for (let index = 0; index < all.length; index++) {
      if (all[index] >= 0xd800 && all[index] <= 0xdbff) {
        if (all[index + 1] >= 0xdc00 && all[index + 1] <= 0xdfff) index++;
        else return { $utf16: all };
      } else if (all[index] >= 0xdc00 && all[index] <= 0xdfff) return { $utf16: all };
    }
    return value;
  }
  if (Array.isArray(value)) return value.map(transport);
  if (value && typeof value === 'object') return Object.fromEntries(Object.keys(value).map(key => [key, transport(value[key])]));
  return value;
}
function observed(operation) {
  try { return { units: units(operation()) }; }
  catch (error) { return { error: { name: error.name, message: error.message } }; }
}
const rawInputs = [
  'null', 'false', 'true', '0', '-0', '42', '-42', '1.5', '9007199254740993', '""', '"한글😀"', '"\\ud800😀\\udc00"',
  '[]', '[null,false,0,"😀"]', '["앞😀",["한글",null],{}]', '{}', '{"korean":"한글","emoji":"😀"}',
  '{"valueOf":42}', '{"valueOf":null}', '{"toString":42}', '{"toString":null}', '{"toString":false}', '{"toString":0}',
  '{"toString":""}', '{"toString":[]}', '{"toString":{}}', '{"valueOf":null,"toString":42}', '{"toString":{"toString":null}}',
  '[{"toString":42}]', '["앞😀",{"toString":42},"뒤"]', '["앞",["😀",{"toString":42}],"뒤"]',
  '{"nested":{"toString":42}}', '{"__proto__":{"toString":42}}', '{"constructor":{"toString":42}}',
  '["\\ud800",[null,"😀","\\udc00"]]', '[false,0,[null,{}]]',
];
const rows = [undefined, ...rawInputs.map(raw => JSON.parse(raw))].map((value, index) => ({
  raw: index ? rawInputs[index - 1] : null, missing: !index, value: transport(value),
  concat: observed(() => '' + value), stringHint: observed(() => String(value)), generatorFallback: observed(() => '' + (value || '')),
}));
const sourcePaths = ['generator/app.js', 'lint-ui.js', 'rust/web-product/src/text.rs', 'rust/web-product/src/generator.rs', 'rust/web-product/src/lint.rs'];
const root = resolve(owner, '../../..'), sourceHashes = {};
for (const path of sourcePaths) sourceHashes[path] = createHash('sha256').update(await readFile(join(root, path))).digest('hex');
const report = { schema: 'krds/product-final-ecmascript-json-coercion@1', nodeVersion: process.version,
  mechanism: 'Actual ECMAScript JSON.parse, default-hint string concatenation, String(value), and the original generator truthy fallback; no expected value normalization.',
  sourceHashes, rows };
await writeFile(join(owner, 'evidence/coercion-reference.json'), JSON.stringify(report, null, 2) + '\n', { flag: 'wx' });
console.log(JSON.stringify({ rows: rows.length, conversionErrors: rows.filter(row => row.concat.error).length,
  hintsAgree: rows.every(row => JSON.stringify(row.concat) === JSON.stringify(row.stringHint)), sourceHashes }));
