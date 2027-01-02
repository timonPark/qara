use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgConnection, PgExecutor};

use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::stages::stage_id;

/// 목록의 버전 하나. 내용은 길어서 따로 읽는다.
#[derive(FromRow, Serialize)]
pub struct ListedVersion {
    pub number: i32,
    /// 이 버전을 만든 피드백. 앞 단계의 내용으로 만들었으면 없다.
    pub feedback: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 내용까지 읽은 버전 하나.
#[derive(FromRow, Serialize)]
pub struct Version {
    pub number: i32,
    pub body: String,
    pub feedback: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// 이 단계의 다음 번호로 버전을 저장하고, 그 번호를 돌려준다.
/// 번호가 겹치지 않게, 부르는 쪽이 `begin_change` 로 시작한 트랜잭션 안에서 한다.
pub async fn insert_version(
    connection: &mut PgConnection,
    stage_id: i64,
    body: &str,
    feedback: Option<&str>,
) -> Result<i32, ApiError> {
    let insert = "INSERT INTO versions (stage_id, number, body, feedback)
                  SELECT $1, coalesce(max(number), 0) + 1, $2, $3 FROM versions WHERE stage_id = $1
                  RETURNING number";
    let insert = sqlx::query_scalar(insert).bind(stage_id).bind(body);
    let insert = insert.bind(feedback);
    Ok(insert.fetch_one(connection).await?)
}

/// 이 단계에 버전이 하나라도 있는가.
pub async fn has_version(connection: &mut PgConnection, stage_id: i64) -> Result<bool, ApiError> {
    let select = "SELECT EXISTS (SELECT 1 FROM versions WHERE stage_id = $1)";
    let select = sqlx::query_scalar(select).bind(stage_id);
    Ok(select.fetch_one(connection).await?)
}

/// 이 단계의 버전들. 번호 순서다.
pub async fn versions_of(
    executor: impl PgExecutor<'_>,
    stage_id: i64,
) -> Result<Vec<ListedVersion>, ApiError> {
    let select = "SELECT number, feedback, created_at FROM versions
                  WHERE stage_id = $1 ORDER BY number";
    let select = sqlx::query_as(select).bind(stage_id);
    Ok(select.fetch_all(executor).await?)
}

/// 이 단계의 이 번호의 버전. 없으면 `None` 이다.
pub async fn version_of(
    executor: impl PgExecutor<'_>,
    stage_id: i64,
    number: i32,
) -> Result<Option<Version>, ApiError> {
    let select = "SELECT number, body, feedback, created_at FROM versions
                  WHERE stage_id = $1 AND number = $2";
    let select = sqlx::query_as(select).bind(stage_id).bind(number);
    Ok(select.fetch_optional(executor).await?)
}

/// 이 단계의 가장 최신 버전. 하나도 없으면 `None` 이다.
pub async fn latest_version(
    executor: impl PgExecutor<'_>,
    stage_id: i64,
) -> Result<Option<Version>, ApiError> {
    let select = "SELECT number, body, feedback, created_at FROM versions
                  WHERE stage_id = $1 ORDER BY number DESC LIMIT 1";
    let select = sqlx::query_as(select).bind(stage_id);
    Ok(select.fetch_optional(executor).await?)
}

/// 이 단계의 내용을 바탕으로 다른 것을 만들 때 읽는 버전.
#[derive(FromRow)]
pub struct SourceVersion {
    pub id: i64,
    pub body: String,
}

/// 이 인스턴스의 이 단계에서 가장 최신 버전. 하나도 없으면 `None` 이다.
pub async fn latest_source(
    connection: &mut PgConnection,
    instance_id: i64,
    kind: Stage,
) -> Result<Option<SourceVersion>, ApiError> {
    let stage_id = stage_id(connection, instance_id, kind).await?;
    let select = "SELECT id, body FROM versions
                  WHERE stage_id = $1 ORDER BY number DESC LIMIT 1";
    let select = sqlx::query_as(select).bind(stage_id);
    Ok(select.fetch_optional(connection).await?)
}

/// 이 인스턴스의 이 단계에서 가장 최신 버전의 내용. 하나도 없으면 내줄 것이 없어 거절한다.
pub async fn latest_body(
    connection: &mut PgConnection,
    instance_id: i64,
    kind: Stage,
) -> Result<String, ApiError> {
    let latest = latest_source(connection, instance_id, kind).await?;
    latest.map(|version| version.body).ok_or(ApiError::NotReady)
}
