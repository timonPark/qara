//! 프로토타입과 PRD 의 버전. AI 로 만들고, 저장하고, 읽는다.
mod maker;
mod making;
mod materials;
mod one_at_a_time;
mod prd;
mod prd_format;
mod prototype;
mod store;
mod versioned_stage;

use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use sqlx::PgPool;

use crate::ai::{Answer, FailureKind, failed_answer};
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::notices::respond;
use crate::sessions::LoggedInAccount;
use crate::stages::OwnStage;
use maker::{Maker, maker_of};
use making::{VersionPlace, keep_version};
use materials::Materials;
pub use one_at_a_time::MakingStages;
pub use store::has_version;
use store::{ListedVersion, Version, version_of, versions_of};
use versioned_stage::VersionedStage;

/// 버전의 주소.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/instances/{id}/stages/{kind}/versions",
            get(list).post(make),
        )
        .route("/instances/{id}/stages/{kind}/versions/{number}", get(read))
}

/// 이 단계의 버전들을 번호 순서로 돌려준다.
async fn list(
    VersionedStage(stage): VersionedStage,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<ListedVersion>>, ApiError> {
    Ok(Json(versions_of(&pool, stage.id).await?))
}

/// 주소에서 읽는 값.
#[derive(Deserialize)]
struct VersionPath {
    number: i32,
}

/// 이 번호의 버전을 내용까지 돌려준다.
async fn read(
    VersionedStage(stage): VersionedStage,
    path: Result<Path<VersionPath>, PathRejection>,
    State(pool): State<PgPool>,
) -> Result<Json<Version>, ApiError> {
    let Path(VersionPath { number }) = path.map_err(|_| ApiError::NotFound)?;
    let found = version_of(&pool, stage.id, number).await?;
    found.map(Json).ok_or(ApiError::NotFound)
}

/// 앞 단계의 내용으로 첫 버전을 만들며 진행을 알린다.
async fn make(
    account: LoggedInAccount,
    VersionedStage(stage): VersionedStage,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    let maker = maker_of(stage.kind).ok_or(ApiError::NotReady)?;
    // 버전이 있는지 보기 전에 차례를 잡는다. 나중에 잡으면 그사이 끝난 만들기의 버전을 놓친다.
    let turn = state.making.start(stage.id).ok_or(ApiError::Busy)?;
    let materials = first_materials(&state.pool, maker, &stage).await?;
    let answer = ask(&state, account.id, &stage, &(maker.compose)(&materials)).await;
    let place = VersionPlace {
        pool: state.pool,
        stage,
        made_from: materials.earlier,
        _turn: turn,
    };
    Ok(respond(keep_version(place, maker, answer)))
}

/// 첫 버전을 만들 재료. 지금 만들 수 없으면 거절한다.
async fn first_materials(
    pool: &PgPool,
    maker: &Maker,
    stage: &OwnStage,
) -> Result<Materials, ApiError> {
    if has_version(&mut *pool.acquire().await?, stage.id).await? {
        return Err(ApiError::HasVersions);
    }
    let materials = Materials::read(pool, stage).await?;
    if !(maker.is_ready)(&materials) {
        return Err(ApiError::NotReady);
    }
    Ok(materials)
}

/// AI 를 부른다. 부르지 못한 것도 만들기의 실패로 알린다.
async fn ask(state: &AppState, account_id: i64, stage: &OwnStage, prompt: &str) -> Answer {
    let answer = state.ai.ask(account_id, stage.kind, prompt);
    let not_asked = |_| failed_answer(FailureKind::Other.into());
    answer.await.unwrap_or_else(not_asked)
}
