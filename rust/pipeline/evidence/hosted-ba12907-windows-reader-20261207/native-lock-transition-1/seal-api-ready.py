from pathlib import Path
import datetime
import difflib
import hashlib
import json
import stat
import tarfile

ROOT = Path(__file__).resolve().parents[5]
OUT = Path(__file__).resolve().parent
EVIDENCE = OUT.parent


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def seal(path):
    raw = path.read_bytes()
    assert path.is_file() and not path.is_symlink(), path
    return {"path": str(path.relative_to(ROOT)), "bytes": len(raw),
            "sha256": digest(raw), "mode": stat.S_IMODE(path.stat().st_mode)}


def save(path, raw):
    with path.open("xb") as stream:
        stream.write(raw)
    return seal(path)


archive_receipt = json.loads((OUT / "pre-correction-custody.json").read_bytes())
archive = ROOT / archive_receipt["archive"]["path"]
assert seal(archive) == archive_receipt["archive"]
prior_sources = {}
with tarfile.open(archive, "r:gz") as bundle:
    for name in ["rust/pipeline/src/app.rs", "rust/pipeline/src/lift_fixture_custody.rs"]:
        row = next(row for row in archive_receipt["entries"] if row["role"] == "source" and row["identity"]["path"] == name)
        entry = bundle.getmember(row["entry"])
        assert entry.isfile() and entry.mode == row["identity"]["mode"]
        raw = bundle.extractfile(entry).read()
        assert len(raw) == row["identity"]["bytes"] and digest(raw) == row["identity"]["sha256"]
        prior_sources[name] = {"identity": row["identity"], "bytes": raw}
current = {}
snapshots = []
for name in ["rust/pipeline/src/lift_fixture_custody.rs", "rust/pipeline/src/app.rs", "rust/pipeline/src/lib.rs"]:
    path = ROOT / name
    current[name] = seal(path)
    dest = OUT / ("api-ready-" + name.replace("/", "-") + ".asset")
    save(dest, path.read_bytes())
    dest.chmod(current[name]["mode"])
    snapshots.append({"source": current[name], "snapshot": seal(dest)})
patches = {}
for name, label in [("rust/pipeline/src/app.rs", "minimal-two-lock-call-sites-1.patch"),
                    ("rust/pipeline/src/lift_fixture_custody.rs", "two-lock-validator-transition-1.patch")]:
    patch = "".join(difflib.unified_diff(
        prior_sources[name]["bytes"].decode().splitlines(keepends=True),
        (ROOT / name).read_text().splitlines(keepends=True),
        fromfile="a/" + name, tofile="b/" + name))
    patches[name] = save(OUT / label, patch.encode())
test_receipt = EVIDENCE / "19-native-lock-library-controls.json"
checks = json.loads(test_receipt.read_bytes())
assert checks["exit_code"] == 0 and checks["sources_unchanged"] and checks["shared_index_unchanged"]
assert not checks["changed_immutable_inputs"]
for stream in ["stdout", "stderr"]:
    assert seal(ROOT / checks[stream]["path"]) == checks[stream]
assert "13 passed; 0 failed" in (ROOT / checks["stdout"]["path"]).read_text()
for name, identity in current.items():
    assert identity == next(row for row in checks["sources_after"] if row["path"] == name)
index = Path(checks["shared_index_after"]["absolute_path"])
assert index.stat().st_size == checks["shared_index_after"]["bytes"]
assert digest(index.read_bytes()) == checks["shared_index_after"]["sha256"]
record = {
    "schema": "krds/two-native-fixture-lock-api-source-ready@1",
    "parent": "ba129077b9572ee94983487795f2b9e54a6b5ff1",
    "recorded_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    "api": {
        "after_lift": "pub fn after_lift(source: &Path, before: &ExecutedFixtureCustody, runner: &mut Runner) -> Result<ExecutedFixtureCustody>",
        "guard_derivation": "pub fn expected_protected_inputs(&self, original: &BTreeMap<String, Value>) -> Result<BTreeMap<String, Value>>",
        "opaque_handle": "ExecutedFixtureCustody has private fields and no Deserialize or public constructor",
        "derivation": "requires the successful same-run after-lift handle, both full-resolved reports, both exact original guard rows and current consumed native lock bytes/modes; clones the supplied map and changes only the two qualified fixture lock rows",
        "before_phase": "two new locked no-deps metadata commands, six exact original targets, complete unchanged package maps after every process",
        "after_phase": "successful same-run pinned producer, immutable before receipt, exact one-edge lock transitions, two new locked exact-target commands and two new full resolved locked commands, complete unchanged native maps and six native manifests after every process",
    },
    "files": snapshots, "patches_from_pre_correction": patches,
    "pre_correction_sources": [row["identity"] for row in prior_sources.values()],
    "focused_controls": {"receipt": seal(test_receipt), "command_sha256": checks["command_sha256"],
                         "stdout": checks["stdout"], "stderr": checks["stderr"], "passed": 13},
    "shared_index": checks["shared_index_after"],
    "not_accepted": ["additional app/server/domain lock candidates", "missing/changed manifests, contracts, original or copied fixture inputs", "no-deps-only after-lift proof", "stale or absent same-run producer"],
    "source_ready_only": True, "actual_after_lift_qualification": False,
    "actual_windows_qualification": False,
    "primary_owns_next_app_protection_integration": True,
}
receipt = OUT / "two-lock-api-source-ready-1.json"
identity = save(receipt, (json.dumps(record, ensure_ascii=False, indent=2) + "\n").encode())
body = (
    "The stable API is after_lift(source: &Path, before: &ExecutedFixtureCustody, runner: &mut Runner) -> Result<ExecutedFixtureCustody>, and the opaque successful handle exposes expected_protected_inputs(&self, original: &BTreeMap<String, Value>) -> Result<BTreeMap<String, Value>>. "
    "The derivation clones your original map and changes only rust/generation-core/Cargo.lock and rust/http-host/Cargo.lock after the same-run successful pinned producer, exact frozen fixture custody, both exact target checks and both full resolved locked dependency confirmations; it requires the exact original guard rows and rechecks the consumed native lock bytes and modes. "
    "All other rows remain unchanged and unqualified extra native lock changes still refuse. "
    f"The module is {current['rust/pipeline/src/lift_fixture_custody.rs']['bytes']} bytes with SHA256 {current['rust/pipeline/src/lift_fixture_custody.rs']['sha256']}, and the minimal app call site is {current['rust/pipeline/src/app.rs']['bytes']} bytes with SHA256 {current['rust/pipeline/src/app.rs']['sha256']}. "
    f"The source-ready receipt is {identity['path']} with SHA256 {identity['sha256']}, with exact preserved source snapshots and the minimal two-lock call-site patch beside it. "
    f"All 13 focused fixture library controls pass in receipt 19 with command SHA256 {checks['command_sha256']}, while the passing reader controls, successful receipt-14 CLI snapshot, original corpora and index remain preserved. "
    "I have stopped editing app.rs; integrate your independently qualified complete protected-map boundary now and send the stable source identities for the combined final checks. "
    "These are source and private control results; actual Windows and pinned Linux lift qualification remain pending.\n"
)
save(OUT / "two-lock-api-handoff-1.txt", body.encode())
print(json.dumps({"receipt": identity, "sources": current, "patches": patches,
                  "body_file": str(OUT / "two-lock-api-handoff-1.txt")}, indent=2))
