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

// ---- 자동 업데이트 (GitHub Releases, 2026-12-09) ----
// RustDesk 내장 업데이터(서명 메타데이터 + SHA256 검증)를 그대로 쓰고, 주소·키·버전만 우리 것으로 바꾼다.
// 배포: hdx/make-update-release.py 가 서명 파일과 latest.json 을 만들어 릴리스에 올린다.
/// HDXRemote 자체 버전. 업데이트 비교에 쓴다 (crate::VERSION 1.5.4 는 피어 호환성 판단용이라 건드리지 않음).
/// 릴리스 태그 = UPDATE_TAG_PREFIX + HDX_VERSION. 새로 배포할 때마다 올린다.
pub const HDX_VERSION: &str = "1.0.7";
pub const UPDATE_REPO_OWNER: &str = "hdxwill";
pub const UPDATE_REPO_NAME: &str = "hdxremote";
pub const UPDATE_TAG_PREFIX: &str = "hdxremote-";
/// 최신 릴리스를 가리키는 파일 ({"url": ".../releases/tag/hdxremote-X.Y.Z"}). 서명 없음 — 실제 검증은 서명 메타데이터로.
pub const UPDATE_LATEST_URL: &str =
    "https://github.com/hdxwill/hdxremote/releases/latest/download/latest.json";
/// 릴리스에 올리는 서명 메타데이터 파일 이름 (서명은 같은 이름 + ".sig")
pub const UPDATE_METADATA_FILE: &str = "hdxremote-update.json";
/// 업데이트 서명 공개키 (개인키는 RemoteAccess/server/keys/update-signing.key — git 밖, 출력 금지)
pub const UPDATE_KEY_ID: &str = "hdx-2026-ed25519";

/// 릴리스 페이지 주소의 다운로드 접두사
pub fn update_download_prefix(release_id: &str) -> String {
    format!(
        "https://github.com/{}/{}/releases/download/{}/",
        UPDATE_REPO_OWNER, UPDATE_REPO_NAME, release_id
    )
}

/// 최신 버전 확인: latest.json 을 받아 RustDesk 의 응답 처리기에 넘길 바이트를 돌려준다.
pub async fn fetch_latest_release_bytes() -> hbb_common::ResultType<hbb_common::bytes::Bytes> {
    let client = crate::hbbs_http::create_http_client_async_with_url_strict(UPDATE_LATEST_URL).await?;
    let resp = client.get(UPDATE_LATEST_URL).send().await?;
    let status = resp.status();
    if !status.is_success() {
        hbb_common::bail!("HDXRemote update check failed with HTTP status: {status}");
    }
    Ok(resp.bytes().await?)
}

/// 메인 창을 실행할 때: 새 버전이 있으면 서비스(--server)에 바로 업데이트하도록 요청한다.
/// 내려받기·서명 검증·설치는 기존 자동 업데이트(updater.rs)가 그대로 맡고, 접속 중이면 서비스가 거절한다.
/// 설치본에서만 동작 (QS·설치 안 한 실행은 제외).
#[cfg(target_os = "windows")]
pub fn check_update_on_launch() {
    if is_quick_support() || !crate::platform::is_cur_exe_the_installed() {
        return;
    }
    std::thread::spawn(|| {
        if let Err(e) = crate::common::do_check_software_update() {
            hbb_common::log::error!("Update check on launch failed: {}", e);
            return;
        }
        let url = crate::common::SOFTWARE_UPDATE_URL.lock().unwrap().clone();
        if url.is_empty() {
            return;
        }
        match crate::ipc::hdx_request_update() {
            Ok(true) => {
                let version = url.rsplit(UPDATE_TAG_PREFIX).next().unwrap_or_default();
                let msg = serde_json::json!({"name": "hdx_updating", "version": version});
                #[cfg(feature = "flutter")]
                let _ = crate::flutter::push_global_event(
                    crate::flutter::APP_TYPE_MAIN,
                    msg.to_string(),
                );
            }
            Ok(false) => hbb_common::log::info!("Update postponed by the service"),
            Err(e) => hbb_common::log::error!("Update request failed: {}", e),
        }
    });
}

pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();
    *config::PROD_RENDEZVOUS_SERVER.write().unwrap() = RENDEZVOUS_SERVER.to_owned();

    // 사용자가 바꿀 수 없는 설정 (keys.rs 분류에 따라 display/local/settings/builtin 으로 들어감)
    // (json! 매크로는 `keys::X` 경로를 키로 못 쓰므로 Map 으로 구성)
    // [HDXRemote] 자동 업데이트: 우리 GitHub 릴리스(서명 검증)로만. QS 는 매번 새로 받으므로 끔
    // [원본] let update = if is_quick_support() { "N" } else { "Y" };
    // [HDXRemote] 맥용은 릴리스에 업데이트 파일이 없으므로 끔 (직접 받아 설치)
    let update = if is_quick_support() || cfg!(target_os = "macos") {
        "N"
    } else {
        "Y"
    };
    let overwrite: serde_json::Map<String, serde_json::Value> = [
        (keys::OPTION_CUSTOM_RENDEZVOUS_SERVER, RENDEZVOUS_SERVER),
        (keys::OPTION_RELAY_SERVER, RELAY_SERVER),
        (keys::OPTION_KEY, RS_PUB_KEY),
        (keys::OPTION_APPROVE_MODE, "password"),
        // [원본] 8자리 영숫자 — 원복 시 아래 주석 해제 + "6" 줄 주석 처리, TEMP_PW_FORMAT=false
        // (keys::OPTION_TEMPORARY_PASSWORD_LENGTH, "8"),
        // [HDXRemote] 영문 3 + 숫자 3 (refresh_temporary_password). 길이 옵션은 실제 길이(6)와 맞춤
        (keys::OPTION_TEMPORARY_PASSWORD_LENGTH, "6"),
        // [원본] 공식 업데이터가 RustDesk 로 덮어쓰지 않도록 끔 — 원복 시 아래 2줄 주석 해제, update 2줄 주석 처리
        // (keys::OPTION_ENABLE_CHECK_UPDATE, "N"),
        // (keys::OPTION_ALLOW_AUTO_UPDATE, "N"),
        (keys::OPTION_ENABLE_CHECK_UPDATE, update),
        (keys::OPTION_ALLOW_AUTO_UPDATE, update),
        (keys::OPTION_HIDE_SERVER_SETTINGS, "Y"),
        // [HDXRemote] 트레이·설정의 "서비스 중지" 숨김 — "종료"로 착각해 누르면 서비스가 삭제되고
        // 이 PC로 접속이 안 됨(2026-12-10). 이미 중지된 경우 설정 화면의 "시작" 버튼은 그대로 보임
        (keys::OPTION_HIDE_STOP_SERVICE, "Y"),
        // [원본 시도, build13] 모든 연결을 웹소켓(443)으로 — OSS hbbs 는 웹소켓(TCP)으로 오는 ID 등록(RegisterPk)을
        // NOT_SUPPORT 로 거부해 "Connecting to the HDXRemote network..." 에서 멈춤(2026-12-10). 대신 아래 RELAY_VIA_WSS 사용
        // (keys::OPTION_ALLOW_WEBSOCKET, "Y"),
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

    // [HDXRemote] 첫 일회용 비밀번호도 영문3+숫자3 으로
    refresh_temporary_password();

    if is_quick_support() {
        config::HARD_SETTINGS
            .write()
            .unwrap()
            .insert("conn-type".to_owned(), "incoming".to_owned());
    }
    // [HDXRemote] 맥용은 접속하는 쪽 전용 (2026-12-30). 맥으로 들어오는 접속은 화면 기록·손쉬운 사용 권한과
    // 백그라운드 서비스 시험이 끝난 뒤 이 블록을 지워서 연다
    #[cfg(target_os = "macos")]
    config::HARD_SETTINGS
        .write()
        .unwrap()
        .insert("conn-type".to_owned(), "outgoing".to_owned());
}

/// 우리 hbbs(OSS 1.1.16)가 로그인 토큰·키 교환을 지원하는가. OSS 는 미지원.
/// 클라이언트는 토큰이 있으면 hbbs 의 키 교환 메시지를 기다리는데 OSS hbbs 는 보내지 않아
/// "Failed to secure tcp: deadline has elapsed" 로 접속이 실패한다 (2026-12-09).
/// Pro 서버 등 지원 서버로 바꾸면 true.
pub const HBBS_SUPPORTS_TOKEN: bool = false;

/// hbbs 로 보낼 토큰. 미지원 서버면 빈 값 (OSS hbbs 는 토큰을 쓰지 않으므로 기능 손실 없음).
pub fn rendezvous_token(token: &str) -> &str {
    if HBBS_SUPPORTS_TOKEN {
        token
    } else {
        ""
    }
}

// ---- 일회용 비밀번호: 영문 소문자 3 + 숫자 3 (예: abc123) (2026-12-10) ----
// 전화로 불러 주기 쉽게. 생성은 hbb_common(서브모듈, 수정 안 함)이 하므로, 갱신 직후 이 형식으로 덮어쓴다.
/// false 면 RustDesk 기본 형식(영숫자, OPTION_TEMPORARY_PASSWORD_LENGTH 길이)
pub const TEMP_PW_FORMAT: bool = true;
/// 헷갈리는 l, o 제외
const TEMP_PW_LETTERS: &[u8] = b"abcdefghijkmnpqrstuvwxyz";

pub fn new_temporary_password() -> String {
    use hbb_common::rand::Rng;
    let mut rng = hbb_common::rand::thread_rng();
    let mut s = String::with_capacity(6);
    for _ in 0..3 {
        s.push(TEMP_PW_LETTERS[rng.gen_range(0..TEMP_PW_LETTERS.len())] as char);
    }
    for _ in 0..3 {
        s.push((b'0' + rng.gen_range(0..10u8)) as char);
    }
    s
}

/// `password::update_temporary_password()` 바로 뒤에 호출 — 방금 만든 비밀번호를 우리 형식으로 바꾼다.
pub fn refresh_temporary_password() {
    if TEMP_PW_FORMAT {
        *hbb_common::password_security::TEMPORARY_PASSWORD
            .write()
            .unwrap() = new_temporary_password();
    }
}

// ---- 중계는 443 웹소켓으로 (2026-12-10) ----
// 고객사 방화벽·보안 장비가 21117(중계) 연결을 막거나 중간에 끊는 경우가 있어(QS 시험에서 발생),
// 화면이 오가는 중계 연결만 wss://remote.hdxwill.com/ws/relay (Caddy 443 → hbbr 21119)로 보낸다.
// ID 등록·연결 요청은 기존대로 hbbs 21115/21116 (OSS hbbs 는 웹소켓 등록 미지원).
// 원복: 두 상수를 false 로.
/// 우리 중계 서버로 가는 중계 연결을 443 웹소켓으로
pub const RELAY_VIA_WSS: bool = true;
/// 직접(P2P) 연결을 시도하지 않고 처음부터 중계 — 방화벽이 직접 연결을 받아만 두고 응답하지 않으면
/// 18초를 기다린 뒤에야 중계로 넘어가므로(QS 시험에서 발생) 처음부터 중계한다. 화면 데이터가 모두 서버를 거침.
pub const ALWAYS_RELAY: bool = true;
const RELAY_WSS_URL: &str = "wss://remote.hdxwill.com/ws/relay";

/// `relay_server`("host:port")가 우리 중계 서버면 443 웹소켓으로 연결한 스트림을 돌려준다. 아니면 None(기존 방식).
pub async fn connect_relay_wss(
    relay_server: &str,
    ms_timeout: u64,
) -> Option<hbb_common::ResultType<hbb_common::Stream>> {
    if !RELAY_VIA_WSS || config::use_ws() {
        return None; // 끔, 또는 이미 전체 웹소켓 모드(기존 경로가 처리)
    }
    let host = relay_server
        .rsplit_once(':')
        .map(|(h, _)| h)
        .unwrap_or(relay_server);
    let own = RELAY_SERVER.split(':').next().unwrap_or(RELAY_SERVER);
    if !host.eq_ignore_ascii_case(own) {
        return None;
    }
    hbb_common::log::info!("[HDXRemote] relay via {}", RELAY_WSS_URL);
    Some(
        hbb_common::websocket::WsFramedStream::new(RELAY_WSS_URL, None, ms_timeout)
            .await
            .map(hbb_common::Stream::WebSocket),
    )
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
