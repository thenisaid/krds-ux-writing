"""Prepare the final implementation handoff while keeping the older evidence explicit."""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
handoff = '''2026년 12월 9일 현재 검토 수정은 공개 부모 `edf9d3cbad2c2b4ff037597f7167af57dcf364ff`의 두 결함을 다룬다. 원본 요청 생성은 원시 값이 문자열 `GET`·`HEAD`일 때만 본문을 생략하고, `Node`는 이후 표준 메서드를 정규화한다. 수정한 공유 `Rust` facade는 본문이 붙은 소문자·혼합 표기 및 배열 `GET`·`HEAD`를 같은 `TypeError`로 거부한다. `Vercel`은 생성된 메서드로 처리하고 `Cloudflare`는 원시 문자열 `OPTIONS`일 때만 해당 콜백을 선택한다. [최종 소스의 원본 900개 기록과 추가 검사](pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209/10-final-raw-method-core-original-900-and-five-controls-2.json)의 `Cargo` 시험 21개와 형식·엄격 검사가 통과했다. 두 깊은 JSON 오류 기록은 이 900개 재생 범위에 포함하지 않으며 기존 전체 증명에서 별도로 유지한다.

같은 공개 부모의 실행 `48133779694`는 세 실제 `Vercel` 비교를 모두 종료 코드 0으로 마친 뒤 후속 `Rust` 검사에서 실패했다. `JS` verifier는 검토된 `7e727f17` 매니페스트를 선택하지만 `Rust` gate는 이전 `3e7bc923`을 요구한 것이 원인이다. [세 성공 비교와 뒤 최초 실패, 전체 311개 파일](pipeline/evidence/hosted-edf9d3c-platform-input-pin-repair-20261209/01-exact-edf-platform-runtime-successes-and-stale-pin-failure-custody.json)을 원문·권한과 함께 보존했다. 수정은 `Rust` 선택 참조도 동일한 승인 버전에 연결하며 기존 바이트·권한·원본 대응 단언을 유지한다. 정상 버전, 이전 버전과 매니페스트·설정 한 바이트 변경 거부를 포함한 `pipeline` 시험 152개 및 형식·엄격 검사가 통과했다. 최종 `pipeline/src/bootstrap.rs`의 `69066f86`과 `default-build/src/bootstrap.rs`의 `f62e19c0`는 구분해 결합했다. 새 공개 머리의 전체 공급자·`workerd`·호스트 검증은 계속 필요하다.

기존 담당자 `ctx_a433f30e1e92`는 [최종 method 소스 동결](pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/01-frozen-corrected-source-originals-and-five-indices.json)을 완료했으며 동결 소스로 25개 입력의 두 플랫폼·두 반복을 비교한다. 이전 [76회 실제 native 비교의 실패](pipeline/evidence/hosted-238f5bc-native-method-counterpart-20261209/10-final-source-bound-native-method-delivery-and-original-current-index-preservation.json), 첫 문자열 전용 후보의 소스 거부와 모든 최초 기록 실패는 그대로 보존한다. 별도 `Node`·`workerd` 생성 검사는 원본 콜백 또는 24개 미실행 provider wire 사례의 실행으로 바꾸어 주장하지 않는다. 원본 6239개 기록, 99개 증명 파일, 67개 잠금 파일, 상위 232개 소스와 다섯 기존 index를 유지한다.

외부 preview의 확인된 첫 오류는 `/vercel/path0/vercel.json` 바이트 봉인 불일치다. 호스트의 정확한 변경 바이트와 원인은 아직 확보하지 못했으며 진단 `JSON`과 뒤 첫 오류는 항목 58에서 이미 요청했다. 실제 입력 없이 재봉인하거나 검사를 우회하지 않는다. 현재 부모의 `Mac` 전체 증명 취소와 세 플랫폼 gate 실패, 최초 `09`의 디스크 부족, 24개 미실행, 19개 기존 한계 및 원인 미상의 원래 index 거부를 성공으로 소급 변경하지 않는다. 변경 요청 32는 초안이며 운영 전환·`DNS`·`main` 병합·원본 제거와 계정·네트워크 변경을 하지 않는다.

'''
mapping = '''2026-12-09 reviewed changes against published parent `edf9d3cbad2c2b4ff037597f7167af57dcf364ff` repair request construction and the downstream provider version gate. The shared facade keeps the raw method value for exact string GET/HEAD body omission, applies Node normalization and attached-body rejection, uses constructed methods for Vercel, and selects the Cloudflare OPTIONS callback only from the raw string. [The final-source core command](pipeline/evidence/hosted-edf9d3c-native-method-repair-20261209/10-final-raw-method-core-original-900-and-five-controls-2.json) passes 900 original records and all 21 tests, including five added regressions; fmt and strict Clippy pass. The two deep-JSON error records remain outside this local 900-record replay and retain their separate full-gate scope.

Run `48133779694` has three successful actual Vercel runtime receipts followed by the same Rust gate failure: its manifest constant still selected `3e7bc923` while the approved JS verifier selected `7e727f17`. [The exact archive and all 311 physical files](pipeline/evidence/hosted-edf9d3c-platform-input-pin-repair-20261209/01-exact-edf-platform-runtime-successes-and-stale-pin-failure-custody.json) retain those runtime successes and subsequent failed steps separately. The Rust validator now selects the same reviewed manifest and keeps source, mode, byte and version assertions. Its full 152-test suite, previous-version and one-byte mutation refusals, fmt and strict Clippy pass. The final `pipeline/src/bootstrap.rs` hash is `69066f86`; the separate default builder source hash is `f62e19c0`. Fresh exact-head provider/workerd and complete host CI remain required.

The same helper `ctx_a433f30e1e92` sealed [the corrected source epoch](pipeline/evidence/hosted-edf9d3c-corrected-native-method-qualification-20261209/01-frozen-corrected-source-originals-and-five-indices.json) and compares 25 inputs for two platforms with two repeats. The old 76-call native failures, first string-only source refusal, audit refusals, all 24 unexecuted provider wire cases and 19 inherited limits remain explicit. Standalone host controls do not attest original callback or provider wire execution. All original records, canonical locks, upstream sources and five prior indices stay unchanged. The parent Mac complete proof cancellation and three failed platform steps are historical results. Preview input is already requested on item 58; its `vercel.json` byte mismatch is separate from this CI pin repair. PR 32 stays draft, with no cutover, DNS, account/network changes, main merge or original retirement.

'''
for relative, prefix, marker in (
    ("rust/HANDOFF.md", handoff, "게시 원본은 변경 없는 Git 보관 파일로 보관한다."),
    ("rust/MAP.md", mapping, "Current source distribution retains the immutable upstream as a pinned Git archive."),
):
    source = ROOT / relative
    before = source.read_text()
    assert before.count(marker) == 1
    header = before.split("\n\n", 1)[0] + "\n\n"
    after = header + prefix + marker + before.split(marker, 1)[1]
    asset = OUT / ("20-current-" + source.name + ".asset")
    with asset.open("x") as stream:
        stream.write(after)
    print(json.dumps({"source": relative, "before_sha256": hashlib.sha256(before.encode()).hexdigest(),
                      "candidate": str(asset.relative_to(ROOT)), "bytes": len(after.encode()),
                      "candidate_sha256": hashlib.sha256(after.encode()).hexdigest(), "live_source_changed": False}))
