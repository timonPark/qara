use serde_json::json;
use sqlx::{PgConnection, PgPool};

use super::answers::Answers;
use super::checking::Problem;
use super::composition::TrdOption;
use super::prompt::{again_prompt, options_prompt};
use super::reading::read_options;
use super::store::{NewAnalysis, insert_analysis};
use crate::ai::Stage;
use crate::api_error::ApiError;
use crate::making::Asking;
use crate::notices::{Notice, Progress, TaskFailure};
use crate::ongoing::TaskTurn;
use crate::stages::{
    ChangedContent, StageChange, Stages, begin_change, clear_recheck, hold_stages, made_before,
    pass_recheck,
};
use crate::versions::{SourceVersion, latest_source};

/// 분석의 바탕이 되는 확정된 PRD.
pub struct ConfirmedPrd {
    version: SourceVersion,
    /// 읽을 때의 여섯 단계.
    stages: Stages,
}

impl ConfirmedPrd {
    /// 이 인스턴스의 확정된 PRD 를 읽는다. 확정돼 있지 않으면 거절한다.
    pub async fn read(pool: &PgPool, instance_id: i64) -> Result<Self, ApiError> {
        let mut held = begin_change(pool, instance_id).await?;
        let stages = hold_stages(&mut held, instance_id).await?;
        if !stages.is_confirmed(Stage::Prd) {
            return Err(ApiError::NotReady);
        }
        let version = latest_source(&mut held, instance_id, Stage::Prd).await?;
        let version = version.ok_or(ApiError::NotReady)?;
        Ok(Self { version, stages })
    }
}

/// PRD 를 분석하는 중. 단계를 차례로 돌리고, 모두 끝나면 한 번에 저장한다.
/// 도중에 실패하거나 멈추면 아무것도 남지 않는다.
pub struct Analysis {
    pub pool: PgPool,
    pub instance_id: i64,
    pub asking: Asking,
    pub prd: ConfirmedPrd,
    pub answers: Answers,
}

/// 분석의 단계 수. 지금은 구성 받기 하나다.
const STEPS: u32 = 1;

/// 분석의 단계가 이만큼 끝났다는 진행.
pub fn steps_done(done: u32) -> Progress {
    Progress {
        step: "analyzing".to_owned(),
        done: Some(done),
        total: Some(STEPS),
    }
}

/// AI 의 답이 점검에 걸렸다.
const BAD_FORMAT: TaskFailure = TaskFailure::Own {
    kind: "bad_format",
    detail: None,
};

impl Analysis {
    /// 끝까지 분석해 저장하고, 끝이나 분석하지 못한 까닭을 알린다.
    pub async fn run(self, turn: TaskTurn) {
        let end = self.analyze(&turn).await.unwrap_or_else(|end| end);
        turn.finish(end);
    }

    /// 단계를 차례로 돌린 뒤 저장한다. 도중에 끝나면 그 알림을 돌려준다.
    async fn analyze(&self, turn: &TaskTurn) -> Result<Notice, Notice> {
        turn.tell(steps_done(0));
        let options = self.receive_options(turn).await?;
        turn.tell(steps_done(1));
        self.keep(&options).await.map_err(Notice::failed)?;
        Ok(Notice::Done(json!({})))
    }

    /// 구성이 서로 다른 안 3종을 받는다. 점검에 걸리면 한 번만 다시 부탁한다.
    async fn receive_options(&self, turn: &TaskTurn) -> Result<Vec<TrdOption>, Notice> {
        let prompt = options_prompt(&self.prd.version.body, &self.answers);
        let problem = match self.ask_options(prompt.clone(), turn).await? {
            Ok(options) => return Ok(options),
            Err(problem) => problem,
        };
        let again = self.ask_options(again_prompt(&prompt, problem), turn);
        again.await?.map_err(|_| Notice::Failed(BAD_FORMAT))
    }

    /// 이 글로 AI 를 한 번 불러 안들을 읽는다. 답은 왔지만 점검에 걸렸으면 안쪽의 까닭으로 돌려준다.
    async fn ask_options(
        &self,
        prompt: String,
        turn: &TaskTurn,
    ) -> Result<Result<Vec<TrdOption>, Problem>, Notice> {
        let heard = self.asking.hear(Stage::Trd, prompt, turn, |_| ()).await?;
        Ok(read_options(&heard, &self.answers))
    }

    /// 분석 한 줄과 안 세 줄을 한 번에 저장한다.
    async fn keep(&self, options: &[TrdOption]) -> Result<(), ApiError> {
        let mut transaction = begin_change(&self.pool, self.instance_id).await?;
        let analysis = NewAnalysis {
            instance_id: self.instance_id,
            prd_version_id: self.prd.version.id,
            answers: &self.answers,
            options,
        };
        insert_analysis(&mut transaction, &analysis).await?;
        self.compare_prd(&mut transaction).await?;
        Ok(transaction.commit().await?)
    }

    /// 지금의 확정된 PRD 로 분석했으면 이 단계의 다시 확인을 지운다.
    /// 분석하는 사이에 PRD 의 새 버전이 생겼거나 PRD 에 다시 확인이 표시됐으면 이 단계에도 표시한다.
    async fn compare_prd(&self, connection: &mut PgConnection) -> Result<(), ApiError> {
        let (instance_id, before) = (self.instance_id, &self.prd.stages);
        let latest = latest_source(connection, instance_id, Stage::Prd).await?;
        if latest.is_none_or(|latest| latest.id != self.prd.version.id) {
            let change = new_prd_version(instance_id);
            return made_before(connection, change, Stage::Trd, before).await;
        }
        let now = hold_stages(connection, instance_id).await?;
        if now.is_confirmed(Stage::Prd) {
            return clear_recheck(connection, instance_id, Stage::Trd).await;
        }
        pass_recheck(connection, instance_id, Stage::Prd, Stage::Trd).await
    }
}

/// PRD 의 새 버전이 생겼다는 것. 확정은 그 버전을 만든 쪽이 이미 풀었다.
fn new_prd_version(instance_id: i64) -> StageChange {
    StageChange {
        instance_id,
        kind: Stage::Prd,
        what: ChangedContent::Version,
        unconfirms: false,
    }
}
