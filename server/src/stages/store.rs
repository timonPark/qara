use std::collections::HashMap;

use sqlx::{PgConnection, PgPool, Postgres, Transaction};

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
    let select = "SELECT instance_id, kind, confirmed_at, needs_recheck, recheck_reason
                  FROM stages WHERE instance_id = ANY($1)";
    let saved: Vec<SavedStage> = sqlx::query_as(select)
        .bind(instance_ids)
        .fetch_all(pool)
        .await?;
    Ok(group_by_instance(saved))
}

/// 이 인스턴스의 여섯 단계. 트랜잭션이 끝날 때까지 다른 요청이 바꾸지 못하게 붙든다.
pub async fn hold_stages(
    connection: &mut PgConnection,
    instance_id: i64,
) -> Result<Stages, ApiError> {
    let select = "SELECT instance_id, kind, confirmed_at, needs_recheck, recheck_reason
                  FROM stages WHERE instance_id = $1 ORDER BY id FOR UPDATE";
    let select = sqlx::query_as(select).bind(instance_id);
    let saved: Vec<SavedStage> = select.fetch_all(connection).await?;
    Ok(Stages::from(saved))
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
