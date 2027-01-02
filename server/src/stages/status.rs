use std::collections::HashSet;

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::ai::Stage;

/// 단계의 상태. 저장하지 않고 여기서만 계산한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StageState {
    Confirmed,
    /// 진행 단계다. 진행 단계가 다시 확인이면 이 상태인 단계는 없다.
    InProgress,
    Recheck,
    Waiting,
}

/// 저장된 단계 한 줄.
#[derive(sqlx::FromRow)]
pub struct SavedStage {
    pub id: i64,
    pub instance_id: i64,
    pub kind: Stage,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub needs_recheck: bool,
    pub recheck_reason: Option<String>,
}

impl SavedStage {
    /// 이 단계의 상태. `current` 는 이 인스턴스의 진행 단계다.
    fn state(&self, current: Option<Stage>) -> StageState {
        if self.needs_recheck {
            StageState::Recheck
        } else if self.confirmed_at.is_some() {
            StageState::Confirmed
        } else if current == Some(self.kind) {
            StageState::InProgress
        } else {
            StageState::Waiting
        }
    }

    /// 상태를 더한다.
    fn with_state(self, current: Option<Stage>) -> StageStatus {
        StageStatus {
            id: self.id,
            state: self.state(current),
            kind: self.kind,
            confirmed_at: self.confirmed_at,
            needs_recheck: self.needs_recheck,
            recheck_reason: self.recheck_reason,
        }
    }
}

/// 상태를 계산한 단계 하나.
#[derive(Serialize)]
pub struct StageStatus {
    #[serde(skip)]
    id: i64,
    kind: Stage,
    state: StageState,
    confirmed_at: Option<DateTime<Utc>>,
    needs_recheck: bool,
    recheck_reason: Option<String>,
}

/// 진행 단계. 앞에서부터 보아 확정되지 않은 첫 단계다.
#[derive(Clone, Copy, Serialize)]
pub struct CurrentStage {
    kind: Stage,
    state: StageState,
}

/// 화면에 알리는 단계 하나.
#[derive(Serialize)]
pub struct OpenedStage {
    #[serde(flatten)]
    status: StageStatus,
    /// 지금 결과물을 만드는 중인가. 상태와는 따로다.
    making: bool,
}

/// 한 인스턴스의 여섯 단계. 순서대로다.
pub struct Stages(Vec<StageStatus>);

impl Stages {
    /// 진행 단계. 여섯 단계를 모두 확정했으면 없다.
    pub fn current(&self) -> Option<CurrentStage> {
        let not_confirmed = |stage: &&StageStatus| stage.state != StageState::Confirmed;
        self.0.iter().find(not_confirmed).map(|stage| CurrentStage {
            kind: stage.kind,
            state: stage.state,
        })
    }

    /// 만드는 중인지를 더한다. `making` 은 만드는 중인 단계들의 번호다.
    pub fn with_making(self, making: &HashSet<i64>) -> Vec<OpenedStage> {
        let stages = self.0.into_iter().map(|status| OpenedStage {
            making: making.contains(&status.id),
            status,
        });
        stages.collect()
    }

    /// 이 단계가 확정돼 있는가. 다시 확인이 표시된 단계는 확정한 것이 아니다.
    pub fn is_confirmed(&self, kind: Stage) -> bool {
        let mut found = self.0.iter().filter(|stage| stage.kind == kind);
        found.any(|stage| stage.state == StageState::Confirmed)
    }

    /// 이 단계에 다시 확인이 표시돼 있는가. 확정하기 전에 표시된 단계도 그렇다.
    pub fn needs_recheck(&self, kind: Stage) -> bool {
        let mut found = self.0.iter().filter(|stage| stage.kind == kind);
        found.any(|stage| stage.needs_recheck)
    }

    /// 이 단계보다 앞선 단계를 모두 확정했는가. 다시 확인이 표시된 단계는 확정한 것이 아니다.
    pub fn earlier_are_confirmed(&self, kind: Stage) -> bool {
        let mut earlier = self.0.iter().filter(|stage| stage.kind < kind);
        earlier.all(|stage| stage.state == StageState::Confirmed)
    }

    /// 이 단계를 확정한 적이 있고 풀리지 않았는가. 다시 확인이 표시된 단계도 그렇다.
    pub fn was_confirmed(&self, kind: Stage) -> bool {
        let mut found = self.0.iter().filter(|stage| stage.kind == kind);
        found.any(|stage| stage.confirmed_at.is_some())
    }

    /// 이 단계의 내용이 바뀌면 다시 확인을 표시할 뒤 단계들. 순서대로다.
    /// 확정했던 단계와, 확정하기 전이어도 이미 내용이 있는 단계다.
    pub fn to_recheck_after(&self, changed: Stage, with_content: &[Stage]) -> Vec<Stage> {
        let later = self.0.iter().filter(|stage| stage.kind > changed);
        let to_mark = later
            .filter(|stage| stage.confirmed_at.is_some() || with_content.contains(&stage.kind));
        to_mark.map(|stage| stage.kind).collect()
    }
}

impl From<Vec<SavedStage>> for Stages {
    /// 단계의 순서대로 놓고 상태를 계산한다.
    fn from(mut saved: Vec<SavedStage>) -> Self {
        saved.sort_by_key(|stage| stage.kind);
        let not_confirmed = |stage: &&SavedStage| stage.state(None) != StageState::Confirmed;
        let current = saved.iter().find(not_confirmed);
        let current = current.map(|stage| stage.kind);
        let stages = saved.into_iter().map(|stage| stage.with_state(current));
        Self(stages.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::{SavedStage, Stages};
    use crate::ai::Stage;

    /// 문제인식과 TRD 만 확정한 인스턴스.
    fn stages() -> Stages {
        let saved = Stage::ALL.map(|kind| SavedStage {
            id: 1,
            instance_id: 1,
            kind,
            confirmed_at: matches!(kind, Stage::Problem | Stage::Trd).then(chrono::Utc::now),
            needs_recheck: false,
            recheck_reason: None,
        });
        Stages::from(Vec::from(saved))
    }

    #[test]
    fn a_stage_that_is_not_confirmed_is_marked_only_when_it_has_content() {
        let marked =
            |with_content: &[Stage]| stages().to_recheck_after(Stage::Problem, with_content);

        assert_eq!(marked(&[]), [Stage::Trd]);
        assert_eq!(marked(&[Stage::Prd]), [Stage::Prd, Stage::Trd]);
    }
}
