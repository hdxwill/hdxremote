#!/usr/bin/env bash
# HDXRemote Windows x64 빌드 (Git Bash). 공식 flutter-build.yml(1.5.4) build-for-windows-flutter 잡을 로컬로 옮긴 것.
# 사용: bash hdx/build-windows.sh [--skip-bridge]
# 산출: hdx/out/windows/{HDXRemote-files/, HDXRemote.exe, HDXRemote_QS.exe}
# 사전: scripts/setup-toolchain.sh 완료
set -euo pipefail

TOOLS="${TOOLS:-/c/dev/rustdesk-tools}"
REPO="$(cd "$(dirname "$0")/.." && pwd)"
ROOT="$REPO/hdx"
OUT="${OUT:-$ROOT/out/windows}"
SKIP_BRIDGE=0; [ "${1:-}" = "--skip-bridge" ] && SKIP_BRIDGE=1

export PATH="$HOME/.cargo/bin:$TOOLS/flutter/bin:$TOOLS/LLVM/bin:$PATH"
export VCPKG_ROOT="$TOOLS/vcpkg"
export LIBCLANG_PATH="$TOOLS/LLVM/bin"
log() { echo "[$(date '+%H:%M:%S')] $*"; }

cd "$REPO"

# 1) Dart 패키지 (lockfile 고정)
log "flutter pub get"
(cd flutter && flutter pub get --enforce-lockfile)

# 2) Rust ↔ Dart 브리지 생성 (flutter_ffi.rs 가 바뀌었을 때만)
if [ $SKIP_BRIDGE -eq 0 ] && { [ ! -f src/bridge_generated.rs ] || [ ! -f flutter/lib/generated_bridge.dart ] || [ src/flutter_ffi.rs -nt src/bridge_generated.rs ]; }; then
  log "flutter_rust_bridge_codegen"
  flutter_rust_bridge_codegen --rust-input ./src/flutter_ffi.rs \
    --dart-output ./flutter/lib/generated_bridge.dart \
    --c-output ./flutter/macos/Runner/bridge_generated.h \
    --llvm-path "$(cygpath -w "$TOOLS/LLVM")"   # ffigen 은 기본 위치(C:\Program Files\LLVM)만 찾음
  cp ./flutter/macos/Runner/bridge_generated.h ./flutter/ios/Runner/bridge_generated.h
fi

# 3) 빌드 (공식과 같은 인자)
log "build.py --portable --flutter --hwcodec --vram"
python build.py --portable --flutter --skip-portable-pack --hwcodec --vram

# 4) 산출물 정리
#   HDXRemote-files/    폴더판(이름을 HDXRemote 로 하면 Git Bash 가 HDXRemote.exe 와 혼동) (HDXRemote.exe + DLL + data)
#   HDXRemote.exe       단일 파일 — 전체판 (제어하기·지원받기, 설치 가능)
#   HDXRemote-install.exe 단일 파일 — 같은 파일, 실행하면 바로 설치 화면 (직원 배포용)
#   HDXRemote_QS.exe    단일 파일 — 지원받기 전용판 (이름의 _QS 로 판별: company.rs + 공식 quick_support)
SRC="$REPO/flutter/build/windows/x64/runner/Release"
rm -rf "$OUT/HDXRemote-files" && mkdir -p "$OUT"
cp -r "$SRC" "$OUT/HDXRemote-files"
mv "$OUT/HDXRemote-files/rustdesk.exe" "$OUT/HDXRemote-files/HDXRemote.exe"
# [HDXRemote] Windows 7 지원: flutter 가 캐시의 엔진을 기본 엔진(Win8+ 전용 GetHostNameW 사용)으로 되돌려 놓는 경우가 있어
# setup-toolchain.sh 가 받아 둔 RustDesk 엔진 dll 로 덮어쓰고, Win7 에 없는 함수를 쓰면 빌드 중단 (2026-12-16, Win7 "시작 지점 없음")
cp -f "$TOOLS/dl/engine/flutter_windows.dll" "$OUT/HDXRemote-files/flutter_windows.dll"
if grep -q -a GetHostNameW "$OUT/HDXRemote-files/flutter_windows.dll"; then
  echo "flutter_windows.dll 이 Windows 7 미지원(GetHostNameW) — hdx/setup-toolchain.sh 의 RustDesk 엔진 확인"; exit 1
fi

log "단일 파일 패커"
(cd "$REPO/libs/portable" && \
  "$TOOLS/pyenv/Scripts/python.exe" ./generate.py -f "$(cygpath -w "$OUT/HDXRemote-files")" -o . \
    -e "$(cygpath -w "$OUT/HDXRemote-files/HDXRemote.exe")")
cp -f "$REPO/target/release/rustdesk-portable-packer.exe" "$OUT/HDXRemote.exe"
cp -f "$REPO/target/release/rustdesk-portable-packer.exe" "$OUT/HDXRemote_QS.exe"
# [HDXRemote] 직원 배포용: 이름이 install.exe 로 끝나면 실행 즉시 설치 화면 (common::is_setup). 같은 파일
cp -f "$REPO/target/release/rustdesk-portable-packer.exe" "$OUT/HDXRemote-install.exe"
# 패커 빌드가 libs/portable 에 남기는 생성물 정리 (git 추적 대상 아님)
rm -f "$REPO/libs/portable/data.bin" "$REPO/libs/portable/app_metadata.toml"

log "완료: $OUT"
ls -la "$OUT"
