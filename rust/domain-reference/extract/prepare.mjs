import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {fileURLToPath} from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, '../../..');
const source = path.join(here, 'source');
fs.mkdirSync(path.join(source, 'scripts'), {recursive:true});
fs.mkdirSync(path.join(here, 'tests'), {recursive:true});
fs.mkdirSync(path.join(here, 'tmp'), {recursive:true});
const hashes = {};
for (const name of ['scripts/extract-jargon.js', 'principles.md', 'jargon-dictionary.json', 'jargon-dictionary.js']) {
  const bytes = fs.readFileSync(path.join(repo, name));
  hashes[name] = crypto.createHash('sha256').update(bytes).digest('hex');
  fs.writeFileSync(path.join(source, name === 'scripts/extract-jargon.js' ? 'scripts/extract-jargon.cjs' : name), bytes);
}
fs.writeFileSync(path.join(here, 'original-sha256.json'), JSON.stringify(hashes, null, 2)+'\n');
let tests = fs.readFileSync(path.join(repo, 'tests/extract-jargon-script.test.js'), 'utf8');
tests = tests.replace("const require = createRequire(import.meta.url);", "import Extract from '../api.js';");
tests = tests.replace("} = require('../scripts/extract-jargon.js');", '} = Extract;');
tests = tests.replace('const ROOT = process.cwd();', "const ROOT = path.resolve('rust/domain-reference/extract/source');\nconst TMP_ROOT = path.resolve('rust/domain-reference/extract/tmp');");
tests = tests.replaceAll('os.tmpdir()', 'TMP_ROOT');
fs.writeFileSync(path.join(here, 'tests/extract-jargon-script.test.js'), tests);
