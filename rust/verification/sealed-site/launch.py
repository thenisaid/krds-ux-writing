"""Check actual delivered server/preview startup with no environment secrets."""
import hashlib
import json
import pathlib
import shutil
import subprocess

root = pathlib.Path(__file__).resolve().parents[3]
release = root / "rust/dist/final-sealed-internal"
out = pathlib.Path(__file__).resolve().parent
fixture = out / "target/launch-fixture"
fixture.mkdir(parents=True, exist_ok=False)
default = fixture / "default"
(default / "site").mkdir(parents=True)
# An actual manifest alone used to make the default root acceptable.
shutil.copy2(release / "site/rust-assets.json", default / "site/rust-assets.json")
observations = []
for name in ("krds-server", "krds-preview"):
    original = release / name
    copied = default / name
    shutil.copy2(original, copied)
    for kind, binary in (("explicit-original-root", original), ("default-unverified-root", copied)):
        environment = {"PATH": "", "PORT": "0"}
        if kind == "explicit-original-root":
            environment["KRDS_ASSET_ROOT"] = str(root)
        result = subprocess.run([str(binary)], cwd=fixture, env=environment,
                                capture_output=True, timeout=5)
        expected = b"missing regular Rust asset manifest" if kind == "explicit-original-root" else b"Missing site asset"
        observations.append({
            "binary": name, "case": kind,
            "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
            "exit_code": result.returncode, "stdout_bytes": len(result.stdout),
            "stderr": result.stderr.decode("utf-8"),
            "matches_rejection": result.returncode == 1 and expected in result.stderr,
        })
report = {"observations": observations, "passed": all(row["matches_rejection"] for row in observations)}
(out / "delivered-startup.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps({"passed": report["passed"], "rejected_launches": len(observations)}))
raise SystemExit(0 if report["passed"] else 1)
