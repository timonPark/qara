use futures_util::stream::{self, Stream, StreamExt};
use serde_json::json;
use sqlx::{PgConnection, PgPool};

use super::maker::Maker;
use super::materials::changed_stage;
use super::one_at_a_time::MakingTurn;
use super::store::insert_version;
use crate::agreements::EarlierAgreement;
use crate::ai::{Answer, AnswerPart, Failure, FailureKind};
use crate::api_error::ApiError;
use crate::conversation::{Speaker, leave_message};
use crate::notices::{Notice, Progress, TaskFailure};
use crate::stages::{
    ChangedContent, OwnStage, StageChange, begin_change, clear_recheck, made_before,
};

/// 만든 버전을 저장할 곳. 갖고 있는 동안 그 단계에서 다른 만들기가 시작되지 않는다.
pub struct VersionPlace {
    pub pool: PgPool,
    pub stage: OwnStage,
    /// 만들기를 시작할 때 읽은 앞 단계들의 합의. 저장할 때의 것과 견준다.
    pub made_from: Vec<EarlierAgreement>,
    pub _turn: MakingTurn,
}

/// 결과물을 만드는 중. 도중에 버리면 AI 호출이 멈추고 아무것도 남지 않는다.
struct Making {
    place: VersionPlace,
    answer: Answer,
    maker: &'static Maker,
    /// 지금까지 받은 조각을 이은 것.
    heard: String,
}

/// AI 의 답을 받는 동안 진행을 알리고, 끝까지 오면 버전으로 저장한 뒤 그 번호를 싣고 끝난다.
pub fn keep_version(
    place: VersionPlace,
    maker: &'static Maker,
    answer: Answer,
) -> impl Stream<Item = Notice> + Send + use<> {
    let making = Making {
        place,
        answer,
        maker,
        heard: String::new(),
    };
    stream::unfold(Some(making), async |making| {
        let mut making = making?;
        let notice = making.next_notice().await;
        let goes_on = matches!(notice, Notice::Progress(_));
        Some((notice, goes_on.then_some(making)))
    })
}

impl Making {
    /// 다음에 알릴 것.
    async fn next_notice(&mut self) -> Notice {
        match self.answer.next().await {
            Some(AnswerPart::Chunk(text)) => {
                self.heard.push_str(&text);
                Notice::Progress(self.progress())
            }
            Some(AnswerPart::Done) => self.finish().await,
            Some(AnswerPart::Failed(failure)) => failed(failure),
            None => failed(FailureKind::Other),
        }
    }

    /// 답이 끝까지 왔다. 형식을 검사해 버전으로 저장한다.
    async fn finish(&mut self) -> Notice {
        let Some(body) = (self.maker.extract)(&self.heard) else {
            return Notice::Failed(BAD_FORMAT);
        };
        let kept = self.place.keep(body, self.maker.next_step).await;
        kept.map_or_else(failed, |number| Notice::Done(json!({ "number": number })))
    }

    /// 지금까지 받은 글자 수. 전체가 얼마인지는 알 수 없다.
    fn progress(&self) -> Progress {
        Progress {
            step: "writing".to_owned(),
            done: u32::try_from(self.heard.chars().count()).ok(),
            total: None,
        }
    }
}

/// 답에 온전한 결과물이 없었다.
const BAD_FORMAT: TaskFailure = TaskFailure::Own {
    kind: "bad_format",
    detail: None,
};

/// 만들지 못했다는 알림.
fn failed(failure: impl Into<Failure>) -> Notice {
    Notice::from(AnswerPart::Failed(failure.into()))
}

impl VersionPlace {
    /// 온전한 결과물을 새 버전으로 저장하고, 대화에 AI 의 말 한 줄을 함께 남긴다. 버전의 번호를 돌려준다.
    async fn keep(&self, body: &str, next_step: &str) -> Result<i32, ApiError> {
        let mut transaction = begin_change(&self.pool, self.stage.instance_id).await?;
        let number = insert_version(&mut transaction, self.stage.id, body).await?;
        self.compare_sources(&mut transaction).await?;
        let told = format!("버전 {number} 이 생겼습니다. {next_step}");
        leave_message(&mut transaction, self.stage.id, Speaker::Ai, &told).await?;
        transaction.commit().await?;
        Ok(number)
    }

    /// 지금의 앞 단계 합의로 만든 버전이면 다시 확인을 지운다.
    /// 만드는 사이에 합의가 바뀌었으면 이 버전에는 그것이 없으니 다시 확인을 표시한다.
    async fn compare_sources(&self, connection: &mut PgConnection) -> Result<(), ApiError> {
        let OwnStage {
            instance_id, kind, ..
        } = self.stage;
        let now = EarlierAgreement::read(&mut *connection, instance_id, kind).await?;
        let Some(changed) = changed_stage(&self.made_from, &now) else {
            return clear_recheck(connection, instance_id, kind).await;
        };
        let change = StageChange {
            instance_id,
            kind: changed,
            what: ChangedContent::Agreement,
            unconfirms: false,
        };
        made_before(connection, change, kind).await
    }
}
