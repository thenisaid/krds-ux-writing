// Test orchestration only; the original scenario actions and expectations are unchanged.
const fs = require('node:fs');
const path = require('node:path');
const cp = require('node:child_process');
const names = JSON.parse(fs.readFileSync(path.join(__dirname, 'common-selection.json')));
const result = cp.spawnSync(process.execPath,
  [path.join(__dirname, 'common-run.cjs'), process.argv[2], ...names],
  {stdio: 'inherit', env: process.env});
process.exitCode = result.status ?? 1;
