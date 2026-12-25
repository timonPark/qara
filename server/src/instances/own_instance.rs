use axum::extract::{FromRequestParts, Path};
use axum::http::request::Parts;

use super::store::{Instance, find_own_instance};
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::sessions::LoggedInAccount;

/// 주소의 `{id}` 가 가리키는 내 인스턴스. 인스턴스에 딸린 모든 주소의 핸들러가 인자로 받는다.
/// 로그인하지 않은 요청과, 내 것이 아닌 번호는 핸들러에 닿기 전에 거절된다.
pub struct OwnInstance(pub Instance);

/// 주소에서 읽는 값. 단계 종류처럼 다른 값이 함께 있어도 된다.
#[derive(serde::Deserialize)]
struct InstancePath {
    id: i64,
}

impl FromRequestParts<AppState> for OwnInstance {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let account = LoggedInAccount::from_request_parts(parts, state).await?;
        let path = Path::from_request_parts(parts, state).await;
        let Path(InstancePath { id }) = path.map_err(|_| ApiError::NotFound)?;
        let found = find_own_instance(&state.pool, account.id, id).await?;
        found.map(Self).ok_or(ApiError::NotFound)
    }
}
