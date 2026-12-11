import fs from 'node:fs';
const base = new URL('.', import.meta.url);
const bodies = fs.readFileSync(new URL('original-factories.js', base), 'utf8').replaceAll('export function ', 'function ');
const api = `
const dictionary = JSON.parse(fs.readFileSync(new URL('./assets/jargon-dictionary.json', import.meta.url), 'utf8'));
const Original = createOriginalLint(dictionary);
const Schema = createOriginalSchema();
const Validator = createOriginalValidator(Schema);
export function lint(text, options) { return Original.lint(text, options); }
export function formatCLI(result) { return Original.formatCLI(result); }
export function isSimpleReplacement(alt) { return Original.isSimpleReplacement(alt); }
export function lintWithDictionary(text, options, jargonDict) { return createOriginalLint(jargonDict).lint(text, options); }
export function validateRulePack(jsonString) { return Validator.validateRulePack(jsonString); }
export function isPlainObject(value) { return Schema.isPlainObject(value); }
export function getJargonDictionary() { return dictionary; }
export default { lint, formatCLI, isSimpleReplacement, validateRulePack, isPlainObject, ADMIN_JARGON: Original.ADMIN_JARGON,
  COMPOUND_TERM_EXCEPTIONS: Original.COMPOUND_TERM_EXCEPTIONS, PATTERN_RULES: Original.PATTERN_RULES, version:Original.version };
`;
fs.writeFileSync(new URL('api.js', base), "import fs from 'node:fs';\n" + bodies + api);
