use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// 요청이 실패한 이유. `{ "error": "<code>" }` 로 답하고, 화면이 code 를 사용자가 읽을 글로 바꾼다.
#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    code: &'static str,
}

impl ApiError {
    pub const fn new(status: StatusCode, code: &'static str) -> Self {
        Self { status, code }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        #[derive(Serialize)]
        struct Body {
            error: &'static str,
        }
        (self.status, Json(Body { error: self.code })).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        eprintln!("DB 요청이 실패했다: {error}");
        if is_connection_error(&error) {
            Self::new(StatusCode::SERVICE_UNAVAILABLE, "db_unavailable")
        } else {
            Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal")
        }
    }
}

/// 원래의 거절 글에는 잘못 넣은 값이 들어 있을 수 있어 상태 코드만 쓴다.
impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        Self::new(rejection.status(), "invalid_request")
    }
}

/// DB 를 켜면 풀리는 오류인가. 표가 없는 것 같은 오류에 DB 를 켜라고 알리지 않으려고 나눈다.
fn is_connection_error(error: &sqlx::Error) -> bool {
    match error {
        sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => true,
        // 08: 연결 오류, 57P: DB 가 꺼지거나 켜지는 중
        sqlx::Error::Database(error) => error
            .code()
            .is_some_and(|code| code.starts_with("08") || code.starts_with("57P")),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_connection_errors_say_the_db_is_unavailable() {
        assert_eq!(
            ApiError::from(sqlx::Error::PoolTimedOut).code,
            "db_unavailable"
        );
        assert_eq!(ApiError::from(sqlx::Error::RowNotFound).code, "internal");
    }
}
