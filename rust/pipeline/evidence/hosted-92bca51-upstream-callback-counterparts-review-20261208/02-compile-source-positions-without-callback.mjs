import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { pathToFileURL, fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../..');
const baseline = JSON.parse(fs.readFileSync(path.join(here, '00-research-inputs-ready.json')));
const handler = process.argv[2];
const name = handler === 'vercel' ? 'api/generate.js' : handler === 'cloudflare' ? 'functions/api/generate.js' : null;
if (!name) throw new Error('explicit source-only compiler handler required');
const row = baseline.source_snapshots['rust/upstream-reference/fd64901/source/' + name];
const source = fs.readFileSync(path.join(root, row.snapshot.path), 'utf8');
const module = new vm.SourceTextModule(source, { identifier: pathToFileURL(path.join(root, row.original.path)).href });
// The source module is not linked or evaluated. No upstream callback executes.
process.stderr.write(JSON.stringify({ schema: 'krds/source-only-v8-compiler-observation@1', handler,
  module_status: module.status, original_callbacks_executed: false, native_rust_executed: false,
  source: row.snapshot, source_url: module.identifier, actual_Node_version: process.version,
  exec_args: process.execArgv }) + '\n');
