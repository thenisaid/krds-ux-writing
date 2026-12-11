import original from './reference.cjs';

export function normalizePath(input: string): string { return original.NAV.normalizePath(JSON.parse(input)); }
export function pathForFile(input: string): string { return original.NAV.pathForFile(JSON.parse(input)); }
export function labelProblems(input: string): string { return JSON.stringify(original.NAV.labelProblems(JSON.parse(input))); }
export function activeTabFor(input: string): string { return JSON.stringify(original.NAV.activeTabFor(JSON.parse(input))); }
export function activeSubFor(input: string): string { return JSON.stringify(original.NAV.activeSubFor(JSON.parse(input))); }
export function ariaCurrentFor(input: string): string { return JSON.stringify(original.NAV.ariaCurrentFor(JSON.parse(input))); }
export function basePaths(context: string, input: string): string { return JSON.stringify(original.basePaths(JSON.parse(context),JSON.parse(input))); }
export function parseDerivedGuide(input: string): string { return JSON.stringify(original.parse(input)); }
export function renderArchive(input: string): string { return original.render(JSON.parse(input)); }
export function buildFullEntries(input: string): string { return JSON.stringify(original.fullScope(JSON.parse(input)).entries()); }
export function renderFullRows(input: string): string { return original.fullScope(null).rows(JSON.parse(input)); }
export function normalizeDictionary(input: string): string { return original.fullScope(null).normalize(JSON.parse(input)); }
export function buildVisNode(input: string): string { return JSON.stringify(original.graphScope.buildVisNode(JSON.parse(input))); }
export function buildVisEdge(input: string, index: number): string { return JSON.stringify(original.graphScope.buildVisEdge(JSON.parse(input),index)); }
