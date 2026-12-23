use super::super::cli::Finished;

/// 저장된 로그인을 보는 인자. AI 에 요청을 보내지 않는다. 실행할 때와 같은 곳에서 로그인을 찾게 한다.
pub const LOGIN_CHECK: &[&str] = &["-c", FILE_LOGIN, "login", "status"];

/// 로그인을 파일에서 찾게 하는 설정. 실행할 때는 사용자의 설정을 읽지 않으므로 정해 준다.
pub const FILE_LOGIN: &str = r#"cli_auth_credentials_store="file""#;

/// 구독 계정으로 로그인했을 때의 글. API 키로 로그인하면 종료 코드는 같고 글이 다르다.
const SUBSCRIPTION_LOGIN: &str = "Logged in using ChatGPT";

/// 구독 계정으로 로그인돼 있는가. 알 수 없으면 `None` 이다. 글에는 가린 키가 있을 수 있어 남기지 않는다.
pub fn is_logged_in(check: &Finished) -> Option<bool> {
    let known = matches!(check.status.code(), Some(0 | 1));
    let mut lines = check.errors.lines();
    known.then(|| lines.any(|line| line.trim() == SUBSCRIPTION_LOGIN))
}
