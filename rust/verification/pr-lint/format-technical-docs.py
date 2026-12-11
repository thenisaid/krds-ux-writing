"""Task-only Markdown formatting, using the unchanged native prose linter.

Technical identifiers become code spans; link destinations retain exact case
through normal URL encoding. Immutable records and captured sources are not
inputs to this formatter. It never changes the selection or linting rules.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

binary = Path('rust/cli/target/release/krds-lint').resolve()
paths = [Path(p) for p in sys.argv[1:]]
changes = []

def lint(path):
    result = subprocess.run([str(binary), '--json', str(path)], capture_output=True, check=False)
    if not result.stdout:
        raise RuntimeError(f'No complete lint JSON for {path}')
    return json.loads(result.stdout)

def link(match):
    label, destination = match.groups()
    label = re.sub(r'\b[A-Z]{4,}\b', lambda x: x.group().lower(), label)
    # Encoding an ASCII letter does not change the destination filename.
    destination = re.sub(r'[A-Z]{4,}',
        lambda x: ''.join(f'%{ord(c):02X}' for c in x.group()), destination)
    return f'[{label}]({destination})'

def unit_index(text, units):
    count = 0
    for index, character in enumerate(text):
        if count == units:
            return index
        count += len(character.encode('utf-16-le', 'surrogatepass')) // 2
    if count == units:
        return len(text)
    raise ValueError('Invalid UTF-16 diagnostic position')

for path in paths:
    original = path.read_text()
    # Do not rewrite code fences, commands or literal quoted output.
    in_fence = False
    lines = []
    for line in original.splitlines(keepends=True):
        if re.match(r'^\s*(```|~~~)', line):
            in_fence = not in_fence
        lines.append(line if in_fence else re.sub(r'\[([^\]\n]*)\]\(([^)\n]+)\)', link, line))
    text = ''.join(lines)
    if text != original:
        path.write_text(text)
    report = lint(path)
    issues = [i for i in report['issues'] if i['severity'] == 'error']
    if any(i['type'] not in {'english-only-label', 'error-code-standalone'} for i in issues):
        raise ValueError(f'Nontechnical prose errors require review: {path}')
    lines = text.splitlines(keepends=True)
    for issue in sorted(issues, key=lambda i: (i['line'], i['col']), reverse=True):
        row = issue['line'] - 1
        start = unit_index(lines[row], issue['col'] - 1)
        value = issue['match']
        if lines[row][start:start + len(value)] != value:
            raise ValueError(f'Diagnostic text changed: {path}:{issue["line"]}')
        lines[row] = lines[row][:start] + '`' + value + '`' + lines[row][start + len(value):]
    output = ''.join(lines)
    if output != original:
        path.write_text(output)
        final = lint(path)
        changes.append({'path': str(path), 'formatted_identifiers': len(issues),
            'remaining_errors': final['summary']['errors']})
        if final['summary']['errors']:
            raise ValueError(f'Formatting left unresolved errors: {path}')

Path('rust/verification/pr-lint/technical-formatting.json').write_text(
    json.dumps(changes, ensure_ascii=False, indent=2) + '\n')
print(json.dumps({'files': len(changes), 'prose_rules_unchanged': True}))
