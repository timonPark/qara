use sqlx::PgConnection;

use super::not_confirmed::{NotConfirmed, Refusal};
use super::own_stage::OwnStage;
use super::readiness::unmet_condition;
use super::store::hold_stages;

/// 이 단계를 확정한다. 다시 확인이 표시돼 있었으면 지운다. 이미 확정한 단계면 아무것도 바꾸지 않는다.
/// 다른 저장과 함께 되거나 함께 되지 않게, 부르는 쪽이 `begin_change` 로 시작한 트랜잭션 안에서 한다.
pub async fn confirm_stage(
    connection: &mut PgConnection,
    stage: &OwnStage,
) -> Result<(), NotConfirmed> {
    let stages = hold_stages(connection, stage.instance_id).await?;
    if stages.is_confirmed(stage.kind) {
        return Ok(());
    }
    if !stages.earlier_are_confirmed(stage.kind) {
        return Err(NotConfirmed::Refused(Refusal::EarlierNotConfirmed));
    }
    if let Some(reason) = unmet_condition(connection, stage).await? {
        return Err(NotConfirmed::Refused(reason));
    }
    let update = "UPDATE stages SET confirmed_at = now(), needs_recheck = false,
                      recheck_reason = NULL WHERE id = $1";
    let update = sqlx::query(update).bind(stage.id);
    update.execute(connection).await?;
    Ok(())
}
