use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::stages::OwnStage;

/// 주소가 가리키는, 결과물을 버전으로 갖는 내 단계. 다른 단계 종류에는 버전의 주소가 없다.
pub struct VersionedStage(pub OwnStage);

impl FromRequestParts<AppState> for VersionedStage {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let stage = OwnStage::from_request_parts(parts, state).await?;
        match stage.kind {
            Stage::Prototype | Stage::Prd => Ok(Self(stage)),
            Stage::Problem | Stage::Definition | Stage::Trd | Stage::Design => {
                Err(ApiError::NotFound)
            }
        }
    }
}
