import {spawnSync} from 'node:child_process';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const result=spawnSync(process.execPath,[path.join(root,'node_modules/vitest/vitest.mjs'),'run','--config','rust/domain-reference/extract/vitest.config.mjs'],{cwd:root,stdio:'inherit'});
process.exit(result.status ?? 1);
