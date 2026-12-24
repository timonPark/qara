use super::super::failure::{Failure, FailureDetail, FailureKind};

/// 로그인돼 있지 않다는 글귀.
const LOGGED_OUT: &str = "authentication required";

/// 사용 한도에 걸렸다는 글귀.
const RATE_LIMITED: &[&str] = &["RESOURCE_EXHAUSTED", r#""error_code":429"#];

/// 답이 길이 한도에 걸렸다는 글귀.
const TRUNCATED: &str = "output token limit";

/// 이 글이 가리키는 실패. 모르는 글이면 `None` 이다. 근거는 `docs/qara-ai-connection.md` 6.1 에 있다.
pub fn described_by(text: &str) -> Option<Failure> {
    if text.contains(LOGGED_OUT) {
        Some(FailureDetail::CliLoggedOut.into())
    } else if RATE_LIMITED.iter().any(|phrase| text.contains(phrase)) {
        Some(FailureKind::RateLimited.into())
    } else if text.contains(TRUNCATED) {
        Some(FailureKind::Truncated.into())
    } else {
        None
    }
}
