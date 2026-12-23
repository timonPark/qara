use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, put};
use axum::{Json, Router};
use serde::Deserialize;

use super::Ai;
use super::api_key::ApiKey;
use super::kinds::{Method, Provider};
use super::secret_key::{EncryptedApiKey, KeyOwner};
use super::store::{NewConnection, delete_api_key, save_connection};
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::sessions::LoggedInAccount;

const MAX_MODEL_LETTERS: usize = 100;

/// AI 마다 저장하는 연결의 주소.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/ai/connections/{provider}", put(save))
        .route("/ai/connections/{provider}/api-key", delete(delete_key))
}

/// 저장할 연결. API 키가 로그에 찍히지 않도록 Debug 를 붙이지 않는다.
#[derive(Deserialize)]
struct ConnectionInput {
    method: Method,
    api_key: Option<String>,
    model: Option<String>,
}

/// 이 AI 의 연결을 저장한다.
async fn save(
    account: LoggedInAccount,
    State(ai): State<Ai>,
    provider: Result<Path<Provider>, PathRejection>,
    body: Result<Json<ConnectionInput>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(provider) = provider?;
    let Json(input) = body?;
    let listed = ai.connections.find(provider, input.method);
    listed.ok_or(ApiError::ConnectionNotListed)?;
    let owner = KeyOwner::new(&account, provider);
    let connection = NewConnection {
        method: input.method,
        api_key: encrypt_key(&ai, owner, input.api_key)?,
        model: input.model.map(trim_model).transpose()?,
    };
    save_connection(&ai.pool, owner, connection).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// 저장한 API 키만 지운다. 연결 방식과 모델 이름은 남는다.
async fn delete_key(
    account: LoggedInAccount,
    State(ai): State<Ai>,
    provider: Result<Path<Provider>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(provider) = provider?;
    delete_api_key(&ai.pool, KeyOwner::new(&account, provider)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// 모델 이름의 앞뒤 빈칸을 뗀다. `model` 칸에 들어가지 않는 길이는 받지 않는다.
fn trim_model(typed: String) -> Result<String, ApiError> {
    let model = typed.trim();
    if model.chars().count() > MAX_MODEL_LETTERS {
        return Err(ApiError::ModelTooLong);
    }
    Ok(model.to_owned())
}

/// 새로 넣은 키가 있으면 암호화한다.
fn encrypt_key(
    ai: &Ai,
    owner: KeyOwner,
    typed: Option<String>,
) -> Result<Option<EncryptedApiKey>, ApiError> {
    let Some(typed) = typed else {
        return Ok(None);
    };
    let api_key = ApiKey::parse(&typed).ok_or(ApiError::InvalidApiKey)?;
    let secret_key = ai.secret_key.as_ref();
    let secret_key = secret_key.ok_or(ApiError::SecretKeyNotConfigured)?;
    Ok(Some(secret_key.encrypt(&api_key, owner)))
}
