use serde::Serialize;
use sqlx::PgConnection;

use super::content::stages_with_content;
use super::status::Stages;
use super::store::{hold_stages, mark_recheck, take_back_confirmation};
use crate::ai::Stage;
use crate::api_error::ApiError;

/// 단계의 내용 가운데 바뀐 것.
#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum ChangedContent {
    /// 합의.
    Agreement,
    /// 프로토타입이나 PRD 의 버전.
    Version,
    /// TRD 나 디자인에서 고른 안.
    Option,
}

/// 어느 단계의 무엇이 바뀌었는가.
#[derive(Clone, Copy)]
pub struct StageChange {
    pub instance_id: i64,
    pub kind: Stage,
    pub what: ChangedContent,
    /// 이 단계의 확정도 푼다. 다시 확정해야 하는 변경인지는 부르는 쪽이 정한다.
    pub unconfirms: bool,
}

/// 단계의 내용이 바뀌어 달라진 것.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Aftermath {
    /// 바뀐 단계의 확정이 풀렸는가.
    pub unconfirmed: bool,
    /// 다시 확인을 표시한 단계들. 순서대로다.
    pub recheck: Vec<Stage>,
}

/// `made` 단계의 결과물을 앞 단계의 바뀌기 전 내용으로 만들었다고 알린다. 그 단계에 다시 확인을 표시하고 이유를 남긴다.
/// 바뀐 단계가 확정하지 않은 단계면 `stage_changed` 처럼 아무것도 바꾸지 않는다.
/// 만들기 시작할 때(`before`) 확정돼 있었으면, 그사이 마지막 합의를 버려 확정이 풀렸어도 표시한다.
/// 그 결과물의 저장과 함께, `begin_change` 로 시작한 트랜잭션 안에서 한다.
pub async fn made_before(
    connection: &mut PgConnection,
    change: StageChange,
    made: Stage,
    before: &Stages,
) -> Result<(), ApiError> {
    let now = hold_stages(connection, change.instance_id).await?;
    if before.was_confirmed(change.kind) || now.was_confirmed(change.kind) {
        mark_recheck(connection, change, &[made]).await?;
    }
    Ok(())
}

/// 확정한 단계의 내용이 바뀌었다고 알린다. 뒤 단계에 다시 확인을 표시하고 이유를 남긴다.
/// 확정하지 않은 단계면 아무것도 바꾸지 않는다.
/// 내용을 바꾸는 저장과 함께 되거나 함께 되지 않게, 부르는 쪽의 트랜잭션 안에서 한다.
/// 그 트랜잭션은 `begin_change` 로 시작한다.
pub async fn stage_changed(
    connection: &mut PgConnection,
    change: StageChange,
) -> Result<Aftermath, ApiError> {
    let stages = hold_stages(connection, change.instance_id).await?;
    if !stages.was_confirmed(change.kind) {
        return Ok(Aftermath::default());
    }
    if change.unconfirms {
        take_back_confirmation(connection, change).await?;
    }
    let with_content = stages_with_content(connection, change.instance_id).await?;
    let recheck = stages.to_recheck_after(change.kind, &with_content);
    mark_recheck(connection, change, &recheck).await?;
    let unconfirmed = change.unconfirms;
    Ok(Aftermath {
        unconfirmed,
        recheck,
    })
}
