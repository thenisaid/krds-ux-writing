// npm installation infrastructure; the installed command is the native binary.
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, lstatSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const manifest = join(root, 'rust/upstream-qualification/Cargo.toml');
if (existsSync(manifest)) {
  if (process.env.npm_config_global === 'true') {
    execFileSync('cargo', ['+1.99.1', 'run', '--quiet', '--locked', '--release',
      '--manifest-path', manifest, '--bin', 'krds-npm-prepare', '--', '--source', root],
    { cwd: root, stdio: 'inherit' });
  }
} else {
    const record = JSON.parse(readFileSync(join(root, 'rust/build/npm-cli/package-integrity.json'), 'utf8'));
    const path = join(root, 'rust/build/npm-cli/krds-lint.exe');
    const info = lstatSync(path);
    const bytes = readFileSync(path);
    if (record.schema !== 'krds/native-npm-cli-integrity@1'
        || record.platform !== process.platform || record.architecture !== process.arch
        || record.binary.path !== 'rust/build/npm-cli/krds-lint.exe'
        || record.binary.bytes !== bytes.length
        || record.binary.sha256 !== createHash('sha256').update(bytes).digest('hex')
        || !info.isFile() || info.isSymbolicLink()
        || (process.platform !== 'win32' && ((info.mode & 0o777) !== record.binary.mode
          || !(info.mode & 0o111)))) {
      throw new Error('Installed native CLI package does not match its sealed bytes and host');
    }
}
