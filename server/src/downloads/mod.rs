//! 확정한 결과물을 파일로 내려받는 것.
mod deliverable;
mod file_name;

use axum::Router;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Deserialize;
use sqlx::PgPool;

use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::instances::own_instance::OwnInstance;
use crate::stages::{begin_change, hold_stages};
pub use deliverable::{Deliverable, Deliverables, all_deliverables};
use file_name::FileName;

/// 내려받기의 주소.
pub fn routes() -> Router<AppState> {
    Router::new().route("/instances/{id}/downloads/{deliverable}", get(download))
}

/// 주소에서 읽는 값.
#[derive(Deserialize)]
struct DeliverablePath {
    deliverable: String,
}

/// 내 인스턴스의 결과물 하나를 파일로 내준다.
async fn download(
    OwnInstance(instance): OwnInstance,
    path: Result<Path<DeliverablePath>, PathRejection>,
    State(deliverables): State<Deliverables>,
    State(pool): State<PgPool>,
) -> Result<Response, ApiError> {
    let Path(DeliverablePath { deliverable: name }) = path.map_err(|_| ApiError::NotFound)?;
    let deliverable = deliverables.named(&name).ok_or(ApiError::NotFound)?;
    let content = confirmed_content(&pool, instance.id, deliverable).await?;
    Ok(as_file(deliverable, &instance.name, content))
}

/// 확정한 결과물의 내용. 그 단계를 확정하지 않았거나 다시 확인이 표시돼 있으면 거절한다.
/// 확인한 뒤 읽는 사이에 새 버전이 생겨 확정하지 않은 내용이 나가지 않게, 단계들을 붙든 채로 읽는다.
async fn confirmed_content(
    pool: &PgPool,
    instance_id: i64,
    deliverable: &Deliverable,
) -> Result<String, ApiError> {
    let mut transaction = begin_change(pool, instance_id).await?;
    let stages = hold_stages(&mut transaction, instance_id).await?;
    if !stages.is_confirmed(deliverable.confirmed) {
        return Err(ApiError::NotReady);
    }
    (deliverable.content)(&mut transaction, instance_id).await
}

/// 브라우저가 화면에 열지 않고 파일로 받게 하는 답.
/// 프로토타입의 HTML 이 qara 의 주소에서 열리면 가둠 없이 로그인한 채로 qara 를 부를 수 있기 때문이다.
fn as_file(deliverable: &Deliverable, instance_name: &str, content: String) -> Response {
    let Deliverable {
        suffix, extension, ..
    } = deliverable;
    let name = FileName::new(instance_name, suffix, extension);
    let headers = [
        (CONTENT_DISPOSITION, name.as_attachment()),
        (CONTENT_TYPE, deliverable.content_type.to_owned()),
        (X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        (CACHE_CONTROL, "no-store".to_owned()),
    ];
    (headers, content).into_response()
}
