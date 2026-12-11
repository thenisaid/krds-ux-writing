import hashlib
import json
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
CORPUS = ROOT / "rust/web-common/tooling/native-rs/cases.jsonl"
BIN = OUT / "private-cargo-target/release/krds-common-private-diagnostic"
FIXTURE = OUT / "private/characterization/native-fixture"

def seal(path):
    data = path.read_bytes()
    return {"path": str(path), "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(), "mode": path.stat().st_mode & 0o777}

def differences(expected, actual, path="$"):
    if type(expected) is not type(actual):
        return [{"path": path, "expected": expected, "actual": actual}]
    if isinstance(expected, dict):
        if list(expected) != list(actual):
            return [{"path": path+".<keys>", "expected": list(expected), "actual": list(actual)}]
        return [d for key in expected for d in differences(expected[key],actual[key],path+"."+key)]
    if isinstance(expected, list):
        if len(expected) != len(actual):
            return [{"path":path+".<length>", "expected":len(expected), "actual":len(actual)}]
        return [d for index,(e,a) in enumerate(zip(expected,actual)) for d in differences(e,a,path+"["+str(index)+"]")]
    return [] if expected == actual else [{"path":path, "expected":expected, "actual":actual}]

def main():
    if FIXTURE.exists():
        raise RuntimeError("fresh diagnostic fixture required")
    if not FIXTURE.is_relative_to(OUT):
        raise RuntimeError("diagnostic fixture must remain within its owned view")
    data = CORPUS.read_bytes()
    cases = [json.loads(line) for line in data.split(b"\n") if line]
    for case in cases:
        spec = json.loads(case["args"][0])
        if any(Path(name).is_absolute() or ".." in Path(name).parts for name in spec.get("files",{})):
            raise RuntimeError("corpus has an external file write")
    sources = sorted((ROOT/"rust/web-common/tooling/native/src").rglob("*.rs")) + [CORPUS,ROOT/"rust/web-common/tooling/native-rs/src/port.rs",OUT/"private/tooling/native-rs/Cargo.toml",OUT/"private/tooling/native-rs/Cargo.lock",OUT/"private/tooling/native-rs/src/main.rs",BIN]
    before = [seal(path) for path in sources]
    command = {"argv": [str(BIN)], "cwd":str(OUT), "stdin":seal(CORPUS)}
    start = time.monotonic()
    stdout = OUT / "03-common-replay.stdout"
    stderr = OUT / "03-common-replay.stderr"
    with stdout.open("xb") as out, stderr.open("xb") as err:
        process = subprocess.run(command["argv"],cwd=OUT,input=data,stdout=out,stderr=err)
    actual = [json.loads(line) for line in stdout.read_bytes().split(b"\n") if line]
    mismatches = []
    for index,(case,value) in enumerate(zip(cases,actual)):
        if case.get("ok") == value.get("ok"):
            continue
        expected = json.loads(case["ok"]) if "ok" in case else case
        observed = json.loads(value["ok"]) if "ok" in value else value
        mismatches.append({"index":index,"fn":case["fn"],"input":json.loads(case["args"][0]),"differences":differences(expected,observed),"expected_return":case.get("ok"),"actual_return":value.get("ok")})
    after = [seal(path) for path in sources]
    report = {"schema":"krds/private-common-replay@1", "qualification":"diagnostic on Mac in a distinct path; no recording normalization and no gate qualification", "command":command, "exit_code":process.returncode,"elapsed_seconds":time.monotonic()-start,"scheduled":len(cases),"observed":len(actual),"exact_matches":len(actual)-len(mismatches),"sources_before":before,"sources_after":after,"sources_unchanged":before==after,"streams":{"stdout":seal(stdout),"stderr":seal(stderr)},"mismatches":mismatches}
    with (OUT/"03-common-replay.json").open("x") as file:
        json.dump(report,file,ensure_ascii=False,indent=2)
        file.write("\n")
    print(json.dumps({key:report[key] for key in ["qualification","exit_code","scheduled","observed","exact_matches","sources_unchanged"]},ensure_ascii=False))
    for mismatch in mismatches:
        print(json.dumps({"index":mismatch["index"],"fn":mismatch["fn"],"input_fn":mismatch["input"].get("fn"),"differences":mismatch["differences"]},ensure_ascii=False)[:1300])
    return process.returncode

if __name__ == "__main__":
    raise SystemExit(main())
