# Test Server Command

Rust 정적 제품을 제공하는 로컬 서버를 관리해 /browse 검증을 준비합니다.

## Usage

```text
/test-server [start|stop|restart] [port]
```

기본 포트는 8300입니다. `--directory`가 지정되면 빌드된 Rust 사이트 디렉터리를 사용합니다.
기본 경로는 `rust/dist/product/site`이며 원본 소스를 자동 실행하지 않습니다.

## 실행

사이트가 아직 없으면 [Rust 제품 안내](../../rust/%52%45%41%44%4D%45.md)의 고정 도구체인과 빌드 명령을 먼저 실행합니다.
start는 현재 전용 작업장에 소유한 Orca 터미널을 생성해 다음 명령을 실행합니다.

```sh
PORT=8300 KRDS_ASSET_ROOT=rust/dist/product/site cargo +1.99.1 run --locked --release --manifest-path rust/http-host/Cargo.toml --bin krds-preview
```

사용자가 지정한 포트와 빌드 디렉터리를 해당 환경변수에 전달합니다.
`http://localhost:8300/index.html`의 실제 응답을 확인한 뒤 /browse를 실행합니다.
stop은 이 명령으로 만든 터미널/프로세스만 종료합니다. restart는 그 프로세스를 종료한 뒤 같은 설정으로 시작합니다.
포트 점유가 다른 작업의 프로세스라면 그 프로세스를 종료하지 말고 사용 가능한 별도 포트를 선택합니다.
사용자가 유지할 터미널은 Orca의 `--keep-open`으로 만듭니다.

Rust 서버는 `WASM MIME`, 접두 경로, 공개 자산 목록과 비공개 경로 차단을 검증합니다.
`python3 -m http.server`, 원본 Node 서버와 Playwright MCP는 운영 미리보기의 실행 경로가 아닙니다.
원본 Node 개발 서버는 2026-12-08에 `server.js`에서 `tools/local-server.js`로 옮겨졌다(Vercel zero-config 엔트리포인트 오감지 방지). 비교 자료이며 `npm run start:reference`로만 실행한다.
