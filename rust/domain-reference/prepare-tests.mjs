import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../..');
fs.mkdirSync(path.join(here, 'tests'), {recursive:true});
for (const name of ['krds-lint.test.js','krds-lint-compound-terms.test.js','krds-lint-redos.test.js','rulepack-validator.test.js']) {
  let source = fs.readFileSync(path.join(root, 'tests', name), 'utf8');
  source = source.replace(/import KRDSLint from '\.\.\/krds-lint\.js';/, "import KRDSLint from '../api.js';");
  source = source.replace(/import RulePackValidator from '\.\.\/rulepack-validator\.js';/, "import RulePackValidator from '../api.js';");
  source = source.replaceAll("new URL('../krds-lint.js', import.meta.url)", "new URL('../../../krds-lint.js', import.meta.url)");
  source = source.replaceAll("path.join(__dirname, '..', 'krds-lint.js')", "path.join(__dirname, '../../..', 'krds-lint.js')");
  source = source.replaceAll("path.join(__dirname, '..')", "path.join(__dirname, '../../..')");
  fs.writeFileSync(path.join(here, 'tests', name), source);
}
