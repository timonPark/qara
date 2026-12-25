use serde::Serialize;
use sqlx::PgPool;

use super::base_url::BaseUrl;
use super::kinds::{Method, Provider};
use super::secret_key::{EncryptedApiKey, KeyOwner};
use crate::api_error::ApiError;

/// 저장한 연결 하나를 화면에 알리는 모양. API 키는 저장돼 있는지만 알린다.
#[derive(Serialize, sqlx::FromRow)]
pub struct SavedConnection {
    provider: Provider,
    method: Method,
    has_api_key: bool,
    model: Option<String>,
    base_url: Option<String>,
}

/// 이 계정이 고른 AI. 고른 적이 없으면 Claude 다.
pub async fn chosen_provider(pool: &PgPool, account_id: i64) -> Result<Provider, ApiError> {
    let select = sqlx::query_scalar("SELECT provider FROM ai_settings WHERE account_id = $1");
    let chosen = select.bind(account_id).fetch_optional(pool).await?;
    Ok(chosen.unwrap_or(Provider::Claude))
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

/// 저장할 연결.
pub struct NewConnection {
    pub method: Method,
    /// 없으면 저장된 키를 그대로 둔다.
    pub api_key: Option<EncryptedApiKey>,
    /// 없으면 저장된 이름을 그대로 두고, 비어 있으면 지운다.
    pub model: Option<String>,
    /// 로컬 모델의 서버 주소. 없으면 저장된 주소를 그대로 둔다.
    pub base_url: Option<BaseUrl>,
}

/// 보내지 않은 값(NULL)은 저장된 것을 그대로 둔다.
const UPSERT_CONNECTION: &str = "
    INSERT INTO ai_connections AS saved (account_id, provider, method, api_key, model, base_url)
    VALUES ($1, $2, $3, $4, NULLIF($5::varchar, ''), $6)
    ON CONFLICT (account_id, provider) DO UPDATE
    SET method = EXCLUDED.method,
        api_key = COALESCE(EXCLUDED.api_key, saved.api_key),
        model = CASE WHEN $5 IS NULL THEN saved.model ELSE EXCLUDED.model END,
        base_url = COALESCE(EXCLUDED.base_url, saved.base_url),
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
        .bind(connection.model)
        .bind(connection.base_url);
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
