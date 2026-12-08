from pathlib import Path
import difflib
import hashlib
import json
import os
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[3]
B = Path(__file__).resolve().parent
Q = ROOT / "rust/pipeline/evidence/hosted-cd4f865-current-qualification-20261208"
ENV = {**os.environ, "GIT_OPTIONAL_LOCKS": "0"}


def seal(path):
    info = path.lstat()
    assert stat.S_ISREG(info.st_mode) and info.st_nlink == 1
    raw = path.read_bytes()
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(), "mode": stat.S_IMODE(info.st_mode)}


def bind(path):
    return {"path": str(path.relative_to(ROOT)), **seal(path)}


prior_path = Q / "27-final-source-repair-checkpoint.json"
prior = json.loads(prior_path.read_bytes())
for relative, row in prior["source_repairs"].items():
    assert seal(ROOT / relative) == row["after"], relative
relative = "rust/upstream-qualification/src/callback_probe.rs"
before = subprocess.check_output(["git", "show", prior["published_parent"] + ":" + relative], cwd=ROOT, env=ENV)
after = (ROOT / relative).read_bytes()
expected = before.replace(b'.map_err(|()| "production callback deadline expired before local mock headers")?;',
    b'.map_err(|port::ApiDeadlineExpired| {\n            "production callback deadline expired before local mock headers"\n        })?;')
expected = expected.replace(b'.map_err(|()| "production callback deadline expired during local mock read")?;',
    b'.map_err(|port::ApiDeadlineExpired| {\n                        "production callback deadline expired during local mock read"\n                    })?;')
assert expected == after and expected != before
retained = Q / "33-corrected-deadline-callers"
retained.mkdir()
patch = retained / "callback-probe.patch.asset"
patch.open("xb").write("".join(difflib.unified_diff(before.decode().splitlines(True), after.decode().splitlines(True),
                                               fromfile=relative + "-before", tofile=relative + "-after")).encode())
for number in [366, 367]:
    receipt = next(p for p in B.glob(str(number) + "-*.json") if not p.name.endswith(("source-before.json", "source-after.json")))
    row = json.loads(receipt.read_bytes())
    assert row["exit_code"] == 0 and not row["timed_out"] and row["observed_inputs_unchanged"]
    for path in [receipt, *[ROOT / item["path"] for item in row["streams"].values()],
                 *[ROOT / item["path"] for item in row["source_observations"].values()]]:
        target = retained / path.name
        target.open("xb").write(path.read_bytes())
        target.chmod(seal(path)["mode"])
        assert seal(target) == seal(path)
    prior["verified_commands"][str(number)] = {"original_receipt": bind(receipt), "retained_receipt": bind(retained / receipt.name),
                                               "command": row["command"], "exit_code": 0, "source_selection_command": False,
                                               "streams": row["streams"]}
prior["source_repairs"][relative] = {"before": {"bytes": len(before), "sha256": hashlib.sha256(before).hexdigest()},
                                     "after": seal(ROOT / relative), "patch": bind(patch)}
refusal = Q / "32-first-exact-candidate-7-compile-refusal/refusal.json"
assert json.loads(refusal.read_bytes())["full_qualification_passed"] is False
runtime_path = Q / "31-current-cloudflare-full-runtime.json"
runtime = json.loads(runtime_path.read_bytes())
assert runtime["passed"] and runtime["failures"] == [] and runtime["skipped"] == []
baseline = json.loads((ROOT / prior["preservation_baseline"]["path"]).read_bytes())
for group in ["canonical_67_locks", "original_proof_and_app_state_inputs"]:
    for relative, expected in baseline[group].items():
        assert seal(ROOT / relative) == expected, relative
shared = Path(subprocess.check_output(["git", "rev-parse", "--git-path", "index"], cwd=ROOT, env=ENV).decode().strip())
assert seal(shared) == prior["shared_index"]
prior.update(schema="krds/current-corrected-deadline-callers-checkpoint@1",
             previous_thirteen_source_repair_checkpoint=bind(prior_path),
             first_exact_candidate_7_compile_refusal=bind(refusal),
             first_exact_candidate_7_full_qualification_remains_failed=True,
             exact_expiry_error_class_matched_without_changing_error_text_or_timer_behavior=True,
             actual_complete_cloudflare_runtime=bind(runtime_path),
             actual_cloudflare_full_runtime_command=bind(B / "362-actual-current-cloudflare-complete-wasm-runtime.json"),
             same_production_sources_and_WASM_allow_reuse_of_complete_cloudflare_runtime=True,
             next_private_candidate_8_complete_upstream_gate_pending=True,
             source_repair_checks_passed=True)
path = Q / "33-final-corrected-source-repair-checkpoint.json"
path.open("x").write(json.dumps(prior, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"checkpoint": bind(path), "source_repairs": len(prior["source_repairs"]),
                  "first_failure_preserved": True, "shared_index_unchanged": True}))
