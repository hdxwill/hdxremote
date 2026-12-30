# HDXRemote — HDXWILL 원격지원 프로그램 (RustDesk 기반)

이 저장소는 [RustDesk](https://github.com/rustdesk/rustdesk) 1.5.4 를 (주)HDXWILL 이 수정한 것입니다.
원본과 같은 **GNU AGPL-3.0** ([`../LICENCE`](../LICENCE)) 으로 배포합니다.
RustDesk 는 Purslane Tech Pte. Ltd. 의 저작물이며, "RustDesk" 이름과 로고는 해당 회사의 상표입니다.
HDXRemote 는 RustDesk 공식 제품이 아닙니다.

| 배포 파일 | 설명 |
|------|------|
| `HDXRemote-install.exe` | 지원하는 쪽(사내) 설치 파일. 실행하면 바로 설치 화면 (`HDXRemote.exe` 와 같은 파일, 이름이 `install.exe` 로 끝나면 설치 화면) |
| `HDXRemote.exe` | 같은 파일. 설치본의 자동 업데이트가 내려받는 파일. 다른 PC 에 접속하려면 사내 계정 로그인 필요 |
| `HDXRemote_QS.exe` | 지원받는 쪽. 실행하면 ID·일회용 비밀번호만 표시(수신 전용) |

각 배포 버전의 소스는 같은 이름의 git 태그(`hdxremote-*`)로 찾을 수 있습니다.

## 원본(RustDesk 1.5.4) 대비 수정 사항

수정 위치마다 `[HDXRemote]` 주석이 있습니다: `git grep -n "HDXRemote" -- src flutter`
전체 차이: `git diff 1.5.4 -- . ':!hdx'`

| 날짜 | 파일 | 내용 |
|------|------|------|
| 2026-12-08 | `src/company.rs` (신규) | 앱 이름 HDXRemote, 사내 서버 주소·공개키·릴레이·로그인(API) 서버 고정(사용자 변경 불가), 접속 승인 비밀번호만, 일회용 비밀번호 8자리, 업데이트 확인 끔, 서버 설정 숨김, 원격 화면 기본 '창에 맞춤', 실행 파일 이름에 `_QS` 가 있으면 수신 전용 |
| 2026-12-08 | `src/lib.rs`, `src/core_main.rs`, `src/flutter_ffi.rs` | `company` 모듈 선언·호출 (각 1~2줄) |
| 2026-12-08 | `src/common.rs` | `read_custom_client_advanced_settings` 를 `pub(crate)` 로 |
| 2026-12-08 | `flutter/lib/common.dart` | 메인 창에서 접속 전 계정 로그인 요구 |
| 2026-12-09 | `src/common.rs`, `src/updater/artifact.rs`, `src/update_metadata.rs`, `src/company.rs` | 자동 업데이트를 이 저장소 릴리스로: 확인 주소 `releases/latest/download/latest.json`, 버전 비교 `HDX_VERSION`, 서명 공개키를 HDXWILL 키로 (RustDesk 사 릴리스는 받지 않음). 서명 도구 `hdx/make-update-release.py` |
| 2026-12-09 | `src/client.rs`, `src/company.rs` | 로그인 상태에서 접속 실패 수정: 키 교환을 지원하지 않는 OSS hbbs 로는 로그인 토큰을 보내지 않음 |
| 2026-12-09 | `flutter/lib/desktop/pages/desktop_home_page.dart` | 실행 시 로그인 전에는 로그인 화면만 표시 (수신 전용 QS 제외) |
| 2026-12-10 | `src/company.rs` | 트레이·설정의 "서비스 중지" 메뉴 숨김 (`hide-stop-service`) |
| 2026-12-10 | `src/company.rs`, `src/ipc.rs`, `src/server/connection.rs` | 일회용 비밀번호를 영문 소문자 3 + 숫자 3 (예: `abc123`, l·o 제외) 으로 — 갱신 직후 `company::refresh_temporary_password()` 로 덮어씀 |
| 2026-12-10 | `src/company.rs`, `src/client.rs`, `src/server.rs` | 중계 연결만 웹소켓 443(`wss://remote.hdxwill.com/ws/relay` → 리버스 프록시 → hbbr 21119)으로, 처음부터 중계(`RELAY_VIA_WSS`, `ALWAYS_RELAY`) — 21117 을 막거나 끊는 방화벽 대응. ID 등록은 기존 21115/21116 (OSS hbbs 는 웹소켓 등록 미지원이라 전체 웹소켓 모드는 쓰지 않음) |
| 2026-12-23 | `src/tray.rs`, `src/platform/windows.rs` | 트레이 메뉴에 "종료" 추가: 창과 트레이만 닫고 서비스(원격 접속)는 유지. 메뉴를 눌러도 몇 초 늦게 반응하던 문제 수정 (클릭 시 이벤트 루프를 깨움) |
| 2026-12-23 | `flutter/windows/runner/service_control.h` | 서비스 비정상 종료 자동 재시작을 실제 설치 경로(네이티브 서비스 등록)에도 적용. 2026-12-16 의 `sc failure` 는 예비 경로에만 있어 적용되지 않았음 |
| 2026-12-23 | `src/common.rs`, `libs/portable/src/main.rs` | 중복 다운로드로 이름이 `...-install (1).exe` 가 되어도 설치 화면이 나오게 함 |
| 2026-12-23 | `src/keyboard.rs`, `src/server/input_service.rs` | 한/영·한자 전용 키가 있는 키보드(스캔코드 0xF2·0xF1)로 접속하면 원격 PC 의 한/영이 바뀌지 않던 문제 수정: 0x72·0x71 로 바꿔 누름+뗌 전송, 받는 쪽도 같은 변환 |
| 2026-12-23 | `src/company.rs`, `src/updater.rs`, `src/ipc.rs`, `src/flutter_ffi.rs`, `flutter/lib/common.dart` | 설치본을 실행할 때 새 버전이 있으면 서비스에 요청해 바로 업데이트 (접속 중이면 미룸) |
| 2026-12-23 | `flutter/lib/desktop/pages/remote_tab_page.dart`, `flutter/lib/common.dart` | 원격 창을 항상 보통 창으로 열기 (2026-12-08 의 처음부터 전체화면 취소). 최대화·전체화면 상태에서 창 크기 대신 위치가 저장되던 오류 수정 |
| 2026-12-17 | `libs/portable/` | 단일 exe 압축 해제 시 옛 실행본이 파일을 잠그면: 그 폴더의 옛 프로세스 종료 후 다시 씀 → 그래도 안 되면 새 폴더(`hdxremote-<빌드>`)에 풀어 실행. 쓰기 확인 후에만 meta 기록 |
| 2026-12-16 | `src/platform/windows.rs` | 서비스 설치 시 비정상 종료 자동 재시작(`sc failure ... restart/5000`) |
| 2026-12-16 | `hdx/build-windows.sh` | Windows 7 지원: 빌드 산출물의 `flutter_windows.dll` 을 RustDesk 엔진으로 덮어쓰고 Win8+ 전용 함수(`GetHostNameW`) 사용 시 빌드 중단 |
| 2026-12-09 | `res/icon.ico`, `res/tray-icon.ico`, `flutter/windows/runner/resources/app_icon.ico`, `flutter/assets/icon.png` | 아이콘을 간결한 "HR" 글자 아이콘으로 교체 (원본 `hdx/hdx-icon-hr.png`, 이전 원본 `hdx/hdx-icon-src.ico` 보존) |
| 2026-12-08 | `flutter/lib/desktop/pages/remote_tab_page.dart` | 원격 창을 전체화면으로 열기 |
| 2026-12-08 | `flutter/lib/models/user_model.dart` | 로그인 옵션 응답 `null` 허용 (rustdesk-api 호환) |
| 2026-12-08 | `flutter/windows/runner/Runner.rc` | 회사·제품명 (원본 줄은 주석으로 보존, 저작권 표기 유지) |
| 2026-12-08 | `res/icon.ico`, `res/tray-icon.ico`, `flutter/windows/runner/resources/app_icon.ico`, `flutter/assets/icon.png` | HDXWILL 아이콘 (원본 `hdx/hdx-icon-src.ico`) |
| 2026-12-08 | `flutter/pubspec.lock` | `flutter pub get` 이 바꾼 따옴표 표기 |
| 2026-12-30 | `flutter/macos/**`, `build.py`, `src/company.rs`, `.github/workflows/hdx-macos.yml` | 맥용(Apple Silicon) 시험판: 이름·아이콘·번들 ID, 접속하는 쪽 전용, 자동 업데이트 끔. `macos` 브랜치에 푸시하면 GitHub Actions 가 빌드 |
| 2026-12-08 | `hdx/` (신규) | 이 안내, 빌드 스크립트, 아이콘 원본 |

서버는 수정하지 않은 [rustdesk-server](https://github.com/rustdesk/rustdesk-server) (AGPL-3.0) 와
[rustdesk-api](https://github.com/lejianwen/rustdesk-api) (MIT) 를 사용합니다.

## 빌드 (Windows x64)

전제: Windows 10/11, Visual Studio 2022 Build Tools(C++ 데스크톱, Windows SDK), Git for Windows, Python 3, 7-Zip, **Windows 개발자 모드 켜기**(Flutter 플러그인 심볼릭 링크)

```bash
git clone --recurse-submodules <이 저장소> && cd <저장소>
bash hdx/setup-toolchain.sh     # Rust 1.75, LLVM 15, Flutter 3.24.5(+RustDesk 엔진), vcpkg, flutter_rust_bridge 1.80.1 → C:\dev\rustdesk-tools
bash hdx/build-windows.sh       # 산출: hdx/out/windows/{HDXRemote-files/, HDXRemote.exe, HDXRemote-install.exe, HDXRemote_QS.exe}
```

`HDXRemote_QS.exe`, `HDXRemote-install.exe` 는 `HDXRemote.exe` 와 같은 파일이며 이름(`_QS`, `install.exe`)으로 동작이 바뀝니다.

다른 서버를 쓰려면 `src/company.rs` 의 `RENDEZVOUS_SERVER`, `RELAY_SERVER`, `API_SERVER`, `RS_PUB_KEY` 를 바꾸십시오.
