"""Extract source-frame presentation, excluding record values and final errors."""
import json
from pathlib import Path
here = Path(__file__).resolve().parent
frames = json.loads((here / 'owl-trace-frames.json').read_text())
sites = {
    'required_entries': 'missing-entries', 'required_issues': 'missing-issues',
    'len_entries': 'bad-entries-type', 'issue_get': 'bad-issue',
    'categories_membership': 'bad-entry', 'categories_insert': 'list-category',
    'term_contains': 'int-banned', 'issue_add': 'null-original',
    'serialize': 'int-category', 'parse_xml': 'invalid-control',
    'parse_jargon': 'malformed-json', 'read_jargon': 'missing-file',
}
assets = {}
for site,name in sites.items():
    frame = frames[name]
    if site == 'serialize':
        frame = frame.replace("argument of type 'int'", "argument of type '{VALUE_TYPE}'")
    assets[site] = frame
# The source uses equivalent adjacent calls for the second input and length.
assets['parse_issues'] = assets['parse_jargon'].replace('line 98,', 'line 99,').replace("jargon_data  = json.load(open(JARGON_PATH,", "issues_data  = json.load(open(ISSUES_PATH,")
assets['read_issues'] = assets['read_jargon'].replace('line 98,', 'line 99,').replace("jargon_data  = json.load(open(JARGON_PATH,", "issues_data  = json.load(open(ISSUES_PATH,")
(here.parent / 'assets/python-trace-frames.json').write_text(json.dumps(assets, ensure_ascii=False, indent=2) + '\n')

