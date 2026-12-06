// Characterization-only transport: JSON.stringify preserves unpaired UTF16 units.
import original from './reference.cjs';
export function utf16Api(input: string): string {
  const spec = JSON.parse(input);
  let result;
  if (spec.fn === 'normalizePath') result = original.NAV.normalizePath(spec.value);
  else if (spec.fn === 'pathForFile') result = original.NAV.pathForFile(spec.value);
  else if (spec.fn === 'basePaths') result = original.basePaths(spec.context, spec.value);
  else if (spec.fn === 'normalizeDictionary') result = original.fullScope(null).normalize(spec.value);
  else if (spec.fn === 'fullRows') result = original.fullScope(null).rows(original.fullScope(spec.value).entries());
  return JSON.stringify(result);
}
