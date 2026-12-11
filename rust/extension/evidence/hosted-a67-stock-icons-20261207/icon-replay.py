import base64
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import zlib

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
CORPUS = ROOT/"rust/extension/icons-check/cases.jsonl"

def seal(path):
    data = path.read_bytes()
    return {"path":str(path),"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest(),"mode":path.stat().st_mode & 0o777}

def idat(data):
    offset = 8
    result = b""
    while offset < len(data):
        length = int.from_bytes(data[offset:offset+4],"big")
        if data[offset+4:offset+8] == b"IDAT":
            result += data[offset+8:offset+8+length]
        offset += length + 12
    return result

def main():
    label,binary = sys.argv[1:]
    binary = Path(binary).resolve()
    sources = [CORPUS,ROOT/"rust/extension/src/icons.rs",OUT/"private/icon-probe/Cargo.toml",OUT/"private/icon-probe/Cargo.lock",OUT/"private/icon-probe/src/main.rs",binary]
    before = [seal(path) for path in sources]
    data = CORPUS.read_bytes()
    cases = [json.loads(line) for line in data.split(b"\n") if line]
    stdout = OUT/(label+".stdout")
    stderr = OUT/(label+".stderr")
    with stdout.open("xb") as out, stderr.open("xb") as err:
        process = subprocess.run([str(binary)],cwd=OUT,input=data,stdout=out,stderr=err)
    actual = [json.loads(line) for line in stdout.read_bytes().split(b"\n") if line]
    comparisons = []
    for case,value in zip(cases,actual):
        expected = base64.b64decode(json.loads(case["ok"]),validate=True)
        observed = base64.b64decode(value["value"],validate=True)
        expected_idat,actual_idat = idat(expected),idat(observed)
        comparisons.append({"size":value["size"],"zlib":value["zlib"],"exact_match":expected==observed,"raw_pixels_match":zlib.decompress(expected_idat)==zlib.decompress(actual_idat),"recorded_png_bytes":len(expected),"actual_png_bytes":len(observed),"recorded_png_sha256":hashlib.sha256(expected).hexdigest(),"actual_png_sha256":hashlib.sha256(observed).hexdigest(),"expected_idat_hex":expected_idat.hex(),"actual_idat_hex":actual_idat.hex()})
    after = [seal(path) for path in sources]
    report = {"schema":"krds/icon-backend-diagnostic@1","qualification":"actual Mac process using a named backend; not actual Linux or complete gate qualification","argv":[str(binary)],"exit_code":process.returncode,"scheduled":len(cases),"observed":len(actual),"exact_matches":sum(c["exact_match"] for c in comparisons),"sources_before":before,"sources_after":after,"sources_unchanged":before==after,"streams":{"stdout":seal(stdout),"stderr":seal(stderr)},"comparisons":comparisons}
    with (OUT/(label+".json")).open("x") as file:
        json.dump(report,file,indent=2)
        file.write("\n")
    print(json.dumps({k:report[k] for k in ["qualification","exit_code","scheduled","observed","exact_matches","sources_unchanged"]}))
    for row in comparisons:
        print(json.dumps({k:row[k] for k in ["size","zlib","exact_match","raw_pixels_match","recorded_png_bytes","actual_png_bytes"]}))

if __name__ == "__main__":
    main()
