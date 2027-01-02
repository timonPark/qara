//! 단계의 결과물을 AI 로 만드는 일이 함께 쓰는 것. AI 의 답을 끝까지 모으고, 하던 일을 이어서 보고, 멈춘다.
use axum::Router;
use axum::extract::{FromRequestParts, State};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use futures_util::stream::{self, StreamExt};

use crate::ai::{Ai, Answer, AnswerPart, FailureKind, Stage, failed_answer};
use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::notices::{Notice, respond_watching};
use crate::ongoing::{OngoingTasks, TaskTurn};
use crate::stages::OwnStage;

/// 만들고 있는 것의 주소.
pub fn routes() -> Router<AppState> {
    let making = get(watch).delete(stop);
    Router::new().route("/instances/{id}/stages/{kind}/making", making)
}

/// 주소가 가리키는, 결과물을 AI 로 만드는 내 단계. 다른 단계 종류에는 만들고 있는 것의 주소가 없다.
struct MadeStage(OwnStage);

impl FromRequestParts<AppState> for MadeStage {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let stage = OwnStage::from_request_parts(parts, state).await?;
        match stage.kind {
            Stage::Prototype | Stage::Prd | Stage::Trd => Ok(Self(stage)),
            Stage::Problem | Stage::Definition | Stage::Design => Err(ApiError::NotFound),
        }
    }
}

/// 만드는 중인 것을 지금까지의 진행부터 이어서 알린다. 마지막 만들기가 실패했으면 그 까닭을, 둘 다 아니면 없다고 답한다.
async fn watch(MadeStage(stage): MadeStage, State(ongoing): State<OngoingTasks>) -> Response {
    let watching = ongoing.watch(stage.id);
    watching.map_or_else(|| StatusCode::NO_CONTENT.into_response(), respond_watching)
}

/// 만들기를 멈춘다. 만드는 중이 아니어도, 그사이 다 만들었어도 멈춘 것과 똑같이 답한다.
async fn stop(MadeStage(stage): MadeStage, State(ongoing): State<OngoingTasks>) -> StatusCode {
    ongoing.stop(stage.id).await;
    StatusCode::NO_CONTENT
}

/// 누구의 연결로 AI 를 부르는가.
pub struct Asking {
    ai: Ai,
    account_id: i64,
}

impl Asking {
    /// 이 계정의 연결로 부른다.
    pub fn new(ai: Ai, account_id: i64) -> Self {
        Self { ai, account_id }
    }

    /// AI 를 불러 답을 끝까지 모은다. 조각이 올 때마다 지금까지 모은 글을 `tell` 에 알린다.
    /// 그사이 사람이 멈췄거나 답이 온전히 끝나지 않았으면 만들기를 끝낼 알림을 돌려준다. 돌려줄 때는 AI 호출도 끝나 있다.
    pub async fn hear(
        &self,
        kind: Stage,
        prompt: String,
        turn: &TaskTurn,
        tell: impl Fn(&str) + Send,
    ) -> Result<String, Notice> {
        let (mut answer, mut heard) = (self.ask(kind, prompt), String::new());
        // 답을 기다리는 동안에만 멈춘다. 저장을 멈추면 결과물이 남았는데도 멈췄다고 알릴 수 있다.
        while let Some(part) = turn.unless_stopped(answer.next()).await {
            match part.unwrap_or(AnswerPart::Failed(FailureKind::Other.into())) {
                AnswerPart::Chunk(text) => heard.push_str(&text),
                AnswerPart::Done => return Ok(heard),
                AnswerPart::Failed(failure) => return Err(Notice::failed(failure)),
            }
            tell(&heard);
        }
        Err(Notice::Stopped)
    }

    /// AI 를 부른다. 부르지 못한 것도 답의 실패로 알린다.
    fn ask(&self, kind: Stage, prompt: String) -> Answer {
        let (ai, account_id) = (self.ai.clone(), self.account_id);
        let asked = async move {
            let answer = ai.ask(account_id, kind, &prompt).await;
            answer.unwrap_or_else(|_| failed_answer(FailureKind::Other.into()))
        };
        stream::once(asked).flatten().boxed()
    }
}
