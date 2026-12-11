# KRDS Rust 제품 실행과 검증

서비스 실행 코드는 네이티브 Rust와 브라우저 WebAssembly로 빌드합니다.
기존 HTML, CSS, 한국어 콘텐츠, JSON 규칙·사전과 URL을 사용합니다.
루트의 원본 JS·Python·셸 파일과 원본 워크플로우 사본은 비교 자료입니다.
제품은 빌드한 디렉터리에서 실행하며 원본 프로그램을 불러오지 않습니다.
전환 상태와 최종 검증 증거는 MAP.md, `HANDOFF`.md와 각 report.md에서 확인합니다.

## 빌드와 설치

Rust 1.99.1과 wasm-bindgen CLI 0.2.130을 사용합니다. 모든 제품 빌드는
커밋된 Cargo.lock에 대해 --locked를 적용합니다.

```sh
rustup toolchain install 1.99.1 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown
cargo +1.99.1 install wasm-bindgen-cli --version 0.2.130 --locked
./rust/build.sh --out rust/dist/product
```

출력 경로가 이미 있으면 빌더가 덮어쓰기를 거부합니다. 새 빌드는 새 경로에
만듭니다. --internal을 추가하면 기존 내부 그래프·온톨로지 페이지도 포함합니다.
공개 사이트에서 제외하던 내부 페이지를 공개 배포에 자동으로 넣지 않습니다.

빌드 결과의 manifest_sha256을 제품 디렉터리 밖의 CI 결과나 서명 시스템에
보관합니다. 그 값으로 제품 manifest와 모든 실제 파일을 검사합니다.
manifest 자체를 임의로 바꿔서 바이트 검사를 통과시키지 않습니다.
네이티브 배포 디렉터리에는 krds-server, krds-lint, krds-preview,
krds-tools, krds-release와 site/, offline/, extension/이 들어갑니다.

린터만 설치할 수도 있습니다.

```sh
cargo +1.99.1 install --path rust/cli --locked
krds-lint --help
printf '%s\n' '업무를 수행하고 신청서를 제출하시기 바랍니다.' | krds-lint
```

CLI 플래그, 한국어 출력, JSON 형식, 종료 코드와 UTF-16 위치는 원본 기록으로
검증합니다. 기본 사전·규칙은 Rust 제품에 포함됩니다. 사용자 규칙과 파일
입력은 기존 형식을 사용합니다.

## 서비스와 오프라인 제품

```sh
PORT=3000 ./rust/dist/product/krds-server
```

http://localhost:3000/generator/와 /api/generate를 사용합니다.
/krds-ux-writing/ 접두 경로도 유지합니다. .env는 실행 파일 옆에 두며
프로세스 환경변수가 기존과 동일하게 우선합니다. 제품에 .env나 키를 넣지 않습니다.
ANTHROPIC_API_KEY, ANTHROPIC_BASE_URL, OLLAMA_URL, OLLAMA_MODEL,
`PORT`, ALLOW_LAN_ACCESS와 기존 KV 설정의 이름·형식을 유지합니다.
원본의 Origin 허용 목록, 네이티브 TCP 피어 기준 제한, 비공개 경로 차단,
오류 상태·메시지와 플랫폼별 SSE 제한을 유지합니다.

검증된 별도 사이트를 제공하려면 KRDS_ASSET_ROOT에 해당 디렉터리를
지정합니다. 원본 소스 디렉터리는 자동 대체 경로로 사용하지 않습니다.
krds-preview는 같은 Rust 정적 산출물을 제공하는 네이티브 미리보기입니다.

offline/index.html은 네트워크 없이 열 수 있습니다. Windows와 macOS 앱은
같은 오프라인 `WASM` 제품을 네이티브 WebView로 실행합니다.
Windows WebView2와 macOS 시스템 WebView가 플랫폼 요구사항입니다.
설치·패키지·실제 실행 명령은 desktop/`WINDOWS`.md와 windows-report.md에 있습니다.
Chrome 확장 프로그램은 extension/을 개발자 모드에서 불러옵니다.
MV3 패키지의 실행 로직은 Rust `WASM`이며 기존 팝업과 페이지 검사 동작을 유지합니다.

유지보수 도구는 krds-tools로 실행합니다. --root는 원본 프로젝트·데이터·설정
디렉터리를 명시합니다. 각 도구의 기존 옵션을 뒤에 전달합니다.

```sh
./rust/dist/product/krds-tools --root . extract-jargon --dry-run
./rust/dist/product/krds-tools --root . sync-site-nav --check
./rust/dist/product/krds-tools --root . sync-prompts --check
./rust/dist/product/krds-tools --root . principles-lint
```

fetch-mcst-terms, score-mcst-candidates, apply-mcst-approved, lint-delta,
export-owl, switch-ai-mode, verify-real-chrome와 원본 CI 작업도 네이티브로
제공합니다. 실제 외부 서비스 요청·저장은 원본과 동일한 도구 옵션에 따릅니다.
전환 검증에서는 로컬 모의 서버와 소유한 테스트 디렉터리를 사용합니다.
verify-real-chrome은 Chrome 실행 파일을 별도로 요구합니다.

## 검증

빌드 결과의 실제 digest를 --manifest-sha256 값으로 사용합니다.
release/`README`.md에 감사·런타임 검증의 전체 명령과 입력 계약이 있습니다.
감사와 런타임 검증에는 Node, Python, Cargo나 외부 바인딩 생성기가 필요 없습니다.
CLI의 경로 의존 오류 사례는 원본 기록 경로를 읽기 전용으로 제공해 비교합니다.

원본 테스트에는 참조용 Node 22.23.5가 필요합니다. 아래 명령은 원본 231개
Git blob과 별도의 index를 갖춘 공간을 만들어 모든 원본 테스트를 실행합니다.
새 Rust 소스, 빌드 캐시와 검증용 HTML을 원본 사이트 파일로 오인하지 않습니다.

```sh
cargo +1.99.1 run --locked --manifest-path rust/pipeline/Cargo.toml -- reference-tests --source .
cargo +1.99.1 run --locked --manifest-path rust/pipeline/Cargo.toml -- checks --profile core --source . --out rust/build/core-checks
cargo +1.99.1 run --locked --manifest-path rust/pipeline/Cargo.toml -- gates --source . --out rust/build/proof-gates
```

checks는 fmt, clippy -D warnings와 실제 Rust 테스트를 실행합니다.
gates는 원본 참조 검사와 모든 불변 기록의 gate를 순서대로 실행합니다.
gate마다 전용 Cargo 캐시를 사용합니다. 새 실행에는 새 --out 경로를 선택합니다.
원본 Vitest의 watch 모드는 생성된 reference-source에서 npm run test:watch로
사용할 수 있습니다. 루트 npm test는 위의 네이티브 참조 검증 명령입니다.

.github/workflows/rust-validation.yml은 Linux의 인터프리터 없는 실제 제품
재생, 공식 Vercel ELF와 Cloudflare workerd, Windows GUI와 ARM64 macOS 앱을
검증하는 경로입니다. 각 작업은 실제 파일과 보고서를 보관합니다.
실행하지 못한 플랫폼·호스팅 검사를 통과한 것으로 처리하지 않습니다.

## 웹 플랫폼과 운영 전환

Pages는 pages-rust.yml에서 Rust 사이트를 빌드·보관합니다. 현재 저장소의
Pages source=main / 설정을 GitHub Actions 방식으로 바꾸는 일은 운영 전환
단계입니다. publish=true 수동 실행은 main에서만 활성화합니다.
검증 브랜치와 PR에서 사이트를 운영 배포하지 않습니다.

Vercel은 공식 @vercel/rust 24.0.0과 vercel_runtime 2.4.1로 만든 Build Output
API 디렉터리를 사용합니다. 기존 토큰·프로젝트 설정 이름을 유지합니다.
deploy-vercel.yml은 공식 빌드와 라우팅·런타임 검증을 마친 Rust 제품을
배포하도록 연결합니다. Cloudflare는 worker-build 0.9.0과 Wrangler의 공식
`WASM` 경로를 사용합니다. 플랫폼별 산출물과 실제 검증 명령은 platform-report.md에 있습니다.
SDK의 Node는 빌드·참조 검사 도구이며 제품의 서버 실행 코드에는 포함되지 않습니다.

운영 전환 전에 기존 URL과 자산 해시, API Origin, 비밀 설정, 계정·지역·할당량,
호스팅에서의 실제 생성·실패·SSE를 확인합니다. 기존 정상 배포와 소스 SHA,
이전 배포 URL을 복구 기준으로 남깁니다. 문제가 있으면 기존 배포를 다시
지정하고 Pages source 설정을 되돌립니다. main 병합·배포·DNS/트래픽 변경과
원본 폐기는 검증된 PR을 받은 운영 담당자가 마지막 단계로 수행합니다.

제품에 남는 JS는 wasm-bindgen 생성 ABI와 Web/확장/네이티브 연결용 접착층,
오프라인 `WASM` 바이트 데이터입니다. 전체 실제 목록·해시와 근거는 제품
release-manifest.json 및 감사 보고서에 있습니다. 원본 제품 JS의 대체 실행,
사업 로직 JS나 미구현 대체 함수는 운영 산출물에 넣지 않습니다.
