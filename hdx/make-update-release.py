#!/usr/bin/env python3
"""HDXRemote 자동 업데이트용 릴리스 파일 만들기 / 서명 키 만들기.

RustDesk 내장 업데이터(src/update_metadata.rs)가 검증하는 형식 그대로 만든다:
  - hdxremote-update.json      : 버전·파일 주소·크기·SHA256 (서명 대상)
  - hdxremote-update.json.sig  : ed25519 서명 ("RustDesk update metadata v1\\n" + 메타데이터 바이트)
  - latest.json                : {"url": ".../releases/tag/hdxremote-X.Y.Z"}  (업데이트 확인용, 서명 없음)

사용:
  python make-update-release.py genkey <개인키파일>          # 최초 1회. 공개키 바이트 배열을 출력
  python make-update-release.py pubkey <개인키파일>          # 공개키 다시 보기
  python make-update-release.py build <버전> <exe 폴더> <개인키파일> <출력 폴더>
      <exe 폴더> 에 HDXRemote.exe, HDXRemote_QS.exe, HDXRemote-install.exe 가 있어야 함

개인키 파일은 저장소에 넣지 말 것. 내용 출력 금지. 필요: pip install pynacl
"""
import base64
import datetime
import hashlib
import json
import os
import shutil
import sys

from nacl.signing import SigningKey

OWNER, REPO = "hdxwill", "hdxremote"
TAG_PREFIX = "hdxremote-"
KEY_ID = "hdx-2026-ed25519"  # src/company.rs UPDATE_KEY_ID, src/update_metadata.rs 와 같아야 함
METADATA_FILE = "hdxremote-update.json"
CONTEXT = b"RustDesk update metadata v1\n"  # update_metadata.rs UPDATE_METADATA_SIGNATURE_CONTEXT
UPDATE_EXE = "HDXRemote.exe"  # 설치본이 내려받아 --update 로 실행하는 파일
# [원본] OTHER_FILES = ["HDXRemote_QS.exe"]  # 함께 올리는 파일 (업데이트 대상 아님)
OTHER_FILES = ["HDXRemote_QS.exe", "HDXRemote-install.exe"]  # 함께 올리는 파일 (업데이트 대상 아님). install = 직원 배포용 설치 파일


def load_key(path):
    with open(path, "rb") as f:
        seed = f.read()
    if len(seed) != 32:
        sys.exit("개인키 파일 형식이 아님 (32바이트 seed)")
    return SigningKey(seed)


def print_pub(sk):
    pk = list(bytes(sk.verify_key))
    print("공개키 (src/update_metadata.rs TRUSTED_UPDATE_KEYS 에 넣을 값):")
    print("  key_id:", KEY_ID)
    print("  public_key:", pk)


def genkey(path):
    if os.path.exists(path):
        sys.exit(f"이미 있음: {path} (덮어쓰지 않음)")
    sk = SigningKey.generate()
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "wb") as f:
        f.write(bytes(sk))
    print(f"개인키 저장: {path}")
    print_pub(sk)


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def build(version, exe_dir, key_path, out_dir):
    parts = version.split(".")
    if len(parts) != 3 or not all(p.isdigit() for p in parts):
        sys.exit("버전은 X.Y.Z 숫자 형식")
    release_id = TAG_PREFIX + version
    prefix = f"https://github.com/{OWNER}/{REPO}/releases/download/{release_id}/"
    os.makedirs(out_dir, exist_ok=True)
    exe = os.path.join(exe_dir, UPDATE_EXE)
    for name in [UPDATE_EXE] + OTHER_FILES:
        shutil.copy2(os.path.join(exe_dir, name), os.path.join(out_dir, name))
    metadata = {
        "schema_version": 1,
        "app": "rustdesk",
        "package_id": "rustdesk",
        "version": version,
        "release_id": release_id,
        "published_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "signature_key_id": KEY_ID,
        "artifacts": [
            {
                "platform": "windows",
                "arch": "x86_64",
                "format": "exe",
                "url": prefix + UPDATE_EXE,
                "file_name": UPDATE_EXE,
                "size": os.path.getsize(exe),
                "sha256": sha256(exe),
            }
        ],
    }
    meta_bytes = json.dumps(metadata, indent=2).encode()
    sk = load_key(key_path)
    sig = sk.sign(CONTEXT + meta_bytes).signature
    sig_doc = {
        "schema_version": 1,
        "algorithm": "ed25519",
        "key_id": KEY_ID,
        "signature": base64.b64encode(sig).decode(),
    }
    with open(os.path.join(out_dir, METADATA_FILE), "wb") as f:
        f.write(meta_bytes)
    with open(os.path.join(out_dir, METADATA_FILE + ".sig"), "w") as f:
        json.dump(sig_doc, f, indent=2)
    with open(os.path.join(out_dir, "latest.json"), "w") as f:
        json.dump({"url": f"https://github.com/{OWNER}/{REPO}/releases/tag/{release_id}"}, f)
    # 자체 검증
    sk.verify_key.verify(CONTEXT + meta_bytes, sig)
    print(f"릴리스 파일 생성: {out_dir} (태그 {release_id})")
    for name in sorted(os.listdir(out_dir)):
        print("  ", name)


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["genkey"] and len(a) == 2:
        genkey(a[1])
    elif a[:1] == ["pubkey"] and len(a) == 2:
        print_pub(load_key(a[1]))
    elif a[:1] == ["build"] and len(a) == 5:
        build(*a[1:])
    else:
        print(__doc__)
        sys.exit(1)
