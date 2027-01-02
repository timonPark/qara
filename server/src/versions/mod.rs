//! 프로토타입과 PRD 의 버전. AI 로 만들고, 저장하고, 읽는다.
mod basis;
mod maker;
mod making;
mod materials;
mod prd;
mod prd_format;
mod preparing;
mod prototype;
mod store;
mod versioned_stage;

use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use sqlx::PgPool;

use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::making::Asking;
use crate::notices::respond;
use crate::ongoing::TaskTurn;
use crate::sessions::LoggedInAccount;
use crate::stages::OwnStage;
use basis::{AskedVersion, Basis};
use making::{Making, VersionPlace, writing};
use preparing::prepare;
use store::{ListedVersion, Version, version_of, versions_of};
pub use store::{SourceVersion, has_version, latest_body, latest_source};
use versioned_stage::VersionedStage;

/// 버전의 주소.
pub fn routes() -> Router<AppState> {
    // 피드백의 길이를 막지 않는다. Axum 은 정하지 않으면 2MB 가 넘는 본문을 거절한다.
    Router::new()
        .route(
            "/instances/{id}/stages/{kind}/versions",
            get(list).post(make),
        )
        .route("/instances/{id}/stages/{kind}/versions/{number}", get(read))
        .layer(DefaultBodyLimit::disable())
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

/// 앞 단계의 내용이나 피드백으로 새 버전을 만들며 진행을 알린다. 받는 쪽이 끊어도 끝까지 만든다.
async fn make(
    account: LoggedInAccount,
    VersionedStage(stage): VersionedStage,
    State(state): State<AppState>,
    asked: Result<Option<Json<AskedVersion>>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(asked) = asked?.unwrap_or_default();
    let basis = Basis::try_from(asked)?;
    let has_version = has_version(&mut *state.pool.acquire().await?, stage.id).await?;
    // 재료를 읽기 전에 차례를 잡는다. 나중에 잡으면 그사이 끝난 만들기의 버전을 놓친다.
    let name = basis.name(has_version);
    let turn = state.ongoing.start(stage.id, name, writing(0));
    let turn = turn.ok_or(ApiError::Busy)?;
    let notices = turn.notices();
    let asking = Asking::new(state.ai, account.id);
    // 시작하는 도중에 받는 쪽이 끊어도, 대화에 남긴 피드백을 두고 그만두지 않게 떼어 둔다.
    let started = tokio::spawn(start_making(asking, state.pool, stage, basis, turn));
    started.await.map_err(|_| ApiError::Internal)??;
    Ok(respond(notices))
}

/// 재료를 읽고, 요청과 따로 만들기를 시작한다. 지금 만들 수 없으면 거절한다.
async fn start_making(
    asking: Asking,
    pool: PgPool,
    stage: OwnStage,
    basis: Basis,
    turn: TaskTurn,
) -> Result<(), ApiError> {
    match prepare(&pool, &stage, basis).await {
        Ok((maker, materials)) => {
            let place = VersionPlace::new(pool, stage, materials);
            tokio::spawn(Making::new(place, maker, asking).run(turn));
            Ok(())
        }
        Err(refusal) => {
            turn.give_back();
            Err(refusal)
        }
    }
}
