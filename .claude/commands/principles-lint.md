# principles-lint

`principles.md` 품질 검사를 네이티브 Rust 명령으로 실행합니다.

pre-commit hook과 동일한 검사 항목:
- 이중 구분선 (연속된 `---`)
- 중복 헤더 (동일 `##` 헤더 2회 이상)
- 테이블 컬럼 불일치

## 실행

```bash
cargo +1.99.1 run --locked --release --manifest-path rust/tools/Cargo.toml -- --root . principles-lint
```

제품을 설치한 환경에서는 `krds-tools --root . principles-lint`로 실행합니다.
파일 누락, 잘못된 UTF-8, 줄 구분, 중복 제목과 빈 테이블 셀의 기존 한국어
출력·순서·종료 코드를 보존합니다. 원본 Python 명령과 불변 기록은
`rust/quality-reference/`와 `rust/quality-rs/`에 있습니다.

## 주의사항

- 실행에는 Python이나 `grep -P`가 필요하지 않습니다.
- 테이블 빈 셀 `| |` 카운팅: `len(parts) - 2` 방식 (앞뒤 파이프 제외)
- pre-commit hook 위치: `.git/hooks/pre-commit`
