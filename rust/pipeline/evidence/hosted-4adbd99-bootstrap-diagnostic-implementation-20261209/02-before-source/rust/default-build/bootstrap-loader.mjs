// Provider host glue: select a native Rust producer and preserve its exit status.
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
const source = process.argv[2] || '.';
const isolated = process.argv.slice(3);
const linux = process.platform === 'linux' && process.arch === 'x64';
const program = linux ? fileURLToPath(new URL('./bootstrap/krds-build-bootstrap-linux-x64', import.meta.url)) : 'cargo';
const args = linux ? ['--source', source, ...isolated] : ['+1.99.1', 'run', '--locked', '--release', '--manifest-path', fileURLToPath(new URL('./Cargo.toml', import.meta.url)), '--bin', 'krds-default-build', '--', 'build', 'vercel', '--source', source];
const result = spawnSync(program, args, { stdio: 'inherit' });
if (result.error) throw result.error;
process.exit(result.status ?? 1);
