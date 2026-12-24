use super::super::cli::Finished;

/// 저장된 로그인을 보는 인자. AI 에 요청을 보내지 않는다.
pub const LOGIN_CHECK: &[&str] = &["login", "--status"];

/// 로그인돼 있는가. 알 수 없으면 `None` 이다. 출력에는 이메일이 있을 수 있어 종료 코드만 본다.
pub fn is_logged_in(check: &Finished) -> Option<bool> {
    match check.status.code() {
        Some(0) => Some(true),
        Some(1) => Some(false),
        _ => None,
    }
}
