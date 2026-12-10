#!/usr/bin/env bash
# HDXRemote(RustDesk 1.5.4 포크) Windows 빌드 툴체인 설치 — Git Bash에서 실행. 다시 실행해도 안전(이미 있으면 건너뜀).
# 버전은 rustdesk/.github/workflows/flutter-build.yml · bridge.yml (태그 1.5.4) 기준.
# 관리자 권한 불필요. 전제: VS 2022 Build Tools(C++ 데스크톱, MSVC 14.4x, Windows SDK), Git, Python, 7-Zip.
set -euo pipefail

TOOLS="${TOOLS:-/c/dev/rustdesk-tools}"
REPO="$(cd "$(dirname "$0")/.." && pwd)"
RUST_VERSION=1.75
LLVM_VERSION=15.0.6
FLUTTER_VERSION=3.24.5
VCPKG_COMMIT=9e593bb18ea69cc5095e012465dcd675a822ed0d
FRB_VERSION=1.80.1
CARGO_EXPAND_VERSION=1.0.95
ENGINE_SHA=ec8cabf36ee4ff24c8d98de25b00e70781eb03876265aee84d0fe554a110036e
SEVENZ="/c/Program Files/7-Zip/7z.exe"

mkdir -p "$TOOLS/dl"
log() { echo "[$(date '+%H:%M:%S')] $*"; }
dl() { [ -s "$2" ] || curl -fL --retry 3 -o "$2.part" "$1" && { [ -s "$2" ] || mv "$2.part" "$2"; }; }

# 1) Rust
if [ ! -x "$HOME/.cargo/bin/rustup.exe" ]; then
  log "rustup 설치"
  dl https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe "$TOOLS/dl/rustup-init.exe"
  "$TOOLS/dl/rustup-init.exe" -y --profile minimal --default-toolchain "$RUST_VERSION" --no-modify-path
fi
export PATH="$HOME/.cargo/bin:$PATH"
rustup toolchain install "$RUST_VERSION" --profile minimal -c rustfmt
rustup default "$RUST_VERSION"

# 2) LLVM (설치 프로그램을 7-Zip으로 풀어서 사용 — 관리자 권한 불필요)
if [ ! -x "$TOOLS/LLVM/bin/clang.exe" ]; then
  log "LLVM $LLVM_VERSION"
  dl "https://github.com/llvm/llvm-project/releases/download/llvmorg-$LLVM_VERSION/LLVM-$LLVM_VERSION-win64.exe" "$TOOLS/dl/llvm.exe"
  "$SEVENZ" x -y -o"$TOOLS/LLVM" "$TOOLS/dl/llvm.exe" >/dev/null
fi

# 3) Flutter + RustDesk 전용 엔진 + 패치
if [ ! -x "$TOOLS/flutter/bin/flutter.bat" ]; then
  log "Flutter $FLUTTER_VERSION"
  dl "https://storage.googleapis.com/flutter_infra_release/releases/stable/windows/flutter_windows_${FLUTTER_VERSION}-stable.zip" "$TOOLS/dl/flutter.zip"
  "$SEVENZ" x -y -o"$TOOLS" "$TOOLS/dl/flutter.zip" >/dev/null
fi
export PATH="$TOOLS/flutter/bin:$PATH"
if [ ! -f "$TOOLS/flutter/.rustdesk-engine" ]; then
  log "flutter precache + RustDesk 엔진 교체"
  flutter config --no-analytics >/dev/null 2>&1 || true
  flutter precache --windows
  dl https://github.com/rustdesk/engine/releases/download/main/windows-x64-release.zip "$TOOLS/dl/engine.zip"
  echo "$ENGINE_SHA  $TOOLS/dl/engine.zip" | sha256sum -c -
  rm -rf "$TOOLS/dl/engine" && "$SEVENZ" x -y -o"$TOOLS/dl/engine" "$TOOLS/dl/engine.zip" >/dev/null
  cp -rf "$TOOLS/dl/engine/"* "$TOOLS/flutter/bin/cache/artifacts/engine/windows-x64-release/"
  (cd "$TOOLS/flutter" && git apply "$REPO/.github/patches/flutter_3.24.4_dropdown_menu_enableFilter.diff")
  touch "$TOOLS/flutter/.rustdesk-engine"
fi

# 4) vcpkg (커밋 고정) + 의존성(manifest: rustdesk/vcpkg.json)
if [ ! -x "$TOOLS/vcpkg/vcpkg.exe" ]; then
  log "vcpkg $VCPKG_COMMIT"
  [ -d "$TOOLS/vcpkg/.git" ] || git clone https://github.com/microsoft/vcpkg "$TOOLS/vcpkg"
  (cd "$TOOLS/vcpkg" && git checkout -q "$VCPKG_COMMIT")
  # Git Bash에서 cmd 로 .bat 을 상대경로로 부르면 못 찾음 → Windows 전체 경로로 호출
  cmd //c "$(cygpath -w "$TOOLS/vcpkg/bootstrap-vcpkg.bat")" -disableMetrics
fi
export VCPKG_ROOT="$TOOLS/vcpkg"
log "vcpkg install (x64-windows-static) — 처음엔 오래 걸림"
(cd "$REPO" && VCPKG_DEFAULT_HOST_TRIPLET=x64-windows-static "$VCPKG_ROOT/vcpkg" install --triplet x64-windows-static --x-install-root="$VCPKG_ROOT/installed")

# 5) flutter_rust_bridge 코드 생성기
export LIBCLANG_PATH="$TOOLS/LLVM/bin"
cargo install --list | grep -q "^cargo-expand v$CARGO_EXPAND_VERSION" || cargo install cargo-expand --version "$CARGO_EXPAND_VERSION" --locked
cargo install --list | grep -q "^flutter_rust_bridge_codegen v$FRB_VERSION" || cargo install flutter_rust_bridge_codegen --version "$FRB_VERSION" --features uuid --locked

# 6) 단일 파일 패커(libs/portable/generate.py)용 Python 가상환경 — 시스템 Python 은 건드리지 않음
if [ ! -x "$TOOLS/pyenv/Scripts/python.exe" ]; then
  log "Python venv (brotli)"
  python -m venv "$TOOLS/pyenv"
fi
"$TOOLS/pyenv/Scripts/python.exe" -m pip install -q -r "$REPO/libs/portable/requirements.txt"
"$TOOLS/pyenv/Scripts/python.exe" -m pip install -q pynacl==1.5.0   # 업데이트 서명 (hdx/make-update-release.py)

log "완료"
rustc --version; "$TOOLS/LLVM/bin/clang.exe" --version | head -1; flutter --version | head -1; flutter_rust_bridge_codegen --version || true
