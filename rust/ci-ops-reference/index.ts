// Characterization only: execute the original workflow steps with local sinks.
import { runOriginal } from './reference.mjs';
export async function scenario(input: unknown): Promise<unknown> {
  return runOriginal(input);
}
