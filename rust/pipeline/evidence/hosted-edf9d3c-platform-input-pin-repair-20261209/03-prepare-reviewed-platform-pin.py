"""Prepare a reviewable fixed pin and strict refusal tests without editing live source."""
from pathlib import Path
import difflib
import hashlib
import json

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
relative = "rust/pipeline/src/upstream_platform.rs"
source = ROOT / relative
before = source.read_text()
assert hashlib.sha256(before.encode()).hexdigest() == "dc6ff0ae93d6147b4ac452929decbeafc263b8d6e2ca4df86b79bdfeff8fa327"
previous = "3e7bc92314724778c9587aa209d8beaf9d5aacb7d9994ec7fe547d707324beae"
reviewed = "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0"
assert before.count(previous) == 1
after = before.replace(previous, reviewed)
condition = '''    if native["bootstrap"]["sha256"] != BOOTSTRAP_MANIFEST
        || native["vercel"]["sha256"]
            != "38531a84249e653db4d3bb6d22c90af845685995015e9f10ee666b00ee4bcec3"
    {
        return Err("the approved native builder or sealed package input version differs".into());
    }'''
assert after.count(condition) == 1
after = after.replace(condition, "    approved_native_version(native)?;")
helper = "fn approved_native_version(native: &Value) -> Result<()> {\n" + condition + "\n    Ok(())\n}\n\n"
marker = "fn sources(source: &Path, report: &Value) -> Result<()> {"
assert after.count(marker) == 1
after = after.replace(marker, helper + marker)
tests = '''    #[test]
    fn reviewed_bootstrap_version_is_exact_and_refuses_previous_or_changed_inputs() {
        let bootstrap = files::hash(include_bytes!("../../default-build/bootstrap/bootstrap-manifest.json"));
        assert_eq!(bootstrap, "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0");
        let native = json!({"bootstrap":{"sha256":bootstrap},
            "vercel":{"sha256":files::hash(include_bytes!("../../../vercel.json"))}});
        assert!(approved_native_version(&native).is_ok());
        for rejected in [
            "3e7bc92314724778c9587aa209d8beaf9d5aacb7d9994ec7fe547d707324beae",
            "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec1",
        ] {
            let mut changed = native.clone();
            changed["bootstrap"]["sha256"] = json!(rejected);
            assert_eq!(approved_native_version(&changed),
                Err("the approved native builder or sealed package input version differs".into()));
        }
        let mut changed = native;
        changed["vercel"]["sha256"] = json!("38531a84249e653db4d3bb6d22c90af845685995015e9f10ee666b00ee4bcec4");
        assert!(approved_native_version(&changed).is_err());
        let selector = include_str!("../../research/platform-runner/upstream-runtime-fixtures.mjs");
        assert!(selector.contains(&format!("const selectedBootstrapSha = '{BOOTSTRAP_MANIFEST}';")));
    }

'''
marker = "    #[test]\n    fn original_platform_success_cannot_omit_current_upstream_execution()"
assert after.count(marker) == 1
after = after.replace(marker, tests + marker)
asset = OUT / "04-reviewed-platform-pin-candidate.rs.asset"
with asset.open("x") as stream:
    stream.write(after)
patch = "".join(difflib.unified_diff(before.splitlines(True), after.splitlines(True),
                                     fromfile="a/" + relative, tofile="b/" + relative))
with (OUT / "04-reviewed-platform-pin-candidate.patch.asset").open("x") as stream:
    stream.write(patch)
assert source.read_text() == before
print(json.dumps({"current_source_sha256": hashlib.sha256(before.encode()).hexdigest(),
                  "unformatted_candidate_sha256": hashlib.sha256(after.encode()).hexdigest(),
                  "candidate_bytes": len(after.encode()), "live_source_changed": False}))
print(patch)
