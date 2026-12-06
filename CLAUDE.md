# KRDS UX Writing Guide — Project Instructions

## 프로젝트 개요

- **서비스**: KRDS UX Writing 가이드 (공공기관 UX 라이팅 원칙 문서)
- **제품 실행**: `rust/http-host`, `rust/cli`, 공유 Rust 라이브러리와 `rust/web` `WASM`. 루트 HTML/CSS/JSON은 콘텐츠 자산이고 원본 JS/Python/셸은 비교 자료다.
- **빌드·검증**: [`rust/README.md`](rust/%52%45%41%44%4D%45.md), [MAP](rust/MAP.md), [`HANDOFF`](rust/%48%41%4E%44%4F%46%46.md). 고정 Rust 1.99.1·잠금파일·불변 기록을 사용한다.
- **배포**: 검증된 Rust 산출물을 Pages/Vercel/Cloudflare에 전달한다. main 병합·운영 배포·Pages source 변경은 운영 담당자의 마지막 단계다.
- **URL**: https://thenisaid.github.io/krds-ux-writing/

---

## 파일 수정 규칙

### 제품 코드와 비교 자료

제품 실행 코드는 `rust/`의 네이티브·브라우저 crate에서 수정합니다.
루트 원본 프로그램은 비교 자료로 보존합니다. 큰 파일도 현재 전용 작업장에
파일 편집 도구로 작성하며 다른 작업장의 절대 경로로 쓰지 않습니다.

수정한 crate의 `cargo fmt`, `cargo clippy -- -D warnings`, 실제 테스트와
불변 기록 비교를 실행합니다. 브라우저 변경은 결합된 `WASM` 제품에서
기존 화면·검색·드로어·포커스·오류 흐름을 다시 확인합니다.
DOM 조회 실패와 비동기 초기화·관찰자 순서는 원본의 동작을 유지합니다.
검증 명령과 입력 복원 절차는 [`rust/README.md`](rust/%52%45%41%44%4D%45.md)를 따릅니다.

### pre-commit hook (principles-lint)
`.git/hooks/pre-commit` — principles.md 마크다운 테이블 lint 자동 실행
- **macOS 주의**: `grep -P` (`PCRE`) 미지원 → `grep -E` 또는 Python으로 대체
- **빈 셀 컬럼 카운팅**: `c.strip()` 필터링 방식은 빈 셀을 제거해 카운트 오류 → `len(parts)-2` (양끝 파이프 제거) 방식 사용
- chmod +x 필수: `chmod +x .git/hooks/pre-commit`

---

## 로컬 테스트

```bash
# 빌드된 Rust 제품으로 서버 시작 (포트 8300)
PORT=8300 ./rust/dist/product/krds-preview
# → http://localhost:8300/index.html
```

검증에서는 현재 전용 작업장에 소유한 Orca 터미널을 사용하고 그 프로세스만
종료한다. 원본 `/Users/7457948/KRDS`, 다른 작업장과 무관한 포트 점유 프로세스를
변경하거나 종료하지 않는다. 웹 검증 도구는 아래 gstack /browse 지시를 따른다.

---

## 디자인 시스템 (KRDS 토큰)

### 핵심 색상 토큰
| 토큰 | 값 | 용도 |
|------|-----|------|
| `--color-primary-50` | `#256ef4` | Primary 기본 |
| `--color-primary-30` | `#86aff9` | Hero 강조 텍스트 (다크 배경) |
| `--color-success-50` | `#228738` | 성공/Do |
| `--color-danger-30` | `#f48771` | 위험/Don't |
| `--color-border-gray-light` | `#cdd1d5` | 카드 border |
| `--color-surface-inverse` | `#1e2124` | 푸터 배경 |

### 타이포그래피
- 폰트: `Pretendard GOV Variable` (공공기관 전용)
- line-height: **1.5** 고정 (KRDS 표준, `WCAG` 1.4.12)
- 최소 폰트: **13px** (`WCAG` 접근성 기준)

### 컴포넌트 스펙
| 컴포넌트 | border-radius | padding |
|---------|-------------|---------|
| 버튼 | 8px | 14px 28px |
| 카드 | 12px | 22px 26px ~ 28px 32px |
| 배지 | 4px | 4px 12px |

### CSS 아키텍처 (2026-04-07 Mintlify 리디자인)
- **배경**: `body { background: #f8f7f5 }` — 웜 오프화이트 (Mintlify 스타일)
- **GNB**: `rgba(248,247,245,.92)` + `backdrop-filter: blur(12px)`, height 60px, sticky
- **Hero**: `linear-gradient(160deg, #eef4ff 0%, #f8f7f5 55%)` 라이트 그라디언트
- **카드 depth**: border 기반 (`border: 1px solid var(--border)`) — shadow 최소화
- **CSS 교체 전략**: `:root` 변수 블록 보존, `/* ===== RESET & BASE ===== */` 마커 기준으로 Python `re.sub(DOTALL)` 교체
- **다크 모드**: `[data-theme="dark"]` 오버라이드 유지 (JS가 시스템 다크모드 자동 감지)

---

## 접근성 (`WCAG` 2.1)

- 체크리스트: `role="checkbox"`, `aria-checked`, `tabindex="0"`, Enter/Space 키 지원
- 모달: trapFocus/releaseFocus 패턴 (Tab 순환 가두기)
- 색상 대비: 4.5:1 이상 (텍스트), 3:1 이상 (UI 컴포넌트)
- 터치 타겟: 44×44px 이상
- reduced-motion: `@media (prefers-reduced-motion: reduce)` 적용

---

## gstack

웹 브라우징은 반드시 `/browse` 스킬을 사용. `mcp__claude-in-chrome__*` 툴 사용 금지.

스킬이 동작하지 않으면: `cd .claude/skills/gstack && ./setup`

| 스킬 | 역할 |
|------|------|
| `/office-hours` | 제품 전략 재정의 (YC 방식) |
| `/plan-ceo-review` | CEO 관점 플랜 검토 |
| `/plan-eng-review` | 엔지니어링 아키텍처 검토 |
| `/plan-design-review` | 디자인 품질 검토 |
| `/design-consultation` | 디자인 시스템 구축 |
| `/design-review` | 디자인 감사 + 수정 |
| `/review` | 코드 리뷰 (프로덕션 버그 검출) |
| `/investigate` | 루트 코즈 디버깅 |
| `/qa` | 실브라우저 QA + 버그 수정 |
| `/qa-only` | QA 리포트만 (수정 없음) |
| `/ship` | PR 생성 + 테스트 |
| `/land-and-deploy` | 머지 → 배포 → 카나리 검증 |
| `/canary` | 배포 후 모니터링 |
| `/benchmark` | 성능 회귀 감지 |
| `/browse` | 헤드리스 브라우저 |
| `/document-release` | 문서 자동 업데이트 |
| `/retro` | 주간 회고 분석 |
| `/cso` | 보안 감사 (`OWASP` + `STRIDE`) |
| `/autoplan` | CEO+Design+Eng 자동 리뷰 |
| `/careful` | 파괴적 명령어 경고 |
| `/freeze` | 편집 범위 제한 |
| `/guard` | 최대 안전 모드 |
| `/unfreeze` | freeze 해제 |
| `/gstack-upgrade` | gstack 업그레이드 |

---

## 참조 문서

| 파일 | 내용 |
|------|------|
| `ux-evaluation.md` | UX 평가 보고서 (16개 이슈, Phase 1-3 로드맵) |
| `ux-improvement-plan.md` | 타이포그래피·레이아웃 개선 계획 |
| `/tmp/krds_unification_report.md` | KRDS 디자인 통일화 분석 |
| `/tmp/krds_product_ux_review.md` | Product & UX/UI 종합 코드 리뷰 (P1~P3) |
| `principles.md` | KRDS UX Writing 3대 원칙 (무번역·정보핵심화·심리적안전망) 가이드라인 본문 |
| `krds-site-analysis.md` | KRDS 공식 사이트 UX Writing 관점 분석 보고서 (2026-04-08) |
| `response-strategy.md` | KRDS 대응 방안 전략 (Depth Extension 프레임, 10개 공백 매핑) |
| `dry-run-protocol.md` | MVP 내부 검증(Dry-run) 진행 가이드 — 30분 세션 스크립트, Before/After 기록 양식 |
| `dry-run-samples.md` | Dry-run 테스트용 샘플 AI 시스템 프롬프트 3개 — 린터 검출 패턴 포함, 검증 완료 |

---

## 현재 상태 (2026-05-06, v0.1.0.1)

### 완료
- US-001~010 구현
- Phase 2 완료 (전체 이슈)
- P1 KRDS 통일화 (GNB sticky, Hero 색상 토큰, 다크모드 HC)
- P1 접근성 (체크리스트 `ARIA`, 포커스 트랩, reduced-motion, clipboard fallback)
- P1 폰트 (Pretendard GOV Variable CDN, line-height 1.5, 13px 미만 수정)
- P2 GNB 키보드 내비게이션 (ArrowDown/Up/Esc/Tab, `ARIA` menu role)
- P2 검색 미리보기 강화 (preview 텍스트, 키보드 내비게이션)
- P2 border-light 토큰화 (--color-border-gray-lightest)
- P3 CSS 중복 제거 (393줄 감소), 변수명 KRDS 전환
- H4-2: GNB 구조 개선, H6-1: Sticky TOC
- 크롬 확장 프로그램 v1.0.0 (`krds-extension/`, Manifest V3)
- SeMA 강연 자료 P1~P4 + index.html GitHub Pages 배포 완료 (https://thenisaid.github.io/sema-lecture/)
- **Mintlify 스타일 CSS 전체 리디자인** (127KB→106KB, 1,309삭제+734추가, 2026-04-07)
- **보안 감사 + CSP 강화** (2026-04-07, commit d20aad0)
  - CSP meta tag 추가 + `script-src 'unsafe-inline'` 완전 제거
  - `script.js` 분리 (743줄) — inline `<script>` 블록 외부화
  - `onclick` 73개 → `addEventListener` / 이벤트 위임 교체
  - Pretendard CDN SRI(`sha384-...`) + localStorage whitelist 추가
  - Chrome Extension: manifest CSP 명시, innerHTML→DOM API, 섹션 allowlist

- **v0.1.0.1 버그 수정** (2026-05-06, commit eac62c2~cac9722)
  - `api/generate.js`: rate-limit Map 크기 버그 수정 (OOM 방지)
  - `lint.html`: 중복 CSP meta 태그 제거 → DOMPurify CDN 로딩 복구
  - `archive.js`: recommendation 필드 폴백 체인 추가 (`권장 개선안` || `수정 제안` || `개선안`)
  - `VERSION` 파일 생성 (`0.1.0.1`), `CHANGELOG.md` 생성

### 남은 작업 (기존 site 유지보수)
- 없음 (모든 계획 항목 완료)

### CSP 준수 규칙 (2026-04-07 이후 필수)
- `onclick=` 인라인 핸들러 금지 → `addEventListener` 사용
- `innerHTML` 동적 콘텐츠 금지 → `createElement`/`textContent` 사용
- 새 인라인 `<script>` 추가 시 SHA256 해시 재계산 후 CSP 업데이트 필수:
```bash
python3 -c "
import hashlib, base64, re
c = open('/Users/7457948/KRDS/index.html').read()
s = re.findall(r'<script(?!\s+src)>([\s\S]*?)</script>', c)[0]
h = base64.b64encode(hashlib.sha256(s.encode()).digest()).decode()
print(f\"sha256-{h}\")
"
```

### 사이트 현황 (2026-05-19 확인)
- principles.md 전 챕터 완성 (2026-05-02, 2,974줄) — 서문·0장~7장·부록A·B·C 전체
- 웹 사이트 구조도 완성 — foundation/, no-translation/, core-info/, safety-net/, structure/, notation/, components/, derivative/, governance/ 전체 구현
- 콘텐츠 정렬 확인 완료 — 웹 페이지 구조가 principles.md와 일치함 (전면 재작성 불필요)

## Testing

- **Framework**: vitest (`npm test` to run, `npm run test:watch` for watch mode)
- **Test directory**: `tests/`
- **Reference**: `TESTING.md`

Test expectations:
- When writing new functions in `krds-lint.js`, write a corresponding test
- When fixing a bug, write a regression test before the fix
- When adding error handling, write a test that triggers the error
- When adding a conditional (if/else), write tests for BOTH paths
- Never commit code that makes existing tests fail
- 100% coverage is the goal — tests make vibe coding safe

Note: only `krds-lint.js` is unit-testable via Node.js (UMD module). `archive.js` and `script.js` are browser-DOM IIFEs with no exports.

---

## Skill routing

When the user's request matches an available skill, invoke it via the Skill tool. When in doubt, invoke the skill.

Key routing rules:
- Product ideas/brainstorming → invoke /office-hours
- Strategy/scope → invoke /plan-ceo-review
- Architecture → invoke /plan-eng-review
- Design system/plan review → invoke /design-consultation or /plan-design-review
- Full review pipeline → invoke /autoplan
- Bugs/errors → invoke /investigate
- QA/testing site behavior → invoke /qa or /qa-only
- Code review/diff check → invoke /review
- Visual polish → invoke /design-review
- Ship/deploy/PR → invoke /ship or /land-and-deploy
- Save progress → invoke /context-save
- Resume context → invoke /context-restore

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- For codebase questions, first run `graphify query "<question>"` when graphify-out/graph.json exists. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
