use axum::extract::{FromRequestParts, Path};
use axum::http::request::Parts;
use serde::Deserialize;

use super::store::stage_id;
use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::instances::own_instance::OwnInstance;

/// 주소의 `{id}` 와 `{kind}` 가 가리키는, 내 인스턴스의 단계. 단계에 딸린 주소의 핸들러가 인자로 받는다.
/// 로그인하지 않은 요청과 내 것이 아닌 번호는 `OwnInstance` 가, 없는 단계 종류는 여기서 거절한다.
pub struct OwnStage {
    pub id: i64,
    pub kind: Stage,
    pub instance_id: i64,
    /// 이 단계가 속한 인스턴스의 이름.
    pub instance_name: String,
}

/// 주소에서 읽는 값.
#[derive(Deserialize)]
struct StagePath {
    kind: Stage,
}

impl FromRequestParts<AppState> for OwnStage {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let OwnInstance(instance) = OwnInstance::from_request_parts(parts, state).await?;
        let path = Path::from_request_parts(parts, state).await;
        let Path(StagePath { kind }) = path.map_err(|_| ApiError::NotFound)?;
        let mut connection = state.pool.acquire().await?;
        Ok(Self {
            id: stage_id(&mut connection, instance.id, kind).await?,
            kind,
            instance_id: instance.id,
            instance_name: instance.name,
        })
    }
}
