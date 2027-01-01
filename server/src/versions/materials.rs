use sqlx::{PgConnection, PgPool};

use super::store::{Version, version_of, versions_of};
use crate::agreements::{EarlierAgreement, StageAgreements};
use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::stages::{ChangedContent, OwnStage, Stages, begin_change, hold_stages, stage_id};

/// 결과물을 만들 재료. 만들 때마다 그때의 것을 다시 읽는다.
pub struct Materials {
    pub instance_name: String,
    pub earlier: Earlier,
    /// 이 단계의 합의와 버린 합의.
    pub agreements: StageAgreements,
    /// 이미 있는 버전에 이어 만들 때, 그 버전과 피드백. 첫 버전이면 없다.
    pub revision: Option<Revision>,
}

/// 이미 있는 버전에 이어 새 버전을 만드는 일.
pub struct Revision {
    pub latest: Version,
    /// 이미 버전이 된 피드백. 받은 순서대로다.
    pub applied: Vec<String>,
    /// 이번에 반영할 피드백. 없으면 지금의 앞 단계 내용으로 다시 만든다.
    pub feedback: Option<String>,
}

impl Materials {
    /// 이 단계의 결과물을 만들 재료를 읽는다.
    /// 읽는 사이에 바뀌어 서로 맞지 않는 재료가 되지 않게, 단계를 붙든 채 읽는다.
    pub async fn read(
        pool: &PgPool,
        stage: &OwnStage,
        revision: Option<Revision>,
    ) -> Result<Self, ApiError> {
        let mut held = begin_change(pool, stage.instance_id).await?;
        let materials = Self {
            instance_name: stage.instance_name.clone(),
            earlier: Earlier::read(&mut held, stage.instance_id, stage.kind).await?,
            agreements: StageAgreements::read(&mut *held, stage.id).await?,
            revision,
        };
        held.commit().await?;
        Ok(materials)
    }

    /// 이번에 반영할 피드백. 앞 단계의 내용으로 만들면 없다.
    pub fn feedback(&self) -> Option<&str> {
        let revision = self.revision.as_ref();
        revision.and_then(|revision| revision.feedback.as_deref())
    }

    /// 버전이 이미 있는데 피드백 없이, 앞 단계의 내용으로 다시 만드는가.
    pub fn is_remake(&self) -> bool {
        self.revision.is_some() && self.feedback().is_none()
    }

    /// 이 내용이 지금의 최신 버전과 글자 하나까지 같은가.
    pub fn is_latest(&self, body: &str) -> bool {
        let revision = self.revision.as_ref();
        revision.is_some_and(|revision| revision.latest.body == body)
    }
}

/// 결과물의 바탕이 되는 앞 단계들의 내용.
pub struct Earlier {
    /// 여섯 단계의 상태.
    pub stages: Stages,
    /// 합의. 버린 것은 없다.
    pub agreed: Vec<EarlierAgreement>,
    pub discarded: Vec<EarlierAgreement>,
    /// 프로토타입 단계가 앞 단계이고 버전이 있을 때만 있다.
    pub prototype: Option<LatestPrototype>,
}

impl Earlier {
    /// 이 단계보다 앞선 단계들의 내용을 읽는다. 부르는 쪽이 `begin_change` 로 시작한 트랜잭션 안에서 한다.
    pub async fn read(
        connection: &mut PgConnection,
        instance_id: i64,
        before: Stage,
    ) -> Result<Self, ApiError> {
        Ok(Self {
            stages: hold_stages(connection, instance_id).await?,
            agreed: EarlierAgreement::read(&mut *connection, instance_id, before).await?,
            discarded: EarlierAgreement::read_discarded(&mut *connection, instance_id, before)
                .await?,
            prototype: LatestPrototype::read(connection, instance_id, before).await?,
        })
    }

    /// 이것을 읽은 뒤에 어느 단계의 무엇이 바뀌었는가. 여럿이면 가장 뒤의 단계다.
    pub fn changed_until(&self, now: &Self) -> Option<(Stage, ChangedContent)> {
        if self.prototype_number() != now.prototype_number() {
            return Some((Stage::Prototype, ChangedContent::Version));
        }
        let agreed = last_changed(&self.agreed, &now.agreed);
        let discarded = last_changed(&self.discarded, &now.discarded);
        let kind = agreed.max(discarded)?;
        Some((kind, ChangedContent::Agreement))
    }

    /// 프로토타입의 최신 버전의 번호. 버전의 내용은 바뀌지 않으므로 번호만 견주면 된다.
    fn prototype_number(&self) -> Option<i32> {
        self.prototype.as_ref().map(|latest| latest.number)
    }
}

/// 두 번 읽은 앞 단계들의 합의에서 달라진 단계. 여럿이면 가장 뒤의 것이다.
fn last_changed(before: &[EarlierAgreement], now: &[EarlierAgreement]) -> Option<Stage> {
    Stage::ALL.into_iter().rev().find(|kind| {
        let is_here = |one: &&EarlierAgreement| one.kind == *kind;
        before.iter().filter(is_here).ne(now.iter().filter(is_here))
    })
}

/// 프로토타입의 가장 최신 버전과, 거기까지 오며 받은 피드백.
pub struct LatestPrototype {
    pub number: i32,
    /// HTML 전체.
    pub body: String,
    /// 받은 순서대로다.
    pub feedback: Vec<String>,
}

impl LatestPrototype {
    /// 프로토타입이 이 단계보다 앞선 단계일 때 읽는다.
    async fn read(
        connection: &mut PgConnection,
        instance_id: i64,
        before: Stage,
    ) -> Result<Option<Self>, ApiError> {
        if before <= Stage::Prototype {
            return Ok(None);
        }
        let stage_id = stage_id(connection, instance_id, Stage::Prototype).await?;
        let versions = versions_of(&mut *connection, stage_id).await?;
        let Some(number) = versions.last().map(|last| last.number) else {
            return Ok(None);
        };
        let latest = version_of(connection, stage_id, number).await?;
        let feedback = versions.into_iter().filter_map(|one| one.feedback);
        Ok(latest.map(|version| Self::new(version, feedback.collect())))
    }

    /// 버전의 내용과, 거기까지 받은 피드백을 묶는다.
    fn new(Version { number, body, .. }: Version, feedback: Vec<String>) -> Self {
        Self {
            number,
            body,
            feedback,
        }
    }
}
