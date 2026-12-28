use sqlx::PgConnection;

use super::content::has_agreement;
use super::not_confirmed::Refusal;
use super::own_stage::OwnStage;
use crate::ai::Stage;
use crate::api_error::ApiError;

/// 버리지 않은 합의가 하나 이상 있으면 확정할 수 있는 단계인가. 합의가 모두 없어지면 확정도 풀린다.
pub fn confirms_by_agreements(kind: Stage) -> bool {
    matches!(kind, Stage::Problem | Stage::Definition)
}

/// 이 단계의 내용이 확정할 수 있는 조건을 채우지 못한 이유. 채웠으면 없다.
/// 단계를 만드는 이슈가 자기 단계의 조건을 넣는다.
pub async fn unmet_condition(
    connection: &mut PgConnection,
    stage: &OwnStage,
) -> Result<Option<Refusal>, ApiError> {
    if confirms_by_agreements(stage.kind) {
        missing_agreement(connection, stage.id).await
    } else {
        Ok(Some(Refusal::NotReady))
    }
}

/// 버리지 않은 합의가 하나도 없으면 거절한다.
async fn missing_agreement(
    connection: &mut PgConnection,
    stage_id: i64,
) -> Result<Option<Refusal>, ApiError> {
    let has_agreement = has_agreement(connection, stage_id).await?;
    Ok((!has_agreement).then_some(Refusal::NotReady))
}
