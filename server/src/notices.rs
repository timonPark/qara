//! 오래 걸리는 작업의 진행 알림을 `text/event-stream` 으로 흘려보낸다.
use std::time::Duration;

use axum::response::sse::{Event, KeepAlive};
use axum::response::{IntoResponse, Response, Sse};
use futures_util::{Stream, StreamExt};
use serde::Serialize;
use serde_json::{Value, json};

use crate::ai::{AnswerPart, Failure};

/// 아무 알림이 없는 동안 빈 줄을 보내는 간격. Next.js 서버는 300초 동안 조용한 응답을 끊는다.
const KEEP_ALIVE: Duration = Duration::from_secs(15);

/// 진행 알림 하나. 흐름은 `Done` 이나 `Failed` 하나로 끝난다.
#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    /// 지금 하는 일.
    Progress(Progress),
    /// 답의 조각.
    Chunk(String),
    /// 끝. 작업이 정한 결과를 싣는다. 실을 것이 없으면 빈 객체다.
    Done(Value),
    /// 실패로 끝났다.
    Failed(TaskFailure),
}

/// 지금 하는 일의 이름과, 알면 끝난 개수와 전체 개수.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Progress {
    /// 작업이 정한다.
    pub step: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub done: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u32>,
}

/// 작업이 실패한 종류와 세부 원인. AI 호출의 실패가 아닌 것은 작업이 종류의 이름을 정한다.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum TaskFailure {
    Ai(Failure),
    Own {
        kind: &'static str,
        detail: Option<&'static str>,
    },
}

/// 결과가 없는 작업은 AI 호출의 흐름을 그대로 알림으로 바꾸면 된다.
impl From<AnswerPart> for Notice {
    fn from(part: AnswerPart) -> Self {
        match part {
            AnswerPart::Chunk(text) => Self::Chunk(text),
            AnswerPart::Done => Self::Done(json!({})),
            AnswerPart::Failed(failure) => Self::Failed(TaskFailure::Ai(failure)),
        }
    }
}

/// 알림들을 오는 대로 내보내는 응답. 받는 쪽이 끊으면 `notices` 를 버린다.
pub fn respond(notices: impl Stream<Item = Notice> + Send + 'static) -> Response {
    let events = notices.map(|notice| notice.into_event());
    let keep_alive = KeepAlive::new().interval(KEEP_ALIVE);
    Sse::new(events).keep_alive(keep_alive).into_response()
}

impl Notice {
    /// `event` 에 알림의 이름, `data` 에 JSON 을 적는다.
    fn into_event(self) -> Result<Event, axum::Error> {
        let named = |name: &str| Event::default().event(name);
        match self {
            Self::Progress(progress) => named("progress").json_data(progress),
            Self::Chunk(text) => named("chunk").json_data(json!({ "text": text })),
            Self::Done(result) => named("done").json_data(result),
            Self::Failed(failure) => named("failed").json_data(failure),
        }
    }
}
