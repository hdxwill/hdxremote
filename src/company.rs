//! HDXRemote 사내 설정 — RustDesk 공식 custom.txt(RustDesk사 서명 필요) 대신 빌드에 직접 내장.
//!
//! - 서버 주소·공개키 고정 + 사용자 변경 불가(OVERWRITE_SETTINGS)
//! - 접속 승인: 비밀번호만 (수락 클릭 없음)
//! - 업데이트 확인/자동 업데이트 끔 (공식 RustDesk 릴리스로 덮어쓰기 방지)
//! - 실행 파일 이름에 `_QS`가 들어가면 지원받기 전용판(수신 전용)
//!
//! `apply()`는 여러 번 호출돼도 결과가 같다. 공식 custom client 로드 뒤에 호출해 사내 설정이 우선하게 한다.
use std::collections::HashMap;

use base::config::keys;
use hbb_common::config;

pub const APP_NAME: &str = "HDXRemote";
pub const RENDEZVOUS_SERVER: &str = "remote.hdxwill.com";
pub const RELAY_SERVER: &str = "remote.hdxwill.com:21117";
pub const API_SERVER: &str = "https://remote.hdxwill.com";
pub const RS_PUB_KEY: &str = "6iNAUZEZip2R01tqmiK03EFhEjny3+nvrCw1+HREeh4=";
/// 실행 파일 이름(확장자 제외)에 이 문자열이 있으면 지원받기 전용판. 대소문자 무시.
const QUICK_SUPPORT_MARK: &str = "_qs";

pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();
    *config::PROD_RENDEZVOUS_SERVER.write().unwrap() = RENDEZVOUS_SERVER.to_owned();

    // 사용자가 바꿀 수 없는 설정 (keys.rs 분류에 따라 display/local/settings/builtin 으로 들어감)
    // (json! 매크로는 `keys::X` 경로를 키로 못 쓰므로 Map 으로 구성)
    let overwrite: serde_json::Map<String, serde_json::Value> = [
        (keys::OPTION_CUSTOM_RENDEZVOUS_SERVER, RENDEZVOUS_SERVER),
        (keys::OPTION_RELAY_SERVER, RELAY_SERVER),
        (keys::OPTION_KEY, RS_PUB_KEY),
        (keys::OPTION_APPROVE_MODE, "password"),
        (keys::OPTION_TEMPORARY_PASSWORD_LENGTH, "8"),
        (keys::OPTION_ENABLE_CHECK_UPDATE, "N"),
        (keys::OPTION_ALLOW_AUTO_UPDATE, "N"),
        (keys::OPTION_HIDE_SERVER_SETTINGS, "Y"),
        // [원본] 로그인 서버 도입 전: API 요청 자체를 끔 — 원복 시 아래 주석 해제 + API_SERVER 줄 주석 처리
        // (keys::OPTION_REGISTER_DEVICE, "N"),
        // [로그인] rustdesk-api (Caddy HTTPS → 호스트 21114). 로그인·주소록·접속 기록
        (keys::OPTION_API_SERVER, API_SERVER),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), serde_json::Value::from(v)))
    .collect();
    let overwrite = serde_json::Value::Object(overwrite);
    let (display, local, settings, builtin) = key_maps();
    crate::common::read_custom_client_advanced_settings(
        overwrite, &display, &local, &settings, &builtin, true,
    );

    // 기본값 (사용자가 바꿀 수 있음)
    // - view_style=adaptive: 원격 화면을 창 크기에 맞춤. 데스크톱 기본값 original 은 원격 화면이 크면
    //   마우스를 따라 화면이 움직임(scrollauto)
    let defaults: serde_json::Map<String, serde_json::Value> = [(keys::OPTION_VIEW_STYLE, "adaptive")]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), serde_json::Value::from(v)))
        .collect();
    crate::common::read_custom_client_advanced_settings(
        serde_json::Value::Object(defaults),
        &display,
        &local,
        &settings,
        &builtin,
        false,
    );

    if is_quick_support() {
        config::HARD_SETTINGS
            .write()
            .unwrap()
            .insert("conn-type".to_owned(), "incoming".to_owned());
    }
}

/// 지원받기 전용판 여부 — 실행 파일 이름 기준. 단일 파일 포터블은 원래 이름을 환경변수로 넘겨준다.
pub fn is_quick_support() -> bool {
    let exe = std::env::var(crate::common::PORTABLE_APPNAME_RUNTIME_ENV_KEY)
        .ok()
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok());
    exe.and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()))
        .map_or(false, |s| s.contains(QUICK_SUPPORT_MARK))
}

fn key_maps() -> (
    HashMap<String, &'static &'static str>,
    HashMap<String, &'static &'static str>,
    HashMap<String, &'static &'static str>,
    HashMap<String, &'static &'static str>,
) {
    let m = |ks: &'static [&'static str]| {
        ks.iter()
            .map(|s| (s.replace("_", "-"), s))
            .collect::<HashMap<_, _>>()
    };
    (
        m(keys::KEYS_DISPLAY_SETTINGS),
        m(keys::KEYS_LOCAL_SETTINGS),
        m(keys::KEYS_SETTINGS),
        m(keys::KEYS_BUILDIN_SETTINGS),
    )
}
