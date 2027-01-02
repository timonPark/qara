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

/// 진행 알림 하나. 흐름은 `Done`, `Failed`, `Stopped` 가운데 하나로 끝난다.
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
    /// 사람이 멈췄다.
    Stopped,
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

impl Notice {
    /// 흐름의 끝인가.
    pub fn is_end(&self) -> bool {
        matches!(self, Self::Done(_) | Self::Failed(_) | Self::Stopped)
    }

    /// AI 의 답을 받지 못했거나 저장하지 못해 끝났다는 알림.
    pub fn failed(failure: impl Into<Failure>) -> Self {
        Self::Failed(TaskFailure::Ai(failure.into()))
    }
}

/// 결과가 없는 작업은 AI 호출의 흐름을 그대로 알림으로 바꾸면 된다.
impl From<AnswerPart> for Notice {
    fn from(part: AnswerPart) -> Self {
        match part {
            AnswerPart::Chunk(text) => Self::Chunk(text),
            AnswerPart::Done => Self::Done(json!({})),
            AnswerPart::Failed(failure) => Self::failed(failure),
        }
    }
}

/// 이미 시작한 일을 이어서 보는 것.
pub struct Watching<Notices> {
    /// 무엇으로 하는 일인가. 시작한 쪽이 정한 이름이다.
    pub basis: &'static str,
    /// 마지막 알림부터 끝까지.
    pub notices: Notices,
}

/// 알림들을 오는 대로 내보내는 응답. 받는 쪽이 끊으면 `notices` 를 버린다.
pub fn respond(notices: impl Stream<Item = Notice> + Send + 'static) -> Response {
    stream_out(notices, None)
}

/// 이미 하고 있는 일의 알림들을 내보내는 응답. 시작한 화면과 같은 말을 하도록 알림마다 `basis` 를 더한다.
pub fn respond_watching(
    watching: Watching<impl Stream<Item = Notice> + Send + 'static>,
) -> Response {
    stream_out(watching.notices, Some(watching.basis))
}

/// 알림이 없는 동안에도 끊기지 않게 하며 흘려보낸다.
fn stream_out(
    notices: impl Stream<Item = Notice> + Send + 'static,
    basis: Option<&'static str>,
) -> Response {
    let events = notices.map(move |notice| notice.into_event(basis));
    let keep_alive = KeepAlive::new().interval(KEEP_ALIVE);
    Sse::new(events).keep_alive(keep_alive).into_response()
}

/// 알림에 실어 보내는 JSON.
#[derive(Serialize)]
struct Told<Content> {
    #[serde(flatten)]
    content: Content,
    /// 무엇으로 하는 일인가. 이어서 보는 알림에만 있다.
    #[serde(skip_serializing_if = "Option::is_none")]
    basis: Option<&'static str>,
}

impl Notice {
    /// `event` 에 알림의 이름, `data` 에 JSON 을 적는다.
    fn into_event(self, basis: Option<&'static str>) -> Result<Event, axum::Error> {
        let named = |name: &str| Event::default().event(name);
        match self {
            Self::Progress(content) => named("progress").json_data(Told { content, basis }),
            Self::Chunk(text) => {
                let content = json!({ "text": text });
                named("chunk").json_data(Told { content, basis })
            }
            Self::Done(content) => named("done").json_data(Told { content, basis }),
            Self::Failed(content) => named("failed").json_data(Told { content, basis }),
            Self::Stopped => {
                let content = json!({});
                named("stopped").json_data(Told { content, basis })
            }
        }
    }
}
