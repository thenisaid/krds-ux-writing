// Build-excluded characterization signatures; the implementation calls real originals.
import reference from './native-reference.cjs';
export function navApi(input: string): string { return reference.navApi(input); }
export function promptApi(input: string): string { return reference.promptApi(input); }
export function navCli(input: string): string { return reference.navCli(input); }
export function promptCli(input: string): string { return reference.promptCli(input); }
