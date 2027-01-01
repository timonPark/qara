use sqlx::PgPool;

use crate::agreements::{EarlierAgreement, StageAgreements};
use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::stages::OwnStage;

/// 결과물을 만들 재료. 만들 때마다 그때의 것을 다시 읽는다.
pub struct Materials {
    pub instance_name: String,
    /// 앞 단계들의 합의. 버린 것은 없다.
    pub earlier: Vec<EarlierAgreement>,
    /// 이 단계의 합의와 버린 합의.
    pub agreements: StageAgreements,
}

impl Materials {
    /// 이 단계의 결과물을 만들 재료를 읽는다.
    pub async fn read(pool: &PgPool, stage: &OwnStage) -> Result<Self, ApiError> {
        Ok(Self {
            instance_name: stage.instance_name.clone(),
            earlier: EarlierAgreement::read(pool, stage.instance_id, stage.kind).await?,
            agreements: StageAgreements::read(pool, stage.id).await?,
        })
    }
}

/// 두 번 읽은 앞 단계들의 합의에서 달라진 단계. 여럿이면 가장 뒤의 것이다.
pub fn changed_stage(before: &[EarlierAgreement], now: &[EarlierAgreement]) -> Option<Stage> {
    Stage::ALL.into_iter().rev().find(|kind| {
        let is_here = |one: &&EarlierAgreement| one.kind == *kind;
        before.iter().filter(is_here).ne(now.iter().filter(is_here))
    })
}
