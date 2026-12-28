use futures_util::stream::{self, Stream, StreamExt};
use serde_json::json;
use sqlx::PgPool;

use super::messages::{Speaker, leave_message, messages_of};
use super::shown::ShownMessage;
use crate::agreements::StageAgreements;
use crate::ai::{Answer, AnswerPart, Failure, FailureKind};
use crate::api_error::ApiError;
use crate::notices::Notice;
use crate::stages::begin_change;

/// 답을 남길 곳.
pub struct AnswerPlace {
    pub pool: PgPool,
    pub instance_id: i64,
    pub stage_id: i64,
    /// 답하는 사람의 말의 번호.
    pub answered_id: i64,
}

/// 답을 받는 중. 도중에 버리면 AI 호출이 멈추고 아무것도 남지 않는다.
struct Answering {
    place: AnswerPlace,
    answer: Answer,
    /// 지금까지 받은 조각을 이은 것.
    heard: String,
}

/// AI 의 답을 오는 대로 알리고, 끝까지 오면 AI 의 말로 남긴 뒤 그 말을 싣고 끝난다.
pub fn keep_answer(place: AnswerPlace, answer: Answer) -> impl Stream<Item = Notice> + Send {
    let answering = Answering {
        place,
        answer,
        heard: String::new(),
    };
    stream::unfold(Some(answering), async |answering| {
        let mut answering = answering?;
        let notice = answering.next_notice().await;
        let goes_on = matches!(notice, Notice::Chunk(_));
        Some((notice, goes_on.then_some(answering)))
    })
}

impl Answering {
    /// 다음에 알릴 것.
    async fn next_notice(&mut self) -> Notice {
        match self.answer.next().await {
            Some(AnswerPart::Chunk(text)) => {
                self.heard.push_str(&text);
                Notice::Chunk(text)
            }
            Some(AnswerPart::Done) => {
                let kept = self.place.keep(&self.heard).await;
                kept.map_or_else(failed, |message| Notice::Done(json!(message)))
            }
            Some(AnswerPart::Failed(failure)) => failed(failure),
            None => failed(FailureKind::Other),
        }
    }
}

/// 답을 받지 못했다는 알림.
fn failed(failure: impl Into<Failure>) -> Notice {
    Notice::from(AnswerPart::Failed(failure.into()))
}

/// 저장하지 못한 답은 받지 못한 답이다. 까닭은 로그에 있다.
impl From<ApiError> for Failure {
    fn from(_: ApiError) -> Self {
        FailureKind::Other.into()
    }
}

impl AnswerPlace {
    /// 온전한 답을 AI 의 말로 남긴다. 빈 답은 답이 아니다. 그사이 다른 말이 이어졌으면, 엉뚱한 말 뒤에 붙지 않게 남기지 않는다.
    async fn keep(&self, body: &str) -> Result<ShownMessage, Failure> {
        let mut transaction = begin_change(&self.pool, self.instance_id).await?;
        let messages = messages_of(&mut *transaction, self.stage_id).await?;
        let moved_on = messages.last().map(|last| last.id) != Some(self.answered_id);
        if moved_on || body.trim().is_empty() {
            return Err(FailureKind::Other.into());
        }
        let kept = leave_message(&mut transaction, self.stage_id, Speaker::Ai, body).await?;
        transaction.commit().await.map_err(ApiError::from)?;
        // 방금 남긴 말의 제안은 아직 아무도 합의하지 않았다.
        Ok(ShownMessage::new(kept, &StageAgreements::default()))
    }
}
