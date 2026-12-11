"""Preserve the source assertions while changing only fixture/runner plumbing."""
from pathlib import Path
here = Path(__file__).resolve().parent
source = (here.parents[2] / 'tests/switch-ai-mode-script.test.js').read_text()
target = here / 'source-tests'
target.mkdir(exist_ok=True)
original = source.replace("const ROOT = process.cwd();", "const ROOT = new URL('../original/', import.meta.url).pathname;")
original = original.replace("fs.mkdtempSync(path.join(os.tmpdir(), 'krds-switch-ai-mode-'))", "fs.mkdtempSync(path.join(new URL('../runs/', import.meta.url).pathname, 'krds-switch-ai-mode-'))")
(target / 'original.test.js').write_text(original)
native = original.replace("spawnSync('bash', [scriptPath, mode],", "spawnSync(process.env.KRDS_NATIVE_BINARY, ['--root', path.dirname(path.dirname(scriptPath)), 'switch-ai-mode', mode],")
(target / 'native.test.js').write_text(native)
# Assert the only native-suite change is the runner, not any assertion.
assert [line for line in original.splitlines() if 'expect(' in line] == [line for line in native.splitlines() if 'expect(' in line]

