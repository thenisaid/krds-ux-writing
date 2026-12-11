// Source URLs belong to a bound source layout; the reached fault and frames stay exact.
import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { pathToFileURL } from 'node:url';
import { formatHostFrame, formatStackFromHostFields } from './07-source-derived-stack-grammar-v2.mjs';

const metadata = JSON.parse(fs.readFileSync(new URL('./06-source-derived-stack-sites-host-flags-v2.json', import.meta.url)));
const prefix = 'rust/upstream-reference/fd64901/';
const hash = raw => createHash('sha256').update(raw).digest('hex');
export function renderProfileTrace(trace, sourceLayout) {
  if (!sourceLayout || !path.isAbsolute(sourceLayout.reference_root)
      || sourceLayout.source_manifest_sha256 !== '90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696') {
    throw new Error('source URI layout lacks its unchanged original manifest');
  }
  const sources = [];
  const frames = trace.frames.map(frame => {
    const site = metadata.source_sites[frame.site_id];
    if (!site) throw new Error('unknown reached source site');
    if (frame.fields.file !== site.location.source_url || frame.fields.line !== site.location.line
        || frame.fields.column !== site.location.column) throw new Error('frame differs from its compiler-bound source position');
    const fields = { ...frame.fields };
    if (site.source_key.startsWith('node:')) {
      const code = process.binding('natives')[site.source_key.slice(5)];
      if (typeof code !== 'string' || Buffer.byteLength(code) !== site.source.bytes
          || hash(Buffer.from(code)) !== site.source.sha256) throw new Error('actual host builtin source differs from the bound compiler site');
    } else {
      if (!site.source_key.startsWith(prefix)) throw new Error('source site escaped its immutable version');
      const relative = site.source_key.slice(prefix.length);
      const filename = path.join(sourceLayout.reference_root, relative);
      const before = fs.lstatSync(filename, { bigint: true });
      if (!before.isFile() || before.nlink !== 1n) throw new Error('nonordinary profile source site');
      const raw = fs.readFileSync(filename);
      const after = fs.lstatSync(filename, { bigint: true });
      if (before.ino !== after.ino || before.mtimeNs !== after.mtimeNs || before.mode !== after.mode
          || raw.length !== site.source.bytes || hash(raw) !== site.source.sha256
          || Number(after.mode & 0o7777n) !== site.source.mode) throw new Error('profile site source bytes or mode changed');
      fields.file = pathToFileURL(filename).href;
      sources.push({ source_key: site.source_key, source_url: fields.file,
        bytes: raw.length, sha256: hash(raw), mode: site.source.mode });
    }
    return { site_id: frame.site_id, fields, rendered: formatHostFrame(fields) };
  });
  const { name, message } = trace.recorded_error;
  const stack = formatStackFromHostFields(name, message, frames.map(frame => frame.fields));
  return { ...trace, frames, recorded_error: { ...trace.recorded_error, stack },
    stack_UTF16_units: Array.from({ length: stack.length }, (_, index) => stack.charCodeAt(index)),
    stack_UTF8_encoding: { bytes: Buffer.byteLength(stack), sha256: hash(Buffer.from(stack)), base64: Buffer.from(stack).toString('base64') },
    independently_bound_source_layout: sources, recorded_stack_replacement_or_normalization: false };
}
