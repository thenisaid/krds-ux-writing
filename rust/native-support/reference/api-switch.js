import fs from 'node:fs';
import path from 'node:path';
import {spawnSync} from 'node:child_process';
import {fixtureRoot, installFiles, envSnapshot, referenceRoot} from './common.js';
export function switchAi(input) {
  const root = fixtureRoot(input);
  installFiles(root, input.files);
  const source = path.join(referenceRoot, 'original/scripts/switch-ai-mode.sh');
  const script = path.join(root, 'scripts/switch-ai-mode.sh');
  fs.copyFileSync(source, script);
  const steps = [];
  for (const args of input.steps || [[]]) {
    const result = spawnSync('bash', [script, ...args], {cwd: root, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024});
    if (result.error) throw result.error;
    steps.push({stdout: result.stdout, stderr: result.stderr, status: result.status, files: envSnapshot(root)});
  }
  return steps;
}

