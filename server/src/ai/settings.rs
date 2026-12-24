use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use super::Ai;
use super::connection_list::AvailableProvider;
use super::kinds::Provider;
use super::levels::Levels;
use super::store::{
    ChosenSettings, SavedConnection, chosen_settings, save_provider, saved_connections,
};
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::sessions::LoggedInAccount;

/// AI 설정의 주소.
pub fn routes() -> Router<AppState> {
    Router::new().route("/ai/settings", get(read_settings).put(choose_provider))
}

/// `GET /ai/settings` 의 답.
#[derive(Serialize)]
struct Settings {
    provider: Provider,
    available: Vec<AvailableProvider>,
    connections: Vec<SavedConnection>,
    levels: Levels,
}

/// 고른 AI, 고를 수 있는 연결, 저장한 연결, 단계별 답변 수준을 알린다.
async fn read_settings(
    account: LoggedInAccount,
    State(ai): State<Ai>,
) -> Result<Json<Settings>, ApiError> {
    let ChosenSettings { provider, levels } = chosen_settings(&ai.pool, account.id).await?;
    Ok(Json(Settings {
        provider,
        available: ai.connections.available(),
        connections: saved_connections(&ai.pool, account.id).await?,
        levels,
    }))
}

/// 고른 AI.
#[derive(Deserialize)]
struct Choice {
    provider: Provider,
}

/// 쓸 AI 를 바꾼다.
async fn choose_provider(
    account: LoggedInAccount,
    State(ai): State<Ai>,
    body: Result<Json<Choice>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(Choice { provider }) = body?;
    if !ai.connections.has_provider(provider) {
        return Err(ApiError::ConnectionNotListed);
    }
    save_provider(&ai.pool, account.id, provider).await?;
    Ok(StatusCode::NO_CONTENT)
}
