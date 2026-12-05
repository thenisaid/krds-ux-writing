import path from 'node:path';
import fs from 'node:fs';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
export const referenceRoot = path.dirname(fileURLToPath(import.meta.url));
export function python(script, input, seed = 0) {
  const result = spawnSync('python3', [path.join(referenceRoot, script)], {
    input: JSON.stringify(input), encoding: 'utf8', maxBuffer: 64 * 1024 * 1024,
    env: {...process.env, PYTHONHASHSEED: String(seed), PYTHON_COLORS: '0'},
  });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(result.stderr);
  return JSON.parse(result.stdout);
}
export function fixtureRoot(input) {
  const id = input.id;
  if (typeof id !== 'string' || !/^[a-zA-Z0-9_-]+$/.test(id)) throw new Error('Invalid fixture id');
  const root = path.join(referenceRoot, 'runs', id);
  fs.rmSync(root, {recursive: true, force: true});
  fs.mkdirSync(path.join(root, 'scripts'), {recursive: true});
  return root;
}
export function installFiles(root, files) {
  for (const [name, file] of Object.entries(files || {})) {
    const target = path.join(root, name);
    if (file.type === 'directory') { fs.mkdirSync(target, {recursive: true}); continue; }
    fs.mkdirSync(path.dirname(target), {recursive: true});
    if (file.type === 'symlink') fs.symlinkSync(file.target, target);
    else {
      fs.writeFileSync(target, Buffer.from(file.base64 || '', 'base64'));
      if (file.mode != null) fs.chmodSync(target, file.mode);
    }
  }
}
export function envSnapshot(root) {
  const out = {};
  for (const name of ['.env', '.env.cloud-backup', 'env-target', 'backup-target']) {
    const target = path.join(root, name);
    if (!fs.existsSync(target) && !fs.lstatSync(target, {throwIfNoEntry: false})) continue;
    const stat = fs.lstatSync(target);
    const entry = {type: stat.isSymbolicLink() ? 'symlink' : stat.isDirectory() ? 'directory' : 'file', mode: stat.mode & 0o777};
    if (stat.isSymbolicLink()) entry.target = fs.readlinkSync(target);
    else if (stat.isFile()) entry.base64 = fs.readFileSync(target).toString('base64');
    out[name] = entry;
  }
  return out;
}

