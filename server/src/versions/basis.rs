use serde::Deserialize;

use crate::api_error::ApiError;

/// 무엇으로 새 버전을 만드는가.
pub enum Basis {
    /// 앞 단계의 내용.
    Earlier,
    /// 최신 버전과, 사람이 이번에 적은 피드백.
    Feedback(String),
    /// 최신 버전과, 대화에 이미 남아 있는 마지막 피드백.
    LastFeedback,
}

/// 새 버전을 만들어 달라는 요청. 본문이 없거나 비어 있으면 앞 단계의 내용으로 만든다.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct AskedVersion {
    feedback: Option<String>,
    /// 마지막 피드백으로 다시 만든다.
    retry: bool,
}

impl TryFrom<AskedVersion> for Basis {
    type Error = ApiError;

    fn try_from(asked: AskedVersion) -> Result<Self, ApiError> {
        let feedback = match (asked.feedback, asked.retry) {
            (None, false) => return Ok(Self::Earlier),
            (None, true) => return Ok(Self::LastFeedback),
            (Some(_), true) => return Err(ApiError::InvalidRequest),
            (Some(feedback), false) => feedback,
        };
        let feedback = feedback.trim();
        if feedback.is_empty() {
            return Err(ApiError::FeedbackMissing);
        }
        Ok(Self::Feedback(feedback.to_owned()))
    }
}
