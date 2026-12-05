// Read-only extraction of CI scripts omitted by the JS unit analyzer.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {fileURLToPath} from 'node:url';
const dir = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(dir, '../..');
const commentFile = '.github/workflows/krds-lint.yml';
const manualFile = '.github/workflows/ux-lint.yml';
const comment = fs.readFileSync(path.join(root, commentFile), 'utf8');
const manual = fs.readFileSync(path.join(root, manualFile), 'utf8');
const block = comment.split('          script: |\n')[1].split('\n      - name:')[0];
fs.writeFileSync(path.join(dir, 'source-comment.js'), block.split('\n').map(line => line.slice(12)).join('\n'));
const script = manual.split("          node << 'JSEOF'\n")[1].split('\n          JSEOF')[0];
fs.writeFileSync(path.join(dir, 'source-manual.js'), script.split('\n').map(line => line.slice(10)).join('\n') + '\n');
const files = [commentFile, manualFile, 'scripts/lint-delta-run.sh'];
fs.writeFileSync(path.join(dir, 'original-sha256.json'), JSON.stringify(Object.fromEntries(files.map(file => [file, crypto.createHash('sha256').update(fs.readFileSync(path.join(root, file))).digest('hex')])), null, 2) + '\n');
