use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{PgPool, Postgres, Transaction};

use crate::api_error::ApiError;

/// 인스턴스 하나.
#[derive(Serialize, sqlx::FromRow)]
pub struct Instance {
    pub id: i64,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

/// 이 계정의 인스턴스 한 줄을 만든다.
pub async fn insert_instance(
    transaction: &mut Transaction<'_, Postgres>,
    account_id: i64,
    name: &str,
) -> Result<Instance, ApiError> {
    let insert = "INSERT INTO instances (account_id, name) VALUES ($1, $2)
                  RETURNING id, name, created_at";
    let insert = sqlx::query_as(insert).bind(account_id).bind(name);
    Ok(insert.fetch_one(&mut **transaction).await?)
}

/// 이 계정의 인스턴스들. 만든 시각이 늦은 것부터다.
pub async fn instances_of(pool: &PgPool, account_id: i64) -> Result<Vec<Instance>, ApiError> {
    let select = "SELECT id, name, created_at FROM instances
                  WHERE account_id = $1 ORDER BY created_at DESC, id DESC";
    let select = sqlx::query_as(select).bind(account_id);
    Ok(select.fetch_all(pool).await?)
}

/// 내 인스턴스 찾기. 이 계정의 것이 아니면 없는 번호와 똑같이 "없음"이다.
pub async fn find_own_instance(
    pool: &PgPool,
    account_id: i64,
    id: i64,
) -> Result<Option<Instance>, ApiError> {
    let select = "SELECT id, name, created_at FROM instances WHERE account_id = $1 AND id = $2";
    let select = sqlx::query_as(select).bind(account_id).bind(id);
    Ok(select.fetch_optional(pool).await?)
}
