import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import v8 from 'node:v8';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../..');
const sourceMaps = JSON.parse(fs.readFileSync(path.join(here, '01-actual-node-source-positions.json'))).source_maps;
const key = process.argv[2];
const entry = sourceMaps[key];
if (!entry) throw new Error('explicit frozen compiler source identity required');
const code = fs.readFileSync(path.join(root, entry.source.path), 'utf8');
// Startup modules have already compiled. Print only subsequent source-only
// compilations, including anonymous functions; never link/evaluate a callback.
v8.setFlagsFromString('--print-bytecode --print-bytecode-filter=*');
let status;
if (key.startsWith('node:')) {
  const script = new vm.Script(code, { filename: entry.source_url });
  status = script instanceof vm.Script ? 'compiled without runInContext/runInThisContext' : 'unavailable';
} else {
  const module = new vm.SourceTextModule(code, { identifier: entry.source_url });
  status = module.status;
}
v8.setFlagsFromString('--no-print-bytecode');
process.stderr.write(JSON.stringify({ schema: 'krds/source-only-v8-bytecode-site-research@1', key, source: entry.source,
  source_url: entry.source_url, compile_status: status, original_callbacks_executed: false,
  actual_Node_version: process.version, exec_args: process.execArgv,
  effective_print_flags: '--print-bytecode --print-bytecode-filter=* enabled only around memory compilation' }) + '\n');
