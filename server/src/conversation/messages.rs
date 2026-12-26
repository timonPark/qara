use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{PgConnection, PgExecutor, PgPool, Postgres, Transaction};

use crate::api_error::ApiError;

/// 말한 쪽.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Speaker {
    Person,
    Ai,
}

/// 대화에 남은 말 하나. 화면에는 `ShownMessage` 로 바꿔 알린다.
#[derive(sqlx::FromRow)]
pub struct Message {
    pub id: i64,
    pub speaker: Speaker,
    /// 받은 그대로의 글. AI 의 말이면 제안의 표기도 들어 있다.
    pub body: String,
    pub created_at: DateTime<Utc>,
}

/// 이 단계의 대화를 보고 이어 남길 트랜잭션. 끝날 때까지 다른 요청이 이 단계에 말을 남기지 못하게 붙든다.
pub async fn begin_leaving(
    pool: &PgPool,
    stage_id: i64,
) -> Result<Transaction<'static, Postgres>, ApiError> {
    let mut transaction = pool.begin().await?;
    let hold = sqlx::query("SELECT id FROM stages WHERE id = $1 FOR UPDATE").bind(stage_id);
    hold.execute(&mut *transaction).await?;
    Ok(transaction)
}

/// 이 단계의 대화에 말 하나를 남긴다. 내용은 받은 그대로 저장한다.
/// 다른 저장과 함께 되거나 함께 되지 않게, 부르는 쪽의 트랜잭션 안에서 남긴다.
/// 이미 있는 단계에 남길 때는 `begin_leaving` 으로 단계를 먼저 붙든다. 그래야 기다리던 답이 엉뚱한 말 뒤에 남지 않는다.
pub async fn leave_message(
    transaction: &mut Transaction<'_, Postgres>,
    stage_id: i64,
    speaker: Speaker,
    body: &str,
) -> Result<Message, ApiError> {
    let insert = "INSERT INTO messages (stage_id, speaker, body) VALUES ($1, $2, $3)
                  RETURNING id, speaker, body, created_at";
    let insert = sqlx::query_as(insert).bind(stage_id).bind(speaker);
    Ok(insert.bind(body).fetch_one(&mut **transaction).await?)
}

/// 이 단계에서 주고받은 말. 말한 순서대로다.
pub async fn messages_of(
    executor: impl PgExecutor<'_>,
    stage_id: i64,
) -> Result<Vec<Message>, ApiError> {
    let select = "SELECT id, speaker, body, created_at FROM messages
                  WHERE stage_id = $1 ORDER BY created_at, id";
    let select = sqlx::query_as(select).bind(stage_id);
    Ok(select.fetch_all(executor).await?)
}

/// 이 단계에서 AI 가 한 이 번호의 말. 다른 단계의 말이나 사람의 말이면 없다.
pub async fn answer_text(
    connection: &mut PgConnection,
    stage_id: i64,
    id: i64,
) -> Result<Option<String>, ApiError> {
    let select = "SELECT body FROM messages WHERE stage_id = $1 AND id = $2 AND speaker = $3";
    let select = sqlx::query_scalar(select).bind(stage_id).bind(id);
    let select = select.bind(Speaker::Ai);
    Ok(select.fetch_optional(connection).await?)
}
