use axum::Router;
use axum::extract::State;
use axum::response::Response;
use axum::routing::post;
use futures_util::StreamExt;

use super::Ai;
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::notices::{Notice, respond};
use crate::sessions::LoggedInAccount;

/// 연결 확인의 주소.
pub fn routes() -> Router<AppState> {
    Router::new().route("/ai/check", post(check))
}

/// 저장된 연결로 짧은 글 하나를 실제로 보내 본다. 결과는 저장하지 않는다.
async fn check(account: LoggedInAccount, State(ai): State<Ai>) -> Result<Response, ApiError> {
    let answer = ai.check(account.id).await?;
    Ok(respond(answer.map(Notice::from)))
}
