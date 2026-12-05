import {python} from './common.js';
export function exportOwl(input) {
  return python('owl-reference.py', input, input.seed ?? 0);
}

