"""Trace the unchanged Python source independently of facade-only tool coverage."""
import contextlib
import dis
import io
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import types

here = Path(__file__).resolve().parent
source = str(here / 'original/scripts/export-owl.py')
records = [json.loads(line) for line in (here.parent / 'proof/owl-rs/cases.jsonl').read_text().splitlines()]
if len(sys.argv) > 1:
    record = records[int(sys.argv[1])]
    reached = set()
    def trace(frame, event, arg):
        if event == 'line' and frame.f_code.co_filename == source:
            reached.add(frame.f_lineno)
        return trace
    output = io.StringIO()
    sys.stdin = io.StringIO(json.dumps(record['args'][0], ensure_ascii=True))
    with contextlib.redirect_stdout(output):
        sys.settrace(trace)
        runpy.run_path(str(here / 'owl-reference.py'), run_name='__main__')
        sys.settrace(None)
    result = json.loads(output.getvalue())
    assert json.dumps(result, ensure_ascii=True) == json.dumps(record['ok'], ensure_ascii=True)
    print(json.dumps({'lines': sorted(reached), 'exact': True}))
else:
    def executable(code):
        lines = {line for _, line in dis.findlinestarts(code) if line and line > 0}
        for item in code.co_consts:
            if isinstance(item, types.CodeType):
                lines |= executable(item)
        return lines
    code = compile(Path(source).read_text(), source, 'exec')
    possible = executable(code)
    reached = set()
    by_case = []
    for index, record in enumerate(records):
        env = {**os.environ, 'PYTHONHASHSEED': str(record['args'][0]['seed']), 'PYTHON_COLORS': '0'}
        result = subprocess.run([sys.executable, __file__, str(index)], env=env,
                                capture_output=True, text=True, check=True)
        data = json.loads(result.stdout)
        reached.update(data['lines'])
        by_case.append({'id': record['args'][0]['id'], 'lines': len(data['lines']), 'exact': data['exact']})
    print(json.dumps({'source': 'scripts/export-owl.py', 'cases': len(records),
                      'exact_reference_replays': len(by_case), 'executable_lines': len(possible),
                      'reached_executable_lines': len(possible & reached),
                      'unreached_executable_lines': sorted(possible - reached),
                      'method': 'CPython sys.settrace with dis.findlinestarts, recursively including functions',
                      'runtime': sys.version, 'hash_algorithm': sys.hash_info.algorithm,
                      'by_case': by_case}, ensure_ascii=False, indent=2))
