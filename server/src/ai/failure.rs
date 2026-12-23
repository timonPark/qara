use serde::{Deserialize, Serialize};

include!(concat!(env!("OUT_DIR"), "/failure_detail.rs"));

/// AI 호출이 실패한 종류. 뒤의 작업은 이것만 보면 된다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureKind {
    /// 사용자가 AI 설정에서 값을 넣거나 고쳐야 풀린다.
    NotConfigured,
    /// 구독 연결의 CLI 가 없거나 로그인돼 있지 않다.
    CliUnavailable,
    /// AI 쪽이 사용 한도에 걸렸다고 답했다.
    RateLimited,
    /// 답이 길이 한도에 걸려 끝까지 오지 않았다. 그때까지의 조각은 이미 흘려보냈다.
    Truncated,
    /// 위에 들지 않는 모든 실패.
    Other,
}

/// AI 호출의 실패. 세부 원인이 없을 수도 있다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Failure {
    pub kind: FailureKind,
    pub detail: Option<FailureDetail>,
}

/// 세부 원인을 모르는 실패.
impl From<FailureKind> for Failure {
    fn from(kind: FailureKind) -> Self {
        Self { kind, detail: None }
    }
}

/// 종류는 세부 원인이 정한다.
impl From<FailureDetail> for Failure {
    fn from(detail: FailureDetail) -> Self {
        Self {
            kind: detail.kind(),
            detail: Some(detail),
        }
    }
}
