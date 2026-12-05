#!/usr/bin/env python3
"""Apply reviewed formatting from immutable native diagnostics to owned docs."""
import argparse
import difflib
import json
import re
import sys
from urllib.parse import unquote
sys.dont_write_bytecode = True
sys.path.insert(0, str(__import__('pathlib').Path(__file__).resolve().parent))
import importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location('doc_audit', Path(__file__).with_name('audit-docs.py'))
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)

TECHNICAL = {'WASM', 'README', 'HANDOFF', 'PCRE', 'WCAG', 'OWASP', 'STRIDE',
             'ARIA', 'HEAD', 'HTTP', 'MCST', 'PATH', 'CORS', 'IIFE', 'MSVC', 'WINDOWS'}
LINK = re.compile(r'\[([^\]\n]*)\]\(([^)\n]+)\)')
QUOTE = re.compile(r'(?<!\w)("(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])*\'|“[^”\n]*”|‘[^’\n]*’)')

def unit_index(text, units):
    count = 0
    for index, character in enumerate(text):
        if count == units:
            return index
        count += len(character.encode('utf-16-le')) // 2
    if count == units:
        return len(text)
    raise ValueError('Invalid native UTF-16 position')

def fence_states(lines):
    active = None
    protected = []
    for line in lines:
        marker = re.match(r'^\s*(`{3,}|~{3,})', line)
        protected.append(active is not None or marker is not None)
        if marker:
            token = marker.group(1)
            if active is None:
                active = token
            elif token[0] == active[0] and len(token) >= len(active):
                active = None
    return protected

def projection(text):
    # Code spans and URL representation retain the same displayed identifiers.
    text = LINK.sub(lambda m: '[' + m.group(1) + '](' + unquote(m.group(2)) + ')', text)
    return text.replace('`', '').replace('**', '')

def format_document(row):
    name = row['input']['path']
    if name not in audit.DOCUMENTS:
        raise ValueError('Not an owned existing document')
    raw = (audit.ROOT / name).read_bytes()
    if audit.sha(raw) != row['input']['sha256']:
        raise ValueError('Owned document changed after baseline: ' + name)
    original = raw.decode('utf-8')
    lines = original.splitlines(keepends=True)
    protected = fence_states(lines)
    errors = [i for i in row['issues'] if i['severity'] == 'error']
    grouped = {}
    for issue in errors:
        if issue['type'] != 'english-only-label':
            raise ValueError('Unreviewed nontechnical error: ' + name)
        row_index = issue['line'] - 1
        start = unit_index(lines[row_index], issue['col'] - 1)
        end = start + len(issue['match'])
        if lines[row_index][start:end] != issue['match'] or protected[row_index]:
            raise ValueError('Changed diagnostic or protected fence: ' + name)
        if any(m.start() <= start < m.end() for m in QUOTE.finditer(lines[row_index])):
            raise ValueError('Literal quoted text requires separate review: ' + name)
        grouped.setdefault(row_index, []).append((start, end, issue))
    edits, links, prose = [], [], []
    for row_index, diagnostics in grouped.items():
        line = lines[row_index]
        replacements = []
        covered = set()
        for match in LINK.finditer(line):
            label_flags = [n for n, (start, end, _) in enumerate(diagnostics)
                           if match.start(1) <= start < match.end(1)]
            url_flags = [n for n, (start, end, _) in enumerate(diagnostics)
                         if match.start(2) <= start < match.end(2)]
            if not label_flags and not url_flags:
                continue
            for n in label_flags + url_flags:
                if diagnostics[n][2]['match'] not in TECHNICAL:
                    raise ValueError('Nontechnical link diagnostic')
            label, destination = match.groups()
            new_label = '`' + label + '`' if label_flags else label
            new_destination = re.sub(r'[A-Z]{4,}',
                lambda m: ''.join('%' + format(ord(c), '02X') for c in m.group()), destination)
            if unquote(new_destination) != unquote(destination):
                raise ValueError('Link destination changed')
            replacement = '[' + new_label + '](' + new_destination + ')'
            replacements.append((match.start(), match.end(), replacement, 'link-format'))
            links.append({'line': row_index + 1, 'before_label': label, 'after_label': new_label,
                          'before_destination': destination, 'after_destination': new_destination,
                          'decoded_destination_unchanged': True})
            covered.update(label_flags + url_flags)
        for n, (start, end, issue) in enumerate(diagnostics):
            if n in covered:
                continue
            value = issue['match']
            if value in TECHNICAL:
                replacement, kind = '`' + value + '`', 'technical-code-span'
            elif name == 'TESTING.md' and issue['line'] == 140 and value == 'BOTH':
                replacement, kind = '**both**', 'reviewed-prose-emphasis'
                prose.append({'line': 140, 'before': line.rstrip('\r\n'),
                    'before_match': 'BOTH', 'after_match': '**both**',
                    'review': 'Ordinary emphasis, not an identifier; lowercase with bold preserves the instruction to test both branches.'})
            else:
                raise ValueError('Unreviewed prose word: ' + value)
            replacements.append((start, end, replacement, kind))
        previous_end = -1
        for start, end, replacement, kind in sorted(replacements):
            if start < previous_end:
                raise ValueError('Overlapping edits')
            previous_end = end
            edits.append({'line': row_index + 1, 'start_character': start, 'end_character': end,
                          'before': line[start:end], 'after': replacement, 'kind': kind})
        for start, end, replacement, kind in sorted(replacements, reverse=True):
            line = line[:start] + replacement + line[end:]
        lines[row_index] = line
    output = ''.join(lines)
    source_path_updates = []
    if name == 'rust/web-common-report.md':
        old_path, new_path = 'assets/ontology-context.txt', 'assets/ontology-context.asset'
        if output.count(old_path) != 1:
            raise ValueError('Expected the single current ontology source citation')
        asset = audit.consume('rust/web-common/assets/ontology-context.asset',
                              'authorized-ontology-source-path-update')[1]
        if asset['sha256'] != '701590418777019b8c7f8aa46029a5659b82084e842b90ca2047d7e25b88f94d':
            raise ValueError('Ontology asset bytes differ from the reported original')
        output = output.replace(old_path, new_path)
        source_path_updates.append({'line': 20, 'before': old_path, 'after': new_path,
            'asset': asset, 'instruction_message': 'msg_699ba5c3e5f7',
            'review': 'Update the current source citation after the authorized exact-byte asset rename; leave historical evidence unchanged.'})
    before_projection = projection(original)
    if prose:
        before_projection = before_projection.replace('tests for BOTH paths', 'tests for both paths')
    for change in source_path_updates:
        before_projection = before_projection.replace(change['before'], change['after'])
    if before_projection != projection(output):
        raise ValueError('Unexpected normal prose/content change: ' + name)
    # Entire protected fence lines, including commands, remain byte-exact.
    output_lines = output.splitlines(keepends=True)
    if any(lines_before != lines_after for lines_before, lines_after, flag in
           zip(original.splitlines(keepends=True), output_lines, protected) if flag):
        raise ValueError('Fence or command changed')
    return output.encode('utf-8'), {'path': name, 'before_sha256': row['input']['sha256'],
        'after_sha256': audit.sha(output.encode('utf-8')), 'native_errors_before': len(errors),
        'edits': edits, 'links': links, 'normal_prose_edits': prose, 'source_path_updates': source_path_updates,
        'projection_equal_except_reviewed_prose': True, 'protected_fence_lines_unchanged': True}

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--apply', action='store_true')
    args = parser.parse_args()
    baseline = json.loads((audit.OUT / 'before.json').read_text())
    drafts, records, diffs = {}, [], []
    for row in baseline['rows']:
        output, record = format_document(row)
        name = record['path']
        drafts[name] = output
        records.append(record)
        old = (audit.ROOT / name).read_bytes().decode('utf-8')
        diffs.extend(difflib.unified_diff(old.splitlines(keepends=True),
                     output.decode('utf-8').splitlines(keepends=True), fromfile='before/' + name,
                     tofile='after/' + name))
    audit.save('formatting-plan.json', {'binary': baseline['binary'], 'applied': args.apply, 'rows': records})
    (audit.OUT / 'changes.diff').write_text(''.join(diffs))
    for name, output in drafts.items():
        path = audit.OUT / 'target' / 'proposed' / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(output)
    if args.apply:
        # Recheck all ownership inputs before making the first mutation.
        for row in records:
            if audit.sha((audit.ROOT / row['path']).read_bytes()) != row['before_sha256']:
                raise ValueError('Concurrent owned document change')
        for row in records:
            if row['before_sha256'] != row['after_sha256']:
                (audit.ROOT / row['path']).write_bytes(drafts[row['path']])
    print(json.dumps({'documents': len(records), 'changed': sum(r['before_sha256'] != r['after_sha256'] for r in records),
                      'technical_or_link_edits': sum(len(r['edits']) for r in records) - sum(len(r['normal_prose_edits']) for r in records),
                      'reviewed_prose_edits': sum(len(r['normal_prose_edits']) for r in records),
                      'authorized_source_path_updates': sum(len(r['source_path_updates']) for r in records),
                      'applied': args.apply}, indent=2))

if __name__ == '__main__':
    main()
