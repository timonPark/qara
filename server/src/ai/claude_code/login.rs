use serde::Deserialize;

use super::super::cli::Finished;

/// 저장된 로그인을 보는 인자. AI 에 요청을 보내지 않는다.
pub const LOGIN_CHECK: &[&str] = &["auth", "status"];

/// 구독 계정으로 로그인했을 때의 `authMethod`. 다른 값이면 구독이 아니라 API 요금이 나온다.
const SUBSCRIPTION_LOGIN: &str = "claude.ai";

/// `claude auth status` 의 출력 가운데 읽는 칸. 이메일과 조직 이름도 있지만 읽지 않는다.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginReport {
    logged_in: bool,
    auth_method: Option<String>,
}

/// 구독 계정으로 로그인돼 있는가. 알 수 없으면 `None` 이다.
pub fn is_logged_in(check: &Finished) -> Option<bool> {
    match check.status.code() {
        Some(0) => {}
        Some(1) => return Some(false),
        _ => return None,
    }
    let report: LoginReport = serde_json::from_str(&check.text).ok()?;
    let by_subscription = report.auth_method.as_deref() == Some(SUBSCRIPTION_LOGIN);
    Some(report.logged_in && by_subscription)
}
