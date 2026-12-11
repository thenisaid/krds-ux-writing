"""Test-only virtual filesystem around the byte-identical original."""
import builtins
import contextlib
import datetime
import io
import json
import os
import sys

spec = json.load(sys.stdin)
base = spec.get('root', '/virtual/krds')
source = os.path.join(os.path.dirname(__file__), 'original/scripts/export-owl.py')
code = builtins.open(source, encoding='utf-8').read()
original_datetime = datetime.datetime

class FixedDatetime(original_datetime):
    @classmethod
    def now(cls, tz=None):
        value = original_datetime.fromisoformat(spec['now'])
        return value if tz is None else value.replace(tzinfo=tz)

datetime.datetime = FixedDatetime
inputs = {
    base + '/jargon-dictionary.json': spec.get('jargonRaw', json.dumps(spec.get('jargon'), ensure_ascii=True)),
    base + '/agency-issues.json': spec.get('issuesRaw', json.dumps(spec.get('issues'), ensure_ascii=True)),
}
files = {}

class Output(io.StringIO):
    def __init__(self, path):
        super().__init__()
        self.path = path
        files[path] = ''
    def write(self, text):
        text.encode('utf-8')
        result = super().write(text)
        files[self.path] = self.getvalue()
        return result

def virtual_open(path, mode='r', **kwargs):
    if 'w' in mode:
        return Output(path)
    if path not in inputs or path in spec.get('missing', []):
        raise FileNotFoundError(2, 'No such file or directory', path)
    return io.StringIO(inputs[path])

builtins.open = virtual_open
stdout = io.StringIO()
error = None
with contextlib.redirect_stdout(stdout):
    try:
        namespace = {'__file__': base + '/scripts/export-owl.py', '__name__': '__main__'}
        exec(compile(code, source, 'exec'), namespace)
    except BaseException as exc:
        error = {'type': type(exc).__name__, 'message': str(exc)}
result = {'stdout': stdout.getvalue(), 'stderr': '', 'status': 0, 'files': files}
if error is not None:
    result['error'] = error
    result['status'] = 1
    result['stderr'] = error['type'] + ': ' + error['message'] + '\n'
sys.stdout.write(json.dumps(result, ensure_ascii=True))

