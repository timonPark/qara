//! AI 가 한 제안과, 사람이 확인해 기록한 합의.
mod change;
mod proposals;
mod sentence;
mod store;

use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::routing::{get, patch};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

pub use proposals::{Heard, PROPOSAL_MARK};
pub use store::{Agreement, AgreementState, EarlierAgreement, Origin, StageAgreements};

use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::conversation::answer_text;
use crate::instances::own_instance::OwnInstance;
use crate::stages::OwnStage;
use change::Change;
use sentence::Sentence;
use store::{hold, record, save};

/// 합의의 주소.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/instances/{id}/stages/{kind}/agreements",
            get(list).post(agree),
        )
        .route("/instances/{id}/agreements/{agreement_id}", patch(change))
}

/// 합의가 생기는 단계인지 본다. 나머지 단계의 대화는 피드백이라 합의를 만들지 않는다.
fn require_agreements(kind: Stage) -> Result<(), ApiError> {
    match kind {
        Stage::Problem | Stage::Definition | Stage::Prototype => Ok(()),
        Stage::Prd | Stage::Trd | Stage::Design => Err(ApiError::StageWithoutAgreements),
    }
}

/// 이 단계의 합의를 기록한 순서대로 알린다. 버린 것도 들어 있다.
async fn list(
    stage: OwnStage,
    State(pool): State<PgPool>,
) -> Result<Json<StageAgreements>, ApiError> {
    require_agreements(stage.kind)?;
    Ok(Json(StageAgreements::read(&pool, stage.id).await?))
}

/// 합의를 바꾼 답.
#[derive(Serialize)]
struct Changed {
    agreement: Agreement,
}

/// 내가 고른 제안을 합의로 기록한다. 문장은 화면이 보내지 않고, 저장된 AI 의 말에서 꺼낸다.
async fn agree(
    stage: OwnStage,
    State(pool): State<PgPool>,
    picked: Result<Json<Origin>, JsonRejection>,
) -> Result<Json<Changed>, ApiError> {
    require_agreements(stage.kind)?;
    let Json(origin) = picked?;
    let mut transaction = pool.begin().await?;
    let proposal = proposal_at(&mut transaction, stage.id, origin).await?;
    let agreement = record(&mut transaction, stage.id, origin, &proposal).await?;
    transaction.commit().await?;
    Ok(Json(Changed { agreement }))
}

/// 이 단계의 AI 의 말에 든 제안의 문장. 그런 말이나 그런 번호가 없으면 "없음"이다.
async fn proposal_at(
    connection: &mut PgConnection,
    stage_id: i64,
    Origin {
        message_id,
        proposal_no,
    }: Origin,
) -> Result<Sentence, ApiError> {
    let answer = answer_text(connection, stage_id, message_id).await?;
    let proposals = Heard::from_answer(&answer.ok_or(ApiError::NotFound)?).proposals;
    let numbered = (1..).zip(proposals);
    let mut found = numbered.filter(|(no, _)| *no == proposal_no);
    found.next().map(|(_, text)| text).ok_or(ApiError::NotFound)
}

/// 주소에서 읽는 합의 번호.
#[derive(Deserialize)]
struct AgreementPath {
    agreement_id: i64,
}

/// 내 인스턴스의 합의 하나를 바꾼다. 달라지는 것이 없으면 저장하지 않고, 바뀐 시각도 그대로다.
async fn change(
    OwnInstance(instance): OwnInstance,
    path: Result<Path<AgreementPath>, PathRejection>,
    State(pool): State<PgPool>,
    change: Result<Json<Change>, JsonRejection>,
) -> Result<Json<Changed>, ApiError> {
    let Path(AgreementPath { agreement_id }) = path.map_err(|_| ApiError::NotFound)?;
    let Json(change) = change?;
    let mut transaction = pool.begin().await?;
    let before = hold(&mut transaction, instance.id, agreement_id).await?;
    let after = change.apply_to(&before)?;
    let agreement = if after == before {
        before
    } else {
        save(&mut transaction, &after).await?
    };
    transaction.commit().await?;
    Ok(Json(Changed { agreement }))
}
