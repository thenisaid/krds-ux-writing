import {python} from './common.js';

export function exportOwlErrors(input) {
  return python('owl-json-process.py', input, input.seed ?? 0);
}
