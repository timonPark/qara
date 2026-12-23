use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};

use super::fake::{CallRecord, FakeAi, Script};
use crate::api_error::ApiError;

/// 화면 테스트가 가짜 AI 를 다루는 주소. 서버를 `QARA_AI=fake` 로 켰을 때만 넣는다.
pub fn routes<Outer>(fake: FakeAi) -> Router<Outer> {
    Router::new()
        .route("/test/ai/scripts", put(set_scripts))
        .route("/test/ai/scripts/release", post(release))
        .route("/test/ai/calls", get(calls))
        .with_state(fake)
}

/// 대본을 모두 바꾼다.
async fn set_scripts(
    State(fake): State<FakeAi>,
    body: Result<Json<Vec<Script>>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(scripts) = body?;
    fake.set_scripts(scripts);
    Ok(StatusCode::NO_CONTENT)
}

/// 멈춰 있는 답을 이어 가게 한다.
async fn release(State(fake): State<FakeAi>) -> StatusCode {
    fake.release();
    StatusCode::NO_CONTENT
}

/// 받은 호출의 기록을 돌려준다.
async fn calls(State(fake): State<FakeAi>) -> Json<Vec<CallRecord>> {
    Json(fake.calls())
}
