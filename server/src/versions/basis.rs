use serde::Deserialize;

use crate::api_error::ApiError;

/// 무엇으로 새 버전을 만드는가.
pub enum Basis {
    /// 앞 단계의 내용. 버전이 이미 있으면 다시 만든다.
    Earlier,
    /// 앞 단계의 내용. 버전이 아직 없을 때만 만든다.
    EarlierIfFirst,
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
    /// 버전이 이미 있으면 만들지 않는다. 다른 창에서 먼저 만든 것을 모르는 화면이 하나 더 만들지 않게 한다.
    first: bool,
    /// 마지막 피드백으로 다시 만든다.
    retry: bool,
}

impl Basis {
    /// 무엇으로 만드는지의 이름. 이어서 보는 화면이 시작한 화면과 같은 말을 하는 데 쓴다.
    pub fn name(&self, has_version: bool) -> &'static str {
        match self {
            Self::Earlier if has_version => "remake",
            Self::Earlier | Self::EarlierIfFirst => "first",
            Self::Feedback(_) => "feedback",
            Self::LastFeedback => "retry",
        }
    }

    /// 대화에 새로 남길 사람의 말. 이번에 적은 피드백일 때만 있다.
    pub fn new_words(&self) -> Option<String> {
        match self {
            Self::Feedback(feedback) => Some(feedback.clone()),
            Self::Earlier | Self::EarlierIfFirst | Self::LastFeedback => None,
        }
    }

    /// 버전이 하나도 없어도 만들 수 있는가. 피드백은 고칠 버전이 있어야 한다.
    pub fn can_be_first(&self) -> bool {
        matches!(self, Self::Earlier | Self::EarlierIfFirst)
    }
}

impl TryFrom<AskedVersion> for Basis {
    type Error = ApiError;

    fn try_from(asked: AskedVersion) -> Result<Self, ApiError> {
        let feedback = match (asked.feedback, asked.first, asked.retry) {
            (None, false, false) => return Ok(Self::Earlier),
            (None, true, false) => return Ok(Self::EarlierIfFirst),
            (None, false, true) => return Ok(Self::LastFeedback),
            (Some(feedback), false, false) => feedback,
            _ => return Err(ApiError::InvalidRequest),
        };
        let feedback = feedback.trim();
        if feedback.is_empty() {
            return Err(ApiError::FeedbackMissing);
        }
        Ok(Self::Feedback(feedback.to_owned()))
    }
}
