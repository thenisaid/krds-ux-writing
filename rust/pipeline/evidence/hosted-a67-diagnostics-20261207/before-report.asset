# 검증 작업 흐름 구현 결과

새 [작업 흐름](../.github/workflows/rust-validation.yml)과 [명령 구현](pipeline/src/cli.rs)는 실제 제품 조립기, 실행 파일, 기록 및 플랫폼 검증기를 사용한다. 초안 요청과 `main`, `thenisaid/rust-service-migration`의 푸시에서 실행하며 배포, 로그인, 병합이나 운영 계정 요청을 수행하지 않는다. 수정 범위는 이 보고서, `rust/pipeline/` 및 새 작업 흐름뿐이다. 기존 작업 흐름과 제품 구현, 원본 기록 및 단언은 수정하지 않았다. 전체 이전 완료, 최종 소스 통합과 배포 승인은 주 담당자의 작업이다.

로컬에서는 원본 테스트 1966개, 파이프라인의 네이티브 테스트 27개, 공개 및 내부 제품의 실제 조립과 바이트 감사, 실제 작업자 엔진과 호스트 개발 실행 파일을 검증했다. 최신 전용 소스의 네이티브 재생은 166개 검사를 통과하고 원래의 절대 경로가 필요한 다섯 검사를 명시적으로 실패 처리했다. 이 맥의 현재 작업장을 임시 같은 경로 실행 공간으로 바꿀 수 없다. 도커도 없다. 전체 같은 경로 증명, 인터프리터 없는 리눅스 재생 및 운영 실행 파일은 호스팅 경계다. 윈도 화면 검사도 호스팅 작업에 남는다. 실제 호스팅 작업이 이 경계를 검사하도록 구현했다.

## 실행 계약

`krds-pipeline`은 독립된 잠금 파일을 사용하는 네이티브 실행 파일이다. 제품 로직은 `krds_release`, `krds_package`, `krds_product_tooling`, 기존 플랫폼 조립기와 실제 데스크톱에서 가져온다. 새 자바스크립트나 파이썬 제품 구현은 없다. 공식 노드 프로그램, 원본 테스트와 셸 바이트 기록기는 빌드 및 비교 기반이다. 최종 서버와 명령 도구는 인터프리터 없이 실행한다.

모든 명시적 출력 경로는 새 경로여야 한다. 충돌, 경로 이탈, 출력과 입력의 중첩, 링크 우회를 거부한다. 자식 환경은 비우고 필요한 컴파일러 및 운영체제 경로만 허용한다. 전용 사용자 경로, 임시 경로와 빈 패키지 설정을 사용한다. 운영 인증 및 분석 환경을 전달하지 않는다. 네이티브 제품 재생은 빈 `PATH`에서 실행하고 소유한 루프백 모의 서버만 사용한다. 기록한 명령의 인수, 종료 상태, 신호, 시간 제한, 표준 출력 및 오류의 원본 바이트와 해시는 각 실행의 `commands.json`과 번호별 파일에 남는다.

현재 소스 사본과 원본 테스트 사본은 별도다. 현재 소스는 파일 바이트, 크기와 권한을 기록하고 소유한 저장소 객체 사본을 사용한다. 유닉스에서는 실제 `krds-fixture-assets`를 잠긴 상태로 빌드한 뒤 `materialize`, `verify`, `immutable`, `immutable-supplement`를 실행한다. 소비한 각 독립 목록의 해시, 파일 및 디렉터리 권한, 개수와 바이트 합계를 검증한다. 합계에는 링크 대상 바이트도 들어간다. 리눅스의 물리적 링크 권한 제한은 정확한 경로별 결과로 보존한다. 윈도 데스크톱 작업에는 유닉스 경로 자료를 넣지 않으며 해당 자료는 리눅스 작업이 검사한다.

| 독립 자료 | 목록 해시 | 항목과 원본 바이트 |
| --- | --- | --- |
| 원본 묶음 | `6c79a2fc50c7af2e824e062c7d4460e26b4da1cce8f1ccf96db62406adcf56b8` | 58개: 파일 31, 디렉터리 24, 링크 3; 569124바이트 |
| 첫 보충 묶음 | `2748973d0c32bd0aea5c907d142160994b510ac187d3b0c63ea6b75ed706bbc4` | 39개: 파일 19, 디렉터리 20; 235260바이트 |
| 통합 감사 묶음 | `bb906d39b8effe6706aa82cb07ce9eadc703fcb8d47a95e7d6dcb7775ea9c581` | 4개: 파일 2, 디렉터리 2; 13183바이트 |
| 읽기 전용 원본 문서 묶음 | `d5a09cebe317d35fc38c448e35f21968fe494afa639640b04f9b7813fdacbaff` | 14개: 파일 9, 디렉터리 5; 58146바이트; 파일 권한 `0444` |

원본 70개 기록의 목록 해시는 `461c24a89e3bba84883a26618b516d91baace0910c762584482511b93fb96dc0`다. 승인된 입력 설정 전환의 두 기록은 `krds/immutable-supplemental-records@2` 및 `3306e04423c7c7aad22082db7dd0bd74ad84afc66f4f8c094083cd471b59d48b`로 별도 확인한다. 전환 증거 해시는 `8f91581311602dfbc5bcfa22c3eb38a07dae17a8b5f220432bd6ab7d3cb0b8df`다. 기존 350바이트 빈 카운터 단언 자료는 그대로이고 명시적 영 입력은 별도의 355바이트 자료로 검사한다. 두 입력의 구분은 주 담당자가 원본 워크플로 비교로 승인했으며 파이프라인이 단언을 변경하지 않았다.

원래의 절대 작업 경로를 사용하는 테스트는 실행 전에 실제 기록과 전용 실행 공간을 비교한다. `cli`, `domain`, `native-support` 검사 및 전체 증명은 경로가 다른 사본에서 원본 절대 경로로 쓰거나 비교하지 못하도록 먼저 실패한다. 리눅스 작업에서는 새로운 `/Users/7457948/orca/workspaces/KRDS/rust-service-migration`을 독점 생성해 원래 경로를 보존하고 종료 후 출력 아래로 이동한다. 현 작업장이나 기존 경로를 덮어쓰지 않는다.

## 원본 테스트 명령

```sh
cargo +1.99.1 build --locked --release --manifest-path rust/pipeline/Cargo.toml
cargo +1.99.1 run --locked --manifest-path rust/pipeline/Cargo.toml -- reference-tests --source .
```

출력을 생략하면 `rust/pipeline/target/reference-tests/` 아래에 매번 새 경로를 만든다. 명시적 `--out NEW`는 같은 명령에서 사용할 수 있고 기존 경로는 거부한다. `ba286e065f7cb1f27019db3e1518466ac60fe2b0`의 정확한 231개 저장소 객체를 복원하고 각각 객체 및 바이트 해시를 확인한다. 새 전용 저장소를 초기화한 뒤 그 231개 경로만 강제로 색인에 넣고 전후 목록을 비교한다. 의존성은 원본 잠금 파일로 설치하고 설치된 테스트 도구 버전도 그 잠금 파일과 비교한다. 모든 기존 테스트를 실행하며 선택이나 단언을 줄이지 않는다.

실제 `reference-local-2/reference-tests.json` 및 기본 출력 실행은 1966/1966 테스트, 64개 파일, 271개 설명 묶음, 원본 파일 변경 0을 기록했다. 사용한 테스트 도구는 `Vitest 4.1.12`, 원본 패키지 잠금 파일 해시는 `047fea81d663398231bf1179be25a34b55d04bce8810059dcc99061a812510cb`다. 주 담당자가 보존한 혼합 작업장 17개 실패와 전용 색인 없는 사본의 한 실패를 단언 변경으로 해결하지 않았다. 자료와 새 출력이 원본 저장소 검색에 섞이지 않도록 별도 소스 및 색인을 사용한다.

## 호스팅 작업과 산출물

| 작업 | 실제 실행과 검증 | 업로드 산출물 |
| --- | --- | --- |
| `ubuntu-24.04`, `x86_64` 제품 | 전체 20개 핵심 구현의 형식, 엄격한 정적 검사 및 테스트; 실제 웹어셈블리 대상 검사; 전체 원본 테스트와 순차 증명; 공개 및 내부 조립; 별도 리눅스 원본 바이트 비교; 인터프리터 없는 컨테이너에서 독립 제품 프로세스 | 공개 및 내부 압축, 외부 목록 해시, 감사 및 바이트 기록; 컨테이너 출처와 프로세스 결과 |
| `ubuntu-24.04`, `x86_64` 공식 플랫폼 | 실제 소스 조립기와 공식 빌더로 운영 리눅스 실행 파일 생성 및 재생; 최종 업로드용 웹어셈블리를 실제 작업자 엔진에서 재생; 필요한 실제 30초 중단과 라우팅 검사 | 조립 소스 및 사이트 압축, 실제 플랫폼 빌드 출력, 업로드 폼, 라우팅 및 런타임 보고서와 해시 |
| `windows-2022`, `x86_64` | 그 호스트에서 최종 오프라인 자료 빌드; 실제 `MSVC` 테스트 및 엄격한 검사; 정적 런타임 플래그로 실행 파일과 압축 생성; 실제 `WebView2` 화면 검사 | 실제 실행 파일과 압축, 서명 및 엔진 버전, 화면 결과와 표준 출력 및 오류 |
| `macos-15`, `aarch64` | 해당 호스트의 최종 오프라인 자료; 실제 네이티브 테스트와 검사; 앱 및 압축 생성; 실제 `WKWebView` 화면 검사 | 실제 앱 압축, 운영체제 및 엔진 버전, 화면 결과와 표준 출력 및 오류 |

`macos-15`는 소비한 공식 실행기 문서의 팔64 라벨이다. 드라이버도 운영체제와 아키텍처를 확인하고 다른 호스트를 성공으로 처리하지 않는다. 가용성이나 화면 자원 실패는 실제 작업 실패 및 보고서로 남는다. 윈도 엔진이 이미 설치되었으면 실제 레지스트리 버전을 조사한다. 없을 때만 마이크로소프트 공식 설치 프로그램을 다운로드해 유효한 마이크로소프트 서명을 확인한 뒤 설치한다. 기존 `package-windows.ps1`, `smoke-windows.ps1`와 네이티브 화면 단언을 그대로 실행한다.

컴파일러는 `Rust 1.99.1`, 잠금 파일, `wasm-bindgen 0.2.130`으로 고정했다. 공식 플랫폼에는 `worker-build 0.9.0`, `cargo-zigbuild 0.24.1`, 공식 플랫폼 실행기의 패키지 잠금 파일과 `Node 22.23.5`를 사용한다. 증명 도구는 `rust-anything 5.0.2`다. 도구 설치는 호스팅 작업의 새 전용 `.tools` 아래에서만 하며 버전 알림에 따른 업그레이드는 없다. 증명은 순차 실행하고 `RUSTUP_TOOLCHAIN=1.99.1` 및 증명별 독립 `CARGO_TARGET_DIR`을 설정한다. 비어 있는 기록, 실패한 검사나 단언 변경은 성공으로 처리하지 않는다. 성공 증명의 캐시만 결과와 해시를 보존한 뒤 제거한다. 의존성 캐시는 컴파일러 레지스트리와 저장소만 사용하고 증명 대상 캐시는 공유하지 않는다.

공식 리눅스 지그 주소는 `https://ziglang.org/download/0.15.2/zig-x86_64-linux-0.15.2.tar.xz`, 검증한 해시는 `02aa270f183da276e5b5920b1dac44a63f1a49e55050ebde3aecc9eb82f93239`다. 고정된 작업 흐름 검사기는 `actionlint 1.7.7`이며 리눅스 배포 파일 해시는 `023070a287cd8cccd71515fedc843f1985bf96c436b7effaecce67290e7e0757`다.

새 액션은 공식 저장소의 정확한 소스를 읽고 다음 커밋에 고정했다. 읽기 전용 저장소 권한과 자료 업로드만 사용하며 체크아웃 인증을 저장하지 않는다.

| 액션 | 커밋 |
| --- | --- |
| 체크아웃 | `11bd71901bbe5b1630ceea73d27597364c9af683` |
| 노드 설치 | `49933ea5288caeca8642d1e84afbd3f7d6820020` |
| 의존성 캐시 | `5a3ec84eff668545956fd18022155c47e93e2684` |
| 자료 업로드 | `ea165f8d65b6e75b540449e92b4886f43607fa02` |

공식 액션의 입력 및 실행 소스는 `pipeline/references/`에 보존했다. 공식 실행기 및 이미지 문서의 원본 바이트는 [문서 압축](pipeline/references/official-snapshots.tar.gz)과 [출처 목록](pipeline/references/official-snapshots.json)에 있다. 압축 해시는 `f30fe37104a0f6047e5d9fe0d095b512424d666997fb29469ab8522119f87300`다. 처음 추가한 원문 문서의 기존 문서 정책 오류 21, 25, 3개를 보존했으며 무시 표식이나 정책 변경 대신 손실 없는 비산문 압축으로 원문을 보관했다.

컨테이너는 `ubuntu:24.04@sha256:b7521181b30c566b297c6b60a0a59124213353c05552c67c76285ffef2866486`의 실제 이미지 식별자, 저장소 다이제스트 및 아키텍처를 검사한다. 컨테이너 네트워크는 `none`이며 루프백 모의 서버는 그 실행 공간 안에서 동작한다. 제품, 기록 및 원래 절대 경로에 복원한 공개 명령 자료는 읽기 전용이다. 보고서는 제품 밖에 쓴다. 네이티브 드라이버가 실제 인터프리터 경로와 설치된 패키지 목록을 조사하며 인터프리터 존재 시 실패한다. 원본 바이트 비교는 컨테이너 이전의 별도 단계에서 원본 파이썬 기록기를 사용한다. 새로운 리눅스 기록 38개 요약, 36개 운영 및 2개 실행 오류를 각각 두 번 기록하고 최종 `krds-tools`로 비교한다. 맥 기록을 덮어쓰거나 리눅스 표준 오류로 간주하지 않는다.

## 실제 로컬 검사

다음 명령은 이 맥에서 실행했다. 명시적 출력은 충돌을 피하려고 실행마다 새 이름을 사용했다. 표에 경로만 쓴 경우 `rust/pipeline/target/` 기준이다. 모든 성공은 실제 종료 상태 및 원본 출력에 근거하며 일부 선택은 `profile_complete:false`로 표시한다.

```sh
cargo +1.99.1 fmt --manifest-path rust/pipeline/Cargo.toml -- --check
cargo +1.99.1 clippy --locked --all-targets --manifest-path rust/pipeline/Cargo.toml -- -D warnings
cargo +1.99.1 test --locked --manifest-path rust/pipeline/Cargo.toml
cargo +1.99.1 build --locked --release --manifest-path rust/pipeline/Cargo.toml --bin krds-pipeline
rust/pipeline/target/actionlint -shellcheck= -pyflakes= .github/workflows/rust-validation.yml
```

모두 종료 0이다. 파이프라인은 모듈 3개 및 통합 17개 테스트를 통과했다. 실제 압축 바이트, 실행 권한, 외부 해시 훼손과 원본 객체 및 추가 경로를 검사한다. 인터프리터 파일과 설치 목록, 빈 성공 표식, 기록 및 잠금 파일 변경도 검사한다. 비밀 환경 제외, 자료 목록 위조와 원본 절대 경로 쓰기 전 차단도 확인한다. 링크 또는 파일 부모를 선언한 자료와 중복 경로는 복원 전에 거부한다. 실제 파일시스템의 부모 링크도 쓰기 전에 검사한다. 변경 없는 원본 복원 목록은 전용 임시 경로에서 전체 바이트, 링크 및 기록 순서 비교를 통과했다. 형식 실패도 실제 검사에서 발견한 뒤 수정했으며 초기 출력은 `core-final-web-1/017.stdout`에 보존했다. 원본 웹 대상 경계 실패 `core-final-rest-1/037.stderr`는 `97b53c3217528be088125e2bd0d1845c72ff60fbc69c67ba282b9d6354803f5e`로 보존했다. 주 담당자가 웹 진입점의 대상 경계를 수정했다. 새 사본에서 네이티브 및 웹어셈블리 검사, 테스트와 잠긴 빌드가 통과했다.

| 실행 결과 | 실제 로컬 관찰 |
| --- | --- |
| `core-final-safe-2` | 자료 8, 도메인 핵심 15, 생성 핵심 16, 서버 13, 도구 핵심 4, 품질 핵심 5, 작업 흐름 핵심 8, 도구 4개 테스트 통과; 이후 지원 프로세스의 원래 절대 소스 경로 비교 한 실패 보존 |
| `core-final-rest-1` | 네 묶음의 실제 복원과 검증; 자료, 패키지, 제품 및 공통 도구, 제품, 공통 화면 및 확장의 형식, 엄격한 검사와 테스트 통과; 실제 제품, 공통 및 확장 웹어셈블리 검사와 빌드 통과; 이어서 웹 네이티브 대상 경계 실패 |
| `core-final-web-1` | 수정된 웹의 네이티브 및 웹어셈블리 검사와 빌드 통과; 릴리스의 엄격한 검사와 20개 테스트 통과; 이후 소유 예제의 형식 오류를 발견하고 수정 |
| `final-own-2-checks.json` | 최신 소유 소스의 형식, 엄격한 검사, 테스트 20개 및 잠긴 최적화 빌드 종료 0 |
| `platform-checks-final-1` | 전체 세 구현의 형식, 엄격한 검사와 테스트 10개; 실제 작업자 웹어셈블리 검사 및 빌드 통과, `profile_complete:true` |
| `gates-local-4` | 먼저 9개 실제 비어 있지 않은 증명, 2887개 기록 통과; 원래 절대 경로가 필요한 추출 증명에서 중지; 전체 성공으로 표시하지 않음 |

지원 테스트의 맥 실패는 원래 소스의 진단 경로와 사본의 `CARGO_MANIFEST_DIR`이 다르기 때문이다. 명령 테스트가 사본을 사용하면서 원래 절대 경로에 자료를 재생성한 초기 사건은 자료 담당자의 `regenerated-raw-fixture-incident.json`에 보존되어 있다. 이 도구는 이후 실제 기록을 읽는 실행 전 경계 검사를 추가했다. 원본 경로를 바꾸거나 자료를 실제 소스에 재생성하여 로컬 통과를 만들지 않는다. 해당 전체 검사는 같은 경로의 임시 리눅스 작업이 수행한다.

## 실제 조립, 감사 및 프로세스

```sh
rust/pipeline/target/release/krds-pipeline release --source . --out rust/pipeline/target/release-final-4
rust/pipeline/target/release/krds-pipeline native-runtime --release rust/pipeline/target/release-final-4/public --fixtures rust/pipeline/target/release-final-4/workspace/rust --anchor rust/pipeline/target/release-final-4/anchors/public.sha256 --out rust/pipeline/target/native-final-public-2
rust/pipeline/target/release/krds-pipeline native-runtime --release rust/pipeline/target/release-final-4/internal --fixtures rust/pipeline/target/release-final-4/workspace/rust --anchor rust/pipeline/target/release-final-4/anchors/internal.sha256 --out rust/pipeline/target/native-final-internal-2
```

공개 101개 및 내부 103개 실제 파일의 조립과 감사, 압축은 종료 0이다. 통합 웹은 실제 `rust/web`을 `--target web`, 오프라인은 실제 `rust/web-product`를 `--target no-modules --no-modules-global krdsOfflineWasm`, 확장은 실제 확장 구현을 `--target web`으로 만든다. 사이트와 오프라인은 기존 네이티브 조립기를 사용하고 실제 오프라인 검증기를 실행한다. 원본 스크립트를 제품 로직으로 실행하지 않는다. 서버, 검사, 미리보기 및 유지 도구는 실제 실행 파일이며 실행 권한은 `0755`다. 릴리스 안의 실제 감사 실행 파일로 제품 밖에 보관한 목록 해시를 검증한다.

| 산출물 | 바이트 또는 파일 수 | 해시 |
| --- | --- | --- |
| 공개 외부 목록 | 파일 101개 | `545d48b5e131e91711aa0200a56d26c673f5731eb314080b86f5055f32e6d679` |
| 내부 외부 목록 | 파일 103개 | `51d06c6d50ee4f25e788d19a19ac1a289acdfd9e8541ad73a61aa570a8d32a0c` |
| 공개 압축 | 21406681 | `60bad149dec1cdff79276617d952396fcdb8549c5c4b595a1dae2f5f777ead10` |
| 내부 압축 | 21396563 | `d47a0620ea9bde50f524ced537ef1efb53684b3d9802876cc7cb1fb3a65823ee` |
| `krds-server` | 5866144 | `72e2a9501cd598478a7ddf30f1f3d1eeba6eaf24c2b48183cb316294e2e8add1` |
| `krds-lint` | 3400352 | `dea1f8ac2670604e071fde4f3547a0fb3c9b0719f638c47dd6e7b4e7a77a7153` |
| `krds-preview` | 2070720 | `fe511a356d93ec8272b6a861a432252c6111852c3e876056fd09a12ac5895a41` |
| `krds-tools` | 11476784 | `f846f170d31a23c2b82bc58c6eb1e80ac396d3d02ad7109918399420ba4c92b2` |
| `krds-release` | 10005200 | `558d1223b40e8a3d3fdae99fb9696fc33700c770af93365b6910e23bb713c6a2` |
| 사이트 웹어셈블리 | 3830780 | `489d26f1831bb7f54627ed914410b970e817708016b8fcd4a0f9f2f104486edf` |
| 오프라인 웹어셈블리 | 3337492 | `9aee2e93306b3b390c05aa392f5ceff01e7c722817e2a70e2866ab25e420930a` |
| 확장 웹어셈블리 | 3487107 | `a862e0876db5ef23c436e2e03c384a33e69243f381842738797ff57f46820f82` |

전용 소스의 공개 및 내부 재생은 각각 실제 서버 41/41 원본 요청, 새 서버의 추가 오류 및 입력 75/75, 실제 사이트 및 미리보기 12/12, 휴대 가능한 명령 프로세스 37/37, 유지 진단 하나와 다섯 로컬 업스트림 효과를 확인했다. 실제 스트리밍에는 한국어와 이모지를 사용했다. `unknown-short-path`, `missing-file`, `missing-after-valid`, `missing-before-valid`, `absolute-path` 다섯 경우는 원래 절대 공개 자료 경로가 없어서 한계로 기록된다. 실제 릴리스 검증기는 종료 1, 파이프라인은 종료 2, `passed:false`, `complete:false`다. 다섯 경우를 제외한 결과를 전체 성공으로 표시하지 않는다. 원래 자료가 우연히 재생성되었던 이전 `native-final-*-1`의 171개 통과도 보존하지만 실제 작업장 쓰기가 없는 결과로 인용하지 않는다.

원본 요청 기록은 상태, 선택된 응답 헤더, 본문과 효과 투영만 저장한다. 원본에 없는 전체 헤더, 서버 표준 출력 및 오류와 종료 상태는 실제 관찰로 보존한다. 원본 기대값은 만들지 않는다. 원본 효과는 로컬 싱크 주소를 `http://sink`로 표시하고 콘텐츠 형식만 선택한다. 실제 루프백 주소와 모든 헤더 및 바이트를 그 변경 없는 투영 옆에 남긴다. 저장된 요청 순서와 본문을 유지한다. 종료 신호는 이 검증기가 소유한 자식의 정리 관찰이며 원본 서버의 종료 기대값이 아니다. 로컬 싱크 기록은 시스템 전체 네트워크 호출 추적을 대신하지 않는다.

## 공식 플랫폼과 맥 화면

```sh
rust/pipeline/target/release/krds-pipeline checks --source . --profile platform --out rust/pipeline/target/platform-checks-final-1
rust/pipeline/target/release/krds-pipeline platform --source . --host-vercel --zig rust/research/platform-runner/.tools/zig-aarch64-macos-0.15.2/zig --out rust/pipeline/target/platform-final-1
rust/pipeline/target/release/krds-pipeline desktop --source . --platform macos --out rust/pipeline/target/macos-final-3
```

실제 공식 플랫폼 명령은 종료 0이며 호스트 개발 실행 파일은 253개 자료, 344개 요청, 라우팅 27개 및 명시적 한계 24개를 기록했다. 최종 공식 작업자 웹어셈블리를 실제 `workerd`에서 실행한 결과도 253개 자료, 344개 요청, 라우팅 25개 및 명시적 한계 24개를 통과했다. 필요한 실제 30초 중단을 포함했다. 호스트 개발 실행 파일 해시는 `e63cd2f87da9d045a05628f1b59414d49c2283eefa674e18e27157a5336c0923`이고 작업자 웹어셈블리는 845474바이트, `a3cf98fd4131fe374af5886297afe82d7ebe490d8ad02ff60ef4d19f8487a706`다. 각각의 빌드 출력 압축 해시는 `6c617db8af87eb99b99a74657397f2e5ddea49a5da73c2c68fb45c56d1a540c5`, `467326d2277680402058e90221714b11ca657604f62eba6783dd183d6841c58c`다. 맥 지그 실행 파일은 `c65cd34917923f575448cc0603dd7c2326da0af0e5c323043d090662dcdf351c`를 소비했다.

공식 플랫폼의 24개 한계는 기존 검증기가 항목별로 작성한 이유를 보존한다. 객체가 아닌 입력과 로컬 범위 밖의 업스트림은 제한으로 기록한다. 웹 요청 생성 실패와 전송기가 거부하는 헤더를 가짜 요청으로 대체하지 않는다. 기존 계약에 따라 응답 전송 메타데이터는 비교 범위 밖이다. 제품 헤더, 본문, 인증 및 업스트림 자료는 원본과 비교한다. 실제 엔진과 노드 원본 파사드는 소비하는 선행 바이트 표식 수가 다르다. 기존 플랫폼 보고서에 기록한 그 계약을 유지한다. 맥 결과는 운영 리눅스 실행 파일의 실행 증거가 아니며 그 경계는 공식 리눅스 작업이 검사한다.

맥의 최초 새 앱 실행 `macos-final-1`은 20초에 화면 콜백 없이 실패했다. 주 담당자는 같은 바이너리의 상속 환경 실행 성공을 별도로 보존했다. 같은 바이너리, 작업 경로와 전용 사용자 경로에서 환경을 비운 두 번의 직접 재생을 수행했다. 다섯 조건의 순차 비교도 수행했다. 빈 환경의 첫 조건과 마지막 조건이 통과했다. 사용자 및 문자 인코딩 후보, 실행 문맥 후보와 합집합도 통과했다. 다섯 출력은 1606바이트, `a22f1b8ba9582c8af2b6997617ae949a01f96bee388b6f3e52feb94fa3c09c27`, 오류는 0바이트로 동일하다. 후보 값은 원문 대신 해시로 기록했다. 이 실험은 최초 실패 원인이나 필요한 추가 환경 필드를 입증하지 않았다. 운영 환경 상속이나 시간 제한은 늘리지 않았다. 바이너리 해시는 `bc2e95ac88e3145df6848c17ebb0678fe750b75004fc40c36f2ee2e79f0296a0`다. 기존 화면 단언과 20초 제한을 유지한다.

현재 소스의 새 `macos-final-2`는 오프라인 빌드 및 검증, 데스크톱 형식과 엄격한 검사에서 종료 0이다. 네이티브 테스트, 앱 압축과 당시 내부 화면 단언도 통과했다. 바이너리는 9634112바이트, 권한 `0755`, 해시 `8a4524f0bfeb0c38ebc3a3000e313155604f0c920f5e4466b946fe2bee99e029`다. 앱 압축은 3144212바이트, 해시 `70ae532179042b98f1e7e7444feac76796c2946d10db1ff6c387e5d8f2e2bae6`다. 운영체제 `macOS 26.6.2`, `25G83`, 엔진 `21624.5.1.11.3`에서 원래의 비운 환경과 20초 제한으로 성공했다. 앱 압축 및 `sw_vers`는 화면 검사 전에 실제로 기록하므로 실패도 빌드 산출물과 호스트 버전을 보존한다. 이 재실행은 최초 실패의 원인을 증명하지 않는다. 윈도 화면과 호스팅 맥 실행기의 성공은 아직 로컬 관찰이 아니다.

`macos-final-2`의 내부 화면 단언은 초기 외부 창 크기의 원본 비교를 포함하지 않았다. 주 담당자가 공식 `Electron 44.0.0`으로 원본 진입점을 다시 실행했다. 원본 외부 크기는 1000×760, 내용 크기는 1000×728, 최소 크기는 640×480이었다. 이전 네이티브 내용 크기 1000×760에는 32픽셀 차이가 있었다. 소비한 원본 출력은 627바이트, 해시 `3a58dac4b9b80e63bd4b16c728ec06d48e4d7b9666402ec95a6cdeb9ef935a82`다. 원본 진입점 해시는 `f61df132d1afaba869dc60e52bcaad161b167925081e3f7c8523463a95fb2c99`다. 이 소스와 첫 통과 산출물을 보존했다.

주 담당자의 크기 수정 이후 새 `macos-final-3`을 실제로 빌드하고 포장했다. 엄격한 검사와 네이티브 테스트 9개, 실제 화면 검사 모두 종료 0이다. 실제 외부 크기 1000×760, 내용 크기 1000×728 및 최소 외부 크기 640×480이 원본 기록과 일치했다. 최소 내용 크기는 640×448이며 네이티브 화면 보고서가 실제 창 프레임을 함께 측정했다. 기존 환경 제한과 20초 시간 제한은 유지했다. 실행 파일은 9658016바이트, 권한 `0755`, 해시 `04707e5ff74af406ee1539ff554e8965db585c89d6aaaf18e8135d73ddab83fc`다. 앱 압축은 3152209바이트, 해시 `1960701ad3090ff0cd3c9b8f75aaa3cdcbc622fff0e85f1d9de1976cd581a52f`다. 운영체제와 엔진 버전은 앞선 실행과 동일하다.

## 소비한 입력과 보존 자료

최근 공개 및 내부 릴리스는 저장소 머리 `4c13291c30869d6ff4ca100e181e2698ed3b9d64` 및 실제 작업장 바이트를 소비했다. 머리 커밋만으로 소비 소스를 식별하지 않는다. 조립의 269개 입력 전후가 일치했고 `build-info.json` 해시는 `b75ae5473ea336ce8593a0e492bba034cc8e7ce1530f0399d6841fe54cab8e9f`다. 외부 소스 사본은 3647개 파일, 508개 디렉터리, 목록 해시 `ad96cbdb8696d446661799f579cb0b48310767d9d7ddbeb6809f0eaccbe9e024`를 기록했다. 이후 웹 대상 수정 및 현재 자료 묶음을 소비한 `core-final-web-1`은 3709개 파일, 517개 디렉터리의 별도 전후 목록을 보존한다. 그 보고서 해시는 `fa9af048a479998ac289af68bccebf0398ac0d8b2f9c327a327aef3e8257585b`다. 당시 웹 진입점 해시는 `09fa3b566629a49bd33f104c13b64e9e57ec8cc6bced3187627518b9c193ce89`다. 공식 플랫폼 및 앞선 릴리스 실행이 이후 소스 변경을 포함한다고 주장하지 않는다. 주 담당자는 최종 소스에서 이 명령을 다시 실행해야 한다.

| 주요 입력 | 소비한 해시 |
| --- | --- |
| 작업 흐름, 15128바이트 | `c8ca8cff015db1187cf3fa956b847d3a5337418e5dfa559140d0f9b3c24de96a` |
| 검증 드라이버, 4335552바이트 | `d2139468a8b17754e37b87c15582c07297d2d8bd6705288a060678ce07de5ba7` |
| 파이프라인 잠금 파일 | `d44d903f64e5a21e054a45b93c223af23dd4b1fdee4aacd5363d28ddac30681a` |
| 도구 잠금 파일 | `6c67fb41ec7ee7bc5023848cbd398c88528f74f689675b9a736d790a26a0bf76` |
| 릴리스 잠금 파일 | `62a9cbf724a02d88d39bab1c828ac529d49833319ad31bfb4ca7dae2c7664bfa` |
| 공식 플랫폼 패키지 잠금 파일 | `15452f387f8456d281329e6f9c0eeb086259b818637a8a1f1e32a7cf07b0a019` |
| 현재 온톨로지 내용 자료 | `701590418777019b8c7f8aa46029a5659b82084e842b90ca2047d7e25b88f94d` |
| 현재 온톨로지 경로 포함 소스 | `6c80db4eb9f80d85513747315bace65e362999a0783493b8c7b9e5f4b9e786dc` |
| 수정된 맥 창 구현 | `d139327d02ba0bca6a8918b568d2d2cabf496f76fa11df52612aac237774b0d3` |
| 수정된 실제 화면 검사 | `8a0e1cd56f1a7e6f6e77b14a006df97bccb0f3be94b9cf3ef5efc40c40cbbd27` |
| 원본 요청 기록 설정 | `4780cf0cb0809af5ccf29463c813eee6cdae75cc824c471d0ac05d3b8cf88459` |
| 원본 서버 기록 | `2b20c26729fb493b84991d954411b8c6c480d517d47dffd40e48f8f13f78b524` |
| 원본 명령 프로세스 기록 | `74d30e214ef8867399656fabc5b3c9a975357e2eea088a7d5b6bc63b144eec16` |
| 원본 명령 자료 복원 목록 | `82ef35e0e5ff804c8399aab769165ce853ef8920f759577c89fd8fb91bc7be06` |

수정된 맥 실행은 머리 `93b3153b78f6f1f8f72d8f32ddfcc0316c1ece85`와 현재 작업장 바이트를 소비했다. 전용 소스의 3711개 파일과 517개 디렉터리를 기록하고 검증했다. 그 소스 보고서는 808080바이트, 해시 `ab8a69f21c6a4db98621faabfe7eecc6b43ac3cec2239ec36185ef0ec3816f9a`다. 앞선 릴리스 및 공식 플랫폼의 입력과 구분한다.

이후 제품 담당자는 제너레이터의 스트리밍 값 변환을 수정하고 있다. 앞선 사이트, 패키지와 웹어셈블리는 표에 적힌 입력 버전의 증거다. 그 이후 스트리밍 수정의 최종 소스 수락 결과로 표시하지 않는다. 주 담당자가 최종 커밋과 입력으로 이 작업 흐름을 다시 실행한다.

로컬 컴파일러는 `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`, `LLVM 23.1.1`, 호스트 `aarch64-apple-darwin`이다. 정확한 버전과 인수는 각 명령 출력에 있다. 최신 품질 핵심, 잠금 파일, 온톨로지 자료 경로 및 웹 대상 경계를 사용한다. 이전 입력의 실패와 성공은 별도 기록한다.

전체 보고서와 표준 출력 및 오류는 [초기 증거 압축](pipeline/evidence/initial-reports.tar.gz)에 원본 바이트 그대로 보존했다. 이 압축은 920개 기록 파일, 30879016바이트이며 해시는 `106da8f1693db71b1bcdfa1c4c94af350397042f172f33825ce2ea0b5aeabb6b`다. 목록 해시는 `73481766f511018f28f899ed5fc37060e143666e98604a349ce8b63ca5fddf71`다. [최종 차이 압축](pipeline/evidence/final-reports.tar.gz)은 추가 및 변경 기록 333개, 4669653바이트다. 그 압축 해시는 `d55aeb739e935042b3443d82afdd11ff480bf686301244aacb00a5dd9158f0c1`이다. 최종 목록 해시는 `39a2bef82f00c9e1a779fbc465022e8db767044afea43cb9aa3d45b799fa866f`다. 각 압축의 `index.json`은 원래 상대 경로, 크기, 권한 및 객체 해시를 기록하고 `objects/<sha256>`에 원본 바이트가 있다. 동일한 출력은 같은 객체를 사용하며 이전 목록 해시를 연결한다. 원문을 다시 직렬화하거나 오류를 지우지 않는다. 제품, 다운로드 도구, 사용자 설정 및 소스 캐시는 보고서 압축에 넣지 않는다. 소유한 성공 실행의 재현 가능한 컴파일 캐시만 제거해 공간을 확보했다. 소스, 제품, 기록과 실패 캐시는 보존했다.

원본과 최종 추가 증거는 다음 네이티브 명령으로 수집했다. 현재 제품과 앱 압축은 각 로컬 출력 경로에 남아 있고 호스팅 작업은 실제 압축 파일을 업로드한다.

```sh
cargo +1.99.1 run --locked --release --manifest-path rust/pipeline/Cargo.toml --example collect_evidence -- rust/pipeline/target rust/pipeline/target/evidence-view-initial rust/pipeline/evidence/initial-reports.tar.gz
cargo +1.99.1 run --locked --release --manifest-path rust/pipeline/Cargo.toml --example collect_evidence -- rust/pipeline/target rust/pipeline/target/evidence-view-final rust/pipeline/evidence/final-reports.tar.gz rust/pipeline/target/evidence-view-initial
```

로컬 `docker --version`은 실행 파일 부재로 종료 127이다. 이 맥에서 네이티브 `container` 명령은 실제 리눅스 호스트 요구로 종료 2다. 두 원본 표준 오류를 보존했다. 소유 문서는 배포된 `krds-lint --json`으로 검사했고 오류, 경고 및 안내 모두 0이다. 최초 형식, 잘못된 옵션 및 문서 검사 결과도 증거에 남아 있다.

파일시스템 용량 부족으로 커밋 준비가 중단된 뒤 소유 파일을 다시 검증했다. 두 증거 압축은 기존 해시와 일치했다. 형식, 엄격한 정적 검사, 테스트 20개, 잠긴 빌드 및 작업 흐름 검사기를 다시 실행해 모두 종료 0을 확인했다. 드라이버 바이너리 해시도 그대로다. 중단된 전용 커밋 색인은 머리 트리로 복원하고 차이가 없음을 확인한 뒤 사용한다. 공유 색인은 검사 전후 469041바이트, 해시 `19b3cf60616666a72c355543f7c485957d122ebb41cb7ac3383f7eb686345587`로 같았다. 복구 검사는 기존 제품 입력의 수락 범위를 확장하지 않는다.

[복구 검사 압축](pipeline/evidence/resume-reports.tar.gz)은 별도 `resume-final` 경로의 원본 기록 15개다. 크기는 3354바이트, 해시는 `fcfac44c9e4d340b4684cffe246d9be2c74fce5b1ea564b594898137123f0610`이다. 목록 해시는 `43bfd1a9eaed75501b972d377bcaf72384b744df90a0ea8ba8de1ad87ec821c1`다. 이전 압축과 기록을 덮어쓰지 않았다. 이 압축도 같은 네이티브 수집기로 만들었다.

```sh
cargo +1.99.1 run --locked --release --manifest-path rust/pipeline/Cargo.toml --example collect_evidence -- rust/pipeline/target/resume-final rust/pipeline/target/evidence-view-resume rust/pipeline/evidence/resume-reports.tar.gz
```

호스팅 리눅스에 원래 같은 경로 전체 검사, 순차 증명과 운영체제별 바이트 기록이 남는다. 인터프리터 없는 실제 컨테이너 재생과 운영 리눅스 실행 파일도 그 경계다. 윈도 실제 화면 검사도 호스팅 작업이 수행한다. 최종 통합 사이트의 결합 브라우저 회귀, 30밀리초 원본 스크롤 타이밍 변동의 판단과 최종 소스 재실행은 주 담당자에게 남는다. 작업 흐름은 이 실행을 기술만 하는 빈 성공 단계가 아니라 실제 명령과 실패 조건으로 수행한다.

## 전용 앱 이전 명령 추가

앞선 소유 범위는 `1fa0a3f6cdecd62c125478d8e2e35f8ddb03e579`에 42개 경로만 커밋했다. 공유 색인은 그대로였다. 그 뒤 주 담당자가 전용 앱 이전 명령을 추가하도록 요청했다. 기존 제품 소스 사본은 앱 스캐폴드를 제외한다. 기존 순차 증명이 앱 파일도 소비한다는 앞선 설명은 잘못이었다. 새 [앱 명령](pipeline/src/app.rs)은 기본 제품 사본 규칙을 유지한다. 실제 앱 소스, 매니페스트, 잠금 파일과 결정 문서를 별도로 복사한다. 각 바이트와 권한을 확인한다. 새 의존성을 삽입하거나 라이브 앱을 수정하지 않는다.

```sh
rust/pipeline/target/release/krds-pipeline app-lift --source . --source-view /Users/7457948/orca/workspaces/KRDS/rust-service-migration --tool-bin rust/pipeline/.tools/bin --out rust/pipeline/target/ci/app-lift
```

호스팅 리눅스 작업에서 순차 증명 다음에 독립된 출력과 같은 절대 경로의 새 사본으로 이 명령을 실행한다. 그 사본의 통합 웹어셈블리를 고정된 도구로 빌드하고 기존 네이티브 사이트 조립기를 사용한다. `lift-site-manifest.json`의 전체 파일 바이트 및 권한 목록을 해시하고 제품 밖의 `lift-site.sha256`에 보관한다. 이전 전후의 앱 검사와 실제 이전 프로세스에는 그 사이트를 `KRDS_ASSET_ROOT`로 전달한다. 원본 실행 스크립트가 포함된 사이트를 자산 경로로 사용하지 않는다.

앱의 형식, 엄격한 정적 검사 및 잠긴 테스트를 이전 전후에 명시적으로 실행한다. `rust-anything 5.0.2`를 실제 버전 출력으로 확인하고 같은 경로의 사본이 유지되는 동안 `app lift --json`을 실행한다. 번호별 원문 출력과 별도의 `lift-report.json`은 실제 도구의 바이트를 보존한다. 차단 사유가 하나라도 있거나 전체 원본 요청 수와 재생 결과가 다르면 실패한다. 성공 보고서도 소유한 실제 실행 파일의 실행 권한과 리눅스 실행 형식을 확인한다. 빈 성공 표식을 재생 증거로 사용하지 않는다.

원본 기록, 테스트 및 포트 소스의 보호 목록을 바이트와 권한으로 대조한다. 실제 라이브 소스의 전체 입력 전후도 비교한다. 자동 변환된 증명 래퍼와 메타데이터는 검토 자료다. 주 담당자가 실제 앱 변경만 선택하며 그 증명 변환물을 게시 소스에 자동 적용하지 않는다. 사본과 이전 도구가 남긴 소유한 추가 사본의 모든 파일을 기록한다. 링크를 따라가지 않는다. 원시 경로 및 대상 바이트와 모든 파일 해시를 보존한다. 소스 압축은 빌드 및 의존성 캐시를 경로별 이유와 함께 제외한다. 그 캐시의 해시도 전체 목록에는 남긴다. 원본 자료 안의 중첩 링크와 `node_modules` 자료는 보존한다. 압축의 소유자 및 시간 필드는 영으로 고정한다. 실제 파일 바이트와 권한은 유지한다. 실패한 이전도 사본, 해시와 원문 진단을 보존한다.

주 담당자의 기존 `app-lift-first.json`, 경로 차이 보고서 및 순수 앱의 41/41 재생 보고서는 별도 원본 증거다. 새 명령의 성공으로 다시 이름 붙이지 않는다. 그 재생의 `fallback:null`은 그대로 두며 영 계측값으로 바꾸지 않는다. 이 맥에서는 현재 작업장을 같은 경로의 임시 공간으로 교체할 수 없다. 전체 앱 이전은 같은 경로를 독점할 수 있는 호스팅 리눅스에서 검사한다.

새 일곱 테스트는 소유한 임시 사본을 사용한다. 바이트와 메타데이터, 충돌 및 부모 링크 차단을 확인한다. 원본 기록과 단언 훼손, 실패 보고서, 결과 해시와 링크 압축도 검사한다. 첫 실행은 네 실패를 보존했다. 파일 종류 필드를 잘못 해석하던 코드와 압축의 파일 유형 비트를 수정했다. 이 맥의 파일시스템은 잘못된 문자 바이트의 파일 이름 생성에 오류 92를 반환했다. 그 원문도 보존하고 해당 물리적 원시 이름 검사는 실제 리눅스 작업에서 수행한다. 기존 20개 단언은 그대로이고 새 일곱 검사까지 27개가 통과했다.

푸시와 초안 요청은 `github.head_ref || github.ref_name`의 같은 동시 실행 그룹을 사용한다. 같은 이전 브랜치의 두 이벤트는 이전 실행 취소로 중복 작업을 줄인다. 리눅스, 공식 플랫폼, 윈도 및 팔64 맥의 네 작업과 모든 증명은 유지한다. 호스팅 실행이나 계정 작업을 이 맥에서 시작하지 않았다.

## 공유 사이트 검증 의존성과 최종 소유 검사

주 담당자의 새 공유 사이트 검증기를 소비했다. 앱 이전은 실제 조립 사이트에 `krds_package::verify_site`를 이전 전후 실행한다. 앱 입력 보호 목록에는 패키지, 네이티브 호스트, 공식 플랫폼 조립기와 웹 부트 어댑터를 추가했다. 앱과 각 조립기의 잠금 파일도 보호한다. 이 변경은 기존 사이트 조립과 원본 기록을 사용한다.

소유한 잠금 파일은 다음 명령으로 갱신했다. 차이는 공식 플랫폼 조립기에 패키지 경로 의존성 하나를 추가한 것이다. 외부 패키지 버전은 바꾸지 않았다. 네이티브 호스트와 앱은 각각 자신의 잠금 파일로 빌드한다.

```sh
cargo +1.99.1 update --offline --workspace --manifest-path rust/pipeline/Cargo.toml
cargo +1.99.1 fmt --manifest-path rust/pipeline/Cargo.toml -- --check
cargo +1.99.1 clippy --locked --manifest-path rust/pipeline/Cargo.toml --all-targets -- -D warnings
cargo +1.99.1 test --locked --manifest-path rust/pipeline/Cargo.toml
cargo +1.99.1 build --locked --release --manifest-path rust/pipeline/Cargo.toml
rust/pipeline/target/actionlint -shellcheck='' -pyflakes='' .github/workflows/rust-validation.yml
```

현재 공유 검증 소스에서 형식, 엄격한 정적 검사, 테스트 27개, 잠긴 빌드와 실제 작업 흐름 검사 모두 종료 0이다. 모듈 세 개, 새 앱 검사 일곱 개와 기존 통합 검사 17개가 통과했다. 검사 원문은 `app-lift-local-3`에 있다. 현재 드라이버는 4448320바이트, 권한 `0755`, 해시 `e609c5d530686aa4e1a59ab5cc72c71f76f5e2402656e2dc2c0852af142d3c27`다. 작업 흐름은 16027바이트, 해시 `b5263f2715c6cc4b8e09f4cf3431f48bcadb453a078241efdd1f6c3e55340eaf`다.

같은 드라이버로 이 맥의 앱 이전을 직접 호출했다. 라이브 소스 경로 거부로 종료 2, `passed:false`, `complete:false`, 시작 프로세스 수 0이다. 실제 경로를 바꾸거나 원본 절대 자료를 재생성하지 않았다. 거부 보고서와 입력 목록도 보존했다. 그 입력 목록은 784249바이트, 해시 `47f69302ab59e72ce3404d58d07242eb8ff994ca7cbc6cb9449fd4641f8e27d4`다. 전체 앱 이전의 성공은 리눅스에서 아직 확인해야 한다.

주 담당자의 `source-ready.json`에 있는 열 개 해시를 실제 네이티브 `verify-hash`로 확인했다. 부트 어댑터, 소유 잠금 파일, 작업 흐름과 증거 압축도 별도로 확인했다. 15개 호출 모두 종료 0이다. 저장소 머리는 증거를 봉인할 때 `31f5863daab0a45c0434550607cf2a2e77440b45`였다. 작업장 소스 해시를 함께 보존하므로 머리 커밋만으로 빌드 입력을 대신하지 않는다.

| 최신 검증 입력 | 확인한 해시 |
| --- | --- |
| 공유 소스 준비 목록 | `b51cb1b042df5b84e71a8efa1acb0207b9ddaec56d35483d62081270425043c5` |
| 패키지 라이브러리 | `5b32bec4d0cd64030173ae726209a2c690f5c93b6fc7ae8a33355ec4545ca32b` |
| 공유 사이트 검증 구현 | `fb064cb3d2c3a62515bdc257f6eecc85fe08321b8d0ea59ecbd0fe060ec1fc1d` |
| 네이티브 호스트 구현 | `eae216a21d365310bc89b6db9a141bcb6a2d88ec3f83db9b156cc90b1c404919` |
| 네이티브 호스트 매니페스트 | `3bc276581f5f1956861f7e81b24dd1ea88f02476c9e712aa4bd0c818804e1698` |
| 네이티브 호스트 잠금 파일 | `0693d27f802a82fb33e7cd5d83466acf08124cd598bb5f7be97ba27f994b238b` |
| 현재 앱 잠금 파일 | `9212cd0bf6022da622b0660057f26a519a6ed593359f9ab3c62f93eccd3595a1` |
| 공식 플랫폼 조립 구현 | `f71a4efcfe984c0f64bfc40b4c5b6d45afe96265dce135b22cd313f563ccd724` |
| 공식 플랫폼 조립 매니페스트 | `3cb84546291375f8a7a603f1ebb907e9a3821e4989c8fe601ff18a179b10ca05` |
| 공식 플랫폼 조립 잠금 파일 | `8f9d0441d57271fe68120bd68b759d6f398b79aa4e0fdd4f988ab0ff89e75f5f` |
| 공식 함수 잠금 파일 | `a2dfbbef359c1f2d59b7a90c3d5567a960e980ea847e78908206f6f010479676` |
| 웹 부트 어댑터 | `dc10ffcb413bda21dde69702277a9f7fc8804527ff70fcfac14ad26dac5396b2` |
| 현재 소유 잠금 파일 | `2637aa83bf8186c6c428fd6079b0f6a407b2661aead9f5e32a01952bdd88e790` |

[앱 추가 증거 압축](pipeline/evidence/app-lift-reports.tar.gz)은 원문 기록 927개, 30881863바이트다. 압축 해시는 `a8a832aec41c14ec336f033e2f6f7dcea0766dc2a688762be46218f6bc5b0110`이다. 목록 해시는 `628aa1466f57a6bebbb35883b0f126b51d3495d1f1045d9df160eaa1af5ad089`다. 기존 최종 목록을 연결하며 그 목록에 없던 초기 원문도 포함한다. 최초 네 테스트 실패와 갱신 전 성공도 남긴다. 이 기록들을 새 소스의 제품 실행 성공으로 표시하지 않는다.

[현재 검증 증거 압축](pipeline/evidence/app-lift-final-checks.tar.gz)은 현재 공유 소스를 소비한 검사 원문 16개, 5500바이트다. 압축 해시는 `519da12deb77f222d353217e3f12abc4d4c571a6e13a394204f0f161ec36431d`다. 목록 해시는 `be123ed2e112b846a0e10cc54856a0812efc7afeadf5e479c3c9790e7559d3ea`다. 그 안의 입력 검증 보고서 해시는 `e3c3e3aef55b5e66b75d08f9d6d69b072f89139bea3f1f15b8ac76d7be96b95f`다. 최종 구조화 검사 보고서 해시는 `2c3e78a5ef05c8fbdbad341451146580e94bd8f9c6ad528ea70ddbaffa8263c5`다. 원문 출력과 이전 압축을 덮어쓰지 않았다.

```sh
rust/pipeline/target/release/examples/collect_evidence rust/pipeline/target rust/pipeline/target/evidence-view-app-lift rust/pipeline/evidence/app-lift-reports.tar.gz rust/pipeline/target/evidence-view-final
rust/pipeline/target/release/examples/collect_evidence rust/pipeline/target/app-lift-local-3 rust/pipeline/target/evidence-view-app-lift-final rust/pipeline/evidence/app-lift-final-checks.tar.gz
```

현재 드라이버 검사는 이후 스트리밍 소스의 최종 제품 실행 수락을 대신하지 않는다. 6239개 원본 기록의 전체 같은 경로 증명과 앱 이전은 실제 리눅스에서 실행해야 한다. 리눅스 바이트 경계, 인터프리터 없는 컨테이너와 운영 공식 함수도 그 경계다. 윈도 화면과 호스팅 팔64 맥 검사는 각각 해당 실행기가 수행한다. 주 담당자가 최종 앱 변경을 검토하고 통합 소스와 브라우저를 확인한다. 초안 요청과 호스팅 실행도 주 담당자의 소유 범위다.


## 원본 플랫폼 전체 증명 행렬 추가 검증

이 추가 기록의 기준 머리는 `01c8ed86e9f445a41f15f108ae56e7b77da621ad`다. [원본 목록](pipeline/proofs/original-inventory.json)은 33단위, 6239기록, 81570064바이트이며 해시는 `b58a7df9a257fe4042cd2a0ef3c9b988a0316bff18c6c9f0f631c3dc89e9b02f`다. [최초 발견 기록](pipeline/evidence/original-inventory-discovery.json)의 해시는 `b4a09fc6f9d9ddfeff0627c17f8cc7871669779c17744e1e25508589774a0b95`다. 두 파일은 중단 전과 동일하다. 발견 당시 35개 구성 중 실제 원본 bridge 33개를 봉인했고 앱 사례 및 앱 front-door 구성 두 개는 증명 단위가 아니므로 제외했다.

수정 전후의 필수 검사는 다음과 같다. 앞선 호스팅 리눅스의 맥 링크 단언 실패와 모든 초기 증거는 그대로 남긴다. 이 로컬 검증은 그 호스팅 실패를 성공으로 바꾸지 않는다.

| 필수 검사 | 수정 전 | 수정 후 |
| --- | --- | --- |
| 네이티브 핵심 검사 | 등록된 기존 22개 구현 | 기존 22개와 `native-support/host-profiles`를 포함한 23개 구현 |
| 원본 증명 선택 | bridge 구성의 동적 검색 | 봉인된 33개 슬롯과 6239개 기록의 경로, 순서, 메타데이터 및 해시를 정확히 요구 |
| 실제 맥 전체 증명 | 별도 전체 증명 작업 없음 | 새 `macos-proofs` 작업에서 원본 33개 말뭉치와 원본 저장소 테스트 전체 실행 |
| 실제 리눅스 전체 증명 | 맥 switch 기대값을 그대로 실행 | 원본 switch 슬롯 하나만 원본 리눅스 관찰의 27개 대응 기록으로 선택하며 전체 33개와 6239개를 실행 |
| 각 native gate 결과 | 비어 있지 않은 통과 검사와 원본 기록 보호 | 고정된 필수 검사 모두의 유일한 통과, 완전한 행동 기록 수 및 원본·선택 소스의 전후 해시 보호 |
| 앞선 독립 검사 실패 | 이후 독립 단계가 생략될 수 있음 | 준비 도구가 성공하면 뒤의 독립 증명·앱 이전·릴리스 및 기본 실행 증거도 수집하며 앞선 실패는 실패로 유지 |
| 제품 의존 바이트 및 컨테이너 검사 | 실제 생성 제품 필요 | 릴리스 단계가 성공한 실제 제품이 있을 때만 실행 |
| 윈도 및 맥 화면 검사 | 기존 작업과 20초 맥 화면 제한 | 기존 작업 블록과 데스크톱 소스가 기준 머리와 완전히 동일 |

선택은 공유 `krds_host_profiles::select(workspace, std::env::consts::OS)`와 별도 `verify` 결과에서만 얻는다. 실행 호스트를 바꾸는 명령 옵션은 없다. 잘못된 실행 운영체제, 빠진 자료, 잘못된 원본 소스·기록 해시, 원본 입력 순서나 인수의 차이, 누락 또는 추가 원본 슬롯, 중복 검사 및 일부만 통과한 행동 결과는 실패한다. 공유 검증기는 맥과 리눅스의 모든 27개 함수·인수와 순서, 원본 리눅스의 두 번 관찰 및 원본만으로 만든 기대값을 확인한다. 성공 26개와 `argv-too-large`의 `E2BIG` 오류 하나를 모두 유지한다.

| 플랫폼 입력 | 증명 경로 | 말뭉치 해시 |
| --- | --- | --- |
| 원본 맥 | `rust/native-support/proof/switch-rs` | `b2c4c68373ef842492cc148251dcbe6f5d8d64ea1e5d31a6171f45cbf1c7d5eb` |
| 원본 리눅스 대응 | `rust/native-support/proof/switch-linux-rs` | `67f5ae3ef6e75c06d76cc266c490141136dff82b9eff6db03efbf51b57c678fa` |

출처 목록 해시는 `e5992ebb8836a77f610eb464c15cba53de7d8469e5ab420d3508f3c205fd4c26`이고 원본 리눅스 관찰 해시는 `94ee56496e2f4d789b7385a2a1f13a59651d6d5ba96ceb8233f788d993f50804`다. 리눅스 대응 증명의 실행 조건은 실제 리눅스다. 맥에서도 그 대응 소스, 매니페스트, 잠금 파일과 자료 해시는 기록하지만 대응 증명을 실행하지 않는다.

맥은 아래 첫 열의 원본 증명을 모두 실행한다. 리눅스는 마지막 열의 선택으로 전체 같은 슬롯 순서를 실행한다. 같은 경로라는 표시는 첫 열 그대로를 뜻한다. 원본 말뭉치별 전체 해시와 두 선택 행렬의 33개 항목은 [검토 기록](pipeline/evidence/profile-matrix-review.json)에 있다.

| 원본 슬롯과 맥 선택 | 전체 기록 | 오류 기록 | 리눅스 선택 |
| --- | ---: | ---: | --- |
| `rust/api-rs` | 257 | 20 | 같은 경로 |
| `rust/api-shared-rs` | 577 | 50 | 같은 경로 |
| `rust/ci-ops-rs` | 63 | 16 | 같은 경로 |
| `rust/ci-rs` | 82 | 22 | 같은 경로 |
| `rust/ci-shell-rs` | 58 | 2 | 같은 경로 |
| `rust/cli-bridge` | 43 | 1 | 같은 경로 |
| `rust/deep-json-rs` | 80 | 2 | 같은 경로 |
| `rust/desktop/main-check` | 12 | 0 | 같은 경로 |
| `rust/domain-core` | 1715 | 43 | 같은 경로 |
| `rust/domain/tooling/extract-files-rs` | 24 | 0 | 같은 경로 |
| `rust/domain/tooling/extract-rs` | 216 | 33 | 같은 경로 |
| `rust/extension/content-check` | 25 | 0 | 같은 경로 |
| `rust/extension/icons-check` | 7 | 0 | 같은 경로 |
| `rust/extension/popup-check` | 57 | 0 | 같은 경로 |
| `rust/functions-rs` | 257 | 20 | 같은 경로 |
| `rust/native-support/proof/chrome-rs` | 15 | 0 | 같은 경로 |
| `rust/native-support/proof/owl-error-rs` | 8 | 0 | 같은 경로 |
| `rust/native-support/proof/owl-json-rs` | 350 | 0 | 같은 경로 |
| `rust/native-support/proof/owl-rs` | 67 | 0 | 같은 경로 |
| `rust/native-support/proof/switch-rs` | 27 | 1 | `rust/native-support/proof/switch-linux-rs` |
| `rust/quality-rs` | 286 | 0 | 같은 경로 |
| `rust/server-rs` | 308 | 12 | 같은 경로 |
| `rust/tools-rs` | 114 | 14 | 같은 경로 |
| `rust/web-common/tooling/functional-rs` | 322 | 2 | 같은 경로 |
| `rust/web-common/tooling/graph-boundary-rs` | 46 | 0 | 같은 경로 |
| `rust/web-common/tooling/native-rs` | 657 | 0 | 같은 경로 |
| `rust/web-common/tooling/utf16-rs` | 33 | 1 | 같은 경로 |
| `rust/web-product/generator-check` | 141 | 0 | 같은 경로 |
| `rust/web-product/lint-check` | 112 | 0 | 같은 경로 |
| `rust/web-product/offline-check` | 10 | 0 | 같은 경로 |
| `rust/web-product/tooling/build-check` | 20 | 0 | 같은 경로 |
| `rust/web-product/tooling/offline-check` | 46 | 0 | 같은 경로 |
| `rust/web-product/tooling/release-check` | 204 | 0 | 같은 경로 |
| 합계 | 6239 | 239 | 두 실제 호스트 각각 33개 필수 슬롯 |


각 슬롯의 필수 검사 이름은 `fmt`, `clippy`, `cargo test`, `unsafe`, `lockfile`, `ported`, `size`, `literals`, `tests`, `error cases`, `panics`, `build`, `coverage`, `api`, `behavior`다. 행동 결과의 일치 수와 전체 수는 해당 봉인 기록 수와 모두 같아야 한다. 27개 대응 실행만으로 전체 6239개의 수락을 대신할 수 없다. 각 native gate의 비정상 종료, 시간 제한 및 실패 결과를 보존하고 다음 독립 슬롯을 계속 실행한다. 보호한 입력의 변경은 다음 실행을 중단한다. 최종 성공에는 모든 33개 실행과 6239개 일치, 모든 슬롯 통과 및 전후 입력 일치를 함께 요구한다.

호스팅 실행은 `original-proof-inventory-before.json`, `original-proof-inventory-after.json`, `proof-plan-before.json`, `proof-plan-after.json`, 슬롯별 결과 및 원문 프로세스 스트림을 보존한다. 원본과 선택 증명의 구성, 매니페스트, 잠금 파일, 말뭉치와 모든 러스트 소스 해시를 각각 기록한다. 원본 발견 및 선택 거부도 실행 전에 진단으로 남긴다. 성공 증명 캐시만 증거 수집 후 제거하고 실패 캐시는 유지한다.

실제 맥의 새 `macos-15` 작업과 실제 리눅스 작업은 각각 독점 생성한 `/Users/7457948/orca/workspaces/KRDS/rust-service-migration`에서 실행하고 그 사본을 출력 아래에 보존한다. 현재 맥 작업장, 기존 경로 또는 겹친 경로를 덮어쓰는 기존 거부는 그대로다. 두 작업 모두 정확한 원본 231개 저장소 객체, 전용 색인 및 전체 원본 테스트를 사용한다. 리눅스 앱 이전은 실제 사이트, 실행 파일과 전체 41개 요청 검사를 요구하며 주 담당자의 소스 검토 전에는 참고 산출물이다. 공식 플랫폼과 기존 윈도 및 맥 화면 요구 사항도 그대로다.

주 담당자가 작성한 독립 실패 보존 조건을 유지했다. 리눅스의 독립 단계는 `native_tooling` 성공을, 공식 플랫폼의 독립 단계는 `official_tooling` 성공을 요구한다. 바이트 및 컨테이너 검사는 `payloads` 성공을 요구한다. `continue-on-error`는 없다. 모든 고정 action 참조와 도구 버전은 기존 값 그대로이며 새 맥 증명도 노드 `22.23.5`, 러스트 `1.99.1`, 바인딩 도구 `0.2.130` 및 증명 도구 `5.0.2`를 사용한다. 새 전체 증명 작업은 기존 맥의 필수 20초 화면 검사를 대체하지 않는다.

로컬에서는 전용 기존 release 캐시를 사용해 다음 검사만 수행했다. 실제 절대 대상 경로와 모든 인수는 검토 기록에도 있다.

```sh
cargo +1.99.1 update --offline --workspace --manifest-path rust/pipeline/Cargo.toml
cargo +1.99.1 fmt --manifest-path rust/pipeline/Cargo.toml -- --check
CARGO_TARGET_DIR=rust/pipeline/target cargo +1.99.1 clippy --locked --release --all-targets --manifest-path rust/pipeline/Cargo.toml -- -D warnings
CARGO_TARGET_DIR=rust/pipeline/target cargo +1.99.1 test --locked --release --manifest-path rust/pipeline/Cargo.toml --test proof_matrix
CARGO_TARGET_DIR=rust/pipeline/target cargo +1.99.1 test --locked --release --manifest-path rust/pipeline/Cargo.toml
CARGO_TARGET_DIR=rust/pipeline/target cargo +1.99.1 build --locked --release --manifest-path rust/pipeline/Cargo.toml --bin krds-pipeline
rust/pipeline/target/actionlint -shellcheck='' -pyflakes='' .github/workflows/rust-validation.yml
rust/pipeline/target/release/krds-pipeline proof-plan --source . --out rust/pipeline/target/profile-matrix-plan-local-1
```

모든 최종 호출은 종료 0이다. 새 집중 검사 7개와 전체 파이프라인 검사 43개가 통과했으며 기존 36개 검사를 모두 포함하고 생략은 0이다. 집중 검사는 두 호스트의 전체 선택 모델, 누락·추가·중복·변경 슬롯, 잘못된 해시 및 출처, 실제 호스트 거부, 누락 또는 일부 gate 결과, 빠진 소스 및 말뭉치와 링크 우회, 프로세스를 시작하지 않는 불완전 목록 거부 진단을 검사한다. 기존 세 통합 검사 파일의 바이트는 기준 머리와 동일하다. 잠금 파일에는 로컬 `krds-host-profiles` 및 직접 의존성 연결만 추가했고 외부 패키지 버전은 바꾸지 않았다. 고정 작업 흐름 검사기는 `1.7.7`이다.

현재 맥의 실제 공유 선택 및 출처 검증과 33개 원본 목록 관찰도 성공했다. 최초 발견 목록, 전후 실제 관찰 및 선택 모델의 원본 목록은 정확히 같다. 원본 33개 말뭉치와 구성 파일은 실제 기준 머리 객체와 모두 일치한다. 이 관찰은 읽기 전용 `proof-plan`이며 `qualification:false`, 시작한 gate 프로세스 0이다. 라이브 맥에서 경로가 고정된 원본 증명을 실행하거나 전체 소스를 복사해 빌드하지 않았다.

초기 정적 검사는 사용하지 않는 import 때문에 종료 101이었고 해당 원문을 그대로 보존했다. 수정 뒤의 정적 검사와 최종 검사는 종료 0이다. 이 작업자는 성공 또는 실패 캐시를 삭제하지 않았다. 빌드 전마다 공간과 실행 중인 컴파일러를 확인했다. 검증 뒤 공간이 300메비바이트 아래로 내려갔을 때는 추가 대규모 빌드나 소스 복사를 하지 않았으며 최신 확인에서는 25기비바이트가 남았다.

[검토 기록](pipeline/evidence/profile-matrix-review.json)은 실제 명령, 원문 해시, 선택 목록, 전후 원본 목록 검증, 기존 단언 보호 및 소비한 주 담당자 프로필 소스의 정확한 해시를 포함한다. 80789바이트이며 해시는 `39ccd692ce0770a165ac0e5daf3d1d3909263bcad4ddfd426bf1f3b33d82902a`다. [새 원문 증거 압축](pipeline/evidence/profile-matrix-local-1.tar.gz)은 초기 실패 스트림을 포함해 30개 파일을 보존하며 44807바이트, 해시 `758056793fbb6af922c1d86c70a3e65c59c7139242a128d16df5b729465945b9`다. 기존 목록과 압축은 다시 쓰지 않았다.

| 검증에 소비한 소유 입력 | 해시 |
| --- | --- |
| `.github/workflows/rust-validation.yml` | `3a1ff5f36b1bfd57670c6b338f3520791546f0304142a5eaa2e2b1591e928852` |
| `rust/pipeline/Cargo.toml` | `16194a570e164424ffa83c93dfa7a2553f9e7d3d915368847db56b1e28856a8b` |
| `rust/pipeline/Cargo.lock` | `d5803c4b5e85bef3755842fd1ba5bb1383974599e2d53689d73ac8d8754e0c9f` |
| `rust/pipeline/src/checks.rs` | `50d54da2cdbcf9e035dc72936461d7001eba39e9da6d29980a711c5c2e709d76` |
| `rust/pipeline/src/cli.rs` | `0c945e81b32fe87336995db8febab5f852ee580c24365b3b786ecf88f0aeaac8` |
| `rust/pipeline/src/lib.rs` | `d50b87f4a1208ee1586cf728d725089c60445c3d91e7caf05994a70667eee299` |
| `rust/pipeline/src/proofs.rs` | `f90fd75a48ab6635df32ec252417701d3164d086ad3f65198f323eb8f0ed45f9` |
| `rust/pipeline/tests/proof_matrix.rs` | `34235e38fca10703b8387a0cd5f1088513929f94e1365606d56a189b9f4c218c` |
| `rust/pipeline/proofs/original-inventory.json` | `b58a7df9a257fe4042cd2a0ef3c9b988a0316bff18c6c9f0f631c3dc89e9b02f` |
| 실제 네이티브 드라이버 | `6290e6a0515413b246c4c2366ae9da72d223a51a74dd236ba8f53a5d07a7a95e` |


앱 이전의 호스트 선택은 별도 미해결 경계다. 실제 고정 도구 `rust-anything 5.0.2 app lift --help`에는 저장소와 `--json`만 있고 실행 프로필 옵션이 없다. 현재 `pipeline/src/app.rs`는 전체 증명의 선택 계획을 그 외부 도구에 전달하지 않는다. 앱 front-door에는 `server-rs`만 명시적으로 연결돼 있으며 switch 증명의 실제 도달성은 이 읽기 전용 목록으로 확정하지 않았다. 따라서 앱 이전이 리눅스 대응 switch를 소비한다고 표시하지 않는다. 도달 가능한 맥 switch gate를 리눅스에서 통과한 것으로 처리해서도 안 된다. 실제 리눅스 앱 이전의 모든 도달 gate가 올바른 호스트 원본 계약으로 통과한 증거가 필요하며 전체 33슬롯 검증은 별도로 계속 필수다.

[앱 이전 호스트 경계 기록](pipeline/evidence/app-lift-host-profile-boundary.json)은 이 도구 도움말, 실제 소스 해시와 미확인 범위를 보존한다. 추가 도구 소스 조회는 원본을 실행하지 않았고 원격 응답 `403`으로 종료 `22`였다. 그 실패 스트림도 [별도 압축](pipeline/evidence/app-lift-host-profile-boundary.tar.gz)에 그대로 있다. 앱 이전이나 원본을 실행하지 않았고 원본 맥 기록·구성·단언을 리눅스 자료로 바꾸지 않았다. 기존 앱 이전은 비정상 종료와 불완전 보고서를 거부하고 실제 실행 파일, 전체 41개 요청, 영 폴백 및 보호 입력을 계속 요구한다.

수정 경로는 `rust/pipeline/Cargo.toml`, `rust/pipeline/Cargo.lock`, `rust/pipeline/src/checks.rs`, `rust/pipeline/src/cli.rs`, `rust/pipeline/src/lib.rs`, 새 `rust/pipeline/src/proofs.rs`, 새 `rust/pipeline/tests/proof_matrix.rs`, 원본 목록과 새 검토 증거, `.github/workflows/rust-validation.yml` 및 이 보고서다. [소유 소스 패치](pipeline/evidence/profile-matrix-source-final.patch)와 [전달 봉인](pipeline/evidence/profile-matrix-delivery.json)도 별도로 제공한다. 공유 색인에 추가하거나 커밋 및 푸시하지 않았다.

아직 실제 새 호스팅 맥과 리눅스 각각의 전체 33단위·6239기록 실행 수락은 남아 있다. 주 담당자가 프로필 라이브러리, 리눅스 대응 증명, 관련 잠금 파일과 이 소유 변경을 함께 검토해 통합하고 실제 전체 작업을 실행해야 한다. 모든 기존 원본 저장소 테스트, 리눅스 인터프리터 없는 제품, 공식 플랫폼, 앱 이전과 윈도 및 맥 화면 검사도 계속 필수다. 호스팅 실행 관찰, 출판 및 이후 통합은 주 담당자 범위다.

최초 전달 검사에서는 공유 색인 바이트 해시의 동일성 단언이 실패했다. 이전 해시는 `4d26e0a2f792019036c9ec01c3b892c4f7ce06bcfc2d8d11b3fcba9ec11c5342`, 관찰한 현재 해시는 `016093ff054f97400bec29f1394d5b994dc006b6024b74a48a8f349531f1d838`다. 색인 크기는 두 번 모두 1796497바이트다. 전체 13104개 색인 항목의 경로·모드·객체는 기준 머리와 정확히 같고 staged 차이는 비어 있다. 바이트 변경의 행위자나 원인은 확정하지 않았으며 색인을 복원하거나 staging 작업을 수행하지 않았다. 이후 읽기 전용 저장소 명령은 `GIT_OPTIONAL_LOCKS=0`을 사용한다. [두 관찰과 최초 실패](pipeline/evidence/profile-matrix-index-observation.json)를 보존했다. 최초 소스 패치와 성공한 역방향 확인 스트림도 덮어쓰지 않고, 이 추가 진단을 포함한 최종 패치를 별도 경로로 제공한다.

## bddb33d 호스팅 실패의 입력·보고서·출력 권한 수정

이번 수정의 기준 머리는 `bddb33d4101a442e8de5b1daec23f6eff47f2ee2`, 실제 실행은 `47722925969`다. 맥 전체 증명은 원본 Git 테스트와 33개 원본 목록, 네 자료 봉인 검증을 통과한 뒤 증명 계획에서 `No such file or directory (os error 2)`로 중단됐다. 소비한 `staging.json`에는 출처 목록이 요구하는 공개 관찰 두 파일이 없었다. 별도로 원본 build-check의 소스 루트인 `rust/web-product/tooling/characterization/build`도 일반 `build` 캐시 제외에 걸려 빠졌다. 그 아래 세 원본 파일 역시 모두 없었고, 증명 계획의 소스 루트 정규 경로 확인이 실패할 수 있는 실제 누락이었다. 공유 프로필 검증기가 공개 압축 파일을 직접 읽어 이 오류를 냈다고 단정하지 않는다.

실제 소스 선택기에 아래 다섯 파일과 그 디렉터리 부모만 봉인 예외로 등록했다. 일반 증거·캐시·자격 증명 제외는 유지한다. 예외 파일의 원문 해시가 다르거나 보통 파일·디렉터리 대신 링크 또는 다른 종류가 있으면 실패한다. 선언된 프로필 또는 build-check 구성에 필요한 파일이 빠지면 출력 생성 전에 실패한다. 이 파일들의 소비 해시와 기존 호스팅 사본에서의 누락은 [검토 기록](pipeline/evidence/hosted-bddb-fix-20261207/review.json)에 각각 남겼다.

| 복원하는 원본 입력 | SHA-256 |
| --- | --- |
| `rust/pipeline/evidence/hosted-originals-20261207/index.json` | `c94b37f0586a37916631f661d43dcac723b990bbb50880afe28a7da2c209d9e5` |
| `rust/pipeline/evidence/hosted-originals-20261207/proofs.asset` | `c8e6f9d7f031bb138e86a1bb19c6017065bea0f07be7eb6fe6a6e3773b3ded25` |
| `rust/web-product/tooling/characterization/build/index.ts` | `0f97dd0d12fe9bca5b331063bbd8cc688aca330ee2e47fc5eee74b2894abbf26` |
| `rust/web-product/tooling/characterization/build/reference.cjs` | `7cf62fe8c684341c2cd38bd9fe5f6f0e4ad04360e684a4a2ef1a3900c386ac9b` |
| `rust/web-product/tooling/characterization/build/inputs.jsonl` | `7520c3f15e9cf034f44998a22586d71e4e3f4b2d567cdf331ebc8c204dbe6a8c` |

윈도 최초 로그는 소비한 목록 해시를 노출하지 않았다. 주 담당자의 별도 색인 체크아웃 재현에서는 원본 14276바이트·500 `LF`가 14776바이트·500 `CRLF`로 바뀌며 목록 해시가 `2531691316f02265c6f880afd82bdbaca9dccb5bc8cc54f4cb3c2d1a8ccc845b`가 됐다. 원본 말뭉치와 출처 목록도 바뀌었다. 주 담당자가 소유한 루트 `.gitattributes`의 `* -text`를 적용한 재현은 세 원본 해시를 그대로 보존한다. 파일 내용과 기대값을 정규화하지 않았다. 기존 `original inventory seal changed` 오류 문구는 유지하고 기대 해시, 실제 소비 해시와 바이트 수를 덧붙였다. 실제 새 윈도 실행의 성공은 아직 관찰하지 않았다.

실제 리눅스 압축은 300개 파일·77843320바이트이며 SHA-256은 `fd4b1f97a2fd5d513c9ee185917545278b4c0f282638455179e1b1cf40b70f57`다. `linux-operations-verify.json`은 숫자 `total:36`, `passed:36`과 통과한 36개 행을 기록하지만 `differences` 필드는 내보내지 않는다. 파이프라인의 그 필드 요구를 실제 원본 기록기의 계약으로 수정했다. 숫자 합계, 모든 행의 수·순서·이름·통과 상태, 원본 기대 관찰과 실제 관찰의 코드·표준 출력·표준 오류·파일 바이트, 원문 기록 해시와 실제 실행 파일 해시를 모두 요구한다. 36개 운영 입력과 별도 두 실행 오류 입력은 그대로 필수이고 일부 결과나 요약 플래그만으로 통과할 수 없다. 실제 36개 관찰을 그대로 복사한 새 테스트 자료 두 파일은 각각 `4a0e3ffb7ffec9af12d347d4d77139bb7a7dc3dd59e4b203b68f84aeb3d71388` 및 `c988ab7f76d2ef8127b02c2201237cae7c683920a8a9f555c683eeb7aa1958cc`로 원문과 같다. 두 입력의 집중 검사는 별도 계약 모델이며 새 원본 기대값이 아니다.

컨테이너 최초 오류는 재생 전 `/reports/qualification` 생성의 권한 거부였다. 당시 명령에는 명시적 `--user`가 없고 실제 UID도 기록되지 않았으므로 그 실행의 UID를 추정하지 않는다. 새 출력 디렉터리는 배타적으로 0700 권한으로 만들고 소유자의 숫자 UID:GID를 명시적 비루트 컨테이너 사용자로 설정한다. 루트 UID 또는 GID, 링크·다른 종류의 출력 부모, 기존 출력과 충돌을 거부한다. 실제 컨테이너가 생성한 출력의 소유 UID:GID도 기록해 선언과 일치해야 한다. 자료·제품·원본 CLI·봉인 마운트 다섯 개는 계속 읽기 전용이고 보고서 마운트 하나만 쓰기 가능하다. 읽기 전용 루트, 모든 capability 제거, 권한 상승 금지, 고정 이미지, 네트워크 `none` 및 기존 임시 공간 제한을 유지한다. 자료 파일의 바이트나 권한을 바꾸지 않는다. 이 맥의 검사는 실제 파일 소유자와 쓰기 가능성, 명령 보안 옵션 및 충돌 보존을 검증했으며 실제 Docker 재생 수락을 대신하지 않는다.

새 집중 검사는 총 여덟 개다. 네 개는 최소 원본 모델에 실제 `stage::inputs`와 `copy_inputs`를 적용해 봉인 자료와 build 루트 복원, 관련 없는 증거·자격 증명 제외, 다섯 입력 각각의 누락·변경 거부, 종류·링크 대체 및 `CRLF` 진단을 검사한다. 전체 소스 복제에 남은 제외 파일로 성공을 얻지 않는다. 나머지 네 개는 실제 리눅스 결과 계약, 빠진·바뀐·뒤바뀐 관찰과 해시 거부, 두 입력 계약, 비루트 사용자와 실제 배타적 출력 선택을 검사한다. 기존 네 파이프라인 검사 파일과 원본 33개 말뭉치·구성·기록 메타데이터는 기준 머리 바이트와 같다.

고정 `cargo +1.99.1` 형식 검사, `clippy --locked --release --all-targets -- -D warnings`, 집중 검사와 전체 검사, 잠긴 실행 파일 빌드가 종료 0이다. 최종 실제 맥 전체 결과는 51개 통과·실패 0·생략 0이며 기존 43개를 모두 포함한다. 이전 47개 성공 소스 관찰과 최초 형식 실패도 별도 원문으로 보존한다. 고정 `actionlint 1.7.7`도 종료 0이며 이번에는 작업 흐름과 도구 버전을 수정하지 않았다. 소스는 검사 전후 16개 소비 입력 봉인과 일치했다.

| 수정한 구현·검사 | 최종 SHA-256 |
| --- | --- |
| `rust/pipeline/src/stage.rs` | `bf2cc620c1feff9dbf14574f588f05a0ae3970eaf81fa2334519d9e80646244d` |
| `rust/pipeline/src/proofs.rs` | `ffcb5e6d0ba68c65883e6b2c41b08209845caea5f1e65adf7f442693bf99374b` |
| `rust/pipeline/src/bytes.rs` | `566ed6a424d0913d22578c685945e2623856c63787eadb4e375ad95341d9bcc9` |
| `rust/pipeline/src/products.rs` | `a636e47dd198a6cb7584a7591b0f5468ea40734bbe9071d065425f0899d8a560` |
| `rust/pipeline/tests/staged_profiles.rs` | `3b111449d4c74b929a68e72529287b8405767e2a38e92f8fd8883c1416a2f67a` |
| `rust/pipeline/tests/linux_boundaries.rs` | `c32292127c47a8018d3ff6f9b8b51e7e1cdc68be9425f1e549df419fe86538da` |

최종 네이티브 드라이버는 4826672바이트, SHA-256 `657bea8f5f72ee305d1eb5f920911ef46dc9125f1c96ea3c22b4dfe5bf0fb23f`다. 작업 흐름은 기존 21560바이트 및 `3a1ff5f36b1bfd57670c6b338f3520791546f0304142a5eaa2e2b1591e928852`와 같다. 이번 공유 색인 관찰은 전후 1805002바이트 및 `31e83a7f32e6cd252ed9b0fb9e418c5cec57a36ebd397715d0ee212dd910b36b`로 같았다. staging·커밋·푸시·색인 복원을 수행하지 않았고 라이브 맥의 원래 절대 경로에서 원본 재생을 시작하지 않았다.

[검토 기록](pipeline/evidence/hosted-bddb-fix-20261207/review.json)은 55717바이트, SHA-256 `8c5d0605a5651e33396a1c74405f44a400afa1cbcb0f05504318cb6dcdeda621`다. [소유 소스 패치](pipeline/evidence/hosted-bddb-fix-20261207/source.patch), [소스 선택 원문 압축](pipeline/evidence/hosted-bddb-fix-20261207/staging-local.tar.gz), [리눅스 경계 원문 압축](pipeline/evidence/hosted-bddb-fix-20261207/linux-local.tar.gz) 및 [전달 봉인](pipeline/evidence/hosted-bddb-fix-20261207/delivery.json)을 별도로 제공한다. 새 자료만 만들었고 기존 관찰·실패·봉인 압축은 덮어쓰지 않았다.

필수 호스팅 검사는 이전 행렬 그대로다. 실제 새 맥과 리눅스의 배타적인 원래 경로에서 각각 전체 33개 슬롯·6239개 기록과 원본 Git 테스트가 통과해야 한다. 앞선 실패는 실패로 남고 독립 증명·앱 이전·제품·플랫폼 실행은 기존 작업 흐름 조건에 따라 결과를 보존한다. 바이트 및 컨테이너 검사는 성공한 제품 출력이 있어야 실행한다. 실제 윈도 인프라와 GUI, 맥 GUI의 기존 20초 제한, 인터프리터 없는 리눅스 제품, 공식·기본 플랫폼 검사도 모두 계속 필수다. 주 담당자가 루트 바이트 보존 규칙과 실제 호스트를 선택하는 남은 네이티브 원본 독자, 앱 재생 계측 및 이 패치를 함께 검토해 출판하고 실제 실행을 관찰한다.

실제 초기 앱 이전은 `lifted:false`이며 `the front door does not report its fallbacks (src/original.rs changed?)` 차단 사유, 빈 단위 목록과 null 재생을 그대로 남겼다. 따라서 고정 앱 이전 도구가 선택된 리눅스 증명을 소비했다는 증거는 아직 없다. 도달하는 맥 전용 gate를 리눅스 통과로 처리할 수 없고 실제 리눅스 앱 이전에서 모든 도달 gate·실행 파일·전체 41개 `HTTP` 관찰을 별도로 확인해야 한다. 이번 수정으로 앱 차단 사유나 원래 기대값을 우회하지 않았다.

## 9d7d9ab hosted boundary fixes and final source custody

This follow-up remains anchored to published source `9d7d9ab48b10c37ecf6d039942c8cdbcab5c35ac` and failed run `47731894116`. The primary published the reviewed implementation as `a67e1874d29d5ae8fbf019418b5d7af5426e779e` while this delivery was assembled. The original baseline, first failures, source assertions, recordings and earlier receipts remain unchanged. This delivery records local source validation; actual qualification of the newly published head remains pending with the primary.

The retained Mac and Linux gate reports each record `executed_units:4`, `matched_cases:897`, `passed:false`, `complete:false` and `records_assertions_locks_unchanged:false`. Four gates were attempted, but only the first three slots qualified. The fourth, `ci-rs`, returned a successful raw gate with all 82 behavior cases matching; Cargo changed a guarded lock file, so that slot remained failed. The original lock is 46331 bytes, SHA-256 `0d72e2180d6233d815ebff5fee948306b0702f1fb8a14478443069b579210b6e`; the observed rewrite is 46340 bytes, SHA-256 `30a0bf79ccbe014140c65168e4b4403b55a3666143d3359c631d34c8446a681f`. The primary repaired the actual `libc` dependency edges in the `ci-rs` and `tools-rs` locks and retained the refusal and both observations. The pipeline still rejects source mutation after any gate, even when the behavior result passes, and now names the exact changed input and expected/consumed hashes.

Windows passed compilation and its earlier infrastructure tests before failing the unchanged `missing_or_changed_sealed_inputs_fail_before_creating_any_output` assertion at `tests/staged_profiles.rs:134`. The diagnostics used native backslash spelling while the unchanged assertion required the repository-relative slash spelling and expected hash. The implementation retains the original error prefix and native path, and adds the exact repository path, expected hash and consumed hash or missing-file observation. No assertion or hash was changed. The previous Windows `CRLF` custody failure remains preserved; the primary's byte-preserving root attributes fix is unchanged, and this Mac validation does not claim a new Windows result.

Linux also failed to compile the unchanged web-product coercion test because its selected private source omitted `rust/verification/product-final/evidence/coercion-reference.json`. That exact input is now the sixth sealed staging exception, SHA-256 `3125c7567494f05d3ee4376f09bd8df14601f5a5ffbcd0d89556cb74c197586a`. Its ordinary directory parents and exact file bytes are required. The previous five exceptions stay unchanged; unrelated evidence, credentials, caches and aliases remain excluded or refused. New regressions consume `stage::inputs` and `copy_inputs`, so they exercise the actual private-view selection rather than a source clone retaining excluded files.

The retained Linux app prerequisite matched all 27 behavior inputs but exited 1 with a failed `literals` check and absent `coverage` check. No lift qualified. The primary moved the unchanged test-only fixture reads into `tests/profile/port_tests.rs`, preserving the same assertion bodies and recording. Proof custody now includes nested `tests/**/*.rs`, with ordinary-file/directory checks and alias refusal. The raw failed literals result and missing coverage observation remain in the retained diagnostics and byte-identical gate fixtures.

The before/after required checks are explicit below. Local selection models and source guards do not satisfy the actual hosted execution requirements.

| Required boundary before this patch | Required boundary after this patch |
| --- | --- |
| Actual Mac: all 33 original slots and 6239 records, with exact original Git suite | The same complete suite in a fresh exclusively created canonical Mac view; original Mac switch proof, corpora and metadata remain unchanged |
| Actual Linux: corresponding 33 slots and 6239 records, with exact original Git suite | The same complete suite; only the 27-case switch execution slot selects the validated Linux counterpart, with identical ordered `fn`/`args` |
| Every gate requires `fmt`, `clippy`, `cargo test`, `unsafe`, `lockfile`, `ported`, `size`, `literals`, `tests`, `error cases`, `panics`, `build`, `coverage`, `api`, `behavior` | The exact same ordered required-check list, duplicate refusal, every present check passed, complete behavior count and unchanged guarded inputs |
| Missing Linux coverage leaves the profile unqualified | Only the sealed Linux counterpart may obtain its missing coverage check from two independently executed same-run original captures; existing failed coverage or any other missing/failing check still fails |
| Linux app prerequisite, pinned lift, actual ELF and all 41 `HTTP` cases | All remain required, with a separately retained complete prerequisite composite, actual native app dependency closure, startup boundary and fallback accounting |
| Original official/default platform checks and both Vercel outer checks | All remain required; isolated shipped-bootstrap qualification and the unchanged complete Vercel runtime verifier are additional mandatory evidence |
| Linux byte/process comparison and readonly nonroot container replay | All remain required after successful payload production; fixture bytes/modes, collision refusal, dropped capabilities and network-none remain unchanged |
| Windows and Mac GUI, including the 20-second smoke deadlines | All remain required; the separate full Mac proof job does not replace its GUI smoke |

The original inventory remains 14276 bytes, SHA-256 `b58a7df9a257fe4042cd2a0ef3c9b988a0316bff18c6c9f0f631c3dc89e9b02f`. Before and after inventories contain the exact same 33 slots and 6239 records. All 99 original corpus/config/metadata files still match the baseline. The Mac switch corpus stays `b2c4c68373ef842492cc148251dcbe6f5d8d64ea1e5d31a6171f45cbf1c7d5eb`; the Linux counterpart stays `67f5ae3ef6e75c06d76cc266c490141136dff82b9eff6db03efbf51b57c678fa`, including 26 returns and the single E2BIG error. Its initial metadata stays `1ead5dacacbd6849ff30c5cc8c668fd7d5773806e1caf07f6a8df18cccdb2907`, and the origin manifest stays `e5992ebb8836a77f610eb464c15cba53de7d8469e5ab420d3508f3c205fd4c26`. Both actual-host selections still use the shared validated profile API and reject an unsupported or wrong execution OS.

The new Linux coverage path invokes the actual pinned `rust-anything 5.0.2` recorder twice through pinned Node `22.23.5`, in separate newly reserved capture directories outside the original proof crate:

```text
rust-anything record NEW_CAPTURE_DIR --count 0 --inputs SEALED_INPUTS_JSONL --json
```

The input file contains only the exact ordered 27 original `fn`/`args` pairs. Both fresh case files must match the frozen Linux corpus bytes and every return/error/file byte/mode; both repeats must agree. Serialization disagreement remains a failure. Raw `.rust-anything/coverage/*.json`, recorder stdout/stderr, command/tool/Node identities, fresh metadata hashes and unchanged JavaScript source hashes are retained. Independently measured coverage must agree across both repeats, contain exactly the unchanged `api-switch.js`/`common.js` source inventory, have valid nonzero line totals and reached counts no greater than totals, and match the fresh recorder metadata and retained V8 reports.

A private same-run execution binding and exact input/stream/file seals are required before a coverage sidecar can be consumed. Missing, stale, altered, partial, wrong-host, wrong-source, wrong-case or unexecuted evidence fails. The pinned raw gate is preserved separately and must itself report `passed:true`, unique present checks all passed and exact 27/27 behavior. Only its missing Linux `coverage` check may be supplied by this executed sidecar. The resulting composite records the sidecar path/hash and consumed identities, then passes through the unchanged complete required-check validator. It is written to a new report and never replaces the raw or historical gate. This requirement applies to both the full Linux matrix and the app prerequisite. The workflow also runs an independent original-coverage diagnostic after earlier failures, retaining those failures. No original metadata is edited, and no Rust result or Mac coverage supplies the oracle.

The primary wired the existing native transport as the second real app unit and retained the same transport function bodies in `http-host/src/port.rs`, re-exported from its original library root. Pipeline custody now includes both host source files, all native source, custom main and `src/units/native_host.rs`. Lifted-source verification requires both actual wired units and the existing Rust checks for the server, host, generation-core and package. App state is sealed before and after; the only accepted state transition is the documented pinned serializer transition to `lifted:true` and its exact empty-field omissions. Other state changes and guarded-source changes fail. Actual pinned lift's internal Linux-profile consumption remains unverified: an external passing prerequisite or reachable cross-host gate cannot establish that consumption. Actual lift, its native closure, generated ELF and all 41 `HTTP` observations must succeed at the new head.

The independently added provider qualification consumes the shipped static Linux x64 bootstrap through the absolute pinned Node executable, with initial `PATH` `/usr/bin:/bin`:

```text
PINNED_NODE rust/default-build/bootstrap-loader.mjs ROOT --isolated --out rust/build/default-vercel-bootstrap/ci-isolated-1
```

It binds manifest `81884b5ccc6c8771ee6cd1e1b3bd476c0e03184bd75bdbb734a42a34160044fe`, static ELF `2fa95d492a793bc3af82a103710dd4a6631470085c378c082e7ca12a8848c341` and loader `463395d10db2933ad836bc2bb8c1b89b0c9c96d17bba4b2167b713268bd3da50`. All eleven bundle inputs are verified. Independent initial absence probes for Cargo, wasm-bindgen, cargo-zigbuild and Zig precede launch. The unchanged sibling npm lock is installed through the existing provider step. The setup is a fresh exclusively owned source-relative directory; private Cargo/Rustup/target/tools remain below it, and only pinned tools are installed. Every attempted preparation step, launch error, paired stream, `bootstrap-input.json`, journal and successful `result.json` is preserved. Actual payload anchors are verified before the existing complete production runtime verifier consumes the output, requiring the existing 253 fixtures, 344 requests, 27 routes, 24 authored skips and full timeout requirements. The prepared bootstrap report does not qualify runtime behavior by itself. No provider account, credentials, dashboard or global configuration is changed.

Independent workflow stages still run after earlier check failures when their pinned tooling succeeded; none uses `continue-on-error`. The Linux canonical parent is prepared in its own independent step before actionlint, so an earlier check failure does not remove the parent required by later qualifications. Byte/container checks still depend on a successfully produced payload. All actions and tool versions remain pinned, and earlier failures still fail the job. The live Mac canonical workspace, existing views, overlapping views, namespaces, symlinks and output collisions retain their existing refusal behavior. No root-bound legacy replay or full source-copy build was run locally.

The source-definition count required correction in the delivery utility, independently of product tests. Published `9d7d9ab` contains **55 original test definitions**. Local Mac compiled and executed **53 originals**, because these two unchanged definitions are Windows-only:

| Original Windows-only definition | Unchanged published and consumed body SHA-256 |
| --- | --- |
| `desktop.rs::native_powershell_paths_read_unicode_files_with_the_runner_policy` | `658ce7d0c31cc1fc6c58fb3904ae82babf8a84182cb2dbf3379066d80557608a` |
| `stage.rs::native_windows_git_arguments_keep_utf16_through_the_command_boundary` | `005ab858d21a009b4cdcae44f1f3f983430771e7e1d38b10df426e54689b8719` |

The published and consumed definition sets are exactly equal, and every one of the 55 original body hashes matches. No definition was removed to meet 53; other hosts still execute their original compiler-selected tests. Mac passed **78/78 tests**, consisting of its 53 originals plus 25 new regressions, with zero failed, ignored or filtered tests. After the final test-fixture selection adjustment, the affected native-app custody suite passed 3/3. The earlier integrated run and affected final run remain separately retained.

Utility command 29 failed on the wrong initial-receipt key, `shared_index` instead of `source_index`. Command 30 wrote a receipt with all 106 source files, 55 unchanged original bodies and 99 original proof files, then failed its incorrect assertion requiring 53 source definitions. Its immutable `consumed-source-3.json` is SHA-256 `3fb10d2c2ce68529fd0330850dcefe978a70befa29609240b346ae4a2ac8628b`. Commands 31 and 32 verify the actual published definition set and separately bind the Mac execution count; they pass with source-before/after equality. Their receipts are `4f020ca46b0e72cf1896fc364f4d62e3d6353a23d3fdf537ee7363097aa5e751` and `6a3474af38f301db8ba104abb2ec456a2a81e2b2ae3be8fd2e02660173891509`. Earlier new-model failures 08, 14 and 19 are also preserved: a new environment-model assertion, a new fixture's incorrect recorded root, and a new test's macro syntax error. Corrections were limited to those new models; the original assertions remain byte-identical.

The final consumed-source set contains 106 files and has table SHA-256 `e09a9e603460492e81b71cc515eaf3940094a8cd257783d9bf66a000b95e7031`. The primary independently verified the same source set and ran the final identical locked release build. Its report is SHA-256 `38da49e731be17b6fd91795161d6ed41ecac632aff6bfc1595f2fb692cc16300`; its before/after source tables and exact streams were verified for this delivery. The resulting CLI is SHA-256 `96c01c40f4bc0e63f8d5a9caa5287e7b0a810a98c94a51ec9511c991a2ec6d16`. The helper reused this build and did not repeat identical passed compilation.

| Final retained validation | Result | Exact command identity SHA-256 |
| --- | --- | --- |
| `24-integrated-native-tests` | 78 passed, zero failed/ignored/filtered | `c825ef7e4bebf5828b46ba47509432c5cc223de54d9aa1be8398627bad555bcc` |
| `28-final-native-app-custody` | 3 passed after affected fixture adjustment | `0660cab1de2cf3da093b4a6827c7df176e6d8be779a015c8f2e26d5b1386085a` |
| `26-final-strict-selected-inputs` | Locked release all-target Clippy, `-D warnings`, exit 0 | `0f055d43a0c19d7b18a5b66e30e2646579b6f9f1b0b01c3e6507781c8b6a7ebd` |
| `27-final-selected-format-check` | Pinned `1.99.1` fmt check, exit 0 | `c4b65154b9bd96c952024973fb67ea64008f5e2370a4e98841e1a020be7cc935` |
| `22-final-actionlint` | Pinned `1.7.7`, exit 0 | `8351fe07634994376f0a7639c566194d9cae162c49c7e6640a682b5639a39cce` |
| Primary final locked `1.99.1` CLI release build | Exit 0, unchanged sources, reused | `4a98d3b7295d7f89333378635c1515acbaaea810dc6f928bd2c3a21643c972b0` |

All Cargo commands used the explicit owned `rust/pipeline/target` directory and pinned `1.99.1`. Complete argv, cwd, environment overrides and paired stream seals are in [the command inventory](pipeline/evidence/hosted-9d7-fix-20261207/commands.json). The primary build command identity is independently derived from its exact argv/cwd/target object, retained alongside the original report. New focused controls cover exact staged inputs, native Windows diagnostics, immutable gate guards, nested test custody, missing/failed/duplicate coverage policy, same-run evidence and bundle/setup/payload/runtime refusal. They do not substitute model results for actual Linux recorder, lift or provider execution.

| Edited implementation or workflow | Final SHA-256 |
| --- | --- |
| `.github/workflows/rust-validation.yml` | `904a122a77d1017459ade51a261a7f918f7ad2f0a4484020f6f42405243f13e4` |
| `rust/pipeline/src/app.rs` | `484900829054a36b28ca84406b372493dd8861e84a0243fec490d80e98258376` |
| `rust/pipeline/src/bootstrap.rs` | `7ad0797c997f726c74f4a25acb7420e64273f642c733fbc48ecc21d96d6f20d7` |
| `rust/pipeline/src/checks.rs` | `61dbab99925453b98d2f8ea92da09bbc041d8245aa1af8266637cfc8729e1d83` |
| `rust/pipeline/src/cli.rs` | `d0d72587e5d85247cdd50229056018a49188da4c99818b6252836dc5d13f35ab` |
| `rust/pipeline/src/coverage.rs` | `aeca8f0a2e78daa0c6cc35da6ab19d3365b72e09a48db10cf3a89803bb693221` |
| `rust/pipeline/src/lib.rs` | `a79512c76380bd4807876ce90a1a4c70f420f5b6b7ee66932d23bce85651c3a7` |
| `rust/pipeline/src/proofs.rs` | `84f5ad4c81b63b031d49593aa245aa88bbe61da12e1c00de56f4feff65939947` |
| `rust/pipeline/src/stage.rs` | `33d4bef03e194871638e43abd3db4ef81e2738b8911d11ca1558f1f7db833ac2` |

The exact added test paths are `rust/pipeline/tests/bootstrap_boundary.rs`, `coverage_policy.rs`, `hosted_9d7_boundaries.rs`, `native_app_custody.rs` and `proof_test_inputs.rs`. New byte-identical hosted gate snapshots and native-state model inputs are `rust/pipeline/tests/fixtures/9d7d9ab-linux-ci-gate.asset`, `9d7d9ab-linux-lift-profile-gate.asset`, `9d7d9ab-macos-ci-gate.asset`, `native-app-state.asset` and `native-host-unit.asset`. Their complete source hashes, all other consumed hashes and exact before/after original inventory are in [the review](pipeline/evidence/hosted-9d7-fix-20261207/review.json). The report and new delivery evidence are the only additions after the reviewed implementation was published.

The review is 147854 bytes, SHA-256 `3d3187b570eb4bfd35bef6f2484acc7051599f299c0ce215bf4ed3e3254fb362`. [The source receipt](pipeline/evidence/hosted-9d7-fix-20261207/consumed-source.json) preserves the exact final consumed-source bytes. [The original definition inventory](pipeline/evidence/hosted-9d7-fix-20261207/original-test-definitions.json) preserves all 55 original body hashes and the host-count explanation. [The new validation archive](pipeline/evidence/hosted-9d7-fix-20261207/local-validation.tar.gz) contains 117 entries, 93668 bytes, SHA-256 `3c8538063761f7acf4e32611e9c9e2697b78cdc6bef2bc872a9cba0259fb2174`, including every retained local failure and paired stream. Entry bytes and modes are preserved; archive mtimes are zero for reproducibility. [The original primary build report and streams](pipeline/evidence/hosted-9d7-fix-20261207/primary-build/report.json) are copied byte-exactly into this new owned evidence directory.

The immutable hosted ZIPs remain unchanged: Linux has 391 exact files and ZIP SHA-256 `94d4c7b7740f41402e5e2a013b3e1bbbbfe6bd8ba37bfc24382b404910cfbd8c`; Mac proof has 63 exact files and ZIP SHA-256 `da9d5eabcebe255fbfb3ae1fe39a66aeebefd2199a892f03633a5f3d3f05e102`. Their verified extractions, archive snapshots and job logs remain under `rust/pipeline/target/hosted-9d7d9ab-20261207-1/completed-logs-1`. The helper neither downloaded nor observed a new hosted run.

Source receipts 4 and 5 observed the same shared index: 1808991 bytes, SHA-256 `7a89513e8feb5cbcda4998fb100cd60d1a55a37eb1e3868bcded5949931e2c78`. After primary publication advanced `HEAD`, the delivery separately observed 1823279 bytes, SHA-256 `5ecffdbc4ff230ff1ef3ce2c753e0f4eb8be591d8b316dcffe9d85796ec33e79`. The observations are retained without attributing an external index change. The helper used read-only Git with `GIT_OPTIONAL_LOCKS=0` and performed no staging, commit, push or index restoration.

[The reviewable source patch](pipeline/evidence/hosted-9d7-fix-20261207/source.patch) is anchored to `9d7d9ab`, including the new implementation files explicitly and this report append. [The delivery seal](pipeline/evidence/hosted-9d7-fix-20261207/delivery.json) binds the patch, report, source receipt, commands and archive without rewriting earlier evidence. The primary owns final publication and actual-host observation. Both full 33-slot/6239-case matrices, exact original Git suites, same-run original Linux coverage and composite consumption, actual pinned Linux lift/native ELF/all 41 `HTTP` cases, isolated shipped-bootstrap setup and complete Vercel runtime, both Vercel outer checks, byte/container replay, Windows/Mac GUI and official/default platform jobs remain mandatory at the newly published head.
