"""Update only current handoff text, preserving every historical paragraph."""
from pathlib import Path
import hashlib
import json
import stat

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent


def seal(path):
    data = path.read_bytes()
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(),
            "mode": stat.S_IMODE(path.stat().st_mode)}


edits = {
    "HANDOFF.md": (
        "기존 담당자 `ctx_a433f30e1e92`는 [최종 method 소스 동결](pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/01-frozen-corrected-source-originals-and-five-indices.json)을 완료했으며 동결 소스로 25개 입력의 두 플랫폼·두 반복을 비교한다.",
        "기존 담당자 `ctx_a433f30e1e92`가 [동결한 최종 소스](pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/01-frozen-corrected-source-originals-and-five-indices.json)의 [25개 입력·100회 실제 호출·50개 반복 쌍](pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/05-corrected-method-comparison-and-scoped-result-qualification.json)은 남은 불일치 없이 통과했다. 이전 여덟 생성 거부 쌍과 네 `Vercel` 정규화 쌍, 추가 여섯 배열 거부 쌍이 새 소스에서 일치한다. 첫 audit의 19개 예상 대 25개 실제 입력 거부는 보존하고, 수정한 audit는 성공한 원문과 소비 바이너리·입력 신원을 사용했으며 100회 실행이나 원본 `Node` 관측을 반복하지 않았다.",
    ),
    "MAP.md": (
        "The same helper `ctx_a433f30e1e92` sealed [the corrected source epoch](pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/01-frozen-corrected-source-originals-and-five-indices.json) and compares 25 inputs for two platforms with two repeats.",
        "The same helper `ctx_a433f30e1e92` sealed [the corrected source epoch](pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/01-frozen-corrected-source-originals-and-five-indices.json); [25 inputs, 100 actual calls and 50 repeat pairs](pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/05-corrected-method-comparison-and-scoped-result-qualification.json) pass with zero remaining mismatches. The eight admission pairs, four Vercel normalization pairs and six added array rejection pairs match in this source epoch. The first stale 19-versus-25 audit refusal stays retained; the corrected audit reused the successful raw output and consumed-binary/input custody without repeating native execution or original Node observations.",
    ),
}
expected = {"HANDOFF.md": "f7427fc2da41f11d55fa749221e29d751b1f78e2aac7a9de54b6d01ebcf42709",
            "MAP.md": "fe3bd0f3c841df16c4000b6141a2bffcb66a844c7522635d92a903d47873e263"}
markers = {"HANDOFF.md": "게시 원본은 변경 없는 Git 보관 파일로 보관한다.",
           "MAP.md": "Current source distribution retains the immutable upstream as a pinned Git archive."}
rows = {}
for name, (before_text, after_text) in edits.items():
    path = ROOT / "rust" / name
    before = seal(path)
    assert before["sha256"] == expected[name] and before["mode"] == 0o644
    candidate_path = OUT / ("20-current-" + name + ".asset")
    text = candidate_path.read_text()
    assert text.count(before_text) == 1
    corrected = text.replace(before_text, after_text)
    marker = markers[name]
    assert corrected.split(marker, 1)[1] == path.read_text().split(marker, 1)[1]
    asset = OUT / ("27-reviewed-current-" + name + ".asset")
    with asset.open("x") as stream:
        stream.write(corrected)
    with path.open("w") as stream:
        stream.write(corrected)
    assert seal(path) == seal(asset)
    rows[str(path.relative_to(ROOT))] = {"before": before, "reviewed_candidate": seal(candidate_path),
                                        "after": seal(path), "historical_suffix_unchanged": True}
report = {"schema": "krds/current-docs-with-completed-100-call-method-control@1",
          "files": rows, "runtime_reexecution": False, "passed": True}
receipt = OUT / "27-applied-current-handoff-docs-and-historical-preservation.json"
with receipt.open("x") as stream:
    stream.write(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"receipt": str(receipt.relative_to(ROOT)), **seal(receipt), "passed": True}))
