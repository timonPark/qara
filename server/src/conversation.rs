//! 단계마다 사람과 AI 가 주고받은 말.
use sqlx::{Postgres, Transaction};

use crate::api_error::ApiError;

/// 말한 쪽.
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Speaker {
    Person,
    Ai,
}

/// 이 단계의 대화에 말 하나를 남긴다. 내용은 받은 그대로 저장한다.
/// 다른 저장과 함께 되거나 함께 되지 않게, 부르는 쪽의 트랜잭션 안에서 남긴다.
pub async fn leave_message(
    transaction: &mut Transaction<'_, Postgres>,
    stage_id: i64,
    speaker: Speaker,
    body: &str,
) -> Result<(), ApiError> {
    let insert = "INSERT INTO messages (stage_id, speaker, body) VALUES ($1, $2, $3)";
    let insert = sqlx::query(insert).bind(stage_id).bind(speaker).bind(body);
    insert.execute(&mut **transaction).await?;
    Ok(())
}
