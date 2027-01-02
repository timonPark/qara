//! 앱 하나의 여섯 단계를 묶은 인스턴스. 계정마다 따로다.
mod new_instance;
pub mod own_instance;
mod store;

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use sqlx::PgPool;

use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::conversation::{Speaker, leave_message};
use crate::sessions::LoggedInAccount;
use crate::stages::{
    CurrentStage, NotConfirmed, OpenedStage, OwnStage, Stages, begin_change, confirm_stage,
    create_stages, stage_id, stages_of,
};
use new_instance::NewInstance;
use own_instance::OwnInstance;
use store::{Instance, insert_instance, instances_of};

/// 인스턴스의 주소.
pub fn routes() -> Router<AppState> {
    // 첫 말의 길이를 막지 않는다. Axum 은 정하지 않으면 2MB 가 넘는 본문을 거절한다.
    Router::new()
        .route("/instances", get(list).post(create))
        .route("/instances/{id}", get(open))
        .route("/instances/{id}/stages/{kind}/confirm", post(confirm))
        .layer(DefaultBodyLimit::disable())
}

/// 인스턴스와 여섯 단계, 첫 말을 함께 만든다. 하나라도 만들지 못하면 아무것도 남지 않는다.
async fn create(
    account: LoggedInAccount,
    State(pool): State<PgPool>,
    body: Result<Json<NewInstance>, JsonRejection>,
) -> Result<(StatusCode, Json<Instance>), ApiError> {
    let Json(new) = body?;
    let (name, first_message) = (new.name()?, new.first_message()?);
    let mut transaction = pool.begin().await?;
    let instance = insert_instance(&mut transaction, account.id, name).await?;
    create_stages(&mut transaction, instance.id).await?;
    let problem = stage_id(&mut transaction, instance.id, Stage::Problem).await?;
    leave_message(&mut transaction, problem, Speaker::Person, first_message).await?;
    transaction.commit().await?;
    Ok((StatusCode::CREATED, Json(instance)))
}

/// 목록의 한 줄.
#[derive(Serialize)]
struct ListedInstance {
    #[serde(flatten)]
    instance: Instance,
    /// 진행 단계. 여섯 단계를 모두 확정했으면 없다.
    current: Option<CurrentStage>,
}

/// 내 인스턴스를 만든 시각이 늦은 것부터 알린다.
async fn list(
    account: LoggedInAccount,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<ListedInstance>>, ApiError> {
    let instances = instances_of(&pool, account.id).await?;
    let ids: Vec<i64> = instances.iter().map(|instance| instance.id).collect();
    let stages = stages_of(&pool, &ids).await?;
    let lines = instances.into_iter().map(|instance| ListedInstance {
        current: stages.get(&instance.id).and_then(Stages::current),
        instance,
    });
    Ok(Json(lines.collect()))
}

/// 인스턴스 하나와 그 여섯 단계.
#[derive(Serialize)]
struct OpenedInstance {
    #[serde(flatten)]
    line: ListedInstance,
    stages: Vec<OpenedStage>,
}

impl OpenedInstance {
    /// 이 인스턴스의 여섯 단계를 읽는다.
    async fn read(state: &AppState, instance: Instance) -> Result<Self, ApiError> {
        // 상태보다 먼저 본다. 거꾸로 하면 그사이 끝난 만들기를, 끝났는데도 옛 상태로 알린다.
        let making = state.ongoing.running();
        let stages = stages_of(&state.pool, &[instance.id])
            .await?
            .remove(&instance.id);
        let stages = stages.ok_or(ApiError::Internal)?;
        let current = stages.current();
        let line = ListedInstance { instance, current };
        let stages = stages.with_making(&making);
        Ok(Self { line, stages })
    }
}

/// 내 인스턴스 하나를 단계의 상태와 함께 알린다.
async fn open(
    OwnInstance(instance): OwnInstance,
    State(state): State<AppState>,
) -> Result<Json<OpenedInstance>, ApiError> {
    Ok(Json(OpenedInstance::read(&state, instance).await?))
}

/// 내 인스턴스의 단계 하나를 확정하고, 바뀐 인스턴스를 알린다.
async fn confirm(
    stage: OwnStage,
    OwnInstance(instance): OwnInstance,
    State(state): State<AppState>,
) -> Result<Json<OpenedInstance>, NotConfirmed> {
    let mut transaction = begin_change(&state.pool, stage.instance_id).await?;
    confirm_stage(&mut transaction, &stage).await?;
    transaction.commit().await?;
    Ok(Json(OpenedInstance::read(&state, instance).await?))
}
