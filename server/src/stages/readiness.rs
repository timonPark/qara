use sqlx::PgConnection;

use super::not_confirmed::Refusal;
use super::own_stage::OwnStage;
use crate::agreements::StageAgreements;
use crate::ai::Stage;
use crate::api_error::ApiError;

/// 이 단계의 내용이 확정할 수 있는 조건을 채우지 못한 이유. 채웠으면 없다.
/// 단계를 만드는 이슈가 자기 단계의 조건을 넣는다.
pub async fn unmet_condition(
    connection: &mut PgConnection,
    stage: &OwnStage,
) -> Result<Option<Refusal>, ApiError> {
    match stage.kind {
        Stage::Problem | Stage::Definition => missing_agreement(connection, stage.id).await,
        Stage::Prototype | Stage::Prd | Stage::Trd | Stage::Design => Ok(Some(Refusal::NotReady)),
    }
}

/// 버리지 않은 합의가 하나도 없으면 거절한다.
async fn missing_agreement(
    connection: &mut PgConnection,
    stage_id: i64,
) -> Result<Option<Refusal>, ApiError> {
    let agreements = StageAgreements::read(connection, stage_id).await?;
    let has_agreement = agreements.agreed().next().is_some();
    Ok((!has_agreement).then_some(Refusal::NotReady))
}
