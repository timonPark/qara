use sqlx::PgPool;

use super::store::Version;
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
    /// 피드백으로 고쳐 만들 때, 무엇을 어떻게 고치는가.
    pub revision: Option<Revision>,
}

/// 최신 버전을 피드백대로 고치는 일.
pub struct Revision {
    pub latest: Version,
    pub feedback: String,
}

impl Materials {
    /// 이 단계의 결과물을 만들 재료를 읽는다.
    pub async fn read(
        pool: &PgPool,
        stage: &OwnStage,
        revision: Option<Revision>,
    ) -> Result<Self, ApiError> {
        Ok(Self {
            instance_name: stage.instance_name.clone(),
            earlier: EarlierAgreement::read(pool, stage.instance_id, stage.kind).await?,
            agreements: StageAgreements::read(pool, stage.id).await?,
            revision,
        })
    }

    /// 이번에 반영할 피드백. 앞 단계의 내용으로 만들면 없다.
    pub fn feedback(&self) -> Option<&str> {
        let revision = self.revision.as_ref();
        revision.map(|revision| revision.feedback.as_str())
    }

    /// 이 내용이 고치려던 최신 버전과 글자 하나까지 같은가.
    pub fn is_latest(&self, body: &str) -> bool {
        let revision = self.revision.as_ref();
        revision.is_some_and(|revision| revision.latest.body == body)
    }
}

/// 두 번 읽은 앞 단계들의 합의에서 달라진 단계. 여럿이면 가장 뒤의 것이다.
pub fn changed_stage(before: &[EarlierAgreement], now: &[EarlierAgreement]) -> Option<Stage> {
    Stage::ALL.into_iter().rev().find(|kind| {
        let is_here = |one: &&EarlierAgreement| one.kind == *kind;
        before.iter().filter(is_here).ne(now.iter().filter(is_here))
    })
}
