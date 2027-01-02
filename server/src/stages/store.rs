use std::collections::HashMap;

use sqlx::{PgConnection, PgPool, Postgres, Transaction};

use super::changed::StageChange;
use super::status::{SavedStage, Stages};
use crate::ai::Stage;
use crate::api_error::ApiError;

/// 이 인스턴스의 여섯 단계를 만든다. 모두 확정하지 않은 단계다.
pub async fn create_stages(
    transaction: &mut Transaction<'_, Postgres>,
    instance_id: i64,
) -> Result<(), ApiError> {
    for kind in Stage::ALL {
        let insert = sqlx::query("INSERT INTO stages (instance_id, kind) VALUES ($1, $2)");
        let insert = insert.bind(instance_id).bind(kind);
        insert.execute(&mut **transaction).await?;
    }
    Ok(())
}

/// 이 인스턴스에서 이 종류인 단계의 번호.
pub async fn stage_id(
    connection: &mut PgConnection,
    instance_id: i64,
    kind: Stage,
) -> Result<i64, ApiError> {
    let select = sqlx::query_scalar("SELECT id FROM stages WHERE instance_id = $1 AND kind = $2");
    let select = select.bind(instance_id).bind(kind);
    Ok(select.fetch_one(connection).await?)
}

/// 이 인스턴스들의 단계. 인스턴스 번호로 찾는다.
pub async fn stages_of(
    pool: &PgPool,
    instance_ids: &[i64],
) -> Result<HashMap<i64, Stages>, ApiError> {
    let select = "SELECT id, instance_id, kind, confirmed_at, needs_recheck, recheck_reason
                  FROM stages WHERE instance_id = ANY($1)";
    let saved: Vec<SavedStage> = sqlx::query_as(select)
        .bind(instance_ids)
        .fetch_all(pool)
        .await?;
    Ok(group_by_instance(saved))
}

/// 이 인스턴스의 단계나 대화를 바꿀 트랜잭션을 시작한다. 끝날 때까지 다른 요청은 여섯 단계를 바꾸지 못하고 기다린다.
/// 늘 여섯 단계를 먼저 붙들어, 동시에 바꾸는 요청끼리 서로 기다리지 않는다. 그래서 바꾸는 쪽은 `pool.begin` 이 아니라 이것으로 시작한다.
/// AI 의 답처럼 오래 걸리는 것을 기다리는 동안에는 열어 두지 않는다.
pub async fn begin_change(
    pool: &PgPool,
    instance_id: i64,
) -> Result<Transaction<'static, Postgres>, ApiError> {
    let mut transaction = pool.begin().await?;
    hold_stages(&mut transaction, instance_id).await?;
    Ok(transaction)
}

/// 이 인스턴스의 여섯 단계. 트랜잭션이 끝날 때까지 다른 요청이 바꾸지 못하게 붙든다.
/// 이미 `begin_change` 로 붙든 트랜잭션에서 다시 불러도 된다.
pub async fn hold_stages(
    connection: &mut PgConnection,
    instance_id: i64,
) -> Result<Stages, ApiError> {
    let select = "SELECT id, instance_id, kind, confirmed_at, needs_recheck, recheck_reason
                  FROM stages WHERE instance_id = $1 ORDER BY id FOR UPDATE";
    let select = sqlx::query_as(select).bind(instance_id);
    let saved: Vec<SavedStage> = select.fetch_all(connection).await?;
    Ok(Stages::from(saved))
}

/// 이 단계들에 다시 확인을 표시하고, 어느 단계의 무엇이 바뀌어서인지 남긴다. 이미 있던 이유는 덮어쓴다.
pub async fn mark_recheck(
    connection: &mut PgConnection,
    change: StageChange,
    kinds: &[Stage],
) -> Result<(), ApiError> {
    let update = "UPDATE stages SET needs_recheck = true, recheck_reason = concat($3, ':', $4)
                  WHERE instance_id = $1 AND kind = $2";
    for kind in kinds {
        let update = sqlx::query(update).bind(change.instance_id).bind(kind);
        let update = update.bind(change.kind).bind(change.what);
        update.execute(&mut *connection).await?;
    }
    Ok(())
}

/// 내용이 바뀐 단계의 확정을 푼다. 그 단계의 다시 확인은 그대로 둔다.
pub async fn take_back_confirmation(
    connection: &mut PgConnection,
    change: StageChange,
) -> Result<(), ApiError> {
    let update = "UPDATE stages SET confirmed_at = NULL WHERE instance_id = $1 AND kind = $2";
    let update = sqlx::query(update).bind(change.instance_id);
    update.bind(change.kind).execute(connection).await?;
    Ok(())
}

/// 앞 단계 `from` 에 표시된 다시 확인을 이유까지 `to` 단계에도 표시한다. `from` 에 표시가 없으면 아무것도 바꾸지 않는다.
/// `to` 의 결과물을 만드는 사이에 `from` 에 표시됐으면, 그때 `to` 는 비어 있어 함께 표시되지 않았다.
/// 그 결과물의 저장과 함께, `begin_change` 로 시작한 트랜잭션 안에서 한다.
pub async fn pass_recheck(
    connection: &mut PgConnection,
    instance_id: i64,
    from: Stage,
    to: Stage,
) -> Result<(), ApiError> {
    let update = "UPDATE stages SET needs_recheck = true, recheck_reason = earlier.recheck_reason
                  FROM stages AS earlier
                  WHERE stages.instance_id = $1 AND stages.kind = $3
                    AND earlier.instance_id = $1 AND earlier.kind = $2 AND earlier.needs_recheck";
    let update = sqlx::query(update).bind(instance_id).bind(from).bind(to);
    update.execute(connection).await?;
    Ok(())
}

/// 이 단계의 다시 확인을 지운다. 확정은 그대로 둔다. 결과물을 바뀐 앞 단계의 내용으로 다시 만든 단계가 부른다.
/// 그 저장과 함께 되거나 함께 되지 않게, 부르는 쪽이 `begin_change` 로 시작한 트랜잭션 안에서 한다.
pub async fn clear_recheck(
    connection: &mut PgConnection,
    instance_id: i64,
    kind: Stage,
) -> Result<(), ApiError> {
    hold_stages(connection, instance_id).await?;
    let update = "UPDATE stages SET needs_recheck = false, recheck_reason = NULL
                  WHERE instance_id = $1 AND kind = $2";
    let update = sqlx::query(update).bind(instance_id).bind(kind);
    update.execute(connection).await?;
    Ok(())
}

/// 인스턴스마다 나누고, 단계의 순서대로 놓는다.
fn group_by_instance(saved: Vec<SavedStage>) -> HashMap<i64, Stages> {
    let mut groups: HashMap<i64, Vec<SavedStage>> = HashMap::new();
    for stage in saved {
        groups.entry(stage.instance_id).or_default().push(stage);
    }
    let in_order = |(id, stages): (i64, Vec<SavedStage>)| (id, Stages::from(stages));
    groups.into_iter().map(in_order).collect()
}
