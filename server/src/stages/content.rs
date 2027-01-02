use sqlx::PgConnection;

use super::store::stage_id;
use crate::agreements::StageAgreements;
use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::trd::has_analysis;
use crate::versions::has_version;

/// 이 인스턴스에서 내용이 있는 단계들. 확정하지 않았어도 들어 있다.
pub async fn stages_with_content(
    connection: &mut PgConnection,
    instance_id: i64,
) -> Result<Vec<Stage>, ApiError> {
    let mut found = Vec::new();
    for kind in Stage::ALL {
        if has_content(connection, instance_id, kind).await? {
            found.push(kind);
        }
    }
    Ok(found)
}

/// 이 단계에 내용이 있는가. 단계를 만드는 이슈가 자기 단계의 것을 넣는다.
async fn has_content(
    connection: &mut PgConnection,
    instance_id: i64,
    kind: Stage,
) -> Result<bool, ApiError> {
    let stage_id = stage_id(connection, instance_id, kind).await?;
    match kind {
        Stage::Problem | Stage::Definition => has_agreement(connection, stage_id).await,
        Stage::Prototype => {
            Ok(has_agreement(connection, stage_id).await?
                || has_version(connection, stage_id).await?)
        }
        Stage::Prd => has_version(connection, stage_id).await,
        Stage::Trd => has_analysis(connection, instance_id).await,
        Stage::Design => Ok(false),
    }
}

/// 버리지 않은 합의가 하나라도 있는가.
pub async fn has_agreement(connection: &mut PgConnection, stage_id: i64) -> Result<bool, ApiError> {
    let agreements = StageAgreements::read(connection, stage_id).await?;
    Ok(agreements.agreed().next().is_some())
}
