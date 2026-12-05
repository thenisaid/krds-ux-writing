import {python} from './common.js';
export function validateChrome(input) {
  return python('chrome-reference.py', input);
}

