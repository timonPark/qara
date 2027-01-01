use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

/// 지금 결과물을 만들고 있는 단계들. 저장하지 않으므로 서버를 끄면 함께 사라진다.
#[derive(Clone, Default)]
pub struct MakingStages(Arc<Mutex<HashSet<i64>>>);

/// 한 단계에서 만들고 있다는 표. 버리면 그 단계에서 다시 만들 수 있다.
pub struct MakingTurn {
    stages: MakingStages,
    stage_id: i64,
}

impl MakingStages {
    /// 이 단계에서 만들기를 시작한다. 이미 만드는 중이면 `None` 이다.
    pub fn start(&self, stage_id: i64) -> Option<MakingTurn> {
        let started = self.change(|stages| stages.insert(stage_id));
        started.then(|| MakingTurn {
            stages: self.clone(),
            stage_id,
        })
    }

    /// 만들고 있는 단계들을 바꾼다. 번호를 넣고 빼는 것뿐이라, 잠금을 쥔 채 죽은 작업이 있어도 이어 쓴다.
    fn change(&self, change: impl FnOnce(&mut HashSet<i64>) -> bool) -> bool {
        change(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Drop for MakingTurn {
    fn drop(&mut self) {
        self.stages.change(|stages| stages.remove(&self.stage_id));
    }
}
