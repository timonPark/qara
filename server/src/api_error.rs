use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::ai::{Failure, FailureKind};

/// 요청을 거절한 이유. `{ "error": "email_taken" }` 처럼 답하고, 화면이 사용자가 읽을 글로 바꾼다.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiError {
    InvalidRequest,
    InvalidEmail,
    PasswordTooShort,
    EmailTaken,
    InvalidCredentials,
    InvalidCode,
    NotLoggedIn,
    DbUnavailable,
    MailNotConfigured,
    MailUnavailable,
    ConnectionNotListed,
    InvalidApiKey,
    ModelTooLong,
    SecretKeyNotConfigured,
    NameMissing,
    NameTooLong,
    FirstMessageMissing,
    MessageMissing,
    AgreementMissing,
    AgreementTooLong,
    /// 버린 합의라 문장을 고칠 수 없다.
    AgreementDiscarded,
    /// 아직 말을 받지 않는 단계다.
    StageNotOpen,
    /// 합의가 생기지 않는 단계다.
    StageWithoutAgreements,
    /// 마지막 말이 사람의 것이 아니라 답할 말이 없다.
    NothingToAnswer,
    /// 결과물을 만들거나 내려받을 조건이 되지 않았다.
    NotReady,
    /// 같은 단계에서 결과물을 만드는 중이다.
    Busy,
    /// 버전이 이미 있어 첫 버전을 만들거나 AI 와 대화할 수 없다. 다시 확인이 없는 PRD 를 다시 쓸 수도 없다.
    HasVersions,
    /// 버전이 없어 피드백으로 고칠 것이 없다.
    NoVersions,
    /// 피드백이 비었다.
    FeedbackMissing,
    /// TRD 의 질문에 보기에 없는 답을 했다.
    UnknownAnswer,
    /// 꼭 써야 하거나 익숙한 기술을 너무 길게 적었다.
    RequiredTechTooLong,
    /// 없는 것과 내 것이 아닌 것. 둘을 가를 수 없게 똑같이 답한다.
    NotFound,
    Internal,
}

impl ApiError {
    /// 이유에 맞는 HTTP 상태 코드.
    fn status(self) -> StatusCode {
        let wrong_input = StatusCode::UNPROCESSABLE_ENTITY;
        let (bad, unknown_person) = (StatusCode::BAD_REQUEST, StatusCode::UNAUTHORIZED);
        let (conflict, unavailable) = (StatusCode::CONFLICT, StatusCode::SERVICE_UNAVAILABLE);
        match self {
            Self::InvalidRequest | Self::InvalidEmail | Self::PasswordTooShort => wrong_input,
            Self::ConnectionNotListed | Self::InvalidApiKey | Self::ModelTooLong => wrong_input,
            Self::NameMissing | Self::NameTooLong | Self::FirstMessageMissing => wrong_input,
            Self::MessageMissing | Self::AgreementMissing | Self::AgreementTooLong => wrong_input,
            Self::StageNotOpen | Self::StageWithoutAgreements | Self::FeedbackMissing => bad,
            Self::UnknownAnswer | Self::RequiredTechTooLong => bad,
            Self::EmailTaken | Self::NothingToAnswer | Self::AgreementDiscarded => conflict,
            Self::NotReady | Self::Busy | Self::HasVersions | Self::NoVersions => conflict,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::InvalidCredentials | Self::InvalidCode | Self::NotLoggedIn => unknown_person,
            Self::DbUnavailable | Self::SecretKeyNotConfigured => unavailable,
            Self::MailNotConfigured | Self::MailUnavailable => unavailable,
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

/// 거절의 답.
#[derive(Serialize)]
struct Refusal {
    error: ApiError,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status(), Json(Refusal { error: self })).into_response()
    }
}

/// 자세한 내용은 로그에만 남기고 답에는 넣지 않는다.
impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        eprintln!("DB 요청이 실패했다: {error}");
        if is_connection_error(&error) {
            Self::DbUnavailable
        } else {
            Self::Internal
        }
    }
}

/// DB 를 켜면 풀리는 오류인가. 표가 없는 것 같은 오류에 DB 를 켜라고 알리지 않으려고 나눈다.
fn is_connection_error(error: &sqlx::Error) -> bool {
    use sqlx::Error::{Database, Io, PoolClosed, PoolTimedOut};
    match error {
        Io(_) | PoolTimedOut | PoolClosed => true,
        // 08: 연결 오류, 57P: DB 가 꺼지거나 켜지는 중
        Database(error) => error
            .code()
            .is_some_and(|code| code.starts_with("08") || code.starts_with("57P")),
        _ => false,
    }
}

/// AI 의 답을 저장하지 못한 것은 답을 받지 못한 것이다. 까닭은 로그에 있다.
impl From<ApiError> for Failure {
    fn from(_: ApiError) -> Self {
        FailureKind::Other.into()
    }
}

/// Axum 이 만든 거절 글에는 사용자가 넣은 값이 들어 있을 수 있어 버린다.
impl From<JsonRejection> for ApiError {
    fn from(_: JsonRejection) -> Self {
        Self::InvalidRequest
    }
}

/// 주소에 모르는 값이 있다.
impl From<PathRejection> for ApiError {
    fn from(_: PathRejection) -> Self {
        Self::InvalidRequest
    }
}

#[cfg(test)]
mod tests {
    use super::ApiError;

    #[test]
    fn other_db_errors_do_not_say_the_db_is_unavailable() {
        assert_eq!(ApiError::from(sqlx::Error::RowNotFound), ApiError::Internal);
    }
}
