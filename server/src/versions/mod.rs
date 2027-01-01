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
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use futures_util::stream::{self, StreamExt};
use serde::Deserialize;
use sqlx::PgPool;

use crate::ai::{Ai, Answer, FailureKind, Stage, failed_answer};
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::notices::{respond, respond_watching};
use crate::ongoing::{OngoingTasks, TaskTurn};
use crate::sessions::LoggedInAccount;
use crate::stages::OwnStage;
use basis::{AskedVersion, Basis};
use maker::Maker;
use making::{Making, VersionPlace, writing};
use materials::Materials;
use preparing::prepare;
use store::{ListedVersion, Version, version_of, versions_of};
pub use store::{has_version, latest_body};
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
        .route(
            "/instances/{id}/stages/{kind}/making",
            get(watch).delete(stop),
        )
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

/// 만드는 중인 것을 지금까지의 진행부터 이어서 알린다. 마지막 만들기가 실패했으면 그 까닭을, 둘 다 아니면 없다고 답한다.
async fn watch(
    VersionedStage(stage): VersionedStage,
    State(ongoing): State<OngoingTasks>,
) -> Response {
    let watching = ongoing.watch(stage.id);
    watching.map_or_else(|| StatusCode::NO_CONTENT.into_response(), respond_watching)
}

/// 만들기를 멈춘다. 만드는 중이 아니어도, 그사이 다 만들었어도 멈춘 것과 똑같이 답한다.
async fn stop(
    VersionedStage(stage): VersionedStage,
    State(ongoing): State<OngoingTasks>,
) -> StatusCode {
    ongoing.stop(stage.id).await;
    StatusCode::NO_CONTENT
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
        Ok(prepared) => {
            tokio::spawn(making_of(asking, pool, stage, prepared).run(turn));
            Ok(())
        }
        Err(refusal) => {
            turn.give_back();
            Err(refusal)
        }
    }
}

/// 읽은 재료로 AI 를 불러 만드는 일.
fn making_of(
    asking: Asking,
    pool: PgPool,
    stage: OwnStage,
    (maker, materials): (&'static Maker, Materials),
) -> Making {
    let answer = asking.ask(stage.kind, (maker.compose)(&materials));
    let place = VersionPlace {
        pool,
        stage,
        materials,
    };
    Making::new(place, maker, answer)
}

/// 누구의 연결로 AI 를 부르는가.
struct Asking {
    ai: Ai,
    account_id: i64,
}

impl Asking {
    /// 이 계정의 연결로 부른다.
    fn new(ai: Ai, account_id: i64) -> Self {
        Self { ai, account_id }
    }

    /// AI 를 부른다. 부르지 못한 것도 만들기의 실패로 알린다.
    fn ask(self, kind: Stage, prompt: String) -> Answer {
        let asked = async move {
            let answer = self.ai.ask(self.account_id, kind, &prompt).await;
            answer.unwrap_or_else(|_| failed_answer(FailureKind::Other.into()))
        };
        stream::once(asked).flatten().boxed()
    }
}
