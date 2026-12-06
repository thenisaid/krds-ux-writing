"""Full unchanged official Python Playwright/native process pairs, entirely local."""
import base64
import hashlib
import importlib.metadata
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import time

HERE = Path(__file__).resolve().parent
SUPPORT = HERE.parent
PROJECT = SUPPORT.parent.parent
EVIDENCE = SUPPORT / 'evidence'
RUN = HERE / 'runs/full-python-chrome'
CHROMIUM = Path('/Users/7457948/Library/Caches/ms-playwright/chromium-1254/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing')
NATIVE = SUPPORT / 'target/release/krds-native-support'
LAUNCHER = SUPPORT / 'target/release/examples/guarded_chromium'
SERVER = SUPPORT / 'target/release/examples/fixture_server'
BROWSE = Path('/Users/7457948/.claude/skills/gstack/browse/dist/browse')
ORIGINAL = HERE / 'original/krds-extension/scripts/verify-real-chrome.py'


def hashes(root):
    return {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(root.rglob('*')) if p.is_file()}


def server(root, name):
    with socket.socket() as probe:
        if probe.connect_ex(('127.0.0.1', 8300)) == 0:
            raise RuntimeError('Port 8300 is already owned; no other server will be stopped')
    log = (EVIDENCE / (name + '-server.log')).open('wb')
    process = subprocess.Popen([str(SERVER), str(root)], stdout=log, stderr=log)
    for _ in range(50):
        if process.poll() is not None:
            raise RuntimeError('Owned fixture server exited before readiness')
        with socket.socket() as probe:
            if probe.connect_ex(('127.0.0.1', 8300)) == 0:
                return process, log
        time.sleep(.05)
    process.terminate()
    process.wait()
    raise RuntimeError('Owned fixture server did not become ready')


def stop_server(pair):
    process, log = pair
    process.terminate()
    process.wait(timeout=10)
    log.close()


def install_original(extension):
    (extension / 'scripts').mkdir(parents=True, exist_ok=True)
    script = extension / 'scripts/verify-real-chrome.py'
    shutil.copyfile(ORIGINAL, script)
    assert script.read_bytes() == ORIGINAL.read_bytes()
    return script


def run_pair(name, extension, env):
    script = install_original(extension)
    before = hashes(extension)
    start = time.monotonic()
    original = subprocess.run([str(HERE / 'playwright-env/bin/python'), str(script)], capture_output=True, env=env, timeout=90)
    original_ms = (time.monotonic() - start) * 1000
    start = time.monotonic()
    native = subprocess.run([str(NATIVE), '--root', str(extension), 'verify-real-chrome'], capture_output=True, env={**env, 'KRDS_CHROME_EVIDENCE': str(EVIDENCE / (name + '-native')), 'KRDS_CDP_TRACE': str(EVIDENCE / (name + '-native-cdp.log'))}, timeout=90)
    native_ms = (time.monotonic() - start) * 1000
    out = {'name': name, 'extension_unchanged': before == hashes(extension), 'stdout_exact': original.stdout == native.stdout, 'stderr_exact': original.stderr == native.stderr, 'status_exact': original.returncode == native.returncode, 'original_ms': original_ms, 'native_ms': native_ms}
    for label, process in [('original', original), ('native', native)]:
        (EVIDENCE / (name + '-' + label + '.stdout')).write_bytes(process.stdout)
        (EVIDENCE / (name + '-' + label + '.stderr')).write_bytes(process.stderr)
        stderr = process.stderr.decode('utf-8')
        out[label] = {'stdout': base64.b64encode(process.stdout).decode(), 'stderr': base64.b64encode(process.stderr).decode(), 'status': process.returncode, 'authored_failures': [line for line in stderr.splitlines() if line.startswith('FAIL: ')], 'driver_error': [line for line in stderr.splitlines() if line.startswith('playwright._impl._errors.')], 'non_authored_error': stderr if not stderr.startswith('FAIL: ') else ''}
    out['authored_failures_exact'] = out['original']['authored_failures'] == out['native']['authored_failures']
    print(json.dumps({k: out[k] for k in ['name','stdout_exact','stderr_exact','status_exact','authored_failures_exact']}, ensure_ascii=False), flush=True)
    return out


def mock_html(case):
    backdrop = '' if case in ['backdrop', 'all'] else '<div class="krds-inline-lint-backdrop"></div>'
    live = '' if case == 'timeout-live' else '<div class="sr-only">' + ('0건 발견' if case in ['live', 'all'] else '16건 발견') + '</div>'
    marks = '' if case in ['marks', 'all'] else '<mark class="krds-inline-lint-mark" onclick="showPopover()">당해</mark>'
    text = '' if case == 'empty-popover' else '권장 대체어: 오늘😀'
    button = '' if case == 'timeout-button' else '<button>샘플 텍스트 불러오기</button>'
    show = '' if case == 'hidden-popover' else 'document.querySelector(".krds-inline-lint-popover").style.display="block";'
    return '<!doctype html><html lang="ko"><meta charset="utf-8"><body>' + backdrop + button + live + marks + '<div class="krds-inline-lint-popover" style="display:none;min-width:100px;min-height:20px">' + text + '</div><script>function showPopover(){' + show + '}</script></body></html>'


def main():
    shutil.rmtree(RUN, ignore_errors=True)
    RUN.mkdir(parents=True)
    (RUN / 'profiles').mkdir()
    shutil.copytree(PROJECT / 'rust/dist/site', RUN / 'site')
    shutil.copytree(PROJECT / 'rust/extension/dist', RUN / 'extension')
    cache = HERE / 'playwright-browsers/chromium-1254/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS'
    cache.mkdir(parents=True, exist_ok=True)
    executable = cache / 'Google Chrome for Testing'
    if executable.is_symlink() or executable.exists(): executable.unlink()
    executable.symlink_to(LAUNCHER)
    env = {**os.environ, 'PLAYWRIGHT_BROWSERS_PATH': str(HERE / 'playwright-browsers'), 'KRDS_REAL_CHROMIUM': str(CHROMIUM), 'KRDS_CHROMIUM_EXECUTABLE': str(LAUNCHER), 'TMPDIR': str(RUN / 'profiles'), 'PYTHON_COLORS': '0', 'BROWSE_STATE_FILE': str(HERE / 'browser-session/followup/state.json'), 'GSTACK_CHROMIUM_PATH': str(LAUNCHER)}
    if not env.get('KRDS_REJECT_PROXY', '').startswith('127.0.0.1:'): raise RuntimeError('Local reject proxy missing')
    artifacts = {'site': hashes(RUN / 'site'), 'extension': hashes(RUN / 'extension'), 'source': hashlib.sha256(ORIGINAL.read_bytes()).hexdigest(), 'chromium': hashlib.sha256(CHROMIUM.read_bytes()).hexdigest(), 'launcher': hashlib.sha256(LAUNCHER.read_bytes()).hexdigest(), 'native': hashlib.sha256(NATIVE.read_bytes()).hexdigest(), 'playwright': importlib.metadata.version('playwright'), 'greenlet': importlib.metadata.version('greenlet'), 'proxy': env['KRDS_REJECT_PROXY']}
    (EVIDENCE / 'chrome-followup-consumed-artifacts.json').write_text(json.dumps(artifacts, ensure_ascii=False, indent=2) + '\n')
    records = []
    owned = server(RUN / 'site', 'chrome-followup-product')
    try:
        (HERE / 'browser-session/followup').mkdir(parents=True, exist_ok=True)
        with (EVIDENCE / 'gstack-followup.log').open('wb') as log:
            for args in [['goto', 'http://127.0.0.1:8300/lint.html'], ['snapshot', '-i'], ['console', '--errors'], ['screenshot', str(EVIDENCE / 'gstack-followup.png')]]:
                result = subprocess.run([str(BROWSE), *args], env=env, capture_output=True, timeout=60)
                log.write(result.stdout); log.write(result.stderr)
                if result.returncode: raise RuntimeError('gstack browser step failed: ' + str(args))
        subprocess.run([str(BROWSE), 'stop'], env=env, capture_output=True, timeout=30)
        records.append(run_pair('chrome-followup-success', RUN / 'extension', env))
        records.append(run_pair('chrome-followup-optimized', RUN / 'extension', {**env, 'PYTHONOPTIMIZE': '1'}))
    finally:
        stop_server(owned)
    site = RUN / 'mock-site'
    site.mkdir()
    extension = RUN / 'empty-extension'
    extension.mkdir()
    shutil.copyfile(HERE / 'empty-extension/manifest.json', extension / 'manifest.json')
    owned = server(site, 'chrome-followup-failure')
    try:
        fixtures = HERE / 'chrome-process-fixtures'
        fixtures.mkdir(exist_ok=True)
        for case in ['backdrop', 'live', 'marks', 'hidden-popover', 'empty-popover', 'all', 'timeout-button', 'timeout-live']:
            text = mock_html(case)
            (site / 'lint.html').write_text(text)
            (fixtures / (case + '.html')).write_text(text)
            records.append(run_pair('chrome-followup-' + case, extension, env))
    finally:
        stop_server(owned)
    records.append(run_pair('chrome-followup-no-server', RUN / 'extension', env))
    site_after = hashes(RUN / 'site')
    extension_after = hashes(RUN / 'extension')
    extension_after.pop('scripts/verify-real-chrome.py', None)
    summary = {'pairs': len(records), 'exact_pairs': sum(all(r[k] for k in ['stdout_exact','stderr_exact','status_exact']) for r in records), 'authored_failures_exact_pairs': sum(r['authored_failures_exact'] for r in records), 'site_unchanged': artifacts['site'] == site_after, 'extension_unchanged': artifacts['extension'] == extension_after, 'records': records}
    (EVIDENCE / 'chrome-followup-full-python-pairs.json').write_text(json.dumps(summary, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps({k: summary[k] for k in ['pairs','exact_pairs','authored_failures_exact_pairs','site_unchanged','extension_unchanged']}, indent=2), flush=True)


if __name__ == '__main__':
    main()
