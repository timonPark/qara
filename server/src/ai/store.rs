use serde::Serialize;
use sqlx::PgPool;

use super::kinds::{Method, Provider};
use super::levels::{LevelChange, Levels};
use super::secret_key::{EncryptedApiKey, KeyOwner};
use crate::api_error::ApiError;

/// AI 를 고른 적이 없는 계정이 쓰는 AI.
const FIRST_PROVIDER: Provider = Provider::Claude;

/// 저장한 연결 하나를 화면에 알리는 모양. API 키는 저장돼 있는지만 알린다.
#[derive(Serialize, sqlx::FromRow)]
pub struct SavedConnection {
    provider: Provider,
    method: Method,
    has_api_key: bool,
    model: Option<String>,
    base_url: Option<String>,
}

/// 이 계정이 고른 AI 와 단계별 답변 수준.
#[derive(sqlx::FromRow)]
pub struct ChosenSettings {
    pub provider: Provider,
    #[sqlx(flatten)]
    pub levels: Levels,
}

impl Default for ChosenSettings {
    /// 아무것도 고른 적이 없는 계정.
    fn default() -> Self {
        Self {
            provider: FIRST_PROVIDER,
            levels: Levels::default(),
        }
    }
}

/// 이 계정이 고른 것들. 저장한 적이 없으면 처음에 골라져 있는 것이다.
pub async fn chosen_settings(pool: &PgPool, account_id: i64) -> Result<ChosenSettings, ApiError> {
    let select = "SELECT provider, level_prototype, level_prd, level_trd, level_design
                  FROM ai_settings WHERE account_id = $1";
    let chosen = sqlx::query_as(select).bind(account_id).fetch_optional(pool);
    Ok(chosen.await?.unwrap_or_default())
}

/// 이 계정이 저장한 연결들.
pub async fn saved_connections(
    pool: &PgPool,
    account_id: i64,
) -> Result<Vec<SavedConnection>, ApiError> {
    let select = "SELECT provider, method, api_key IS NOT NULL AS has_api_key, model, base_url
                  FROM ai_connections WHERE account_id = $1 ORDER BY provider";
    let select = sqlx::query_as(select).bind(account_id);
    Ok(select.fetch_all(pool).await?)
}

/// 고른 AI 를 저장한다. 처음 고를 때 줄이 생긴다.
pub async fn save_provider(
    pool: &PgPool,
    account_id: i64,
    provider: Provider,
) -> Result<(), ApiError> {
    let upsert = "INSERT INTO ai_settings (account_id, provider) VALUES ($1, $2)
                  ON CONFLICT (account_id) DO UPDATE SET provider = EXCLUDED.provider";
    let upsert = sqlx::query(upsert).bind(account_id).bind(provider);
    upsert.execute(pool).await?;
    Ok(())
}

/// 보내지 않은 단계(NULL)는 저장된 수준을 그대로 둔다.
const UPDATE_LEVELS: &str = "
    UPDATE ai_settings
    SET level_prototype = COALESCE($2, level_prototype),
        level_prd = COALESCE($3, level_prd),
        level_trd = COALESCE($4, level_trd),
        level_design = COALESCE($5, level_design)
    WHERE account_id = $1";

/// 단계별 답변 수준을 저장한다.
pub async fn save_levels(
    pool: &PgPool,
    account_id: i64,
    change: LevelChange,
) -> Result<(), ApiError> {
    create_settings(pool, account_id).await?;
    let update = sqlx::query(UPDATE_LEVELS)
        .bind(account_id)
        .bind(change.prototype)
        .bind(change.prd)
        .bind(change.trd)
        .bind(change.design);
    update.execute(pool).await?;
    Ok(())
}

/// 이 계정의 설정 줄이 없으면 처음 값으로 만든다.
async fn create_settings(pool: &PgPool, account_id: i64) -> Result<(), ApiError> {
    let insert = "INSERT INTO ai_settings (account_id, provider) VALUES ($1, $2)
                  ON CONFLICT (account_id) DO NOTHING";
    let insert = sqlx::query(insert).bind(account_id).bind(FIRST_PROVIDER);
    insert.execute(pool).await?;
    Ok(())
}

/// 저장할 연결.
pub struct NewConnection {
    pub method: Method,
    /// 없으면 저장된 키를 그대로 둔다.
    pub api_key: Option<EncryptedApiKey>,
    /// 없으면 저장된 이름을 그대로 두고, 비어 있으면 지운다.
    pub model: Option<String>,
}

/// 보내지 않은 값(NULL)은 저장된 것을 그대로 둔다.
const UPSERT_CONNECTION: &str = "
    INSERT INTO ai_connections AS saved (account_id, provider, method, api_key, model)
    VALUES ($1, $2, $3, $4, NULLIF($5::varchar, ''))
    ON CONFLICT (account_id, provider) DO UPDATE
    SET method = EXCLUDED.method,
        api_key = COALESCE(EXCLUDED.api_key, saved.api_key),
        model = CASE WHEN $5 IS NULL THEN saved.model ELSE EXCLUDED.model END,
        updated_at = now()";

/// 이 줄의 연결을 저장한다. 처음 저장할 때 줄이 생긴다.
pub async fn save_connection(
    pool: &PgPool,
    owner: KeyOwner,
    connection: NewConnection,
) -> Result<(), ApiError> {
    let upsert = sqlx::query(UPSERT_CONNECTION)
        .bind(owner.account_id)
        .bind(owner.provider)
        .bind(connection.method)
        .bind(connection.api_key)
        .bind(connection.model);
    upsert.execute(pool).await?;
    Ok(())
}

/// 이 줄의 API 키만 비운다.
pub async fn delete_api_key(pool: &PgPool, owner: KeyOwner) -> Result<(), ApiError> {
    let update = "UPDATE ai_connections SET api_key = NULL, updated_at = now()
                  WHERE account_id = $1 AND provider = $2";
    let update = sqlx::query(update)
        .bind(owner.account_id)
        .bind(owner.provider);
    update.execute(pool).await?;
    Ok(())
}

/// AI 를 부를 때 쓰는, 저장한 연결 하나. API 키는 암호화된 채다.
#[derive(sqlx::FromRow)]
pub struct StoredConnection {
    pub method: Method,
    pub api_key: Option<EncryptedApiKey>,
    pub model: Option<String>,
    pub base_url: Option<String>,
}

impl StoredConnection {
    /// 저장한 적이 없는 연결. 연결 방식 말고는 아무 값도 없다.
    pub fn unsaved(method: Method) -> Self {
        Self {
            method,
            api_key: None,
            model: None,
            base_url: None,
        }
    }
}

/// 이 줄에 저장한 연결.
pub async fn stored_connection(
    pool: &PgPool,
    owner: KeyOwner,
) -> Result<Option<StoredConnection>, ApiError> {
    let select = "SELECT method, api_key, model, base_url
                  FROM ai_connections WHERE account_id = $1 AND provider = $2";
    let select = sqlx::query_as(select).bind(owner.account_id);
    Ok(select.bind(owner.provider).fetch_optional(pool).await?)
}
