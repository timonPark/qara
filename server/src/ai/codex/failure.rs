use super::super::failure::{Failure, FailureDetail, FailureKind};

/// 로그인이 풀렸다는 글의 앞부분.
const LOGGED_OUT: &[&str] = &[
    "Not logged in",
    "Your access token could not be refreshed",
    "unexpected status 401",
];

/// 사용 한도에 걸렸다는 글의 앞부분.
const RATE_LIMITED: &[&str] = &[
    "You've hit your usage limit",
    "Your workspace is out of credits",
    "You hit your spend cap",
    "Quota exceeded",
    "To use Codex with your ChatGPT plan",
    "exceeded retry limit, last status: 429",
    "rate limit exceeded",
];

/// 답이 길이 한도에 걸렸다는 글귀.
const TRUNCATED: &str = "reason: max_output_tokens";

/// 보낸 글이 받는 길이를 넘었다는 글귀.
const TOO_LONG: &[&str] = &[
    "Codex ran out of room in the model's context window",
    "Input exceeds the maximum length",
];

/// 이 글이 가리키는 실패. `codex` 는 원인의 이름을 주지 않아 글로만 가른다. 모르는 글이면 `None` 이다.
/// 근거는 `docs/qara-ai-connection.md` 6.1 에 있다.
pub fn described_by(text: &str) -> Option<Failure> {
    let text = text.replace('’', "'");
    let starts_with = |phrases: &[&str]| phrases.iter().any(|phrase| text.starts_with(phrase));
    if starts_with(LOGGED_OUT) {
        Some(FailureDetail::CliLoggedOut.into())
    } else if starts_with(RATE_LIMITED) {
        Some(FailureKind::RateLimited.into())
    } else if text.contains(TRUNCATED) {
        Some(FailureKind::Truncated.into())
    } else if TOO_LONG.iter().any(|phrase| text.contains(phrase)) {
        Some(FailureDetail::InputTooLong.into())
    } else {
        None
    }
}
