# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Fixed

- **운영 도메인 `https://krds-ux-writing.vercel.app` 전 경로 500 (`FUNCTION_INVOCATION_FAILED`) 수정**: `vercel.json`에 `builds`/`buildCommand`가 없자 Vercel zero-config가 저장소 루트의 `server.js`(로컬 개발 서버)를 Node 백엔드 엔트리포인트로 오감지해, 정적 파일 없이 람다 하나만 배포하고 있었다. 그 람다는 `require()`로 로드되어 `server.listen()`을 부르지 못하는 구조라 요청마다 실패했다. 로컬 서버를 `tools/local-server.js`로 옮겨 엔트리포인트 후보를 없애고(정적 파일 루트는 `PROJECT_ROOT`로 한 단계 위를 가리키게 조정), 참조하던 테스트·문서·CODEOWNERS를 함께 갱신했다. `server.js`를 치운 뒤에도 Vercel CLI 59.3.0이 `package.json`의 `main`(`krds-lint.js`)을 루트 엔트리포인트로 잡아 같은 500이 반복되어, npm에 배포되지 않고 CLI(`bin`)로만 쓰이는 `main` 필드를 제거했다. 그래도 Vercel 빌드가 `Error: No entrypoint found`로 실패해 이 프로젝트가 백엔드 모드로 잡히고 있음이 드러나, `vercel.json`에 `builds`(`api/generate.js` → `@vercel/edge`, 나머지 → `@vercel/static`)를 명시해 zero-config 감지를 끄고 정적 사이트 + Edge 함수 구조를 고정했다(`/generator` rewrite·보안 헤더는 그대로). 재발 방지용 `tests/vercel-deployment-config.test.js`(루트 엔트리포인트 후보와 `main` 부재, `/generator` rewrite·보안 헤더 유지) 추가.
- **배포본 생성기 호출 403**: `api/generate.js`·`functions/api/generate.js`의 `ALLOWED_ORIGINS`에 운영 도메인을 추가하고, "Vercel에 배포하지 않는다"는 사실과 다른 주석을 실제 배포 상태로 정정했다.

### Changed

- **PR lint gate now fails only on errors the PR introduces** (`.github/workflows/krds-lint.yml`): previously any error in a changed file failed CI, so editing one line of an old document charged the PR with every pre-existing error in it (e.g. an unrelated PR with 0 new errors failed with 1,353). The gate now lints each changed file at the PR head and at `origin/<base>`, groups errors by `(category, match)` and compares the multisets (line numbers are ignored; a decrease in one key never offsets an increase in another). Any excess is a new error and fails the check. New files count all errors as new. Renamed files are compared against their old path.
- Fail-closed is kept and extended: if the base-side lint fails, cannot be parsed, or the base ref is missing, the file is reported as a failure instead of being treated as "0 base errors".
- PR comment and step summary now show per-file existing/new counts and list only the new errors. `workflow_dispatch` (full / `target_file`) keeps the old absolute-total behaviour because there is no base to compare with.

- **Home (`index.html`) header tabs and mobile menu unified (D4)**: the 7 desktop tabs are replaced by the generated `gnb` marker region (4 primary tabs: 원칙·사전·사례·도구, no current-location tab, no secondary tabs) and the old `#mobileMenu` panel by the shared hamburger drawer (`shared/drawer.css` + `shared/gnb-desktop.css` + `shared/drawer.js`, no `nav.js`). `script.js` loses the mobile-menu code (`openMobileMenu`·`closeMobileMenu`·`toggleMobileMenu`·`setMobileMenuButtonState`·`trapFocus`·`releaseFocus`·`closestIfPossible` and their wiring); drawer open/close is now `drawer.js`. The breakpoint for the home page moves from 768px to 900px, so the tabs are replaced by the hamburger between 769 and 900px too. The external link "KRDS 공식 사이트 ↗" is no longer in the mobile menu (the footer and the body keep the same link). `node scripts/sync-site-nav.js --check` is now 20/20.

### Added

- Logo accessible name now starts with the visible wordmark: `LOGO.ariaLabel` is `UXW KRDS UX Writing 가이드라인 홈` on all 20 pages (success criterion 2.5.3, Label in Name). `inspectPage` now requires the logo `aria-label` to equal the definition, and `tests/logo-label-in-name.test.js` pins the 11 pages whose visible `K` mark still leaves them unmet (`KNOWN_UNMET`, may only shrink).
- `scripts/lint-delta.js` (decision logic, dependency-free) with `tests/lint-delta.test.js`, and `scripts/lint-delta-run.sh` (per-file loop called by the workflow).

## [0.1.2] - 2026-08-28

### Changed

- **Version scheme unified**: `package.json`'s `version` field and the root `VERSION` file previously disagreed (`0.1.0` vs `0.1.0.2`) — flagged in the 2026-08-20 audit (REL-06). `0.1.0.2` is not valid semver, so `package.json` could not simply adopt it (`npm publish`/tooling would reject it). Both files now read `0.1.2`; `0.1.0.1`/`0.1.0.2` below map to this release's history. Other independently-versioned artifacts in this repo (web UI, Chrome extension, offline app) intentionally keep their own version numbers — see `README.md` "버전 관리".

### Security

- Product-boundary separation for a government-agency offline deployment: new `offline-app/` (rule-based lint only, no AI/network/history/URL-share), Rule Pack import with schema validation, minimal Electron scaffold with hardened `BrowserWindow` settings.
- Closed a GitHub Pages/Vercel/npm exposure gap where `research/`, `b2g-service-package/`, and `offline-app/` could have been served or packaged publicly.
- `LICENSE`, `NOTICE`, `SECURITY.md` added; `pnpm-lock.yaml` removed in favor of a single npm lockfile; two high-severity dev-dependency advisories (nanoid, postcss) resolved.

## [0.1.0.2] - 2026-05-07

### Quality Assurance

- **Regression verification pass** (Standard tier, 94/100): All 3 High-severity fixes from v0.1.0.1 confirmed intact — `ISSUE-001` (rate-limit Map OOM), `ISSUE-002` (duplicate CSP blocking DOMPurify), `ISSUE-003` (archive recommendation fallback chain)
- **All 665 archive cards** verified: recommendation fields populated across 정부24 (222), 홈택스 (221), 전자가족관계등록 (222)
- **lint.html**: share link enable/disable threshold (>500 chars), `?t=` URL param auto-load, filter tabs all confirmed functional
- **generator/index.html**: cancel 2-step flow, fallback template, dropdown keyboard nav confirmed functional
- No new regressions detected; health score maintained at 94/100

## [0.1.0.1] - 2026-05-06

### Fixed

- **`ISSUE-001`** (`api/generate.js`): Rate-limit Map grew unboundedly — moved `rateLimitMap.set()` inside `RATE_LIMIT_MAP_MAX` capacity guard to prevent OOM risk under sustained traffic
- **`ISSUE-002`** (`lint.html`): Duplicate Content-Security-Policy meta tag blocked `cdn.jsdelivr.net` from `script-src`, preventing DOMPurify CDN from loading and disabling XSS sanitization on lint output
- **`ISSUE-003`** (`archive.js`): Archive recommendation field was always empty — added fallback chain (`권장 개선안` || `수정 제안` || `개선안`) to match label variants across analysis cycles
