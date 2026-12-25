use reqwest::StatusCode;

use super::super::failure::FailureDetail;

/// 서버가 오류로 답한 까닭. 표는 `docs/qara-ai-connection.md` 6.3 에 있다.
pub fn failure_in(status: StatusCode, text: &str) -> FailureDetail {
    let says = |part: &str| text.contains(part);
    match status {
        StatusCode::NOT_FOUND if says("model '") && says("not found") => {
            FailureDetail::UnknownModel
        }
        StatusCode::BAD_REQUEST
            if says("invalid model name") || says("does not support chat") =>
        {
            FailureDetail::UnknownModel
        }
        StatusCode::BAD_REQUEST if says("does not support thinking") => {
            FailureDetail::ModelRejectsSettings
        }
        StatusCode::BAD_REQUEST if says("context length") || says("context size") => {
            FailureDetail::InputTooLong
        }
        _ => FailureDetail::ProviderError,
    }
}
