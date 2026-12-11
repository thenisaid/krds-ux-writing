from pathlib import Path
import json
import os
import stat
import sys

import runpy

helpers = runpy.run_path(str(Path(__file__).with_name("audit-preservation.py")))
ROOT, OUT, EVIDENCE = helpers["ROOT"], helpers["OUT"], helpers["EVIDENCE"]
seal, save_json, source_table = helpers["seal"], helpers["save_json"], helpers["source_table"]

assert len(sys.argv) == 2, "the final build receipt label is required"
build_path = EVIDENCE / (sys.argv[1] + ".json")
build = json.loads(build_path.read_bytes())
assert build["exit_code"] == 0 and not build["timed_out"] and build["sources_unchanged"]
assert build["shared_index_unchanged"] and not build["changed_immutable_inputs"]
assert build["sources_before"] == build["sources_after"] == source_table()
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
libraries = {}
library_snapshots = {}
emitted_libraries = {}
dependency_metadata = {}
for name in ["krds_pipeline", "serde_json"]:
    paths = [Path(path) for path in artifacts[name]["filenames"] if path.endswith(".rlib")]
    assert len(paths) == 1, name
    emitted = paths[0]
    emitted_libraries[name] = seal(emitted)
    if emitted.parent.name == "deps":
        dependency = emitted
    else:
        metadata = [Path(path) for path in artifacts[name]["filenames"]
                    if path.endswith(".rmeta") and Path(path).parent.name == "deps"]
        assert len(metadata) == 1 and metadata[0].stem.startswith("lib" + name + "-"), name
        dependency_metadata[name] = seal(metadata[0])
        dependency = metadata[0].with_suffix(".rlib")
        assert dependency.is_file() and not dependency.is_symlink(), name
        assert dependency.read_bytes() == emitted.read_bytes(), name
        assert stat.S_IMODE(dependency.stat().st_mode) == stat.S_IMODE(emitted.stat().st_mode), name
    libraries[name] = dependency
    snapshot = OUT / ("final-cargo-" + name + ".rlib.asset")
    with snapshot.open("xb") as stream:
        stream.write(dependency.read_bytes())
    snapshot.chmod(stat.S_IMODE(dependency.stat().st_mode))
    assert snapshot.read_bytes() == dependency.read_bytes()
    library_snapshots[name] = seal(snapshot)
cli = Path(artifacts["krds-pipeline"]["executable"])
snapshot = OUT / "native-cli-integrated-final.asset"
with snapshot.open("xb") as stream:
    stream.write(cli.read_bytes())
snapshot.chmod(stat.S_IMODE(cli.stat().st_mode))
assert snapshot.read_bytes() == cli.read_bytes()
assert stat.S_IMODE(cli.stat().st_mode) == 0o755
original_observer_source = EVIDENCE / "metadata-observer.rs"
observer_source = OUT / "metadata-observer-final.rs"
with observer_source.open("xb") as stream:
    stream.write(original_observer_source.read_bytes())
observer_source.chmod(stat.S_IMODE(original_observer_source.stat().st_mode))
argv = ["rustc", "+1.99.1", "--crate-name", "krds_fixture_metadata_observer_final",
        "--edition", "2024", str(observer_source),
        "-L", "dependency=" + str(libraries["krds_pipeline"].parent),
        "--extern", "krds_pipeline=" + str(libraries["krds_pipeline"]),
        "--extern", "serde_json=" + str(libraries["serde_json"]),
        "-C", "opt-level=2", "-o", str(OUT / "metadata-observer-final")]
record = {
    "schema": "krds/fixture-observer-final-current-native-binding@1",
    "build_receipt": seal(build_path), "build_command_sha256": build["command_sha256"],
    "native_cli": seal(cli), "immutable_native_cli_snapshot": seal(snapshot),
    "current_cargo_artifacts": artifacts,
    "libraries": {name: seal(path) for name, path in libraries.items()},
    "emitted_library_files": emitted_libraries, "dependency_metadata_files": dependency_metadata,
    "dependency_rlib_derivation": "exact current Cargo emitted rmeta stem; dependency rlib bytes and mode equal the same artifact's emitted root rlib",
    "immutable_library_snapshots": library_snapshots,
    "observer_source": seal(observer_source),
    "observer_source_matches_historical_source": observer_source.read_bytes() == original_observer_source.read_bytes(),
    "preparation_source": seal(Path(__file__).resolve()), "observer_compile_argv": argv,
    "consumed_sources": build["sources_after"],
    "historical_receipt14_cli": json.loads((OUT / "pre-correction-custody.json").read_bytes())["retained_cli_snapshot"],
    "original_program_or_lift_executed": False, "actual_windows_qualification": False,
}
identity = save_json(OUT / "metadata-observer-final-binding-before.json", record)
print(json.dumps({"binding": identity, "argv": argv, "native_cli": record["native_cli"],
                  "libraries": record["libraries"], "source_count": len(record["consumed_sources"])}, indent=2))
