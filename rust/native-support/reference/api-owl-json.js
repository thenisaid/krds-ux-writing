import {python} from './common.js';

// Process characterization only: executes the byte-identical source in an owned fixture.
export function exportOwlJson(input) {
  return python('owl-json-process.py', input, input.seed ?? 0);
}
