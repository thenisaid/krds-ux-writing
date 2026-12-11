import hashlib
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
BASE = "ba286e065f7cb1f27019db3e1518466ac60fe2b0"

def seal(path):
    data = path.read_bytes()
    return {"path": str(path),"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest(),"mode":path.stat().st_mode & 0o777}

def main():
    original = OUT/"original-clock-view"
    original.mkdir()
    files = []
    for name in ["scripts/sync-site-nav.js","scripts/sync-prompts.js","shared/nav-definition.js"]:
        data = subprocess.check_output(["git","show",BASE+":"+name],cwd=ROOT)
        target = original/name
        target.parent.mkdir(parents=True,exist_ok=True)
        with target.open("xb") as file:
            file.write(data)
        files.append({"git_origin":BASE+":"+name,"consumed":seal(target)})
    facade = ROOT/"rust/web-common/characterization/native-reference.cjs"
    target = original/"rust/web-common/characterization/native-reference.cjs"
    target.parent.mkdir(parents=True)
    with target.open("xb") as file:
        file.write(facade.read_bytes())
    files.append({"source":seal(facade),"consumed":seal(target)})
    clock = original/"clock.cjs"
    with clock.open("x") as file:
        file.write("const NativeDate=Date;const instant=NativeDate.parse(process.env.KRDS_DIAGNOSTIC_CLOCK_UTC);if(!Number.isFinite(instant))throw Error('diagnostic clock required');globalThis.Date=class extends NativeDate{constructor(...args){super(...(args.length?args:[instant]));}static now(){return instant;}};\n")
    wrapper = original/"invoke.cjs"
    with wrapper.open("x") as file:
        file.write("const fs=require('node:fs');const c=JSON.parse(fs.readFileSync(0,'utf8'));const facade=require('./rust/web-common/characterization/native-reference.cjs');process.stdout.write(facade[c.fn](...c.args));\n")
    corpus = ROOT/"rust/web-common/tooling/native-rs/cases.jsonl"
    cases = [json.loads(line) for line in corpus.read_bytes().split(b"\n") if line]
    case = cases[648]
    if case["fn"] != "promptCli":
        raise RuntimeError("expected retained diagnostic function")
    before = [seal(original/name) for name in ["scripts/sync-site-nav.js","scripts/sync-prompts.js","shared/nav-definition.js"]]+[seal(target),seal(clock),seal(wrapper),seal(corpus)]
    receipts = []
    node = subprocess.check_output(["node","-p","JSON.stringify({node:process.version,zlib:process.versions.zlib})"],cwd=OUT).decode().strip()
    for label,time in [("current",None),("frozen","2026-12-05T00:00:00.000Z"),("alternative","2031-08-09T00:00:00.000Z")]:
        env = os.environ.copy()
        overrides = {}
        if time:
            overrides = {"NODE_OPTIONS":"--require="+str(clock),"KRDS_DIAGNOSTIC_CLOCK_UTC":time}
            env.update(overrides)
        stdout = OUT/("04-original-clock-"+label+".stdout")
        stderr = OUT/("04-original-clock-"+label+".stderr")
        command = {"argv":["node",str(wrapper)],"cwd":str(original),"environment_overrides":overrides,"input_index":648,"input_sha256":hashlib.sha256(json.dumps(case,ensure_ascii=False).encode()).hexdigest()}
        with stdout.open("xb") as out, stderr.open("xb") as err:
            process = subprocess.run(command["argv"],cwd=original,env=env,input=json.dumps(case,ensure_ascii=False).encode(),stdout=out,stderr=err)
        observed = json.loads(stdout.read_bytes()) if process.returncode==0 else None
        expected = json.loads(case["ok"])
        receipts.append({"label":label,"command":command,"exit_code":process.returncode,"exact_recorded_match":observed==expected,"observed":observed,"streams":{"stdout":seal(stdout),"stderr":seal(stderr)}})
    after = [seal(original/name) for name in ["scripts/sync-site-nav.js","scripts/sync-prompts.js","shared/nav-definition.js"]]+[seal(target),seal(clock),seal(wrapper),seal(corpus)]
    report = {"schema":"krds/unchanged-original-clock-diagnostic@1","purpose":"Independently execute unchanged original child at explicit UTC test instants; no corpus edit or claim that the exact old recording instant was retained", "node":json.loads(node),"files":files,"sources_before":before,"sources_after":after,"sources_unchanged":before==after,"runs":receipts}
    with (OUT/"04-original-clock.json").open("x") as file:
        json.dump(report,file,ensure_ascii=False,indent=2)
        file.write("\n")
    print(json.dumps({"sources_unchanged":report["sources_unchanged"],"runs":[{k:r[k] for k in ["label","exit_code","exact_recorded_match"]} for r in receipts]},ensure_ascii=False))

if __name__ == "__main__":
    main()
