"""Execute the original explicit checks; browser measurements are separate."""
import contextlib
import io
import json
import os
import sys
results = json.load(sys.stdin)
source = os.path.join(os.path.dirname(__file__), 'original/krds-extension/scripts/verify-real-chrome.py')
code = open(source, encoding='utf-8').read()
code = code[code.index('print(json.dumps(results'):]
stdout, stderr = io.StringIO(), io.StringIO()
status = 0
error = None
with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
    try:
        exec(compile(code, source, 'exec'), {'results': results, 'json': json, 'sys': sys})
    except SystemExit as exc:
        status = exc.code
    except BaseException as exc:
        error = {'type': type(exc).__name__, 'message': str(exc)}
        status = 1
        stderr.write(error['type'] + ': ' + error['message'] + '\n')
out = {'stdout': stdout.getvalue(), 'stderr': stderr.getvalue(), 'status': status}
if error is not None:
    out['error'] = error
print(json.dumps(out, ensure_ascii=True))

