use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, put};
use axum::{Json, Router};
use serde::Deserialize;

use super::Ai;
use super::api_key::ApiKey;
use super::base_url::BaseUrl;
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
    base_url: Option<String>,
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
    let connection = match input.method {
        Method::Local => local_connection(input)?,
        Method::Subscription | Method::Api => company_connection(&ai, owner, input)?,
    };
    save_connection(&ai.pool, owner, connection).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// AI 회사로 연결하는 값. 서버 주소는 쓰지 않으므로 보내도 저장하지 않는다.
fn company_connection(
    ai: &Ai,
    owner: KeyOwner,
    input: ConnectionInput,
) -> Result<NewConnection, ApiError> {
    Ok(NewConnection {
        method: input.method,
        api_key: encrypt_key(ai, owner, input.api_key)?,
        model: input.model.map(trim_model).transpose()?,
        base_url: None,
    })
}

/// 로컬 모델로 연결하는 값. 기본 모델이 없으므로 모델 이름을 꼭 받는다.
/// API 키는 조용히 버리지 않고 거절한다. 저장된 줄 알게 된다.
fn local_connection(input: ConnectionInput) -> Result<NewConnection, ApiError> {
    if input.api_key.is_some() {
        return Err(ApiError::InvalidRequest);
    }
    let base_url = BaseUrl::parse(&input.base_url.unwrap_or_default())?;
    let model = trim_model(input.model.unwrap_or_default())?;
    if model.is_empty() {
        return Err(ApiError::ModelRequired);
    }
    Ok(NewConnection {
        method: input.method,
        api_key: None,
        model: Some(model),
        base_url: Some(base_url),
    })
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
