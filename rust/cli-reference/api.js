// Process adapter for the extensionless original, which analyze does not inventory.
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../..');
export function runCli(input) {
  const result=spawnSync(process.execPath,[path.join(root,'bin/krds-lint'),...input.args],{
    cwd:input.cwd,input:Buffer.from(input.stdinBase64,'base64'),encoding:'utf8',maxBuffer:32*1024*1024
  });
  if(result.error)throw result.error;
  return {status:result.status,stdout:result.stdout,stderr:result.stderr};
}
