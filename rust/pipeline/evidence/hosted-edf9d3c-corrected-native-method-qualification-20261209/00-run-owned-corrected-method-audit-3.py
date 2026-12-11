"""Retain each owned audit's source and full streams, with no blanket build flag."""
import json
from pathlib import Path
import runpy
import sys

globals().update(runpy.run_path(str(Path(__file__).with_name("00-corrected-native-method-common-3.py"))))
label, source_name = sys.argv[1:]
source_path = OUT / source_name
assert source_path.parent == OUT
before = seal(source_path)
cmd, stdout = command(label, [sys.executable, str(source_path)], timeout=900)
after = checked(source_path, before)
wrapper = dump(label + "-runner-custody.json", {"schema": "krds/owned-corrected-native-method-audit-custody@1",
    "task_id": TASK, "dispatch_id": DISPATCH, "source_before": before, "source_after": after,
    "runner_source": seal(Path(__file__)), "common_source": seal(OUT / "00-corrected-native-method-common-3.py"),
    "actual_audit_command": cmd,
    "nested_authorized_probe_build_or_execution_is_identified_in_its_own_command_receipt": True})
print(json.dumps({"wrapper": wrapper, "command": cmd, "stdout": stdout.decode("utf8", "replace")}))
raise SystemExit(cmd["exit_code"] if cmd["exit_code"] is not None else 1)


