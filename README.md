# KRDS UX Writing 가이드라인

> 공공기관 UX Writing 원칙(무번역·정보핵심화·심리적안전망) 자동 검증 도구

## 설치 (CLI)

Rust CLI를 설치합니다. 설치된 실행 파일은 Node.js와 Python 없이 작동합니다.

```bash
rustup toolchain install 1.99.1 --profile minimal
cargo +1.99.1 install --path rust/cli --locked
```

## 사용법

```bash
# 텍스트 직접 검사
echo "귀하의 신청서가 제출되었습니다" | krds-lint

# 파일 검사
krds-lint ./안내문.txt

# JSON 출력 (CI/CD 연동)
krds-lint --json ./안내문.txt

# 디렉터리 전체 검사
krds-lint ./src/
```

## Web UI

브라우저에서 바로 사용: https://thenisaid.github.io/krds-ux-writing/lint.html

Rust 서비스, 기존 화면의 WebAssembly, 오프라인 앱과 Chrome 확장 프로그램의
빌드·실행·검증·운영 전환은 [Rust 제품 안내](rust/%52%45%41%44%4D%45.md)를 따릅니다.
웹 자산과 API의 기존 경로·한국어 출력·저장값을 유지합니다. 원본 프로그램은
비교 자료로 보존하며 제품은 빌드한 디렉터리에서 실행합니다.
전체 전환의 현재 검증 상태는 [MAP](rust/MAP.md)에 있습니다.

## 로컬 LLM 연동

`~/Desktop/LLangs`의 로컬 게이트웨이를 붙이면 KRDS 생성기를 외부 Anthropic API 없이도 사용할 수 있습니다.

```bash
# 1) LLangs 게이트웨이 시작
cd ~/Desktop/LLangs
ollama serve
./start.sh

# 2) KRDS 컨텍스트 초기 인덱싱
curl -X POST http://localhost:8200/v1/index/krds

# 3) KRDS를 로컬 게이트웨이 모드로 전환
cd krds-ux-writing
./rust/dist/product/krds-tools --root rust/dist/product switch-ai-mode local
PORT=3000 ./rust/dist/product/krds-server
```

KRDS는 `ANTHROPIC_BASE_URL=http://localhost:8200/krds`를 감지하면 `ANTHROPIC_API_KEY`가 비어 있어도 `local-llm` 키로 루프백 게이트웨이에 연결합니다. `.env`는 제품 실행 파일 옆에 둡니다. 클라우드 설정으로 되돌릴 때는 같은 네이티브 명령의 `cloud` 모드를 사용합니다.

## 3대 원칙

1. **무번역 원칙** — 행정 용어를 시민 언어로 전환
2. **정보핵심화 원칙** — 불필요한 표현 제거, 핵심만 남기기
3. **심리적 안전망 원칙** — 오류 메시지에 상황·이유·다음 행동 명시

## 버전 관리

이 저장소는 서로 다른 배포 주기를 갖는 여러 산출물을 담고 있어, 산출물마다 독립적인 버전 번호를 쓴다. 하나의 숫자로 통일하지 않는 이유는 각 산출물이 별도 채널(npm, GitHub Pages, Chrome 웹 스토어, 기관 설치 파일)로 릴리스되기 때문이다.

| 산출물 | 버전 출처 | 비고 |
|--------|-----------|------|
| `krds-lint` 네이티브 CLI | `rust/cli/Cargo.toml`의 `version` | Rust 실행 파일과 공유 린트 엔진; 원본 npm 메타데이터는 참조 자료 |
| 웹 데모 사이트 (index.html, lint.html, generator 등) | `VERSION` 파일 + `CHANGELOG.md` | GitHub Pages/Vercel 배포 기준 |
| Chrome 확장 프로그램 | `krds-extension/manifest.json`의 `version` | Chrome 웹 스토어 배포 기준(현재 미등록, 로컬 설치만) |
| 오프라인 데스크톱 앱 | `rust/desktop/Cargo.toml`의 `version` | Rust WebView 셸과 `WASM` 검사기; 원본 Electron 소스는 참조 자료 |

## 라이선스

MIT
