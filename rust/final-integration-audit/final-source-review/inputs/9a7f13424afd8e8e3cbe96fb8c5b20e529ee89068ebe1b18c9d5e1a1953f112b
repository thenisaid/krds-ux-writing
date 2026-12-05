# KRDS Rust 배포 준비

기존 URL과 콘텐츠를 사용하는 Rust 제품의 PR과 배포 산출물을 준비합니다.
main 병합, 운영 배포, Pages source 변경과 트래픽 전환은 운영 담당자의 마지막 단계입니다.

## 검증 순서

1. 현재 전용 작업장의 변경과 base SHA를 확인합니다. 원본 미커밋 작업장과 운영 데이터를 변경하지 않습니다.
2. principles.md가 바뀌면 네이티브 검사로 기존 품질 규칙을 확인합니다.

```sh
cargo +1.99.1 run --locked --release --manifest-path rust/tools/Cargo.toml -- --root . principles-lint --deploy
```

3. [Rust 제품 안내](../../rust/%52%45%41%44%4D%45.md)의 reference-tests, checks와 gates를 실행합니다. 모든 불변 기록을 유지하고 실패를 수정합니다.
4. 새 출력 경로에 실제 제품을 빌드하고, 빌드 결과의 manifest SHA-256으로 감사와 원본 동작 재생을 실행합니다.
5. 프로젝트 /browse 도구에서 빌드된 사이트의 GNB, 드로어, 포커스, 테마, 검색, 린팅, 생성과 오류 흐름을 확인합니다. 원본 JS를 불러오는 경로가 없어야 합니다.
6. 공식 Vercel Linux ELF, Cloudflare workerd, Linux의 인터프리터 없는 제품과 Windows/macOS 실제 GUI 결과를 rust-validation.yml에서 확인합니다.
7. 검증된 변경을 전용 브랜치에 커밋하고 draft PR을 엽니다. 검사와 리뷰를 끝까지 확인하고 실패·요청을 수정합니다.

## 운영 담당자의 전환

Pages는 pages-rust.yml의 공개 `WASM` 산출물을 사용합니다. 기존 Pages source를 GitHub Actions로 바꾸고, main의 수동 실행에서 publish=true를 지정합니다.
Vercel은 deploy-vercel.yml이 검증한 공식 Rust Build Output API 디렉터리를 배포합니다.
Cloudflare는 platform-report.md에 기록된 공식 Rust/Wrangler 업로드를 사용합니다.

전환 전에 이전 정상 배포 ID·URL·소스 SHA와 Pages source 설정을 복구 기준으로 보관합니다.
기존 Origin·환경변수·비밀 설정·계정·지역·할당량을 확인하고 기존 URL에서 실제 성공·오류·SSE를 비교합니다.
문제가 발생하면 이전 정상 배포를 다시 지정하고 Pages source를 이전 설정으로 되돌립니다.
전체 절차는 [Rust 안내](../../rust/%52%45%41%44%4D%45.md), [플랫폼 결과](../../rust/platform-report.md)와 cutover.sh에서 확인합니다.

원본 문서의 Python 검사 코드는 quality-reference/에 보존돼 있으며 운영 명령은 Rust만 호출합니다.
