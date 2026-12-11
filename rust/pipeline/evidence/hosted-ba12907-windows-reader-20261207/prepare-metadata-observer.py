from pathlib import Path
import hashlib
import json
import os
import stat

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent


def seal(path):
    raw = path.read_bytes()
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": hashlib.sha256(raw).hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


receipt = OUT / "14-final-locked-native-cli-build.json"
build = json.loads(receipt.read_bytes())
assert build["exit_code"] == 0 and build["sources_unchanged"]
assert build["shared_index_unchanged"] and not build["changed_immutable_inputs"]
for stream in ["stdout", "stderr"]:
    assert seal(ROOT / build[stream]["path"]) == build[stream]
rows = [json.loads(line) for line in (ROOT / build["stdout"]["path"]).read_text().splitlines()
        if line.startswith("{")]
artifacts = {}
for name in ["krds_pipeline", "krds-pipeline", "serde_json"]:
    matches = [row for row in rows if row.get("reason") == "compiler-artifact"
               and row.get("target", {}).get("name") == name]
    assert len(matches) == 1, name
    artifacts[name] = matches[0]
assert artifacts["krds_pipeline"]["fresh"] is False
assert artifacts["krds-pipeline"]["fresh"] is False
libraries = {}
for name in ["krds_pipeline", "serde_json"]:
    candidates = [Path(path) for path in artifacts[name]["filenames"] if path.endswith(".rlib")]
    assert len(candidates) == 1 and candidates[0].parent.name == "deps", name
    libraries[name] = candidates[0]
cli = Path(artifacts["krds-pipeline"]["executable"])
snapshot = OUT / "native-cli-final.asset"
with snapshot.open("xb") as stream:
    stream.write(cli.read_bytes())
os.chmod(snapshot, stat.S_IMODE(cli.stat().st_mode))
argv = ["rustc", "+1.99.1", "--crate-name", "krds_fixture_metadata_observer",
        "--edition", "2024", str(OUT / "metadata-observer.rs"),
        "-L", "dependency=" + str(libraries["krds_pipeline"].parent),
        "--extern", "krds_pipeline=" + str(libraries["krds_pipeline"]),
        "--extern", "serde_json=" + str(libraries["serde_json"]),
        "-C", "opt-level=2", "-o", str(OUT / "metadata-observer")]
record = {"schema": "krds/fixture-observer-current-native-binding@1",
          "build_receipt": seal(receipt), "build_command_sha256": build["command_sha256"],
          "native_cli": seal(cli), "immutable_native_cli_snapshot": seal(snapshot),
          "current_cargo_artifacts": artifacts,
          "libraries": {name: seal(path) for name, path in libraries.items()},
          "observer_source": seal(OUT / "metadata-observer.rs"),
          "preparation_source": seal(Path(__file__).resolve()),
          "observer_compile_argv": argv,
          "consumed_sources": build["sources_after"],
          "original_program_or_lift_executed": False}
with (OUT / "metadata-observer-binding-before.json").open("xb") as stream:
    stream.write((json.dumps(record, indent=2) + "\n").encode())
print(json.dumps({"argv": argv, "native_cli": record["native_cli"],
                  "libraries": record["libraries"], "source_count": len(record["consumed_sources"])}, indent=2))
