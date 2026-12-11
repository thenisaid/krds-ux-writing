# KRDS 전체 Rust 전환: 플랫폼 선택 근거

2026-12-05. 공식 프로젝트 문서·소스만 조회했으며 KRDS 코드는 읽거나 변경하지 않았다.

**권장 구성:** 공통 도메인 로직을 Rust crate로 두고 서버/API/CLI는 native Rust, 기존 웹 화면의 DOM·검색·테마·드로어 동작은 Rust → `WASM`(`wasm-bindgen`/`web-sys`)으로 구현한다. HTML/CSS·콘텐츠는 자산으로 유지한다. Rust 이식의 완료 조건은 기존 JS 업무 로직과 Node fallback이 런타임에서 제거되는 것으로 잡고, 브라우저 연결용 생성 JS는 빌드 산출물로 구분한다.

| 대상 | 확인한 공식 근거와 설계 제약 |
|---|---|
| 브라우저 UI | [`web-sys` DOM 예제](https://wasm-bindgen.github.io/wasm-bindgen/examples/dom.html)는 Rust에서 Window/Document/Element를 조작하고 `#[wasm_bindgen(start)]`로 시작한다. [배포 문서](https://wasm-bindgen.github.io/wasm-bindgen/reference/deployment.html)의 `--target web`은 생성 ES module을 웹에 직접 넣을 수 있어 bundler/Node가 필요하지 않지만 NPM dependency는 사용할 수 없다. `WASM` 초기화·DOM import를 연결하는 생성 JS shim/loader는 남는다. 이 구성을 ‘배포 파일에 JS 0개’라고 표현하면 안 된다. |
| 서버·정적 자산 | Axum/Tower와 [`tower-http::ServeDir`](https://docs.rs/tower-http/latest/tower_http/services/struct.ServeDir.html)로 native 서버에서 HTML/CSS/`WASM`을 함께 제공할 수 있다. ServeDir은 확장자로 Content-Type을 결정하고 경로의 `..`/역슬래시 등은 404 처리한다. 운영 번들에 공개 자산만 넣고 `.wasm` Content-Type, 경로/캐시/CSP를 실제 응답으로 검증해야 한다. |
| Vercel | **Rust를 커뮤니티 런타임으로만 지원한다는 전제는 현재 틀리다.** [기존 커뮤니티 프로젝트의 deprecation notice](https://github.com/vercel-community/rust#deprecation-notice)는 공식 Vercel Rust 구현으로 대체됐다고 명시한다. 공식 [`@vercel/rust` builder](https://github.com/vercel/vercel/tree/main/packages/rust)는 조회 시 24.0.0, 공식 [`vercel_runtime` Cargo.toml](https://github.com/vercel/vercel/blob/main/crates/vercel_runtime/Cargo.toml)은 2.4.1/edition2024이며 Axum 0.8 feature를 제공한다. [`run` 구현](https://github.com/vercel/vercel/blob/main/crates/vercel_runtime/src/lib.rs)은 Tower service를 받는다. 독립 native Axum 실행과 Vercel runtime adapter를 같은 도메인/Router 위에 두고, 정적 `WASM`과 `/api/*`는 동일 프로젝트/호스트로 배포하는 방향을 검증할 수 있다. 구형 `vercel-rust@4.0.9`/runtime1.x를 새 설계에 쓰지 않는다. |
| CLI | [Cargo install 문서](https://doc.rust-lang.org/cargo/commands/cargo-install.html)는 Rust binary crate의 실행파일 설치를 지원한다. `cargo build --release --locked`와 타깃별 바이너리 배포로 Node/npm 런타임 없이 CLI를 제공할 수 있다. 환경변수·argv·stdin/stdout·exit code 호환성은 기록/재생으로 확인한다. |
| 데스크톱·확장(해당 제품이 있을 때) | [Tauri architecture](https://v2.tauri.app/concept/architecture/)는 Rust 도구+HTML WebView 구성이고 JS API는 선택 요소다. Electron 대체 후보는 Tauri+동일 `WASM` UI이며 운영체제 WebView/권한/IPC 검증이 필요하다. [Chrome manifest CSP 문서](https://developer.chrome.com/docs/extensions/reference/manifest/content-security-policy)는 기본 `script-src 'self'`에서 `WASM`이 비활성이고, extension pages에 `'wasm-unsafe-eval'`을 허용한 최소 CSP를 제시한다. `WASM`과 loader는 확장 패키지에 포함하고 JS extension entry/브라우저 API bridge와 Rust 업무 로직을 구분해야 한다. |

**확인 한계:** Vercel 제품 문서 URL은 이 네트워크에서 한국어 접근 차단 페이지가 HTTP200으로 반환되어 문서 본문을 검증하지 못했다. 공식 GitHub 소스와 docs.rs의 runtime2.4.1은 정상 조회됐다. 함수 시간/메모리/번들 한도, 현재 계정·region·Rust 지원 상태, 실제 배포 route는 아직 미검증이다. 확인한 공식 소스만으로 Rust 지원을 ‘실험적’이라고 단정할 근거도 없으므로 그런 표시는 하지 않는다. KRDS에 Electron/확장이 실제로 배포되는지는 코드/manifest inventory를 수행하는 메인 워커가 판단해야 한다.
