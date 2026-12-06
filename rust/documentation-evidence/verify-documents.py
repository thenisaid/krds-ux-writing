#!/usr/bin/env python3
"""Check document meaning, commands, quoted output, links and original copies."""
import gzip
import importlib.util
import json
from pathlib import Path
import re
import sys
from urllib.parse import unquote, urlsplit
sys.dont_write_bytecode = True

def module(name, filename):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(filename))
    value = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(value)
    return value

audit = module('doc_audit', 'audit-docs.py')
formatting = module('doc_formatting', 'format-documents.py')

def main():
    before = json.loads((audit.OUT / 'before.json').read_text())
    after = json.loads((audit.OUT / 'after.json').read_text())
    plan = json.loads((audit.OUT / 'formatting-plan.json').read_text())
    plans = {r['path']: r for r in plan['rows']}
    after_rows = {r['input']['path']: r for r in after['rows']}
    rows = []
    for row in before['rows']:
        name = row['input']['path']
        original = (audit.ROOT / row['input']['snapshot']).read_bytes().decode('utf-8')
        raw, entry = audit.consume(name, 'independent-content-verification', True)
        current = raw.decode('utf-8')
        change = plans[name]
        expected = formatting.projection(original)
        if change['normal_prose_edits']:
            expected = expected.replace('tests for BOTH paths', 'tests for both paths')
        for update in change['source_path_updates']:
            expected = expected.replace(update['before'], update['after'])
        projected = formatting.projection(current)
        original_lines = original.splitlines(keepends=True)
        final_lines = current.splitlines(keepends=True)
        protected = formatting.fence_states(original_lines)
        fence_equal = (len(original_lines) == len(final_lines)
            and all(a == b for a, b, flag in zip(original_lines, final_lines, protected) if flag))
        quotes_equal = formatting.QUOTE.findall(original) == formatting.QUOTE.findall(current)
        hashes = lambda s: re.findall(r'\b(?:[a-f0-9]{64}|[a-f0-9]{40})\b', s)
        numbers = lambda s: re.findall(r'\d+(?:[.,/]\d+)*', s)
        severities = lambda s: re.findall(r'\bP[0-3]\b', s)
        links = []
        old_links = list(formatting.LINK.finditer(original))
        new_links = list(formatting.LINK.finditer(current))
        if len(old_links) != len(new_links):
            raise ValueError('Link count changed')
        for old, new in zip(old_links, new_links):
            old_label, old_url = old.groups()
            new_label, new_url = new.groups()
            parsed = urlsplit(unquote(old_url))
            local = None
            if not parsed.scheme and not parsed.netloc and parsed.path:
                local = str((audit.ROOT / name).parent.joinpath(parsed.path).resolve())
            links.append({'before': old_url, 'after': new_url,
                'decoded_destination_equal': unquote(old_url) == unquote(new_url),
                'visible_label_equal': old_label.replace('`', '') == new_label.replace('`', ''),
                'local_destination': local,
                'local_exists_at_check': Path(local).exists() if local else None})
        warnings = lambda r: [(i['type'],i['severity'],i['category'],i['match'],i['message'])
                             for i in r['issues'] if i['severity'] == 'warning']
        data = {'path': name, 'before_sha256': row['input']['sha256'], 'after_sha256': entry['sha256'],
            'current_matches_linted_after': entry['sha256'] == after_rows[name]['input']['sha256'],
            'meaning_equal_except_reviewed_edits': expected == projected,
            'fences_and_commands_exact': fence_equal, 'quoted_text_exact': quotes_equal,
            'recorded_hash_strings_exact': hashes(original) == hashes(current),
            'recorded_number_sequences_exact': numbers(expected) == numbers(projected),
            'severity_markers_exact': severities(original) == severities(current),
            'warnings_unchanged': warnings(row) == warnings(after_rows[name]), 'links': links,
            'normal_prose_edits': change['normal_prose_edits'],
            'source_path_updates': change['source_path_updates']}
        data['passed'] = all(data[k] for k in ('current_matches_linted_after',
            'meaning_equal_except_reviewed_edits','fences_and_commands_exact','quoted_text_exact',
            'recorded_hash_strings_exact','recorded_number_sequences_exact','severity_markers_exact','warnings_unchanged')) and all(
                r['decoded_destination_equal'] and r['visible_label_equal'] for r in links)
        rows.append(data)
    manifest_raw, manifest_entry = audit.consume('rust/fixture-assets/bundle/manifest.json',
                                                'original-document-archive-verification', True)
    manifest = json.loads(manifest_raw)
    entries = {r['path_utf8']: r for r in manifest['entries'] if r.get('path_utf8')}
    originals = []
    for name in ('CLAUDE.md','TESTING.md','offline-app/electron/README.md'):
        archived_name = 'rust/reference-project/' + name
        declared = entries[archived_name]
        archive_path = 'rust/fixture-assets/bundle/objects/' + declared['sha256'] + '.gz'
        archive_raw, archive_entry = audit.consume(archive_path, 'original-document-archive-object')
        decoded = gzip.decompress(archive_raw)
        base = audit.git('show', audit.BASE + ':' + name)
        originals.append({'base_path': name, 'archive_path': archived_name,
            'archive_object': archive_entry, 'declared_sha256': declared['sha256'],
            'decoded_sha256': audit.sha(decoded), 'base_sha256': audit.sha(base),
            'matches_exact_base_bytes': decoded == base,
            'matches_manifest': audit.sha(decoded) == declared['sha256'] and len(decoded) == declared['bytes']})
    passed = all(r['passed'] for r in rows) and all(r['matches_exact_base_bytes'] and r['matches_manifest'] for r in originals)
    audit.save('content-verification.json', {'passed': passed, 'documents': rows,
        'original_archive_manifest': manifest_entry, 'original_documents': originals,
        'limitations': ['Document projection is a bounded formatting check, not a full Markdown renderer.',
            'Local destination existence is recorded; no hosted URL or deployment was executed.',
            'Existing historical/fixture-materialized links can be absent in the working checkout.']})
    print(json.dumps({'passed': passed, 'documents': len(rows),
                      'original_document_archives': len(originals),
                      'failed_documents': [r['path'] for r in rows if not r['passed']]}, indent=2))

if __name__ == '__main__':
    main()
