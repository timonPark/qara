use serde::Deserialize;

use super::sentence::Sentence;
use super::store::{Agreement, AgreementState};
use crate::api_error::ApiError;

/// 합의를 어떻게 바꿀지. 한 번에 하나만 한다.
#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Change {
    /// 문장을 고친다.
    Rewrite { body: String },
    /// 버리거나 되살린다.
    Move { state: AgreementState },
}

impl Change {
    /// 바꾼 뒤의 합의. 버린 합의의 문장은 되살린 뒤에 고친다.
    pub fn apply_to(&self, before: &Agreement) -> Result<Agreement, ApiError> {
        let before = before.clone();
        match self {
            Self::Rewrite { .. } if before.state == AgreementState::Discarded => {
                Err(ApiError::AgreementDiscarded)
            }
            Self::Rewrite { body } => Ok(Agreement {
                body: Sentence::new(body)?.as_str().to_owned(),
                ..before
            }),
            Self::Move { state } => Ok(Agreement {
                state: *state,
                ..before
            }),
        }
    }
}
