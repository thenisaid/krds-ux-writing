// Characterization-only facade: errors are data so class and message are compared exactly.
import original from './graph-boundary-reference.cjs';
export function graphBoundary(input: string): string { return original.graphBoundary(input); }
