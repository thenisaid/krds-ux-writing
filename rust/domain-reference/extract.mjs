// Characterization only: expose the unchanged UMD factory bodies to rust-anything.
import fs from 'node:fs';
import vm from 'node:vm';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../..');
const read = name => fs.readFileSync(path.join(root, name), 'utf8');
const factoryBody = (name, parameter) => {
  const source = read(name);
  const marker = 'function (' + parameter + ') {';
  const start = source.lastIndexOf(marker);
  if (start < 0 || !source.trimEnd().endsWith('});')) throw new Error('Unexpected UMD wrapper: ' + name);
  return source.slice(start + marker.length, source.lastIndexOf('});'));
};
const linter = factoryBody('krds-lint.js', 'jargonDict');
const schema = factoryBody('rulepack-schema.js', '');
const validator = factoryBody('rulepack-validator.js', 'Schema');
fs.writeFileSync(path.join(here, 'original-factories.js'),
  'export function createOriginalLint(jargonDict) {' + linter + '}\n' +
  'export function createOriginalSchema() {' + schema + '}\n' +
  'export function createOriginalValidator(Schema) {' + validator + '}\n');
const context = {}; context.globalThis = context;
vm.runInNewContext(read('jargon-dictionary.js'), context);
const rawDictionary = JSON.parse(read('jargon-dictionary.json'));
if (JSON.stringify(context.KRDS_JARGON_DICT.entries) !== JSON.stringify(rawDictionary.entries)) {
  throw new Error('Browser and JSON dictionaries differ');
}
fs.mkdirSync(path.join(here, 'assets'), { recursive: true });
fs.copyFileSync(path.join(root, 'jargon-dictionary.json'), path.join(here, 'assets/jargon-dictionary.json'));
fs.writeFileSync(path.join(here, 'assets/browser-dictionary.json'), JSON.stringify(context.KRDS_JARGON_DICT, null, 2) + '\n');
const factory = await import('./original-factories.js');
const inline = factory.createOriginalLint(null);
const full = factory.createOriginalLint(rawDictionary);
const terms = entries => entries.map(({banned,alt,cat}) => ({banned,alt,cat}));
fs.writeFileSync(path.join(here, 'assets/inline-jargon.json'), JSON.stringify(terms(inline.ADMIN_JARGON), null, 2) + '\n');
const rules = full.PATTERN_RULES.map(rule => ({
  id: rule.id, name: rule.name, severity: rule.severity,
  pattern: rule.pattern.source, flags: rule.pattern.flags, alt: rule.alt,
  // Only static text is an asset. The Rust engine implements interpolated messages.
  message: rule.message('__MATCH__'),
}));
fs.writeFileSync(path.join(here, 'assets/pattern-rules.json'), JSON.stringify(rules, null, 2) + '\n');
const source = read('krds-lint.js');
const agencyStart = source.indexOf('var AGENCY_RULES = ') + 'var AGENCY_RULES = '.length;
const agencyEnd = source.indexOf('\n  };', agencyStart) + '\n  }'.length;
const agencies = vm.runInNewContext('(' + source.slice(agencyStart, agencyEnd) + ')');
const agencyAssets = Object.fromEntries(Object.entries(agencies).map(([name,entries])=>[name,entries.map(rule=>({
  id:rule.id,name:rule.name,severity:rule.severity,pattern:rule.pattern.source,flags:rule.pattern.flags,
  alt:rule.alt,message:rule.message('__MATCH__')
}))]));
fs.writeFileSync(path.join(here,'assets/agency-rules.json'),JSON.stringify(agencyAssets,null,2)+'\n');
fs.writeFileSync(path.join(here, 'assets/compound-terms.json'), JSON.stringify(full.COMPOUND_TERM_EXCEPTIONS, null, 2) + '\n');
const actualSchema = factory.createOriginalSchema();
const {isPlainObject,DATE_FORMAT_REGEX,...schemaData} = actualSchema;
fs.writeFileSync(path.join(here, 'assets/rulepack-schema.json'), JSON.stringify({...schemaData, DATE_FORMAT_REGEX: DATE_FORMAT_REGEX.source}, null, 2) + '\n');
const sums = {};
const {createHash} = await import('node:crypto');
for (const name of ['krds-lint.js','krds-extension/lib/krds-lint.js','offline-app/dist/krds-lint.js',
  'jargon-dictionary.js','krds-extension/lib/jargon-dictionary.js','offline-app/dist/jargon-dictionary.js',
  'jargon-dictionary.json','rulepack-schema.js','offline-app/dist/rulepack-schema.js',
  'rulepack-validator.js','offline-app/dist/rulepack-validator.js','bin/krds-lint']) {
  sums[name] = createHash('sha256').update(read(name)).digest('hex');
}
fs.writeFileSync(path.join(here, 'original-sha256.json'), JSON.stringify(sums, null, 2) + '\n');
console.log(JSON.stringify({dictionary:rawDictionary.entries.length,merged:full.ADMIN_JARGON.length,inline:inline.ADMIN_JARGON.length,patterns:rules.length}));
