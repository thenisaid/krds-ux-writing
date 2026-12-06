// Verification only: unchanged original handlers, with their existing local mocks.
import { nativeScenario } from '../reference-native/source.mjs';
import { scenario as vercel } from '../reference-edge/source.mjs';
import { scenario as cloudflare } from '../reference-cloudflare/source.mjs';

/** @param {unknown} value @returns {Promise<unknown>} */
export async function deepScenario(value) {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw new TypeError('deep scenario must be an object');
  if (value.platform === 'native') return nativeScenario(value.input);
  if (value.platform === 'vercel') return vercel(value.input);
  if (value.platform === 'cloudflare') return cloudflare(value.input);
  throw new TypeError('unknown deep scenario platform');
}
