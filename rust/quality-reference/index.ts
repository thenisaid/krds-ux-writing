import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const reference = require('./reference.cjs');
export function scenario(input: unknown): unknown {
  return reference.scenario(input);
}
