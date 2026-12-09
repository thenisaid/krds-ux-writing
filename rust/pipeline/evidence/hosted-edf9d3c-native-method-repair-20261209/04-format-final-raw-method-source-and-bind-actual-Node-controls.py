"""Format only the reviewed sources and bind new host controls to actual tool bytes."""
from pathlib import Path
import hashlib
import json
import stat
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BASELINE = json.loads((OUT / "00-before-functional-source-originals-five-indices-and-first-failures.json").read_bytes())
SOURCES = list(BASELINE["source_before"])


def seal(path):
    raw = path.read_bytes()
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


def check_protected():
    for name, row in BASELINE["protected_404_before"].items():
        if name not in SOURCES:
            assert seal(ROOT / name) == row, name
    for name, row in BASELINE["original_178_before"].items():
        assert seal(ROOT / name) == row, name
    for name, row in BASELINE["five_existing_indices_before"].items():
        assert seal(Path(row["path"])) == {key: row[key] for key in ("bytes", "sha256", "mode")}, name


check_protected()
before_format = {name: seal(ROOT / name) for name in SOURCES}
format_command = ["rustup", "run", "1.99.1", "rustfmt", "--edition", "2024", *SOURCES]
formatted = subprocess.run(format_command, cwd=ROOT, capture_output=True, check=False, timeout=60)
(OUT / "04-final-source-format.stdout").open("xb").write(formatted.stdout)
(OUT / "04-final-source-format.stderr").open("xb").write(formatted.stderr)
assert formatted.returncode == 0
after_format = {name: seal(ROOT / name) for name in SOURCES}
assert (ROOT / SOURCES[1]).read_bytes() == (ROOT / SOURCES[2]).read_bytes()
node = Path("/opt/homebrew/Cellar/node@22/22.23.5_1/bin/node")
libnode = Path("/opt/homebrew/Cellar/node@22/22.23.5_1/lib/libnode.127.dylib")
script = OUT / "02-actual-Node-raw-method-type-controls.mjs"
core = ROOT / "rust/pipeline/evidence/hosted-238f5bc-native-method-counterpart-20261209/02-exact-unchanged-Request-construction-block.mjs"
tools = {str(path): seal(path) for path in (node, libnode, script, core)}
assert tools[str(node)]["sha256"] == "722311ef9cea5bae78ad7583b102ba86e2c856893da383530cdc5e93d711442b"
assert tools[str(libnode)]["sha256"] == "b387a9d085538ffe9e8b0837deb7f4a37af8b316e7457a999ac6bbba5474ff28"
assert tools[str(core)]["sha256"] == "2f740028b107c5a19c6d848d90ea6a3156e491a1d2b99b085fa5fef320437839"
command = [str(node), str(script)]
control = subprocess.run(command, cwd=ROOT, capture_output=True, check=False, timeout=60)
stdout, stderr = OUT / "04-source-bound-actual-Node-controls.stdout", OUT / "04-source-bound-actual-Node-controls.stderr"
stdout.open("xb").write(control.stdout)
stderr.open("xb").write(control.stderr)
assert control.returncode == 0
host = json.loads(control.stdout)
assert host["Node_version"] == "v22.23.5" and host["actual_executable"] == str(node)
assert len(host["actual_records"]) == 12 and len(host["exact_repeat_pairs"]) == 6
assert all(row["equal"] for row in host["exact_repeat_pairs"])
assert not host["original_or_provider_handlers_executed"]
after_tools = {str(path): seal(path) for path in (node, libnode, script, core)}
assert after_tools == tools
assert {name: seal(ROOT / name) for name in SOURCES} == after_format
check_protected()
record = {"schema": "krds/final-raw-method-source-and-bound-actual-Node-controls@1", "passed": True,
          "published_parent": BASELINE["parent"], "format_command": format_command,
          "format_exit": formatted.returncode, "source_before_format": before_format,
          "source_after_format_and_Node_controls": after_format,
          "Node_command": command, "Node_exit": control.returncode,
          "actual_Node_and_libnode_and_control_sources_before": tools,
          "actual_Node_and_libnode_and_control_sources_after": after_tools,
          "actual_Node_complete_stdout": {"path": str(stdout.relative_to(ROOT)), **seal(stdout)},
          "actual_Node_complete_stderr": {"path": str(stderr.relative_to(ROOT)), **seal(stderr)},
          "actual_12_observations_and_6_exact_repeat_pairs": True,
          "exploratory_prior_72_command_preserved_but_not_an_immediate_tool_snapshot": True,
          "all_other_404_original_178_and_five_indices_unchanged": True,
          "bootstrap_7e727f17_manifest_and_existing_ELF_unchanged": True,
          "original_24_provider_wire_skips_reclassified_as_executed": False,
          "whole_migration_or_provider_qualification_claimed": False}
path = OUT / "04-final-reviewed-raw-method-source-and-actual-Node-binding.json"
path.open("x").write(json.dumps(record, indent=2) + "\n")
print(json.dumps({"record": {"path": str(path.relative_to(ROOT)), **seal(path)},
                  "source_after": after_format, "new_actual_Node_observations": 12,
                  "new_actual_Node_exact_pairs": 6, "originals_and_five_indices_preserved": True}))
