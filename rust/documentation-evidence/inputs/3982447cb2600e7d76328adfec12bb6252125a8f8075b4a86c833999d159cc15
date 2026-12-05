# KRDS 오프라인 데스크톱

이 디렉터리의 Electron main/preload와 원본 npm 메타데이터는 참조 자료로 보존합니다.
현재 제품은 [Rust 데스크톱](../../rust/desktop/)의 Wry/Tao 셸과 동일한 Rust `WASM` 검사기를 사용합니다.

## 빌드와 실행

[제품 빌드 안내](../../rust/%52%45%41%44%4D%45.md)에 따라 오프라인 `WASM` 번들을 만듭니다.
Windows는 WebView2 Evergreen x64 Runtime과 `MSVC` 빌드 도구를 사용하고,
macOS ARM64는 시스템 WKWebView를 사용합니다. 제품 실행에는 Node, Python, Electron이 필요하지 않습니다.

```sh
cargo +1.99.1 run --locked --release --manifest-path rust/pipeline/Cargo.toml -- desktop --platform macos --source . --out rust/build/macos-desktop
```

Windows의 실제 EXE/ZIP 빌드와 GUI 명령은 [`WINDOWS.md`](../../rust/desktop/%57%49%4E%44%4F%57%53.md)에 있습니다.
운영체제별 실제 실행 결과와 남은 검증 범위는 [Windows 결과](../../rust/windows-report.md),
[제품 결과](../../rust/web-product-report.md)와 pipeline-report.md를 확인합니다.
다른 운영체제의 교차 컴파일 성공을 GUI 실행 통과로 보고하지 않습니다.

## 동작과 보안

기존 한국어 창 제목, 1000×760 초기 크기, 640×480 최소 크기, 외부 이동·새 창 차단과
서버 없이 실행하는 방식을 유지합니다. 원본 preload는 공개 API가 없으므로 네이티브 IPC를 추가하지 않습니다.
오프라인 CSP의 connect-src 'none'을 유지하며 검사·규칙팩·포커스·결과 화면은 Rust `WASM`에서 실행합니다.
서명·공증과 배포 채널 등록은 제품 검증 이후 운영 담당자가 수행합니다.

원본 Electron 설치·실행 기록을 포함한 이 문서의 이전 버전은
[rust/reference-project](../../rust/reference-project/offline-app/electron/%52%45%41%44%4D%45.md)에 보존합니다.
