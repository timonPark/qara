//! 단계마다 사람과 AI 가 주고받은 말.
mod answering;
mod messages;
mod openings;
mod prompt;
mod shown;
mod turn;

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

pub use messages::{Speaker, answer_text, leave_message, waiting_words};

use crate::agreements::StageAgreements;
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::sessions::LoggedInAccount;
use crate::stages::{OwnStage, begin_change};
use crate::versions::has_version;
use messages::{Message, messages_of};
use openings::opening_of;
use prompt::purpose_of;
use shown::ShownMessage;
use turn::Turn;

/// 단계의 대화의 주소.
pub fn routes() -> Router<AppState> {
    // 말의 길이를 막지 않는다. Axum 은 정하지 않으면 2MB 가 넘는 본문을 거절한다.
    Router::new()
        .route(
            "/instances/{id}/stages/{kind}/messages",
            get(read).post(send),
        )
        .route("/instances/{id}/stages/{kind}/answer", post(answer_again))
        .layer(DefaultBodyLimit::disable())
}

/// 한 단계의 대화.
#[derive(Serialize)]
struct Conversation {
    /// 대화가 비어 있을 때 보여 줄, 정해 둔 첫 말.
    opening: Option<&'static str>,
    messages: Vec<ShownMessage>,
}

/// 내 인스턴스의 한 단계에서 주고받은 말을 말한 순서대로 알린다.
async fn read(stage: OwnStage, State(pool): State<PgPool>) -> Result<Json<Conversation>, ApiError> {
    let messages = messages_of(&pool, stage.id).await?;
    let opening = opening_of(stage.kind).filter(|_| messages.is_empty());
    let agreements = StageAgreements::read(&pool, stage.id).await?;
    let shown = |message| ShownMessage::new(message, &agreements);
    let messages = messages.into_iter().map(shown).collect();
    Ok(Json(Conversation { opening, messages }))
}

/// 사람이 보낸 말.
#[derive(Deserialize)]
struct Said {
    body: String,
}

impl Said {
    /// 앞뒤 빈칸을 뗀 말. 비었으면 거절하고, 길이는 막지 않는다.
    fn body(&self) -> Result<&str, ApiError> {
        let body = self.body.trim();
        if body.is_empty() {
            return Err(ApiError::MessageMissing);
        }
        Ok(body)
    }
}

/// 사람의 말을 남기고, AI 의 답을 흘려보낸다. 답이 끝까지 오면 AI 의 말로 남긴다.
async fn send(
    account: LoggedInAccount,
    stage: OwnStage,
    State(state): State<AppState>,
    said: Result<Json<Said>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(said) = said?;
    let purpose = purpose_of(stage.kind).ok_or(ApiError::StageNotOpen)?;
    let messages = leave_said(&state.pool, &stage, said.body()?).await?;
    let turn = Turn {
        account_id: account.id,
        stage,
        purpose,
        messages,
    };
    turn.answer(state).await
}

/// 사람의 마지막 말에 대한 답을 받는다. 사람의 말은 더하지 않는다.
async fn answer_again(
    account: LoggedInAccount,
    stage: OwnStage,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    let purpose = purpose_of(stage.kind).ok_or(ApiError::StageNotOpen)?;
    only_before_versions(&mut *state.pool.acquire().await?, stage.id).await?;
    let messages = messages_of(&state.pool, stage.id).await?;
    let turn = Turn {
        account_id: account.id,
        stage,
        purpose,
        messages,
    };
    turn.answer(state).await
}

/// 버전이 생긴 단계면 거절한다. 그때부터 사람의 말은 모두 피드백이라 `versions` 의 주소로 간다.
async fn only_before_versions(
    connection: &mut PgConnection,
    stage_id: i64,
) -> Result<(), ApiError> {
    if has_version(connection, stage_id).await? {
        return Err(ApiError::HasVersions);
    }
    Ok(())
}

/// 사람의 말을 남기고 그때까지의 대화를 돌려준다. 대화가 비어 있었으면 정해 둔 첫 말을 먼저 남긴다.
async fn leave_said(pool: &PgPool, stage: &OwnStage, body: &str) -> Result<Vec<Message>, ApiError> {
    let mut transaction = begin_change(pool, stage.instance_id).await?;
    only_before_versions(&mut transaction, stage.id).await?;
    let is_empty = messages_of(&mut *transaction, stage.id).await?.is_empty();
    if let Some(opening) = opening_of(stage.kind).filter(|_| is_empty) {
        leave_message(&mut transaction, stage.id, Speaker::Ai, opening).await?;
    }
    leave_message(&mut transaction, stage.id, Speaker::Person, body).await?;
    let messages = messages_of(&mut *transaction, stage.id).await?;
    transaction.commit().await?;
    Ok(messages)
}
