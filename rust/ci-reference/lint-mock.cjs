#!/usr/bin/env node
// Optional scripted process outcomes exercise CI's fail-closed boundaries.
const fs = require('node:fs');
const path = require('node:path');
const input = JSON.parse(fs.readFileSync(process.env.CI_CASE_FILE, 'utf8'));
const file = process.argv.at(-1);
const name = path.relative(process.cwd(), file);
const base = name.startsWith('work/base.');
const mock = base ? input.baseMock : (input.prMocks || {})[name];
if (mock) {
  process.stdout.write(mock.stdout || '');
  process.stderr.write(mock.stderr || '');
  process.exit(mock.code || 0);
}
require(path.join(process.env.CI_SOURCE_ROOT, 'bin/krds-lint'));
