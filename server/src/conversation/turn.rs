use axum::response::Response;

use super::answering::{AnswerPlace, keep_answer};
use super::messages::{Message, Speaker};
use super::prompt::TalkPrompt;
use crate::agreements::{EarlierAgreement, StageAgreements};
use crate::ai::{Answer, FailureKind, failed_answer};
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::notices::respond;
use crate::stages::OwnStage;

/// AI 가 말할 차례인 대화.
pub struct Turn {
    pub account_id: i64,
    pub stage: OwnStage,
    pub purpose: &'static str,
    /// 이 단계의 대화 전체. 말한 순서대로다.
    pub messages: Vec<Message>,
}

impl Turn {
    /// AI 를 부르고, 답을 이 단계에 남기며 흘려보낸다. 마지막 말이 사람의 것이 아니면 거절한다.
    pub async fn answer(self, state: AppState) -> Result<Response, ApiError> {
        let last = self.messages.last();
        let last = last.filter(|last| last.speaker == Speaker::Person);
        let place = AnswerPlace {
            answered_id: last.ok_or(ApiError::NothingToAnswer)?.id,
            instance_id: self.stage.instance_id,
            stage_id: self.stage.id,
            pool: state.pool.clone(),
        };
        Ok(respond(keep_answer(place, self.ask(&state).await)))
    }

    /// AI 를 부른다. 사람의 말이 이미 남았으므로, 부르지 못한 것도 거절이 아니라 답의 실패로 알린다.
    async fn ask(&self, state: &AppState) -> Answer {
        let not_asked = |_| failed_answer(FailureKind::Other.into());
        self.try_to_ask(state).await.unwrap_or_else(not_asked)
    }

    /// 앞 단계들과 이 단계의 합의까지 넣은 글로 AI 를 부른다.
    async fn try_to_ask(&self, state: &AppState) -> Result<Answer, ApiError> {
        let (pool, stage) = (&state.pool, &self.stage);
        let earlier = EarlierAgreement::read(pool, stage.instance_id, stage.kind).await?;
        let agreements = StageAgreements::read(pool, stage.id).await?;
        let prompt = TalkPrompt {
            purpose: self.purpose,
            instance_name: &self.stage.instance_name,
            earlier: &earlier,
            agreements: &agreements,
            messages: &self.messages,
        };
        let prompt = prompt.compose();
        let answer = state.ai.ask(self.account_id, self.stage.kind, &prompt);
        answer.await
    }
}
