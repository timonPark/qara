use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::api_error::ApiError;

/// 확정을 거절한 이유. 자기 조건이 있는 단계는 자기 이유를 더한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// 앞 단계가 확정되지 않았거나 다시 확인이 표시돼 있다.
    EarlierNotConfirmed,
    /// 그 단계의 조건이 채워지지 않았다.
    NotReady,
}

/// 확정하지 못한 것. 규칙대로 거절했거나, 하다가 실패했다.
#[derive(Debug)]
pub enum NotConfirmed {
    Refused(Refusal),
    Failed(ApiError),
}

/// 거절의 답.
#[derive(Serialize)]
struct RefusedAnswer {
    reason: Refusal,
}

impl IntoResponse for NotConfirmed {
    fn into_response(self) -> Response {
        match self {
            Self::Refused(reason) => {
                (StatusCode::CONFLICT, Json(RefusedAnswer { reason })).into_response()
            }
            Self::Failed(error) => error.into_response(),
        }
    }
}

impl From<ApiError> for NotConfirmed {
    fn from(error: ApiError) -> Self {
        Self::Failed(error)
    }
}

impl From<sqlx::Error> for NotConfirmed {
    fn from(error: sqlx::Error) -> Self {
        Self::Failed(error.into())
    }
}
