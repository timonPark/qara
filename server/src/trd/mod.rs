//! 확정한 PRD 를 분석해 구성이 서로 다른 TRD 안 3종을 받는다.
//! 분석은 `ongoing` 에 맡겨 화면을 벗어나도 이어지고, 이어 보기와 멈추기의 주소는 `making` 에 있다.
//! 안을 견주는 데 쓰는 점수표와 계열의 표도 여기에 둔다.
mod analysis;
mod answers;
mod base_scores;
mod candidates;
mod checking;
mod composition;
mod families;
mod prompt;
mod reading;
mod store;

pub use base_scores::{BASE_SCORES, CandidateScores, ScoreTable, TableCriterion};
pub use families::{FAMILIES, Family, FamilyTable};

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use sqlx::PgPool;

use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::instances::own_instance::OwnInstance;
use crate::making::Asking;
use crate::notices::respond;
use crate::ongoing::TaskTurn;
use crate::sessions::LoggedInAccount;
use crate::stages::{stage_id, stages_of};
use analysis::{Analysis, ConfirmedPrd, steps_done};
use answers::Answers;
pub use store::has_analysis;
use store::{CurrentAnalysis, current_analysis};

/// TRD 의 주소.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/instances/{id}/trd", get(read))
        .route("/instances/{id}/trd/analyses", post(start))
}

/// TRD 단계의 화면이 읽는 것.
#[derive(Serialize)]
struct OpenedTrd {
    /// PRD 가 확정돼 있어 분석할 수 있는가. 이미 분석하는 중인지는 보지 않는다.
    can_analyze: bool,
    /// 지금 분석하는 중인가.
    analyzing: bool,
    /// 지금의 분석. 분석한 적이 없으면 없다.
    analysis: Option<CurrentAnalysis>,
}

/// 지금의 분석과, 분석하는 중인지를 돌려준다.
async fn read(
    OwnInstance(instance): OwnInstance,
    State(AppState { pool, ongoing, .. }): State<AppState>,
) -> Result<Json<OpenedTrd>, ApiError> {
    let trd_id = trd_stage_id(&pool, instance.id).await?;
    // 하는 중인지를 먼저 본다. 거꾸로 하면 그사이 끝난 분석을 놓친다.
    let analyzing = ongoing.running().contains(&trd_id);
    let can_analyze = is_prd_confirmed(&pool, instance.id).await?;
    let mut connection = pool.acquire().await?;
    let analysis = current_analysis(&mut connection, instance.id, can_analyze).await?;
    Ok(Json(OpenedTrd {
        can_analyze,
        analyzing,
        analysis,
    }))
}

/// 이 인스턴스의 PRD 가 확정돼 있는가.
async fn is_prd_confirmed(pool: &PgPool, instance_id: i64) -> Result<bool, ApiError> {
    let stages = stages_of(pool, &[instance_id]).await?;
    Ok(stages[&instance_id].is_confirmed(Stage::Prd))
}

/// 확정한 PRD 를 이 답들로 분석하며 진행을 알린다. 받는 쪽이 끊어도 끝까지 분석한다.
async fn start(
    account: LoggedInAccount,
    OwnInstance(instance): OwnInstance,
    State(state): State<AppState>,
    answers: Result<Json<Answers>, JsonRejection>,
) -> Result<Response, ApiError> {
    let answers = checked_answers(answers)?;
    let prd = ConfirmedPrd::read(&state.pool, instance.id).await?;
    let turn = take_turn(&state, instance.id).await?;
    let notices = turn.notices();
    let analysis = Analysis {
        pool: state.pool,
        instance_id: instance.id,
        asking: Asking::new(state.ai, account.id),
        prd,
        answers,
    };
    tokio::spawn(analysis.run(turn));
    Ok(respond(notices))
}

/// 이 인스턴스에서 분석할 차례를 잡는다. 이미 분석하는 중이면 거절한다.
async fn take_turn(state: &AppState, instance_id: i64) -> Result<TaskTurn, ApiError> {
    let trd_id = trd_stage_id(&state.pool, instance_id).await?;
    let turn = state.ongoing.start(trd_id, "analysis", steps_done(0));
    turn.ok_or(ApiError::Busy)
}

/// 보낸 답을 읽는다. 읽지 못하는 것은 보기에 없는 답이다.
fn checked_answers(sent: Result<Json<Answers>, JsonRejection>) -> Result<Answers, ApiError> {
    let Json(answers) = sent.map_err(|_| ApiError::UnknownAnswer)?;
    answers.checked()
}

/// 이 인스턴스의 TRD 단계의 번호. 하는 중인 분석을 이 번호로 찾는다.
async fn trd_stage_id(pool: &PgPool, instance_id: i64) -> Result<i64, ApiError> {
    stage_id(&mut *pool.acquire().await?, instance_id, Stage::Trd).await
}
