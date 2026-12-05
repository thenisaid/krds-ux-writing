# 검증 실행 도구

`krds-pipeline`은 기존 제품 구현과 검증 도구를 직접 실행한다. 제품 동작을 복제하지 않는다. 모든 명시적 출력 경로는 새 경로여야 하며, 기존 경로와 겹치거나 심볼릭 링크로 우회하는 요청은 거부한다. 명령의 표준 출력은 결과 자료이고, 표준 오류는 진행 상황과 실패 위치다.

```sh
cargo +1.99.1 build --locked --release --manifest-path rust/pipeline/Cargo.toml
cargo +1.99.1 run --locked --manifest-path rust/pipeline/Cargo.toml -- reference-tests --source .
```

`reference-tests`는 고정된 원본 커밋의 231개 파일을 새 전용 경로에 복원한다. 각 파일의 저장소 객체 해시와 바이트를 확인하고, 별도 저장소 색인에 그 231개 경로만 추가한 뒤 원본 잠금 파일로 설치한 테스트를 모두 실행한다. `--out`을 생략하면 실행마다 새 경로를 만든다. 원본 테스트와 단언은 바꾸지 않는다.

```sh
rust/pipeline/target/release/krds-pipeline checks --source . --profile core --out rust/pipeline/target/checks-new
rust/pipeline/target/release/krds-pipeline checks --source . --profile platform --out rust/pipeline/target/platform-checks-new
rust/pipeline/target/release/krds-pipeline gates --source . --out rust/pipeline/target/gates-new
```

검사는 실제 잠금 파일, 엄격한 정적 검사와 테스트를 사용한다. 증명은 실행마다 독립된 컴파일 캐시를 사용하고 순차 실행한다. 빈 기록이나 실패한 항목을 성공으로 처리하지 않는다. `--crates`는 등록된 일부 구현의 원인 확인에만 사용하며 결과의 `profile_complete`는 거짓이 된다. 작업 흐름은 이 옵션을 사용하지 않는다.

일부 원본 기록과 테스트는 원래의 절대 경로를 요구한다. 임시 리눅스 실행기에서는 다음 경로를 새로 만들 수 있도록 부모 경로를 준비하고 `--source-view`를 지정한다. 기존 작업장과 겹치는 요청은 거부하며, 종료 후 새로 만든 작업장만 출력 경로의 `workspace`로 옮긴다. 다른 파일시스템으로 옮길 때도 바이트, 디렉터리와 링크 대상을 확인한다.

테스트가 기록된 절대 경로에 자료를 복원할 수 있으므로, 소스 사본만으로 쓰기를 가둘 수는 없다. 도구는 각 명령의 기록된 작업 경로와 실제 전용 경로를 먼저 비교한다. 이 맥에서는 원래 경로가 현재 작업장이므로 해당 검사와 전체 증명을 시작하지 않고 실패를 기록한다. 리눅스 작업은 새 실행 공간에서 같은 절대 경로를 사용하며 원본 단언과 경로를 바꾸지 않는다.

```sh
rust/pipeline/target/release/krds-pipeline checks --source . --profile core --source-view /Users/7457948/orca/workspaces/KRDS/rust-service-migration --out rust/pipeline/target/checks-new
rust/pipeline/target/release/krds-pipeline gates --source . --source-view /Users/7457948/orca/workspaces/KRDS/rust-service-migration --out rust/pipeline/target/gates-new
```

`app-lift`는 같은 절대 경로가 비어 있는 전용 리눅스 실행기에서 사용한다. 기존 제품 사본의 제외 규칙을 유지한다. 현재 앱 소스, 매니페스트, 잠금 파일 및 결정 문서를 추가한다. 각 바이트와 권한을 확인한다. 해당 사본의 통합 웹어셈블리와 네이티브 조립기로 실제 사이트를 만든다. 제품 밖의 목록 해시를 보관한다. 앱 검사와 고정된 이전 도구에는 그 사이트 경로를 전달한다.

```sh
rust/pipeline/target/release/krds-pipeline app-lift --source . --source-view /Users/7457948/orca/workspaces/KRDS/rust-service-migration --tool-bin rust/pipeline/.tools/bin --out rust/pipeline/target/app-lift-new
```

도구는 같은 경로의 사본이 유지되는 동안 `rust-anything app lift`를 실행한다. 앱의 형식, 엄격한 정적 검사와 잠긴 테스트를 이전 전후에 실행한다. 원본 기록, 테스트 및 포트 소스의 변경을 거부한다. 이전 도구의 차단 사유, 원문 출력, 실제 실행 파일과 전체 결과 파일의 해시를 보존한다. 실패한 경우도 사본과 소스 압축을 남기며 성공으로 표시하지 않는다. 소스 압축의 캐시 제외 경로는 별도 목록에 있고 전체 파일 해시에는 캐시도 포함된다. 자료 속 링크와 중첩 자료는 보존한다. 라이브러리 증명 코드의 자동 변환 결과는 검토 자료다. 주 담당자가 실제 앱 변경만 선택해 통합한다. 이 명령은 현재 맥 작업장이나 기존 경로를 교체하지 않는다.

현재 소스의 전용 사본을 만든 뒤 유닉스에서는 `krds-fixture-assets materialize`와 `verify`를 실제로 실행한다. 원본 자료의 바이트, 경로, 파일 및 디렉터리 권한을 확인하고 운영체제의 링크 권한 제한도 결과에 보존한다. 윈도 데스크톱 검사에는 유닉스 경로 자료를 넣지 않으며, 그 자료의 검증은 리눅스 작업에서 수행한다. 이 절차는 원본 231개 파일의 테스트 사본과 분리되어 있다.

원본 묶음과 각 보충 묶음은 각각 소비한 목록의 해시, 개수, 바이트와 권한 결과를 대조한다. 바이트 합계에는 링크 대상 바이트도 포함된다. `immutable`의 원본 70개 기록과 `immutable-supplement`의 승인된 입력 설정 전환 두 기록을 별도로 확인한다.

```sh
rust/pipeline/target/release/krds-pipeline release --source . --out rust/pipeline/target/release-new
rust/pipeline/target/release/krds-pipeline linux-byte-paths --source . --release-root rust/pipeline/target/release-new --out rust/pipeline/target/bytes-new
rust/pipeline/target/release/krds-pipeline container --release-root rust/pipeline/target/release-new --fixtures rust/pipeline/target/release-new/workspace/rust --out rust/pipeline/target/container-new
```

`release`는 공개 및 내부 사이트, 오프라인 자료, 확장과 실제 실행 파일을 만들고 각 목록의 해시를 제품 밖의 `anchors`에 보관한다. 배포되는 실행 파일로 그 해시를 사용한 검사를 수행하며 압축 파일도 만든다. 리눅스 바이트 검사는 원본 셸의 운영체제별 결과를 새로 기록하고 최종 실행 파일과 비교한다. 컨테이너 검사는 고정된 공식 이미지에서 인터프리터 파일과 설치 목록을 조사한다. 네트워크 없이 로컬 모의 서버와 실제 제품 실행 파일을 사용한다. 자료와 제품은 읽기 전용이고 결과는 제품 밖에 쓴다.

```sh
rust/pipeline/target/release/krds-pipeline native-runtime --release rust/pipeline/target/release-new/public --fixtures rust/pipeline/target/release-new/workspace/rust --anchor rust/pipeline/target/release-new/anchors/public.sha256 --out rust/pipeline/target/runtime-new
rust/pipeline/target/release/krds-pipeline platform --source . --zig /absolute/path/to/zig --out rust/pipeline/target/platform-new
rust/pipeline/target/release/krds-pipeline desktop --source . --platform macos --out rust/pipeline/target/macos-new
rust/pipeline/target/release/krds-pipeline desktop --source . --platform windows --out rust/pipeline/target/windows-new
```

플랫폼 검사는 기존 공식 조립기와 잠긴 의존성, 실제 생성물을 사용한다. `platform`은 실제 리눅스 실행기에서 운영 실행 파일을 검증하며, `--host-vercel`을 명시한 로컬 실행은 개발용 호스트 실행 파일로 범위를 표시한다. 실제 작업자 엔진과 시간 제한 검사도 수행한다. 데스크톱 검사는 해당 운영체제와 아키텍처를 요구하고 실제 앱의 화면 검사를 실행한다. `--tool-bin`으로 고정 버전 도구 경로를 추가할 수 있다.

명령, 종료 상태, 표준 출력 및 오류의 바이트와 해시, 사용한 소스 해시는 각 출력 경로에 남는다. 운영 비밀과 사용자 환경 설정은 복사하지 않으며 하위 실행 환경을 비운다. 로컬 결과와 아직 실행하지 않은 호스팅 경계는 [검증 보고서](../pipeline-report.md)에 기록한다.
